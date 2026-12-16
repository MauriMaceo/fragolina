//MAYUSCULAS// CONEXIÓN A SQLITE Y MIGRACIÓN INICIAL DEL ESQUEMA //

use std::path::Path;

use rusqlite::{Connection, params};

use super::DataError;
use super::catalog;

//MAYUSCULAS// VERSIÓN ACTUAL DEL ESQUEMA GUARDADA EN PRAGMA USER_VERSION //
const SCHEMA_VERSION: i64 = 13;

//MAYUSCULAS// ABRE LA BASE DE DATOS EN DISCO Y APLICA LA MIGRACIÓN //
pub fn open(path: &Path) -> Result<Connection, DataError> {
    let connection = Connection::open(path)?;
    migrate(&connection)?;
    Ok(connection)
}

//MAYUSCULAS// ABRE UNA BASE DE DATOS EN MEMORIA; SE USA EN TESTS Y COMO RESPALDO //
pub fn open_in_memory() -> Result<Connection, DataError> {
    let connection = Connection::open_in_memory()?;
    migrate(&connection)?;
    Ok(connection)
}

//MAYUSCULAS// CREA LAS TABLAS E ÍNDICES SI NO EXISTEN Y FIJA LA VERSIÓN //
pub fn migrate(connection: &Connection) -> Result<(), DataError> {
    //MAYUSCULAS// VERSIÓN PREVIA PARA DECIDIR SI HAY QUE RESEMBRAR EL CATÁLOGO //
    let previous_version: i64 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let had_foods = table_has_rows(connection, "foods")?;

    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS app_state (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            current_date TEXT NOT NULL,
            meal_count INTEGER NOT NULL,
            meal_names TEXT NOT NULL,
            detached_names TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS meal_entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            meal_index INTEGER NOT NULL,
            name TEXT NOT NULL,
            grams REAL NOT NULL DEFAULT 0,
            calories REAL NOT NULL DEFAULT 0,
            protein REAL NOT NULL DEFAULT 0,
            carbs REAL NOT NULL DEFAULT 0,
            fat REAL NOT NULL DEFAULT 0,
            sodium REAL NOT NULL DEFAULT 0,
            fiber REAL NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_entries_date_meal
            ON meal_entries(date, meal_index);",
    )?;

    add_theme_column(connection)?;
    add_install_date_column(connection)?;
    create_catalog(connection)?;
    add_food_source_column(connection)?;
    add_food_active_column(connection)?;
    create_profile(connection)?;
    add_profile_name_column(connection)?;
    add_food_normalized_column(connection)?;

    //MAYUSCULAS// MIGRACIÓN V5: RESEMBRAR EL CATÁLOGO CON LOS NUEVOS ALIMENTOS UNA SOLA VEZ //
    if previous_version < 5 && had_foods {
        reseed_catalog(connection)?;
    }

    //MAYUSCULAS// MIGRACIÓN V8: AÑADE ALIMENTOS NUEVOS SIN TOCAR LOS EXISTENTES //
    //MAYUSCULAS// EL UNIQUE DE LA COLUMNA NAME HACE LA INSERCIÓN IDEMPOTENTE //
    if previous_version < 8 {
        connection.execute_batch(include_str!("seed_foods_extra.sql"))?;
    }

    //MAYUSCULAS// MIGRACIÓN V9: ANTOJITOS POR PIEZA Y PRODUCTOS COMERCIALES //
    //MAYUSCULAS// IGUAL QUE LA V8, INSERTA POR NOMBRE Y NO DUPLICA FILAS //
    if previous_version < 9 {
        connection.execute_batch(include_str!("seed_foods_extra_v9.sql"))?;
    }

    //MAYUSCULAS// MIGRACIÓN V10: COCINA MEXICANA, BÁSICOS Y MICRONUTRIENTES //
    //MAYUSCULAS// LA CATEGORÍA MEXICANOS NO EXISTÍA: LA CREA EL PROPIO SEED //
    if previous_version < 10 {
        connection.execute_batch(include_str!("seed_foods_v10.sql"))?;
        connection.execute_batch(include_str!("seed_nutrients_v10.sql"))?;
    }

    //MAYUSCULAS// MIGRACIÓN V12: INGREDIENTES QUE FALTABAN EN EL CATÁLOGO //
    if previous_version < 12 {
        connection.execute_batch(include_str!("seed_ingredients_v12.sql"))?;
    }

    //MAYUSCULAS// MIGRACIÓN V13: RETIRA DEL CATÁLOGO LAS RECETAS CALCULADAS //
    //MAYUSCULAS// SE DESACTIVAN, NO SE BORRAN: EL HISTORIAL GUARDA SUS PROPIOS MACROS //
    if previous_version < 13 {
        connection.execute("UPDATE foods SET is_active = 0 WHERE source = 'receta'", [])?;
    }

    //MAYUSCULAS// MIGRACIÓN V11: NOMBRE NORMALIZADO PARA BUSCAR Y DEDUPLICAR //
    backfill_normalized(connection)?;

    connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

//MAYUSCULAS// CREA EL CATÁLOGO DE ALIMENTOS Y LO SIEMBRA SOLO SI ESTÁ VACÍO //
fn create_catalog(connection: &Connection) -> Result<(), DataError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS foods (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            category TEXT NOT NULL,
            source TEXT NOT NULL DEFAULT 'manual',
            is_active INTEGER NOT NULL DEFAULT 1,
            portion_type TEXT NOT NULL,
            base_grams REAL NOT NULL DEFAULT 100,
            calories REAL NOT NULL DEFAULT 0,
            protein REAL NOT NULL DEFAULT 0,
            carbs REAL NOT NULL DEFAULT 0,
            fat REAL NOT NULL DEFAULT 0,
            sodium REAL NOT NULL DEFAULT 0,
            fiber REAL NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS food_variants (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            food_id INTEGER NOT NULL,
            size_label TEXT NOT NULL,
            multiplier REAL NOT NULL,
            FOREIGN KEY(food_id) REFERENCES foods(id) ON DELETE CASCADE,
            UNIQUE(food_id, size_label)
        );

        CREATE INDEX IF NOT EXISTS idx_foods_name ON foods(name);
        CREATE INDEX IF NOT EXISTS idx_foods_category ON foods(category);
        CREATE INDEX IF NOT EXISTS idx_variants_food ON food_variants(food_id);

        CREATE TABLE IF NOT EXISTS food_nutrients (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            food_id INTEGER NOT NULL,
            nutrient TEXT NOT NULL,
            amount REAL NOT NULL DEFAULT 0,
            FOREIGN KEY(food_id) REFERENCES foods(id) ON DELETE CASCADE,
            UNIQUE(food_id, nutrient)
        );

        CREATE INDEX IF NOT EXISTS idx_nutrients_food ON food_nutrients(food_id);",
    )?;

    //MAYUSCULAS// EL SEED ES IDEMPOTENTE: SOLO SE EJECUTA CON LA TABLA VACÍA //
    let count: i64 = connection.query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))?;
    if count == 0 {
        connection.execute_batch(include_str!("seed_foods.sql"))?;
    }

    Ok(())
}

