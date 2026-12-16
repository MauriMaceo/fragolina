//MAYUSCULAS// PUENTE ENTRE LA UI DE SLINT Y EL ESTADO DE DOMINIO //

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use rusqlite::Connection;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::data::{catalog, db, repositories};
use crate::domain::date;
use crate::domain::models::{FeedbackMessage, FoodEntry, MealTotals, MealView};
use crate::domain::profile::{ActivityLevel, Gender, Goal, UserProfile};
use crate::domain::state::AppState;
use crate::domain::targets::{self, Targets};
use crate::{
    DailyRow, DayCardRow, FeedbackRow, FoodDraft, FoodEntryRow, FoodPreview, FoodRow,
    FoodVariantRow, MainWindow, MealRow, SourceRow, SummaryDayRow, SummaryMealRow,
};

//MAYUSCULAS// CONECTA LA BASE DE DATOS Y EL ESTADO CON LAS PROPIEDADES Y CALLBACKS //
pub fn setup(window: &MainWindow, database_path: &Path) {
    let connection = match db::open(database_path) {
        Ok(connection) => Rc::new(connection),
        Err(error) => {
            eprintln!("Error abriendo la base de datos: {error}");
            return;
        }
    };

    let today = date::today_iso();
    let state = match repositories::load_state(&connection, &today) {
        Ok(state) => Rc::new(RefCell::new(state)),
        Err(error) => {
            eprintln!("Error cargando el estado guardado: {error}");
            return;
        }
    };

    //MAYUSCULAS// LA FECHA ACTIVA SE FIJA A HOY Y SE PERSISTE AL ARRANCAR //
    if let Ok(app) = state.try_borrow()
        && let Err(error) = repositories::save_state(&connection, &app)
    {
        eprintln!("Error guardando la fecha activa: {error}");
    }

    //MAYUSCULAS// CARGA EL PERFIL, CALCULA LAS METAS Y LAS APLICA AL ESTADO //
    let profile = match repositories::load_profile(&connection) {
        Ok(profile) => profile,
        Err(error) => {
            eprintln!("Error cargando el perfil: {error}");
            UserProfile::default()
        }
    };
    let initial_targets = targets::compute_targets(&profile);
    if let Ok(mut app) = state.try_borrow_mut() {
        app.set_targets(initial_targets);
    }
    publish_profile(window, &profile);
    window.set_profile_summary(SharedString::from(summary_text(initial_targets)));

    //MAYUSCULAS// MODELO COMPARTIDO: SLINT EDITA LAS FILAS Y RUST LAS LEE AL GUARDAR //
    let names = match state.try_borrow() {
        Ok(app) => Rc::new(VecModel::from(to_shared(app.meal_names()))),
        Err(_) => return,
    };

    window.set_meal_count(state.try_borrow().map(|app| app.meal_count()).unwrap_or(0));
    window.set_meal_names(ModelRc::from(Rc::clone(&names)));

    if let Ok(app) = state.try_borrow() {
        publish(window, &app);
    }

    //MAYUSCULAS// AL ELEGIR OTRO NÚMERO DE COMIDAS SE RECALCULAN NOMBRES Y VISTAS //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let names = Rc::clone(&names);
        let weak = window.as_weak();

        window.on_resize_meals(move |count| {
            {
                let mut app = match state.try_borrow_mut() {
                    Ok(app) => app,
                    Err(_) => return,
                };
                app.resize_meals(count);
                names.set_vec(to_shared(app.meal_names()));

                if let Err(error) = repositories::save_state(&connection, &app) {
                    eprintln!("Error guardando el número de comidas: {error}");
                }
            }

            if let Some(window) = weak.upgrade()
                && let Ok(app) = state.try_borrow()
            {
                publish(&window, &app);
            }
        });
    }

    //MAYUSCULAS// AL GUARDAR SE LLEVAN AL ESTADO LOS NOMBRES ESCRITOS EN LA UI //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let names = Rc::clone(&names);
        let weak = window.as_weak();

        window.on_save_settings(move || {
            let edited = read_names(&names);

            {
                let mut app = match state.try_borrow_mut() {
                    Ok(app) => app,
                    Err(_) => return,
                };
                app.set_meal_names(edited);

                if let Err(error) = repositories::save_state(&connection, &app) {
                    eprintln!("Error guardando los nombres de las comidas: {error}");
                }
            }

            if let Some(window) = weak.upgrade()
                && let Ok(app) = state.try_borrow()
            {
                publish(&window, &app);
            }
        });
    }

    //MAYUSCULAS// EL PERFIL SE GUARDA CON DEBOUNCE Y RECALCULA LAS METAS EN VIVO //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_save_profile(move |name, age, gender, weight, height, activity, goal| {
            let profile = parse_profile(name, age, gender, weight, height, activity, goal);
            let targets = targets::compute_targets(&profile);

            if let Err(error) = repositories::save_profile(&connection, &profile) {
                eprintln!("Error guardando el perfil: {error}");
            }

            {
                let mut app = match state.try_borrow_mut() {
                    Ok(app) => app,
                    Err(_) => return,
                };
                app.set_targets(targets);
            }

            if let Some(window) = weak.upgrade() {
                window.set_profile_summary(SharedString::from(summary_text(targets)));
                if let Ok(app) = state.try_borrow() {
                    publish(&window, &app);
                }
            }
        });
    }

    //MAYUSCULAS// ABRE EL CALENDARIO CON LOS DÍAS PASADOS YA RESUMIDOS //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_open_calendar(move || {
            let Some(window) = weak.upgrade() else {
                return;
            };

            publish_calendar(&window, &connection);
            window.set_calendar_open(true);
        });
    }

    //MAYUSCULAS// ABRE EL RESUMEN NO EDITABLE DE UN DÍA PASADO //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_open_day_summary(move |iso| {
            let Some(window) = weak.upgrade() else {
                return;
            };
            let target = iso.as_str().to_string();

            //MAYUSCULAS// UNA FECHA INVÁLIDA NO ABRE NADA //
            if date::iso_to_days(&target).is_none() {
                return;
            }

            publish_day_summary(&window, &connection, &state, &target);
            window.set_day_summary_open(true);
        });
    }

    //MAYUSCULAS// ABRE EL BUSCADOR DEL CATÁLOGO CON TODOS LOS ALIMENTOS //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_open_food_search(move |meal_index| {
            let meal_name = match state.try_borrow() {
                Ok(app) => app
                    .meal_names()
                    .get(meal_index as usize)
                    .cloned()
                    .unwrap_or_default(),
                Err(_) => return,
            };

            let (rows, total) = catalog_rows(&connection, "", None);

            if let Some(window) = weak.upgrade() {
                window.set_search_meal(meal_index);
                window.set_search_meal_name(SharedString::from(meal_name));
                window.set_search_categories(ModelRc::new(VecModel::from(category_names(
                    &connection,
                ))));
                window.set_search_category(0);
                window.set_search_results(ModelRc::new(VecModel::from(rows)));
                window.set_search_total(total as i32);
                window.set_search_selected(FoodRow::default());
                window.set_search_variants(ModelRc::new(VecModel::from(Vec::new())));
                window.set_search_variant(1);
                window.set_search_amount(SharedString::from(""));
                window.set_search_text(SharedString::from(""));
                window.set_search_preview(empty_preview());
                window.set_search_nutrients(SharedString::from(""));
                window.set_search_open(true);
            }
        });
    }

    //MAYUSCULAS// FILTRA LOS RESULTADOS EN CADA TECLA, SIN ACENTOS NI MAYÚSCULAS //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_search_foods(move |text, category| {
            let category_name = category_name(&connection, category);
            let (rows, total) = catalog_rows(&connection, &text, category_name.as_deref());

            if let Some(window) = weak.upgrade() {
                window.set_search_results(ModelRc::new(VecModel::from(rows)));
                window.set_search_total(total as i32);
                window.set_search_selected(FoodRow::default());
                window.set_search_variants(ModelRc::new(VecModel::from(Vec::new())));
                window.set_search_variant(1);
                window.set_search_amount(SharedString::from(""));
                window.set_search_preview(empty_preview());
                window.set_search_nutrients(SharedString::from(""));
            }
        });
    }

    //MAYUSCULAS// AL TOCAR UN ALIMENTO SE ABRE SU PANEL DE PORCIÓN //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_select_food(move |food_id| {
            let Some(food) = catalog::find(&connection, i64::from(food_id))
                .ok()
                .flatten()
            else {
                return;
            };

            let variants = catalog::variants(&connection, food.id).unwrap_or_default();
            let default_variant = variants
                .iter()
                .position(|variant| (variant.multiplier - 1.0).abs() < 1e-9)
                .unwrap_or(0);

            let amount = if food.portion_type == "grams" {
                "100"
            } else {
                "1"
            };
            let variant_rows: Vec<FoodVariantRow> = variants
                .iter()
                .map(|variant| FoodVariantRow {
                    id: variant.id as i32,
                    size_label: SharedString::from(variant.size_label.as_str()),
                    multiplier: to_f32(variant.multiplier),
                })
                .collect();

            let default_multiplier = variants
                .get(default_variant)
                .map(|variant| variant.multiplier)
                .unwrap_or(1.0);

            if let Some(window) = weak.upgrade() {
                window.set_search_selected(food_row(&food));
                window.set_search_variants(ModelRc::new(VecModel::from(variant_rows)));
                window.set_search_variant(default_variant as i32);
                window.set_search_amount(SharedString::from(amount));
                window.set_search_preview(preview_row(
                    &food,
                    parse_amount(amount),
                    default_multiplier,
                ));
                window.set_search_nutrients(nutrients_text(&connection, food.id));
            }
        });
    }

    //MAYUSCULAS// VALIDA LA CANTIDAD EN RUST: ACEPTA COMA O PUNTO SEGÚN EL TECLADO //
    window.on_amount_ok(|text| {
        let amount = parse_amount(&text);
        amount.is_finite() && amount > 0.0
    });

    //MAYUSCULAS// CALCULA LA VISTA PREVIA DE LA PORCIÓN EN CADA TECLA O CAMBIO DE TAMAÑO //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_preview_catalog_food(move |food_id, amount_text, multiplier| {
            let Some(food) = catalog::find(&connection, i64::from(food_id))
                .ok()
                .flatten()
            else {
                return;
            };

            let preview = preview_row(&food, parse_amount(&amount_text), f64::from(multiplier));

            if let Some(window) = weak.upgrade() {
                window.set_search_preview(preview);
            }
        });
    }

    //MAYUSCULAS// AÑADE EL ALIMENTO DEL CATÁLOGO CON LOS MACROS YA CALCULADOS //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_add_catalog_food(move |food_id, amount_text, multiplier| {
            let Some(food) = catalog::find(&connection, i64::from(food_id))
                .ok()
                .flatten()
            else {
                return;
            };

            let Some(window) = weak.upgrade() else {
                return;
            };

            let amount = parse_amount(&amount_text);
            let input = catalog::to_input(&food, amount, f64::from(multiplier));

            //MAYUSCULAS// SOLO EN DEBUG: DEJA RASTRO DE QUÉ CANTIDAD LLEGÓ DESDE LA UI //
            #[cfg(debug_assertions)]
            eprintln!(
                "ADD_CATALOG food_id={} amount={} grams={} kcal={}",
                food_id, amount, input.grams, input.calories
            );

            //MAYUSCULAS// UNA PORCIÓN VACÍA O CERO NO SE GUARDA; EL DIÁLOGO SIGUE ABIERTO //
            if !input.is_valid() || input.grams <= 0.0 {
                return;
            }

            let meal_index = window.get_search_meal();
            let active_date = match state.try_borrow() {
                Ok(app) => app.current_date().to_string(),
                Err(_) => return,
            };

            let entry =
                match repositories::insert_entry(&connection, &active_date, meal_index, &input) {
                    Ok(entry) => entry,
                    Err(error) => {
                        eprintln!("Error guardando el alimento del catálogo: {error}");
                        return;
                    }
                };

            {
                let mut app = match state.try_borrow_mut() {
                    Ok(app) => app,
                    Err(_) => return,
                };
                app.add_entry(entry);
            }

            if let Ok(app) = state.try_borrow() {
                publish(&window, &app);
            }
            window.set_search_open(false);
        });
    }

    //MAYUSCULAS// PREGUNTA ANTES DE RETIRAR UN ALIMENTO DEL CATÁLOGO //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_open_catalog_delete_confirm(move |food_id| {
            let Some(food) = catalog::find(&connection, i64::from(food_id))
                .ok()
                .flatten()
            else {
                return;
            };

            if let Some(window) = weak.upgrade() {
                window.set_catalog_delete_food(food_id);
                window.set_catalog_delete_name(SharedString::from(food.name.as_str()));
                window.set_catalog_delete_open(true);
            }
        });
    }

    //MAYUSCULAS// DESACTIVA EL ALIMENTO Y LO RETIRA DE LOS RESULTADOS ABIERTOS //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_delete_catalog_food(move |food_id| {
            match catalog::deactivate(&connection, i64::from(food_id)) {
                Ok(updated) if updated > 0 => {}
                Ok(_) => return,
                Err(error) => {
                    eprintln!("Error desactivando el alimento del catálogo: {error}");
                    return;
                }
            }

            let Some(window) = weak.upgrade() else {
                return;
            };

            //MAYUSCULAS// QUITA LA FILA DEL MODELO COMPARTIDO PARA QUE DESAPAREZCA YA //
            let results = window.get_search_results();
            if let Some(model) = results.as_any().downcast_ref::<VecModel<FoodRow>>() {
                let position = (0..model.row_count())
                    .find(|index| model.row_data(*index).is_some_and(|row| row.id == food_id));

                if let Some(position) = position {
                    model.remove(position);
                }
            }

            //MAYUSCULAS// SI ERA EL ALIMENTO ELEGIDO, CIERRA SU PANEL DE PORCIÓN //
            if window.get_search_selected().id == food_id {
                window.set_search_selected(FoodRow::default());
                window.set_search_variants(ModelRc::new(VecModel::from(Vec::new())));
                window.set_search_variant(0);
                window.set_search_amount(SharedString::from(""));
                window.set_search_preview(empty_preview());
                window.set_search_nutrients(SharedString::from(""));
            }

            window.set_catalog_delete_open(false);
        });
    }

    //MAYUSCULAS// ABRE EL DIÁLOGO CON LOS DATOS DEL ALIMENTO QUE SE QUIERE AJUSTAR //
    {
        let state = Rc::clone(&state);
        let weak = window.as_weak();

        window.on_open_edit_food(move |meal_index, entry_id| {
            let draft = {
                let app = match state.try_borrow() {
                    Ok(app) => app,
                    Err(_) => return,
                };

                match app
                    .entries()
                    .iter()
                    .find(|entry| entry.id == i64::from(entry_id))
                {
                    Some(entry) => draft_from_entry(entry),
                    None => return,
                }
            };

            if let Some(window) = weak.upgrade() {
                window.set_food_form_meal(meal_index);
                window.set_food_form_entry(entry_id);
                window.set_food_form_draft(draft);
                window.set_food_form_open(true);
            }
        });
    }

    //MAYUSCULAS// ABRE EL MODAL DE CONFIRMACIÓN CON EL NOMBRE DEL ALIMENTO //
    {
        let state = Rc::clone(&state);
        let weak = window.as_weak();

        window.on_open_delete_confirm(move |meal_index, entry_id| {
            let name = match state.try_borrow() {
                Ok(app) => app
                    .entries()
                    .iter()
                    .find(|entry| entry.id == i64::from(entry_id))
                    .map(|entry| entry.name.clone()),
                Err(_) => None,
            };

            let Some(name) = name else {
                return;
            };

            if let Some(window) = weak.upgrade() {
                window.set_delete_meal(meal_index);
                window.set_delete_entry(entry_id);
                window.set_delete_name(SharedString::from(name));
                window.set_delete_open(true);
            }
        });
    }

    //MAYUSCULAS// AJUSTA LA PORCIÓN DE UNA ENTRADA YA GUARDADA //
    //MAYUSCULAS// LOS MACROS SE ESCALAN DESDE EL REGISTRO ORIGINAL, NUNCA SE TECLEAN //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_save_food(move |_meal_index, entry_id, draft| {
            if entry_id < 0 {
                return;
            }

            let grams = f64::from(draft.grams);
            if !grams.is_finite() || grams <= 0.0 {
                return;
            }

            let stored = match state.try_borrow() {
                Ok(app) => app
                    .entries()
                    .iter()
                    .find(|entry| entry.id == i64::from(entry_id))
                    .cloned(),
                Err(_) => None,
            };

            let Some(stored) = stored else {
                return;
            };

            if stored.grams <= 0.0 {
                return;
            }

            //MAYUSCULAS// LA PORCIÓN ES PROPORCIONAL: LOS MACROS CONSERVAN SU PROPORCIÓN //
            let factor = grams / stored.grams;
            let entry = FoodEntry {
                id: stored.id,
                meal_index: stored.meal_index,
                name: stored.name.clone(),
                grams,
                calories: stored.calories * factor,
                protein: stored.protein * factor,
                carbs: stored.carbs * factor,
                fat: stored.fat * factor,
                sodium: stored.sodium * factor,
                fiber: stored.fiber * factor,
            };

            let saved = repositories::update_entry(&connection, &entry).map(|()| entry);

            let entry = match saved {
                Ok(entry) => entry,
                Err(error) => {
                    eprintln!("Error guardando el alimento: {error}");
                    return;
                }
            };

            {
                let mut app = match state.try_borrow_mut() {
                    Ok(app) => app,
                    Err(_) => return,
                };

                app.replace_entry(entry);
            }

            if let Some(window) = weak.upgrade() {
                if let Ok(app) = state.try_borrow() {
                    publish(&window, &app);
                }
                window.set_food_form_open(false);
            }
        });
    }

    //MAYUSCULAS// PUBLICA LAS FUENTES CON SUS CONTEOS REALES ANTES DE ABRIR LA PANTALLA //
    {
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_open_data_sources(move || {
            if let Some(window) = weak.upgrade() {
                window.set_source_rows(ModelRc::new(VecModel::from(source_rows(&connection))));
                window.set_sources_version(SharedString::from(sources_footer(&connection)));
                window.set_sources_open(true);
            }
        });
    }

    //MAYUSCULAS// ELIMINA UN ALIMENTO, PERSISTE Y REPUBLICA TODO //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_delete_food(move |_meal_index, entry_id| {
            let id = i64::from(entry_id);

            match repositories::delete_entry(&connection, id) {
                Ok(()) => {
                    {
                        let mut app = match state.try_borrow_mut() {
                            Ok(app) => app,
                            Err(_) => return,
                        };
                        app.remove_entry(id);
                    }

                    if let Some(window) = weak.upgrade() {
                        if let Ok(app) = state.try_borrow() {
                            publish(&window, &app);
                        }
                        window.set_delete_open(false);
                    }
                }
                Err(error) => eprintln!("Error eliminando el alimento: {error}"),
            }
        });
    }
}

