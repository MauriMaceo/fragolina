//MAYUSCULAS// CONEXIÓN A SQLITE Y MIGRACIÓN INICIAL DEL ESQUEMA //

use std::path::Path;

use rusqlite::Connection;

use super::DataError;

//MAYUSCULAS// VERSIÓN ACTUAL DEL ESQUEMA GUARDADA EN PRAGMA USER_VERSION //
const SCHEMA_VERSION: i64 = 1;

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

    connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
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
}