//MAYUSCULAS// AÑADE LA COLUMNA THEME A BASES DE DATOS CREADAS ANTES DEL SISTEMA DE TEMAS //
fn add_theme_column(connection: &Connection) -> Result<(), DataError> {
    let has_theme = {
        let mut statement = connection.prepare("PRAGMA table_info(app_state)")?;
        let mut rows = statement.query([])?;
        let mut found = false;

        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            if name == "theme" {
                found = true;
                break;
            }
        }

        found
    };

    if !has_theme {
        connection
            .execute_batch("ALTER TABLE app_state ADD COLUMN theme INTEGER NOT NULL DEFAULT 1;")?;
    }

    Ok(())
}

//MAYUSCULAS// AÑADE LA FECHA DE INSTALACIÓN A BASES DE DATOS CREADAS ANTES DE LA V7 //
fn add_install_date_column(connection: &Connection) -> Result<(), DataError> {
    if !table_has_column(connection, "app_state", "install_date")? {
        connection.execute_batch(
            "ALTER TABLE app_state ADD COLUMN install_date TEXT NOT NULL DEFAULT '';",
        )?;
    }

    Ok(())
}

//MAYUSCULAS// AÑADE LA COLUMNA SOURCE AL CATÁLOGO DE BASES ANTERIORES A LA V4 //
fn add_food_source_column(connection: &Connection) -> Result<(), DataError> {
    if !table_has_column(connection, "foods", "source")? {
        connection
            .execute_batch("ALTER TABLE foods ADD COLUMN source TEXT NOT NULL DEFAULT 'manual';")?;
    }

    Ok(())
}