//MAYUSCULAS// NOMBRES DE CATEGORÍA CON "TODAS" DELANTE PARA LOS CHIPS //
fn category_names(connection: &Connection) -> Vec<SharedString> {
    let mut names = vec![SharedString::from("Todas")];

    //MAYUSCULAS// "RECIENTES" SOLO APARECE SI YA HAY HISTORIAL DE ALIMENTOS //
    if has_recent(connection) {
        names.push(SharedString::from("Recientes"));
    }

    if let Ok(categories) = catalog::categories(connection) {
        names.extend(
            categories
                .iter()
                .map(|category| SharedString::from(category.as_str())),
        );
    }

    names
}

//MAYUSCULAS// TRADUCE EL ÍNDICE DE CHIP A CATEGORÍA; CERO ES "TODAS" //
fn category_name(connection: &Connection, index: i32) -> Option<String> {
    if index <= 0 {
        return None;
    }

    //MAYUSCULAS// EL CHIP EXTRA DESPLAZA LAS CATEGORÍAS REALES UNA POSICIÓN //
    let offset = i32::from(has_recent(connection));
    if offset == 1 && index == 1 {
        return Some(String::from("Recientes"));
    }

    catalog::categories(connection)
        .ok()?
        .get((index - 1 - offset) as usize)
        .cloned()
}

