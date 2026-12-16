//MAYUSCULAS// CAPA DE DATOS: SQLITE Y REPOSITORIOS //

pub mod catalog;
pub mod db;
pub mod json;
pub mod recipes;
pub mod repositories;

//MAYUSCULAS// ERROR PROPIO DE LA CAPA DE DATOS, SIN DEPENDENCIAS EXTRA //
#[derive(Debug)]
pub enum DataError {
    Sqlite(rusqlite::Error),
    Json(String),
}

impl std::fmt::Display for DataError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Sqlite(error) => write!(formatter, "error de SQLite: {error}"),
            Self::Json(detail) => write!(formatter, "JSON inválido: {detail}"),
        }
    }
}

impl std::error::Error for DataError {}

impl From<rusqlite::Error> for DataError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}