//MAYUSCULAS// AÑADE LA COLUMNA IS_ACTIVE PARA EL BORRADO LÓGICO DEL CATÁLOGO //
fn add_food_active_column(connection: &Connection) -> Result<(), DataError> {
    if !table_has_column(connection, "foods", "is_active")? {
        connection
            .execute_batch("ALTER TABLE foods ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;")?;
    }

    connection.execute_batch("CREATE INDEX IF NOT EXISTS idx_foods_active ON foods(is_active);")?;

    Ok(())
}

//MAYUSCULAS// CREA LA FILA ÚNICA CON EL PERFIL DEL USUARIO //
fn create_profile(connection: &Connection) -> Result<(), DataError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS user_profile (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            name TEXT NOT NULL DEFAULT '',
            age INTEGER NOT NULL DEFAULT 30,
            gender TEXT NOT NULL DEFAULT 'male',
            weight_kg REAL NOT NULL DEFAULT 70.0,
            height_cm REAL NOT NULL DEFAULT 170.0,
            activity_level TEXT NOT NULL DEFAULT 'moderate',
            goal TEXT NOT NULL DEFAULT 'maintain'
        );

        INSERT OR IGNORE INTO user_profile (id) VALUES (1);",
    )?;

    Ok(())
}

//MAYUSCULAS// AÑADE EL NOMBRE OPCIONAL A BASES DE DATOS CREADAS ANTES DE LA V6 //
fn add_profile_name_column(connection: &Connection) -> Result<(), DataError> {
    if !table_has_column(connection, "user_profile", "name")? {
        connection
            .execute_batch("ALTER TABLE user_profile ADD COLUMN name TEXT NOT NULL DEFAULT '';")?;
    }

    Ok(())
}

//MAYUSCULAS// AÑADE EL NOMBRE NORMALIZADO PARA BUSCAR Y DEDUPLICAR //
fn add_food_normalized_column(connection: &Connection) -> Result<(), DataError> {
    if !table_has_column(connection, "foods", "name_normalized")? {
        connection.execute_batch(
            "ALTER TABLE foods ADD COLUMN name_normalized TEXT;
             CREATE INDEX IF NOT EXISTS idx_foods_normalized ON foods(name_normalized);",
        )?;
    }

    Ok(())
}

//MAYUSCULAS// RELLENA LOS NOMBRES NORMALIZADOS QUE FALTEN, UNA SOLA VEZ POR ARRANQUE //
fn backfill_normalized(connection: &Connection) -> Result<(), DataError> {
    let transaction = connection.unchecked_transaction()?;

    let pending = {
        let mut statement =
            transaction.prepare("SELECT id, name FROM foods WHERE name_normalized IS NULL")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;

        let mut pending = Vec::new();
        for row in rows {
            pending.push(row?);
        }
        pending
    };

    for (id, name) in pending {
        transaction.execute(
            "UPDATE foods SET name_normalized = ?1 WHERE id = ?2",
            params![catalog::normalize(&name), id],
        )?;
    }

    transaction.commit()?;
    Ok(())
}