//MAYUSCULAS// INDICA SI HAY AL MENOS UN ALIMENTO EN EL HISTORIAL DE ENTRADAS //
fn has_recent(connection: &Connection) -> bool {
    catalog::recent(connection, 1)
        .map(|foods| !foods.is_empty())
        .unwrap_or(false)
}

//MAYUSCULAS// MÁXIMO DE FILAS ENVIADAS A SLINT: EL RESTO SE CUENTA EN EL PIE //
const MAX_SEARCH_ROWS: usize = 60;

//MAYUSCULAS// BUSCA EN EL CATÁLOGO Y CONVIERTE EL RESULTADO EN FILAS DE SLINT //
fn catalog_rows(
    connection: &Connection,
    text: &str,
    category: Option<&str>,
) -> (Vec<FoodRow>, usize) {
    //MAYUSCULAS// "RECIENTES" NO ES UNA CATEGORÍA REAL: SALE DEL HISTORIAL DE ENTRADAS //
    if category == Some("Recientes") {
        let needle = catalog::normalize(text);
        let foods: Vec<_> = catalog::recent(connection, 24)
            .unwrap_or_default()
            .into_iter()
            .filter(|food| needle.is_empty() || catalog::normalize(&food.name).contains(&needle))
            .collect();
        let total = foods.len();
        let rows = foods.iter().take(MAX_SEARCH_ROWS).map(food_row).collect();

        return (rows, total);
    }

    match catalog::search(connection, text, category) {
        Ok(foods) => {
            let total = foods.len();
            let rows = foods.iter().take(MAX_SEARCH_ROWS).map(food_row).collect();

            (rows, total)
        }
        Err(error) => {
            eprintln!("Error buscando en el catálogo: {error}");
            (Vec::new(), 0)
        }
    }
}

