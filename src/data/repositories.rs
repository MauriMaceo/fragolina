//MAYUSCULAS// REPOSITORIOS SQLITE PARA EL ESTADO Y LAS ENTRADAS DEL DÍA //

use rusqlite::{Connection, params};

use super::DataError;
use super::json;
use crate::domain::models::{FoodEntry, FoodInput};
use crate::domain::profile::{ActivityLevel, Gender, Goal, UserProfile};
use crate::domain::state::{AppState, DEFAULT_MEAL_COUNT};

//MAYUSCULAS// COLUMNAS DE UNA ENTRADA EN EL MISMO ORDEN EN TODAS LAS CONSULTAS //
const ENTRY_COLUMNS: &str =
    "id, meal_index, name, grams, calories, protein, carbs, fat, sodium, fiber";

//MAYUSCULAS// CARGA EL ESTADO PERSISTIDO Y LAS ENTRADAS DE LA FECHA ACTIVA //
pub fn load_state(connection: &Connection, date: &str) -> Result<AppState, DataError> {
    ensure_state_row(connection, date)?;

    let (meal_count, meal_names_raw, detached_raw): (i32, String, String) = connection.query_row(
        "SELECT meal_count, meal_names, detached_names FROM app_state WHERE id = 1",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    //MAYUSCULAS// UN JSON CORRUPTO NO IMPIDE ARRANCAR: SE VUELVE A LOS NOMBRES POR DEFECTO //
    let meal_names = json::decode(&meal_names_raw).unwrap_or_default();
    let detached_names = json::decode(&detached_raw).unwrap_or_default();
    let entries = load_entries(connection, date)?;

    //MAYUSCULAS// LA FECHA ACTIVA ES LA SOLICITADA, NO LA QUE QUEDÓ GUARDADA //
    Ok(AppState::from_parts(
        date.to_string(),
        meal_count,
        meal_names,
        detached_names,
        entries,
    ))
}

//MAYUSCULAS// CREA LA FILA ÚNICA DE ESTADO SI TODAVÍA NO EXISTE //
fn ensure_state_row(connection: &Connection, date: &str) -> Result<(), DataError> {
    let default_names: Vec<String> = (1..=DEFAULT_MEAL_COUNT)
        .map(|position| format!("Comida {position}"))
        .collect();

    connection.execute(
        "INSERT OR IGNORE INTO app_state
             (id, current_date, meal_count, meal_names, detached_names, install_date)
         VALUES (1, ?1, ?2, ?3, ?4, ?1)",
        params![date, DEFAULT_MEAL_COUNT, json::encode(&default_names), "[]"],
    )?;

    //MAYUSCULAS// BACKFILL DE LA V7: UNA BASE ANTIGUA ASUME QUE SE INSTALÓ HOY //
    connection.execute(
        "UPDATE app_state SET install_date = ?1
         WHERE id = 1 AND (install_date IS NULL OR install_date = '')",
        [date],
    )?;

    Ok(())
}

//MAYUSCULAS// FECHA DE INSTALACIÓN; SI FALTA SE ASUME HOY PARA NO ROMPER EL CALENDARIO //
pub fn install_date(connection: &Connection) -> Result<String, DataError> {
    let stored: String = connection.query_row(
        "SELECT install_date FROM app_state WHERE id = 1",
        [],
        |row| row.get(0),
    )?;

    if stored.is_empty() {
        Ok(crate::domain::date::today_iso())
    } else {
        Ok(stored)
    }
}

//MAYUSCULAS// GUARDA LA FILA ÚNICA DE ESTADO CON UN UPSERT //
pub fn save_state(connection: &Connection, state: &AppState) -> Result<(), DataError> {
    connection.execute(
        "INSERT INTO app_state
             (id, current_date, meal_count, meal_names, detached_names)
         VALUES (1, ?1, ?2, ?3, ?4)
         ON CONFLICT(id) DO UPDATE SET
             current_date = excluded.current_date,
             meal_count = excluded.meal_count,
             meal_names = excluded.meal_names,
             detached_names = excluded.detached_names",
        params![
            state.current_date(),
            state.meal_count(),
            json::encode(state.meal_names()),
            json::encode(state.detached_names()),
        ],
    )?;

    Ok(())
}

//MAYUSCULAS// LEE TODAS LAS ENTRADAS DE UNA FECHA ORDENADAS POR ID //
pub fn load_entries(connection: &Connection, date: &str) -> Result<Vec<FoodEntry>, DataError> {
    let mut statement = connection.prepare(&format!(
        "SELECT {ENTRY_COLUMNS} FROM meal_entries WHERE date = ?1 ORDER BY id"
    ))?;

    let rows = statement.query_map([date], |row| {
        Ok(FoodEntry {
            id: row.get(0)?,
            meal_index: row.get(1)?,
            name: row.get(2)?,
            grams: row.get(3)?,
            calories: row.get(4)?,
            protein: row.get(5)?,
            carbs: row.get(6)?,
            fat: row.get(7)?,
            sodium: row.get(8)?,
            fiber: row.get(9)?,
        })
    })?;

    let mut entries = Vec::new();
    for entry in rows {
        entries.push(entry?);
    }

    Ok(entries)
}

//MAYUSCULAS// TOTALES DE UN DÍA PASADO, YA AGRUPADOS POR SQLITE //
#[derive(Debug, Clone, PartialEq)]
pub struct DayTotals {
    pub date: String,
    pub calories: f64,
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
    pub meal_count: i32,
    pub food_count: i32,
}

//MAYUSCULAS// TOTALES POR DÍA ENTRE DOS FECHAS: INICIO INCLUIDO Y FIN EXCLUIDO //
pub fn day_totals_between(
    connection: &Connection,
    start: &str,
    end_exclusive: &str,
) -> Result<Vec<DayTotals>, DataError> {
    let mut statement = connection.prepare(
        "SELECT date, SUM(calories), SUM(protein), SUM(carbs), SUM(fat),
                COUNT(DISTINCT meal_index), COUNT(*)
         FROM meal_entries
         WHERE date >= ?1 AND date < ?2
         GROUP BY date
         ORDER BY date DESC",
    )?;

    let rows = statement.query_map(params![start, end_exclusive], |row| {
        Ok(DayTotals {
            date: row.get(0)?,
            calories: row.get(1)?,
            protein: row.get(2)?,
            carbs: row.get(3)?,
            fat: row.get(4)?,
            meal_count: row.get(5)?,
            food_count: row.get(6)?,
        })
    })?;

    let mut totals = Vec::new();
    for row in rows {
        totals.push(row?);
    }

    Ok(totals)
}

//MAYUSCULAS// INSERTA UN ALIMENTO NUEVO Y DEVUELVE LA ENTRADA CON SU ID //
pub fn insert_entry(
    connection: &Connection,
    date: &str,
    meal_index: i32,
    input: &FoodInput,
) -> Result<FoodEntry, DataError> {
    connection.execute(
        "INSERT INTO meal_entries
             (date, meal_index, name, grams, calories, protein, carbs, fat, sodium, fiber)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            date,
            meal_index,
            input.name,
            input.grams,
            input.calories,
            input.protein,
            input.carbs,
            input.fat,
            input.sodium,
            input.fiber
        ],
    )?;

    Ok(FoodEntry {
        id: connection.last_insert_rowid(),
        meal_index,
        name: input.name.clone(),
        grams: input.grams,
        calories: input.calories,
        protein: input.protein,
        carbs: input.carbs,
        fat: input.fat,
        sodium: input.sodium,
        fiber: input.fiber,
    })
}