//MAYUSCULAS// INDICA SI UNA TABLA YA TIENE FILAS //
fn table_has_rows(connection: &Connection, table: &str) -> Result<bool, DataError> {
    if !table_has_column(connection, table, "name")? && table == "foods" {
        return Ok(false);
    }

    let count: i64 = connection.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })?;

    Ok(count > 0)
}

//MAYUSCULAS// INDICA SI UNA COLUMNA EXISTE EN UNA TABLA //
fn table_has_column(connection: &Connection, table: &str, column: &str) -> Result<bool, DataError> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = statement.query([])?;
    let mut found = false;

    while let Some(row) = rows.next()? {
        let name: String = row.get(1)?;
        if name == column {
            found = true;
            break;
        }
    }

    Ok(found)
}

//MAYUSCULAS// BORRA Y SIEMBRA DE NUEVO EL CATÁLOGO EN UNA TRANSACCIÓN //
fn reseed_catalog(connection: &Connection) -> Result<(), DataError> {
    let transaction = connection.unchecked_transaction()?;
    transaction.execute("DELETE FROM food_variants", [])?;
    transaction.execute("DELETE FROM foods", [])?;
    transaction.execute_batch(include_str!("seed_foods.sql"))?;
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_migracion_crea_tablas_e_indice() {
        let connection = open_in_memory().expect("conexión en memoria");

        let tables: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('app_state', 'meal_entries')",
                [],
                |row| row.get(0),
            )
            .expect("consulta de tablas");
        assert_eq!(tables, 2);

        let index: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'idx_entries_date_meal'",
                [],
                |row| row.get(0),
            )
            .expect("consulta de índice");
        assert_eq!(index, 1);
    }

    #[test]
    fn la_migracion_es_idempotente() {
        let connection = open_in_memory().expect("conexión en memoria");
        migrate(&connection).expect("segunda migración");
        migrate(&connection).expect("tercera migración");
    }

    #[test]
    fn la_migracion_v5_resiembra_el_catalogo_antiguo() {
        let connection = Connection::open_in_memory().expect("conexión en memoria");
        connection
            .execute_batch(
                "CREATE TABLE app_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    current_date TEXT NOT NULL,
                    meal_count INTEGER NOT NULL,
                    meal_names TEXT NOT NULL,
                    detached_names TEXT NOT NULL
                );
                CREATE TABLE foods (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL UNIQUE,
                    category TEXT NOT NULL,
                    portion_type TEXT NOT NULL,
                    base_grams REAL NOT NULL DEFAULT 100,
                    calories REAL NOT NULL DEFAULT 0,
                    protein REAL NOT NULL DEFAULT 0,
                    carbs REAL NOT NULL DEFAULT 0,
                    fat REAL NOT NULL DEFAULT 0,
                    sodium REAL NOT NULL DEFAULT 0,
                    fiber REAL NOT NULL DEFAULT 0
                );
                INSERT INTO foods
                    (id, name, category, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
                VALUES (1, 'Alimento viejo', 'Proteínas', 'grams', 100, 100, 10, 0, 5, 10, 0);
                PRAGMA user_version = 3;",
            )
            .expect("esquema v3");

        migrate(&connection).expect("migración v4");

        let source_column: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('foods') WHERE name = 'source'",
                [],
                |row| row.get(0),
            )
            .expect("columna source");
        assert_eq!(source_column, 1);

        let foods: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("catálogo");
        assert!(foods >= 200, "solo quedaron {foods} alimentos");

        let old: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name = 'Alimento viejo'",
                [],
                |row| row.get(0),
            )
            .expect("alimento viejo");
        assert_eq!(old, 0);

        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("versión");
        assert_eq!(version, SCHEMA_VERSION);
    }

    //MAYUSCULAS// LA V5 AÑADE IS_ACTIVE CON VALOR UNO EN LOS ALIMENTOS EXISTENTES //
    #[test]
    fn la_migracion_v5_anade_is_active() {
        let connection = Connection::open_in_memory().expect("conexión en memoria");
        connection
            .execute_batch(
                "CREATE TABLE foods (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL UNIQUE,
                    category TEXT NOT NULL,
                    source TEXT NOT NULL DEFAULT 'manual',
                    portion_type TEXT NOT NULL,
                    base_grams REAL NOT NULL DEFAULT 100,
                    calories REAL NOT NULL DEFAULT 0,
                    protein REAL NOT NULL DEFAULT 0,
                    carbs REAL NOT NULL DEFAULT 0,
                    fat REAL NOT NULL DEFAULT 0,
                    sodium REAL NOT NULL DEFAULT 0,
                    fiber REAL NOT NULL DEFAULT 0
                );
                INSERT INTO foods
                    (id, name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
                VALUES (1, 'Alimento v4', 'Proteínas', 'manual', 'grams', 100, 100, 10, 0, 5, 10, 0);
                PRAGMA user_version = 4;",
            )
            .expect("esquema v4");

        migrate(&connection).expect("migración v5");

        let column: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('foods') WHERE name = 'is_active'",
                [],
                |row| row.get(0),
            )
            .expect("columna is_active");
        assert_eq!(column, 1);

        //MAYUSCULAS// EL CATÁLOGO SE RESIEMBRA Y TODOS LOS ALIMENTOS NUEVOS NACEN ACTIVOS //
        let foods: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("catálogo");
        assert!(foods >= 300, "solo quedaron {foods} alimentos");

        let inactive: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE is_active <> 1",
                [],
                |row| row.get(0),
            )
            .expect("alimentos inactivos");
        assert_eq!(inactive, 0);

        let old: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name = 'Alimento v4'",
                [],
                |row| row.get(0),
            )
            .expect("alimento viejo");
        assert_eq!(old, 0);

        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("versión");
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn la_columna_theme_se_anade_a_una_base_antigua() {
        let connection = Connection::open_in_memory().expect("conexión en memoria");
        connection
            .execute_batch(
                "CREATE TABLE app_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    current_date TEXT NOT NULL,
                    meal_count INTEGER NOT NULL,
                    meal_names TEXT NOT NULL,
                    detached_names TEXT NOT NULL
                );",
            )
            .expect("esquema antiguo");

        migrate(&connection).expect("migración sobre base antigua");

        let theme: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('app_state') WHERE name = 'theme'",
                [],
                |row| row.get(0),
            )
            .expect("columna theme");
        assert_eq!(theme, 1);

        //MAYUSCULAS// LA COLUMNA NUEVA TIENE VALOR MORADO POR DEFECTO EN FILAS EXISTENTES //
        connection
            .execute(
                "INSERT INTO app_state
                     (id, current_date, meal_count, meal_names, detached_names)
                 VALUES (1, '2026-11-11', 3, '[]', '[]')",
                [],
            )
            .expect("fila antigua");
        let stored: i64 = connection
            .query_row("SELECT theme FROM app_state WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("tema por defecto");
        assert_eq!(stored, 1);
    }

    //MAYUSCULAS// LA V6 AÑADE EL NOMBRE VACÍO A UN PERFIL EXISTENTE //
    #[test]
    fn la_migracion_v6_anade_el_nombre() {
        let connection = Connection::open_in_memory().expect("conexión en memoria");
        connection
            .execute_batch(
                "CREATE TABLE user_profile (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    age INTEGER NOT NULL DEFAULT 30,
                    gender TEXT NOT NULL DEFAULT 'male',
                    weight_kg REAL NOT NULL DEFAULT 70.0,
                    height_cm REAL NOT NULL DEFAULT 170.0,
                    activity_level TEXT NOT NULL DEFAULT 'moderate',
                    goal TEXT NOT NULL DEFAULT 'maintain'
                );
                INSERT INTO user_profile (id) VALUES (1);
                PRAGMA user_version = 5;",
            )
            .expect("esquema v5");

        migrate(&connection).expect("migración v6");

        let column: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('user_profile') WHERE name = 'name'",
                [],
                |row| row.get(0),
            )
            .expect("columna name");
        assert_eq!(column, 1);

        let stored: String = connection
            .query_row("SELECT name FROM user_profile WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("nombre por defecto");
        assert_eq!(stored, "");

        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("versión");
        assert_eq!(version, SCHEMA_VERSION);
    }

    //MAYUSCULAS// LA V7 AÑADE LA FECHA DE INSTALACIÓN VACÍA A UNA BASE EXISTENTE //
    #[test]
    fn la_migracion_v7_anade_install_date() {
        let connection = Connection::open_in_memory().expect("conexión en memoria");
        connection
            .execute_batch(
                "CREATE TABLE app_state (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    current_date TEXT NOT NULL,
                    meal_count INTEGER NOT NULL,
                    meal_names TEXT NOT NULL,
                    detached_names TEXT NOT NULL,
                    theme INTEGER NOT NULL DEFAULT 1
                );
                INSERT INTO app_state
                    (id, current_date, meal_count, meal_names, detached_names)
                VALUES (1, '2026-11-11', 3, '[]', '[]');
                PRAGMA user_version = 6;",
            )
            .expect("esquema v6");

        migrate(&connection).expect("migración v7");

        let column: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('app_state') WHERE name = 'install_date'",
                [],
                |row| row.get(0),
            )
            .expect("columna install_date");
        assert_eq!(column, 1);

        let stored: String = connection
            .query_row(
                "SELECT install_date FROM app_state WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("instalación por defecto");
        assert_eq!(stored, "");

        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("versión");
        assert_eq!(version, SCHEMA_VERSION);
    }

    //MAYUSCULAS// LA V8 AÑADE ALIMENTOS NUEVOS UNA SOLA VEZ, SIN DUPLICARLOS //
    #[test]
    fn la_migracion_v8_anade_alimentos_sin_duplicar() {
        let connection = open_in_memory().expect("conexión en memoria");

        let added: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name IN ('Jitomate', 'Tlayuda', 'Tofu firme')",
                [],
                |row| row.get(0),
            )
            .expect("alimentos nuevos");
        assert_eq!(added, 3);

        //MAYUSCULAS// REPETIR LA MIGRACIÓN NO DEBE CREAR FILAS EXTRA //
        let before: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("conteo previo");
        migrate(&connection).expect("segunda migración");
        let after: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("conteo posterior");
        assert_eq!(before, after);
    }

    //MAYUSCULAS// LA V9 AÑADE ANTOJITOS Y PRODUCTOS COMERCIALES CON SUS VARIANTES //
    #[test]
    fn la_migracion_v9_anade_porciones_comerciales() {
        let connection = open_in_memory().expect("conexión en memoria");

        let names: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name IN
                    ('Picadas de frijol', 'Enchiladas de pollo', 'Huevos en salsa roja',
                     'Nutella', 'Zucaritas')",
                [],
                |row| row.get(0),
            )
            .expect("alimentos nuevos");
        assert_eq!(names, 5);

        let cereal_variants: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM food_variants v
                 JOIN foods f ON f.id = v.food_id
                 WHERE f.name = 'Zucaritas'",
                [],
                |row| row.get(0),
            )
            .expect("variantes");
        assert_eq!(cereal_variants, 3);

        //MAYUSCULAS// REPETIR LA MIGRACIÓN NO DEBE DUPLICAR NI ALIMENTOS NI VARIANTES //
        let before: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("conteo previo");
        migrate(&connection).expect("segunda migración");
        let after: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("conteo posterior");
        assert_eq!(before, after);
    }

    //MAYUSCULAS// LA V10 AGRUPA LA COCINA MEXICANA Y AÑADE MICRONUTRIENTES //
    #[test]
    fn la_migracion_v10_crea_la_categoria_mexicanos() {
        let connection = open_in_memory().expect("conexión en memoria");

        let moved: String = connection
            .query_row(
                "SELECT category FROM foods WHERE name = 'Mole poblano'",
                [],
                |row| row.get(0),
            )
            .expect("mole");
        assert_eq!(moved, "Mexicanos");

        let nuevos: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE category = 'Mexicanos' AND name IN
                    ('Cemita', 'Bocoles', 'Empanada de queso', 'Taco de canasta',
                     'Huevos con salchicha', 'Chiles en nogada')",
                [],
                |row| row.get(0),
            )
            .expect("antojitos nuevos");
        assert_eq!(nuevos, 6);

        //MAYUSCULAS// LA GELATINA GENÉRICA SE RENOMBRA PARA DISTINGUIRLA DE LA LIGHT //
        let gelatina: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name IN ('Gelatina con azúcar', 'Gelatina sin azúcar')",
                [],
                |row| row.get(0),
            )
            .expect("gelatinas");
        assert_eq!(gelatina, 2);

        //MAYUSCULAS// LOS MICRONUTRIENTES SE ENLAZAN POR NOMBRE, NO POR ID FIJO //
        let hierro: f64 = connection
            .query_row(
                "SELECT n.amount FROM food_nutrients n
                 JOIN foods f ON f.id = n.food_id
                 WHERE f.name = 'Espinaca' AND n.nutrient = 'iron'",
                [],
                |row| row.get(0),
            )
            .expect("hierro de la espinaca");
        assert!((hierro - 2.71).abs() < 1e-9);
    }

    //MAYUSCULAS// REPETIR LA V10 NO DUPLICA ALIMENTOS NI MICRONUTRIENTES //
    #[test]
    fn la_migracion_v10_es_idempotente() {
        let connection = open_in_memory().expect("conexión en memoria");

        let foods_before: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("conteo de alimentos");
        let nutrients_before: i64 = connection
            .query_row("SELECT COUNT(*) FROM food_nutrients", [], |row| row.get(0))
            .expect("conteo de nutrientes");

        migrate(&connection).expect("segunda migración");

        let foods_after: i64 = connection
            .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
            .expect("conteo de alimentos");
        let nutrients_after: i64 = connection
            .query_row("SELECT COUNT(*) FROM food_nutrients", [], |row| row.get(0))
            .expect("conteo de nutrientes");

        assert_eq!(foods_before, foods_after);
        assert_eq!(nutrients_before, nutrients_after);
    }

    //MAYUSCULAS// LA V11 DEJA TODOS LOS NOMBRES NORMALIZADOS Y LA COLUMNA EXISTE //
    #[test]
    fn la_migracion_v11_normaliza_todos_los_nombres() {
        let connection = open_in_memory().expect("conexión en memoria");

        let pending: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name_normalized IS NULL",
                [],
                |row| row.get(0),
            )
            .expect("nombres pendientes");
        assert_eq!(pending, 0);

        let normalized: String = connection
            .query_row(
                "SELECT name_normalized FROM foods WHERE name = 'Plátano'",
                [],
                |row| row.get(0),
            )
            .expect("plátano normalizado");
        assert_eq!(normalized, "platano");

        let version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("versión");
        assert_eq!(version, SCHEMA_VERSION);
    }

    //MAYUSCULAS// LA V13 RETIRA LAS RECETAS DEL CATÁLOGO SIN BORRAR SUS FILAS //
    #[test]
    fn la_migracion_v13_retira_las_recetas() {
        let connection = open_in_memory().expect("conexión en memoria");

        connection
            .execute(
                "INSERT INTO foods
                    (name, category, source, is_active, portion_type, base_grams,
                     calories, protein, carbs, fat, sodium, fiber)
                 VALUES ('Receta de prueba', 'Mexicanos', 'receta', 1, 'unit', 200,
                         300, 20, 10, 15, 400, 2)",
                [],
            )
            .expect("receta de prueba");
        connection
            .pragma_update(None, "user_version", 12)
            .expect("versión previa");

        migrate(&connection).expect("migración");

        let active: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE source = 'receta' AND is_active = 1",
                [],
                |row| row.get(0),
            )
            .expect("recetas activas");
        assert_eq!(active, 0);

        let stored: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE name = 'Receta de prueba'",
                [],
                |row| row.get(0),
            )
            .expect("fila conservada");
        assert_eq!(stored, 1);
    }
}