//MAYUSCULAS// FILAS DE LA PANTALLA DE FUENTES CON LOS CONTEOS DEL CATÁLOGO //
fn source_rows(connection: &Connection) -> Vec<SourceRow> {
    let counts = catalog::source_counts(connection).unwrap_or_default();
    let count_of = |source: &str| {
        counts
            .iter()
            .find(|(name, _)| name == source)
            .map(|(_, count)| *count)
            .unwrap_or(0)
    };

    //MAYUSCULAS// PRIMERO LAS TABLAS PUBLICADAS, DESPUÉS LAS RECETAS PROPIAS //
    let mut rows = vec![
        SourceRow {
            name: SharedString::from("USDA FoodData Central"),
            license: SharedString::from("Dominio público (CC0)"),
            description: SharedString::from(
                "Departamento de Agricultura de EE. UU. Valores por 100 g de alimentos básicos, cortes y productos preparados.",
            ),
            count: food_count_label(count_of("USDA")),
        },
        SourceRow {
            name: SharedString::from("BEDCA"),
            license: SharedString::from("Uso libre citando la fuente"),
            description: SharedString::from(
                "Base de Datos Española de Composición de Alimentos. Valores por 100 g de alimentos genéricos y cocidos.",
            ),
            count: food_count_label(count_of("BEDCA")),
        },
        SourceRow {
            name: SharedString::from("Recetas calculadas"),
            license: SharedString::from("Cálculo propio sobre USDA y BEDCA"),
            description: SharedString::from(
                "Platillos definidos con ingredientes y gramos: picadillo, milanesa de res y pollo a la poblana. Los macros se suman de las tablas anteriores.",
            ),
            count: food_count_label(count_of("receta")),
        },
        SourceRow {
            name: SharedString::from("Platillos estimados"),
            license: SharedString::from("Elaboración propia del proyecto"),
            description: SharedString::from(
                "Estimaciones a partir de recetas caseras y porciones típicas: moles, gorditas, empanadas, tamales y antojitos.",
            ),
            count: food_count_label(count_of("manual")),
        },
    ];

    //MAYUSCULAS// LOS MICRONUTRIENTES SE MUESTRAN COMO UNA FUENTE MÁS //
    let with_nutrients = catalog::nutrient_food_count(connection).unwrap_or(0);
    rows.push(SourceRow {
        name: SharedString::from("Vitaminas y minerales"),
        license: SharedString::from("Mismas tablas: USDA y BEDCA"),
        description: SharedString::from(
            "Cada valor se guarda por 100 g de alimento y la ficha muestra los cuatro principales con su unidad.",
        ),
        count: food_count_label(with_nutrients),
    });

    rows
}

//MAYUSCULAS// PIE DE LA PANTALLA: VERSIÓN, TAMAÑO DEL CATÁLOGO Y MODO OFFLINE //
fn sources_footer(connection: &Connection) -> String {
    let total: i64 = catalog::source_counts(connection)
        .unwrap_or_default()
        .iter()
        .map(|(_, count)| *count)
        .sum();

    format!(
        "Fragolina {} · {total} alimentos · sin conexión",
        env!("CARGO_PKG_VERSION")
    )
}

//MAYUSCULAS// ETIQUETA DE CONTEO EN SINGULAR O PLURAL //
fn food_count_label(count: i64) -> SharedString {
    match count {
        1 => SharedString::from("1 alimento"),
        _ => SharedString::from(format!("{count} alimentos")),
    }
}

//MAYUSCULAS// CONVIERTE UN ALIMENTO DEL CATÁLOGO EN UNA FILA DE SLINT //
fn food_row(food: &catalog::FoodRecord) -> FoodRow {
    FoodRow {
        id: food.id as i32,
        name: SharedString::from(food.name.as_str()),
        category: SharedString::from(food.category.as_str()),
        portion_type: SharedString::from(food.portion_type.as_str()),
        base_grams: to_f32(food.base_grams),
        calories: to_f32(food.calories),
        protein: to_f32(food.protein),
        carbs: to_f32(food.carbs),
        fat: to_f32(food.fat),
        sodium: to_f32(food.sodium),
        fiber: to_f32(food.fiber),
        detail: SharedString::from(food_detail(food)),
    }
}