//MAYUSCULAS// ACTUALIZA TODOS LOS CAMPOS EDITABLES DE UNA ENTRADA //
pub fn update_entry(connection: &Connection, entry: &FoodEntry) -> Result<(), DataError> {
    connection.execute(
        "UPDATE meal_entries SET
             meal_index = ?1,
             name = ?2,
             grams = ?3,
             calories = ?4,
             protein = ?5,
             carbs = ?6,
             fat = ?7,
             sodium = ?8,
             fiber = ?9
         WHERE id = ?10",
        params![
            entry.meal_index,
            entry.name,
            entry.grams,
            entry.calories,
            entry.protein,
            entry.carbs,
            entry.fat,
            entry.sodium,
            entry.fiber,
            entry.id
        ],
    )?;

    Ok(())
}

//MAYUSCULAS// ELIMINA UNA ENTRADA POR ID //
pub fn delete_entry(connection: &Connection, id: i64) -> Result<(), DataError> {
    connection.execute("DELETE FROM meal_entries WHERE id = ?1", [id])?;
    Ok(())
}

//MAYUSCULAS// CARGA EL PERFIL DEL USUARIO Y LO NORMALIZA A RANGOS VÁLIDOS //
pub fn load_profile(connection: &Connection) -> Result<UserProfile, DataError> {
    let (name, age, gender, weight_kg, height_cm, activity, goal): (
        String,
        i32,
        String,
        f64,
        f64,
        String,
        String,
    ) = connection.query_row(
        "SELECT name, age, gender, weight_kg, height_cm, activity_level, goal
             FROM user_profile WHERE id = 1",
        [],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        },
    )?;

    Ok(UserProfile {
        name,
        age,
        gender: Gender::from_label(&gender),
        weight_kg,
        height_cm,
        activity: ActivityLevel::from_label(&activity),
        goal: Goal::from_label(&goal),
    }
    .sanitized())
}

