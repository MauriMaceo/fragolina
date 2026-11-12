//MAYUSCULAS// PUENTE ENTRE LA UI DE SLINT Y EL ESTADO DE DOMINIO //

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::data::{db, repositories};
use crate::domain::date;
use crate::domain::models::{FeedbackMessage, FoodEntry, FoodInput, MealTotals, MealView};
use crate::domain::state::AppState;
use crate::domain::targets;
use crate::{DailyRow, FeedbackRow, FoodDraft, FoodEntryRow, MainWindow, MealRow};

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

    //MAYUSCULAS// ABRE EL FORMULARIO VACÍO PARA AÑADIR UN ALIMENTO A UNA COMIDA //
    {
        let weak = window.as_weak();

        window.on_open_add_food(move |meal_index| {
            if let Some(window) = weak.upgrade() {
                window.set_food_form_meal(meal_index);
                window.set_food_form_entry(-1);
                window.set_food_form_editing(false);
                window.set_food_form_draft(FoodDraft::default());
                window.set_food_form_open(true);
            }
        });
    }

    //MAYUSCULAS// ABRE EL FORMULARIO CON LOS DATOS DEL ALIMENTO QUE SE QUIERE EDITAR //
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
                window.set_food_form_editing(true);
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

    //MAYUSCULAS// INSERTA O ACTUALIZA UN ALIMENTO, PERSISTE Y REPUBLICA TODO //
    {
        let state = Rc::clone(&state);
        let connection = Rc::clone(&connection);
        let weak = window.as_weak();

        window.on_save_food(move |meal_index, entry_id, draft| {
            let input = food_input(&draft);
            if !input.is_valid() {
                return;
            }

            let active_date = match state.try_borrow() {
                Ok(app) => app.current_date().to_string(),
                Err(_) => return,
            };

            let saved = if entry_id < 0 {
                repositories::insert_entry(&connection, &active_date, meal_index, &input)
            } else {
                let entry = FoodEntry {
                    id: i64::from(entry_id),
                    meal_index,
                    name: input.name.clone(),
                    grams: input.grams,
                    calories: input.calories,
                    protein: input.protein,
                    carbs: input.carbs,
                    fat: input.fat,
                    sodium: input.sodium,
                    fiber: input.fiber,
                };

                repositories::update_entry(&connection, &entry).map(|()| entry)
            };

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

                if entry_id < 0 {
                    app.add_entry(entry);
                } else {
                    app.replace_entry(entry);
                }
            }

            if let Some(window) = weak.upgrade() {
                if let Ok(app) = state.try_borrow() {
                    publish(&window, &app);
                }
                window.set_food_form_open(false);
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

    window.set_daily(daily_row(state.day_totals(), daily.overall.code()));
    window.set_current_date(SharedString::from(date::display_from_iso(
        state.current_date(),
    )));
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
fn daily_row(totals: MealTotals, overall: i32) -> DailyRow {
    DailyRow {
        calories: to_f32(totals.calories),
        protein: to_f32(totals.protein),
        carbs: to_f32(totals.carbs),
        fat: to_f32(totals.fat),
        sodium: to_f32(totals.sodium),
        fiber: to_f32(totals.fiber),
        grams: to_f32(totals.grams),
        calories_target: to_f32(targets::DEFAULT_CALORIES),
        protein_target: to_f32(targets::DEFAULT_PROTEIN),
        carbs_target: to_f32(targets::DEFAULT_CARBS),
        fat_target: to_f32(targets::DEFAULT_FAT),
        calories_ratio: targets::fill_ratio(totals.calories, targets::DEFAULT_CALORIES),
        protein_ratio: targets::fill_ratio(totals.protein, targets::DEFAULT_PROTEIN),
        carbs_ratio: targets::fill_ratio(totals.carbs, targets::DEFAULT_CARBS),
        fat_ratio: targets::fill_ratio(totals.fat, targets::DEFAULT_FAT),
        overall,
    }
}

//MAYUSCULAS// CONVIERTE EL BORRADOR DE SLINT EN DATOS VALIDADOS DEL DOMINIO //
fn food_input(draft: &FoodDraft) -> FoodInput {
    FoodInput {
        name: draft.name.to_string(),
        grams: f64::from(draft.grams),
        calories: f64::from(draft.calories),
        protein: f64::from(draft.protein),
        carbs: f64::from(draft.carbs),
        fat: f64::from(draft.fat),
        sodium: f64::from(draft.sodium),
        fiber: f64::from(draft.fiber),
    }
    .sanitized()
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
    use super::{capitalize_first, meal_row};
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
}