//MAYUSCULAS// LÍNEA COMPACTA CON LOS MICRONUTRIENTES DEL ALIMENTO ELEGIDO //
fn nutrients_text(connection: &Connection, food_id: i64) -> SharedString {
    let Ok(nutrients) = catalog::nutrients(connection, food_id) else {
        return SharedString::from("");
    };

    if nutrients.is_empty() {
        return SharedString::from("");
    }

    //MAYUSCULAS// CUATRO COMO MUCHO: LA LÍNEA DEBE CABER EN UNA PANTALLA DE 360 PX //
    let parts: Vec<String> = nutrients
        .iter()
        .take(4)
        .map(|nutrient| {
            format!(
                "{} {} {}",
                catalog::nutrient_label(&nutrient.nutrient),
                compact_amount(nutrient.amount),
                catalog::nutrient_unit(&nutrient.nutrient)
            )
        })
        .collect();

    SharedString::from(format!("{} (por 100 g)", parts.join(" · ")))
}

//MAYUSCULAS// CIFRA CORTA SEGÚN SU MAGNITUD: 123, 8.7 O 0.73 //
fn compact_amount(value: f64) -> String {
    if value >= 10.0 {
        format!("{value:.0}")
    } else if value >= 1.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.2}")
    }
}

//MAYUSCULAS// VISTA PREVIA VACÍA CUANDO NO HAY CANTIDAD VÁLIDA O NO HAY ALIMENTO //
fn empty_preview() -> FoodPreview {
    FoodPreview {
        text: SharedString::from("—"),
        valid: false,
    }
}

//MAYUSCULAS// CALCULA LA PORCIÓN CON EL MISMO MOTOR QUE GUARDA LA ENTRADA //
fn preview_row(food: &catalog::FoodRecord, amount: f64, multiplier: f64) -> FoodPreview {
    if !amount.is_finite() || amount <= 0.0 {
        return empty_preview();
    }

    let input = catalog::to_input(food, amount, multiplier);
    if !input.is_valid() || input.grams <= 0.0 {
        return empty_preview();
    }

    FoodPreview {
        text: SharedString::from(format!(
            "{} g → {} kcal · {} P · {} C · {} G",
            input.grams.round(),
            input.calories.round(),
            input.protein.round(),
            input.carbs.round(),
            input.fat.round()
        )),
        valid: true,
    }
}

//MAYUSCULAS// SUBTÍTULO DE LA FILA: PORCIÓN, CALORÍAS Y FUENTE DEL DATO //
fn food_detail(food: &catalog::FoodRecord) -> String {
    let source = source_label(&food.source);

    match food.portion_type.as_str() {
        "unit" => format!(
            "Por unidad ({} g) · {:.0} kcal · {source}",
            food.base_grams.round(),
            food.calories
        ),
        "size" => format!(
            "Por tamaño ({} g) · {:.0} kcal · {source}",
            food.base_grams.round(),
            food.calories
        ),
        _ => format!("Por 100 g · {:.0} kcal · {source}", food.calories),
    }
}

//MAYUSCULAS// NOMBRE CORTO DE LA FUENTE QUE VE EL USUARIO EN CADA FILA //
fn source_label(source: &str) -> &str {
    match source {
        "BEDCA" => "BEDCA",
        "USDA" => "USDA",
        "receta" => "receta calculada",
        _ => "estimación",
    }
}

//MAYUSCULAS// REPUBLICA COMIDAS, TOTALES Y FEEDBACK TRAS CADA CAMBIO //
fn publish(window: &MainWindow, state: &AppState) {
    let meals = state.meals();
    let meal_rows: Vec<MealRow> = meals
        .iter()
        .map(|meal| meal_row(meal, state.entries()))
        .collect();
    window.set_meals(ModelRc::new(VecModel::from(meal_rows)));

    //MAYUSCULAS// EL FEEDBACK DEL DÍA USA MEAL-INDEX -1 //
    let daily = state.daily();
    let daily_feedback: Vec<FeedbackRow> = daily
        .messages
        .iter()
        .map(|message| feedback_row(-1, message))
        .collect();
    window.set_daily_feedback(ModelRc::new(VecModel::from(daily_feedback)));

    window.set_daily(daily_row(
        state.day_totals(),
        daily.overall.code(),
        &state.targets(),
    ));
    window.set_long_date(SharedString::from(date::long_display_from_iso(
        state.current_date(),
    )));
}

//MAYUSCULAS// TECHO DE DÍAS DEL CALENDARIO PARA NO CREAR CIENTOS DE CARDS //
const CALENDAR_MAX_DAYS: i32 = 90;

//MAYUSCULAS// DÍA MÁS ANTIGUO DEL CALENDARIO: INSTALACIÓN O TECHO DE 90 DÍAS //
fn calendar_start(install: &str, today: &str) -> String {
    let floor = date::add_days(today, -CALENDAR_MAX_DAYS);

    match (date::iso_to_days(install), date::iso_to_days(&floor)) {
        (Some(install_days), Some(floor_days)) if install_days > floor_days => install.to_string(),
        _ => floor,
    }
}

//MAYUSCULAS// PUBLICA LAS CARDS DEL CALENDARIO: DESDE AYER HASTA LA INSTALACIÓN O 90 DÍAS //
fn publish_calendar(window: &MainWindow, connection: &Connection) {
    let today = date::today_iso();
    let install = repositories::install_date(connection).unwrap_or_else(|error| {
        eprintln!("Error leyendo la fecha de instalación: {error}");
        today.clone()
    });

    //MAYUSCULAS// EL SUELO ES EL DÍA MÁS RECIENTE ENTRE INSTALACIÓN Y HOY MENOS 90 DÍAS //
    let start = calendar_start(&install, &today);

    let summaries =
        repositories::day_totals_between(connection, &start, &today).unwrap_or_else(|error| {
            eprintln!("Error cargando los totales del calendario: {error}");
            Vec::new()
        });

    //MAYUSCULAS// SE RECORREN TODOS LOS DÍAS DEL RANGO, HAYA O NO ENTRADAS //
    let days = date::dates_between(&start, &today);
    let mut rows = Vec::with_capacity(days.len());

    for iso in days.iter().rev() {
        let totals = summaries.iter().find(|summary| &summary.date == iso);

        let row = match totals {
            Some(summary) => DayCardRow {
                date: SharedString::from(iso.as_str()),
                label: SharedString::from(date::short_display_from_iso(iso)),
                totals: SharedString::from(format!(
                    "{} kcal · {} P · {} C · {} G",
                    grouped(summary.calories),
                    grouped(summary.protein),
                    grouped(summary.carbs),
                    grouped(summary.fat)
                )),
                counts: SharedString::from(format!(
                    "{} · {}",
                    count_label(summary.meal_count, "comida", "comidas"),
                    count_label(summary.food_count, "alimento", "alimentos")
                )),
                has_entries: true,
            },
            None => DayCardRow {
                date: SharedString::from(iso.as_str()),
                label: SharedString::from(date::short_display_from_iso(iso)),
                totals: SharedString::from(""),
                counts: SharedString::from(""),
                has_entries: false,
            },
        };

        rows.push(row);
    }

    window.set_calendar_days(ModelRc::new(VecModel::from(rows)));
}