//MAYUSCULAS// GUARDA EL PERFIL YA NORMALIZADO EN LA FILA ÚNICA //
pub fn save_profile(connection: &Connection, profile: &UserProfile) -> Result<(), DataError> {
    let profile = profile.clone().sanitized();

    connection.execute(
        "UPDATE user_profile SET
             name = ?1,
             age = ?2,
             gender = ?3,
             weight_kg = ?4,
             height_cm = ?5,
             activity_level = ?6,
             goal = ?7
         WHERE id = 1",
        params![
            profile.name.as_str(),
            profile.age,
            profile.gender.as_str(),
            profile.weight_kg,
            profile.height_cm,
            profile.activity.as_str(),
            profile.goal.as_str(),
        ],
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::db;

    fn input(name: &str, calories: f64) -> FoodInput {
        FoodInput {
            name: name.to_string(),
            grams: 100.0,
            calories,
            protein: 10.0,
            carbs: 20.0,
            fat: 5.0,
            sodium: 120.0,
            fiber: 3.0,
        }
    }

    #[test]
    fn el_estado_inicial_se_crea_con_tres_comidas() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let state = load_state(&connection, "2026-11-11").expect("estado inicial");

        assert_eq!(state.current_date(), "2026-11-11");
        assert_eq!(state.meal_count(), 3);
        assert_eq!(state.meal_names(), ["Comida 1", "Comida 2", "Comida 3"]);
        assert!(state.entries().is_empty());
    }

    #[test]
    fn el_estado_guardado_se_recupera_completo() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let mut state = load_state(&connection, "2026-11-11").expect("estado inicial");
        state.resize_meals(4);
        state.set_meal_names(vec![
            "Desayuno".to_string(),
            "Almuerzo".to_string(),
            "Cena".to_string(),
            "Recena".to_string(),
        ]);
        save_state(&connection, &state).expect("guardado");

        let reloaded = load_state(&connection, "2026-11-11").expect("recarga");
        assert_eq!(reloaded.meal_count(), 4);
        assert_eq!(reloaded.meal_names()[0], "Desayuno");
        assert_eq!(reloaded.meal_names()[3], "Recena");
    }

    #[test]
    fn diagnostico_insertar_aceite_15g_desde_catalogo() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let foods =
            crate::data::catalog::search(&connection, "Aceite de oliva", None).expect("búsqueda");
        let food = foods.first().expect("aceite");
        let input = crate::data::catalog::to_input(food, 15.0, 1.0);
        let entry = insert_entry(&connection, "2026-11-11", 0, &input).expect("inserción");
        let reloaded = load_entries(&connection, "2026-11-11").expect("recarga");

        println!(
            "DIAG INSERT aceite: base={} kcal/100g -> guardado grams={} kcal={} (esperado 132.6)",
            food.calories, entry.grams, entry.calories
        );
        assert!((entry.grams - 15.0).abs() < 1e-9);
        assert!((entry.calories - 132.6).abs() < 1e-9);
        assert!((reloaded[0].calories - 132.6).abs() < 1e-9);
    }

    #[test]
    fn la_fecha_de_instalacion_se_crea_y_se_recupera() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        load_state(&connection, "2026-11-11").expect("estado inicial");

        assert_eq!(
            install_date(&connection).expect("fecha de instalación"),
            "2026-11-11"
        );
    }

    #[test]
    fn una_fecha_de_instalacion_vacia_se_backfillea_al_cargar() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        load_state(&connection, "2026-11-11").expect("estado inicial");
        connection
            .execute("UPDATE app_state SET install_date = '' WHERE id = 1", [])
            .expect("vaciar instalación");

        load_state(&connection, "2026-11-12").expect("recarga");

        assert_eq!(
            install_date(&connection).expect("fecha de instalación"),
            "2026-11-12"
        );
    }

    #[test]
    fn los_totales_por_dia_suman_macros_y_cuentan_comidas_y_alimentos() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        insert_entry(&connection, "2026-11-09", 0, &input("Lunes", 100.0)).expect("lunes");
        insert_entry(&connection, "2026-11-09", 0, &input("Lunes 2", 50.0)).expect("lunes 2");
        insert_entry(&connection, "2026-11-10", 1, &input("Martes", 200.0)).expect("martes");
        insert_entry(&connection, "2026-11-11", 2, &input("Fuera", 400.0)).expect("fuera");

        let totals =
            day_totals_between(&connection, "2026-11-09", "2026-11-11").expect("totales por día");

        assert_eq!(totals.len(), 2);
        assert_eq!(totals[0].date, "2026-11-10");
        assert_eq!(totals[0].calories, 200.0);
        assert_eq!(totals[0].protein, 10.0);
        assert_eq!(totals[0].carbs, 20.0);
        assert_eq!(totals[0].fat, 5.0);
        assert_eq!(totals[0].meal_count, 1);
        assert_eq!(totals[0].food_count, 1);

        assert_eq!(totals[1].date, "2026-11-09");
        assert_eq!(totals[1].calories, 150.0);
        assert_eq!(totals[1].meal_count, 1);
        assert_eq!(totals[1].food_count, 2);
    }

    #[test]
    fn los_totales_por_dia_cruzan_el_ano_y_omiten_los_dias_vacios() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        insert_entry(&connection, "2024-12-31", 0, &input("Nochevieja", 300.0)).expect("diciembre");
        insert_entry(&connection, "2025-01-02", 1, &input("Enero", 500.0)).expect("enero");

        let totals =
            day_totals_between(&connection, "2024-12-30", "2025-01-03").expect("rango de año");

        assert_eq!(totals.len(), 2);
        assert_eq!(totals[0].date, "2025-01-02");
        assert_eq!(totals[1].date, "2024-12-31");
        assert!(!totals.iter().any(|day| day.date == "2025-01-01"));
    }

    #[test]
    fn un_rango_sin_entradas_devuelve_una_lista_vacia() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let totals =
            day_totals_between(&connection, "2026-11-09", "2026-11-11").expect("rango vacío");

        assert!(totals.is_empty());
    }

    #[test]
    fn el_perfil_por_defecto_se_recupera_y_se_actualiza() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let loaded = load_profile(&connection).expect("perfil por defecto");
        assert_eq!(loaded, UserProfile::default());

        let updated = UserProfile {
            name: "Mauri".to_string(),
            age: 42,
            gender: Gender::Female,
            weight_kg: 61.5,
            height_cm: 165.0,
            activity: ActivityLevel::Intense,
            goal: Goal::Lose,
        };
        save_profile(&connection, &updated).expect("guardado");

        let reloaded = load_profile(&connection).expect("recarga");
        assert_eq!(reloaded, updated);
    }

    #[test]
    fn insertar_actualizar_y_eliminar_entradas() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let mut state = load_state(&connection, "2026-11-11").expect("estado inicial");

        let created =
            insert_entry(&connection, "2026-11-11", 1, &input("Arroz", 350.0)).expect("inserción");
        assert!(created.id > 0);
        state.add_entry(created.clone());
        assert_eq!(state.meal_totals(1).calories, 350.0);

        let mut edited = created.clone();
        edited.calories = 400.0;
        edited.name = "Arroz integral".to_string();
        update_entry(&connection, &edited).expect("actualización");
        state.replace_entry(edited);
        assert_eq!(state.meal_totals(1).calories, 400.0);

        delete_entry(&connection, created.id).expect("borrado");
        state.remove_entry(created.id);

        let reloaded = load_entries(&connection, "2026-11-11").expect("recarga");
        assert!(reloaded.is_empty());
    }

    #[test]
    fn las_entradas_de_otras_fechas_no_se_cargan() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        insert_entry(&connection, "2026-11-10", 0, &input("Ayer", 200.0)).expect("inserción");
        insert_entry(&connection, "2026-11-11", 0, &input("Hoy", 300.0)).expect("inserción");

        let state = load_state(&connection, "2026-11-11").expect("estado");
        assert_eq!(state.entries().len(), 1);
        assert_eq!(state.entries()[0].name, "Hoy");
    }

    #[test]
    fn guardar_el_estado_no_duplica_la_fila_unica() {
        let connection = db::open_in_memory().expect("conexión en memoria");
        let state = load_state(&connection, "2026-11-11").expect("estado inicial");
        save_state(&connection, &state).expect("primer guardado");
        save_state(&connection, &state).expect("segundo guardado");

        let rows: i64 = connection
            .query_row("SELECT COUNT(*) FROM app_state", [], |row| row.get(0))
            .expect("conteo");
        assert_eq!(rows, 1);
    }
}