//MAYUSCULAS// PUBLICA EL RESUMEN READ-ONLY DE UN DÍA PASADO CONCRETO //
fn publish_day_summary(
    window: &MainWindow,
    connection: &Connection,
    state: &Rc<RefCell<AppState>>,
    target: &str,
) {
    let entries = repositories::load_entries(connection, target).unwrap_or_else(|error| {
        eprintln!("Error cargando las entradas del día: {error}");
        Vec::new()
    });

    //MAYUSCULAS// LOS TOTALES DEL DÍA SUMAN TODAS LAS ENTRADAS, TAMBIÉN LAS DE COMIDAS INACTIVAS //
    let totals = MealTotals::from_entries(entries.iter());

    window.set_summary_date(SharedString::from(date::short_display_from_iso(target)));
    window.set_summary_day(SummaryDayRow {
        calories: SharedString::from(format!("{} kcal", grouped(totals.calories))),
        protein: SharedString::from(format!("{} g", grouped(totals.protein))),
        carbs: SharedString::from(format!("{} g", grouped(totals.carbs))),
        fat: SharedString::from(format!("{} g", grouped(totals.fat))),
    });
    window.set_summary_has_entries(!entries.is_empty());

    //MAYUSCULAS// NOMBRES GLOBALES: UNA COMIDA REDUCIDA CONSERVA EL SUYO EN EL HISTÓRICO //
    let (names, detached) = match state.try_borrow() {
        Ok(app) => (app.meal_names().to_vec(), app.detached_names().to_vec()),
        Err(_) => (Vec::new(), Vec::new()),
    };

    let mut indices: Vec<i32> = entries
        .iter()
        .map(|entry| entry.meal_index)
        .filter(|index| *index >= 0)
        .collect();
    indices.sort_unstable();
    indices.dedup();

    let rows: Vec<SummaryMealRow> = indices
        .iter()
        .map(|index| {
            let meal_entries: Vec<&FoodEntry> = entries
                .iter()
                .filter(|entry| entry.meal_index == *index)
                .collect();
            let meal_totals = MealTotals::from_entries(meal_entries.iter().copied());
            let foods: Vec<SharedString> = meal_entries
                .iter()
                .map(|entry| SharedString::from(capitalize_first(&entry.name)))
                .collect();
            let position = *index as usize;
            let name = names
                .get(position)
                .cloned()
                .or_else(|| detached.get(position.saturating_sub(names.len())).cloned());

            SummaryMealRow {
                name: SharedString::from(name.unwrap_or_else(|| format!("Comida {}", index + 1))),
                foods: ModelRc::new(VecModel::from(foods)),
                totals: SharedString::from(format!(
                    "{} kcal · {} P · {} C · {} G",
                    grouped(meal_totals.calories),
                    grouped(meal_totals.protein),
                    grouped(meal_totals.carbs),
                    grouped(meal_totals.fat)
                )),
            }
        })
        .collect();

    window.set_summary_meals(ModelRc::new(VecModel::from(rows)));
}

//MAYUSCULAS// REDONDEA Y AGRUPA MILES CON COMA PARA LAS CIFRAS DEL CALENDARIO //
fn grouped(value: f64) -> String {
    let rounded = value.round() as i64;
    let digits = rounded.unsigned_abs().to_string();
    let mut out = String::new();

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }

    if rounded < 0 { format!("-{out}") } else { out }
}

//MAYUSCULAS// ETIQUETA SINGULAR O PLURAL PARA LOS CONTADORES DEL CALENDARIO //
fn count_label(count: i32, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}

//MAYUSCULAS// CONVIERTE UNA ENTRADA DEL DOMINIO EN UNA FILA DE SLINT //
fn food_entry_row(entry: &FoodEntry) -> FoodEntryRow {
    FoodEntryRow {
        id: entry.id as i32,
        meal_index: entry.meal_index,
        name: SharedString::from(entry.name.as_str()),
        grams: to_f32(entry.grams),
        calories: to_f32(entry.calories),
        protein: to_f32(entry.protein),
        carbs: to_f32(entry.carbs),
        fat: to_f32(entry.fat),
        sodium: to_f32(entry.sodium),
        fiber: to_f32(entry.fiber),
    }
}

//MAYUSCULAS// CONVIERTE LA VISTA DE UNA COMIDA EN UNA CARD DE SLINT //
fn meal_row(meal: &MealView, entries: &[FoodEntry]) -> MealRow {
    //MAYUSCULAS// SOLO LOS ALIMENTOS DE ESTA COMIDA, EN ORDEN DE REGISTRO //
    let meal_entries: Vec<FoodEntryRow> = entries
        .iter()
        .filter(|entry| entry.meal_index == meal.index)
        .map(food_entry_row)
        .collect();

    //MAYUSCULAS// SOLO LOS NOMBRES DE ESOS MISMOS ALIMENTOS, EN ORDEN //
    let foods = meal_entries
        .iter()
        .map(|entry| SharedString::from(capitalize_first(&entry.name)))
        .collect::<Vec<_>>();

    //MAYUSCULAS// SOLO LOS MENSAJES DE FEEDBACK DE ESTA COMIDA //
    let messages: Vec<FeedbackRow> = meal
        .messages
        .iter()
        .map(|message| feedback_row(meal.index, message))
        .collect();

    MealRow {
        index: meal.index,
        name: SharedString::from(meal.name.as_str()),
        foods: ModelRc::new(VecModel::from(foods)),
        entries: ModelRc::new(VecModel::from(meal_entries)),
        messages: ModelRc::new(VecModel::from(messages)),
        entry_count: meal.entry_count,
        feedback_count: meal.messages.len() as i32,
        calories: to_f32(meal.totals.calories),
        protein: to_f32(meal.totals.protein),
        carbs: to_f32(meal.totals.carbs),
        fat: to_f32(meal.totals.fat),
        sodium: to_f32(meal.totals.sodium),
        fiber: to_f32(meal.totals.fiber),
        grams: to_f32(meal.totals.grams),
        overall: meal.overall.code(),
        headline: SharedString::from(
            meal.messages
                .first()
                .map(|message| message.title.as_str())
                .unwrap_or(""),
        ),
        subline: SharedString::from(
            meal.messages
                .get(1)
                .map(|message| message.title.as_str())
                .unwrap_or(""),
        ),
    }
}

//MAYUSCULAS// CONVIERTE UN MENSAJE DE FEEDBACK EN UNA FILA DE SLINT //
fn feedback_row(meal_index: i32, message: &FeedbackMessage) -> FeedbackRow {
    FeedbackRow {
        meal_index,
        level: message.level.code(),
        title: SharedString::from(message.title.as_str()),
        detail: SharedString::from(message.detail.as_str()),
    }
}

//MAYUSCULAS// TOTALES DEL DÍA CON EL PROGRESO DE CADA BARRA HACIA SU OBJETIVO //
fn daily_row(totals: MealTotals, overall: i32, targets: &Targets) -> DailyRow {
    DailyRow {
        calories: to_f32(totals.calories),
        protein: to_f32(totals.protein),
        carbs: to_f32(totals.carbs),
        fat: to_f32(totals.fat),
        sodium: to_f32(totals.sodium),
        fiber: to_f32(totals.fiber),
        grams: to_f32(totals.grams),
        calories_target: to_f32(targets.calories),
        protein_target: to_f32(targets.protein),
        carbs_target: to_f32(targets.carbs),
        fat_target: to_f32(targets.fat),
        calories_ratio: targets::fill_ratio(totals.calories, targets.calories),
        protein_ratio: targets::fill_ratio(totals.protein, targets.protein),
        carbs_ratio: targets::fill_ratio(totals.carbs, targets.carbs),
        fat_ratio: targets::fill_ratio(totals.fat, targets.fat),
        overall,
    }
}

//MAYUSCULAS// VUELCA EL PERFIL CARGADO EN LAS PROPIEDADES EDITABLES DE SLINT //
fn publish_profile(window: &MainWindow, profile: &UserProfile) {
    window.set_profile_name(SharedString::from(profile.name.clone()));
    window.set_profile_age(SharedString::from(profile.age.to_string()));
    window.set_profile_gender(gender_index(profile.gender));
    window.set_profile_weight(SharedString::from(format!("{:.1}", profile.weight_kg)));
    window.set_profile_height(SharedString::from(format!("{:.0}", profile.height_cm)));
    window.set_profile_activity(activity_index(profile.activity));
    window.set_profile_goal(goal_index(profile.goal));
}

//MAYUSCULAS// TEXTO DEL RESUMEN DE METAS QUE SE MUESTRA EN CONFIGURACIÓN //
fn summary_text(targets: Targets) -> String {
    format!(
        "{:.0} kcal · {:.0} P · {:.0} C · {:.0} G",
        targets.calories, targets.protein, targets.carbs, targets.fat
    )
}

//MAYUSCULAS// CONVIERTE LOS CAMPOS DE LA UI EN UN PERFIL VÁLIDO //
fn parse_profile(
    name: SharedString,
    age: SharedString,
    gender: i32,
    weight: SharedString,
    height: SharedString,
    activity: i32,
    goal: i32,
) -> UserProfile {
    let defaults = UserProfile::default();

    UserProfile {
        name: name.as_str().to_string(),
        age: age.as_str().trim().parse::<i32>().unwrap_or(defaults.age),
        gender: gender_from_index(gender),
        weight_kg: parse_decimal(weight.as_str()).unwrap_or(defaults.weight_kg),
        height_cm: parse_decimal(height.as_str()).unwrap_or(defaults.height_cm),
        activity: activity_from_index(activity),
        goal: goal_from_index(goal),
    }
    .sanitized()
}

//MAYUSCULAS// ACEPTA COMA O PUNTO COMO SEPARADOR DECIMAL //
fn parse_decimal(value: &str) -> Option<f64> {
    value.trim().replace(',', ".").parse::<f64>().ok()
}

fn gender_index(gender: Gender) -> i32 {
    match gender {
        Gender::Male => 0,
        Gender::Female => 1,
        Gender::Other => 2,
    }
}

fn gender_from_index(index: i32) -> Gender {
    match index {
        1 => Gender::Female,
        2 => Gender::Other,
        _ => Gender::Male,
    }
}

fn activity_index(activity: ActivityLevel) -> i32 {
    match activity {
        ActivityLevel::Sedentary => 0,
        ActivityLevel::Light => 1,
        ActivityLevel::Moderate => 2,
        ActivityLevel::Intense => 3,
        ActivityLevel::VeryIntense => 4,
    }
}

fn activity_from_index(index: i32) -> ActivityLevel {
    match index {
        0 => ActivityLevel::Sedentary,
        1 => ActivityLevel::Light,
        3 => ActivityLevel::Intense,
        4 => ActivityLevel::VeryIntense,
        _ => ActivityLevel::Moderate,
    }
}

fn goal_index(goal: Goal) -> i32 {
    match goal {
        Goal::Lose => 0,
        Goal::Maintain => 1,
        Goal::Gain => 2,
        Goal::Muscle => 3,
    }
}

fn goal_from_index(index: i32) -> Goal {
    match index {
        0 => Goal::Lose,
        2 => Goal::Gain,
        3 => Goal::Muscle,
        _ => Goal::Maintain,
    }
}

//MAYUSCULAS// RELLENA EL FORMULARIO CON LOS DATOS DE UNA ENTRADA EXISTENTE //
fn draft_from_entry(entry: &FoodEntry) -> FoodDraft {
    FoodDraft {
        name: SharedString::from(entry.name.as_str()),
        grams: to_f32(entry.grams),
        calories: to_f32(entry.calories),
        protein: to_f32(entry.protein),
        carbs: to_f32(entry.carbs),
        fat: to_f32(entry.fat),
        sodium: to_f32(entry.sodium),
        fiber: to_f32(entry.fiber),
    }
}

//MAYUSCULAS// ACEPTA COMA O PUNTO COMO SEPARADOR; UN TEXTO INVÁLIDO VALE CERO //
fn parse_amount(text: &str) -> f64 {
    text.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0)
}

//MAYUSCULAS// EVITA QUE UN VALOR NO FINITO LLEGUE A LA UI //
fn to_f32(value: f64) -> f32 {
    if value.is_finite() { value as f32 } else { 0.0 }
}

//MAYUSCULAS// CONVIERTE LOS NOMBRES DEL DOMINIO AL TIPO DE TEXTO DE SLINT //
fn to_shared(names: &[String]) -> Vec<SharedString> {
    names
        .iter()
        .map(|name| SharedString::from(name.as_str()))
        .collect()
}

//MAYUSCULAS// LEE LAS FILAS DEL MODELO SIN DAR POR HECHO QUE TODAS EXISTEN //
fn read_names(names: &VecModel<SharedString>) -> Vec<String> {
    (0..names.row_count())
        .filter_map(|row| names.row_data(row))
        .map(|name| name.to_string())
        .collect()
}

//MAYUSCULAS// PONE EN MAYÚSCULA SOLO LA PRIMERA LETRA Y RESPETA EL RESTO DEL NOMBRE //
fn capitalize_first(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        calendar_start, capitalize_first, compact_amount, count_label, food_count_label, grouped,
        meal_row, parse_amount, preview_row,
    };
    use crate::domain::models::FoodEntry;
    use crate::domain::state::AppState;
    use crate::{FoodEntryRow, MealRow};
    use slint::Model;

    //MAYUSCULAS// CREA UNA ENTRADA DE PRUEBA CON SU COMIDA Y SU NOMBRE //
    fn entry(id: i64, meal_index: i32, name: &str) -> FoodEntry {
        FoodEntry {
            id,
            meal_index,
            name: name.to_string(),
            grams: 100.0,
            calories: 100.0,
            protein: 5.0,
            carbs: 10.0,
            fat: 2.0,
            sodium: 1.0,
            fiber: 1.0,
        }
    }

    //MAYUSCULAS// LEE LOS NOMBRES DE UN MODELO DE ALIMENTOS SIN SUPONER SU LONGITUD //
    fn names(entries: &slint::ModelRc<FoodEntryRow>) -> Vec<String> {
        (0..entries.row_count())
            .filter_map(|row| entries.row_data(row))
            .map(|entry| entry.name.to_string())
            .collect()
    }

    //MAYUSCULAS// LA VISTA PREVIA USA EL MISMO CÁLCULO ESCALADO QUE EL ALTA //
    #[test]
    fn la_vista_previa_muestra_los_macros_escalados() {
        let connection = crate::data::db::open_in_memory().expect("conexión en memoria");
        let oil = crate::data::catalog::search(&connection, "Aceite de oliva", None)
            .expect("búsqueda")
            .into_iter()
            .next()
            .expect("aceite");

        let preview = preview_row(&oil, 15.0, 1.0);
        assert!(preview.valid);
        assert!(preview.text.contains("15 g"));
        assert!(preview.text.contains("133 kcal"));
        assert!(preview.text.contains("15 G"));

        let invalid = preview_row(&oil, 0.0, 1.0);
        assert!(!invalid.valid);
        assert_eq!(invalid.text.as_str(), "—");
    }

    #[test]
    fn cada_comida_solo_recibe_sus_propios_alimentos() {
        let mut state = AppState::new();
        state.add_entry(entry(1, 0, "manzana"));
        state.add_entry(entry(2, 0, "pera"));
        state.add_entry(entry(3, 1, "arroz"));
        state.add_entry(entry(4, 2, "pollo"));
        state.add_entry(entry(5, 2, "tomate"));

        let meals = state.meals();
        let rows: Vec<MealRow> = meals
            .iter()
            .map(|meal| meal_row(meal, state.entries()))
            .collect();

        assert_eq!(names(&rows[0].entries), vec!["manzana", "pera"]);
        assert_eq!(names(&rows[1].entries), vec!["arroz"]);
        assert_eq!(names(&rows[2].entries), vec!["pollo", "tomate"]);
    }

    #[test]
    fn capitaliza_la_primera_letra_de_un_nombre_en_minusculas() {
        assert_eq!(capitalize_first("alimento"), "Alimento");
    }

    #[test]
    fn las_cifras_del_calendario_agrupan_miles_con_coma() {
        assert_eq!(grouped(0.0), "0");
        assert_eq!(grouped(999.0), "999");
        assert_eq!(grouped(1240.4), "1,240");
        assert_eq!(grouped(12_345.0), "12,345");
        assert_eq!(grouped(-1_240.0), "-1,240");
    }

    #[test]
    fn el_calendario_empieza_en_la_instalacion_o_en_el_techo_de_90_dias() {
        assert_eq!(calendar_start("2026-11-14", "2026-11-14"), "2026-11-14");
        assert_eq!(calendar_start("2026-11-10", "2026-11-14"), "2026-11-10");
        assert_eq!(calendar_start("2025-01-01", "2026-11-14"), "2026-08-16");
        assert_eq!(calendar_start("no-es-fecha", "2026-11-14"), "2026-08-16");
    }

    #[test]
    fn los_contadores_del_calendario_concuerdan_en_singular_y_plural() {
        assert_eq!(count_label(1, "comida", "comidas"), "1 comida");
        assert_eq!(count_label(3, "comida", "comidas"), "3 comidas");
        assert_eq!(count_label(1, "alimento", "alimentos"), "1 alimento");
        assert_eq!(count_label(12, "alimento", "alimentos"), "12 alimentos");
    }

    #[test]
    fn respeta_un_nombre_que_ya_empieza_en_mayuscula() {
        assert_eq!(capitalize_first("Alimento"), "Alimento");
    }

    #[test]
    fn respeta_un_nombre_que_empieza_por_numero() {
        assert_eq!(capitalize_first("123abc"), "123abc");
    }

    #[test]
    fn un_nombre_vacio_sigue_vacio() {
        assert_eq!(capitalize_first(""), "");
    }

    #[test]
    fn la_cantidad_acepta_coma_o_punto() {
        assert!((parse_amount("2") - 2.0).abs() < 1e-9);
        assert!((parse_amount("1,5") - 1.5).abs() < 1e-9);
        assert!((parse_amount(" 1.5 ") - 1.5).abs() < 1e-9);
        assert!((parse_amount("") - 0.0).abs() < 1e-9);
        assert!((parse_amount("abc") - 0.0).abs() < 1e-9);
    }

    #[test]
    fn las_etiquetas_de_conteo_concuerdan_en_numero() {
        assert_eq!(food_count_label(0).as_str(), "0 alimentos");
        assert_eq!(food_count_label(1).as_str(), "1 alimento");
        assert_eq!(food_count_label(523).as_str(), "523 alimentos");
    }

    #[test]
    fn las_cifras_de_micronutrientes_se_abrevian() {
        assert_eq!(compact_amount(53.0), "53");
        assert_eq!(compact_amount(8.7), "8.7");
        assert_eq!(compact_amount(0.73), "0.73");
    }
}
