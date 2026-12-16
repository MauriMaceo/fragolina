//MAYUSCULAS// ACCESO AL CATÁLOGO DE ALIMENTOS Y CÁLCULO DE PORCIONES //

use rusqlite::{Connection, params};

use super::DataError;
use crate::domain::models::FoodInput;

//MAYUSCULAS// COLUMNAS DE UN ALIMENTO EN EL MISMO ORDEN EN TODAS LAS CONSULTAS //
const FOOD_COLUMNS: &str = "id, name, category, source, portion_type, base_grams, calories,
     protein, carbs, fat, sodium, fiber";

//MAYUSCULAS// ALIMENTO DEL CATÁLOGO CON SUS MACROS POR PORCIÓN BASE //
#[derive(Debug, Clone, PartialEq)]
pub struct FoodRecord {
    pub id: i64,
    pub name: String,
    pub category: String,
    pub source: String,
    pub portion_type: String,
    pub base_grams: f64,
    pub calories: f64,
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
    pub sodium: f64,
    pub fiber: f64,
}

//MAYUSCULAS// VARIANTE DE TAMAÑO DE UN ALIMENTO POR PORCIÓN //
#[derive(Debug, Clone, PartialEq)]
pub struct VariantRecord {
    pub id: i64,
    pub size_label: String,
    pub multiplier: f64,
}

//MAYUSCULAS// MICRONUTRIENTE POR 100 G DE UN ALIMENTO //
#[derive(Debug, Clone, PartialEq)]
pub struct NutrientRecord {
    pub nutrient: String,
    pub amount: f64,
}

//MAYUSCULAS// RESULTADO DEL CÁLCULO DE UNA PORCIÓN: GRAMOS REALES Y FACTOR DE MACROS //
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portion {
    pub grams: f64,
    pub factor: f64,
}

//MAYUSCULAS// CATEGORÍAS PRESENTES EN EL CATÁLOGO, EN ORDEN DE PRESENTACIÓN //
pub fn categories(connection: &Connection) -> Result<Vec<String>, DataError> {
    let mut statement = connection.prepare(
        "SELECT DISTINCT category FROM foods
         WHERE is_active = 1
         ORDER BY CASE category
             WHEN 'Mexicanos' THEN 0
             WHEN 'Proteínas' THEN 1
             WHEN 'Comidas' THEN 2
             WHEN 'Comerciales' THEN 3
             WHEN 'Cereales' THEN 4
             WHEN 'Verduras' THEN 5
             WHEN 'Frutas' THEN 6
             WHEN 'Lácteos' THEN 7
             WHEN 'Legumbres' THEN 8
             WHEN 'Bebidas' THEN 9
             ELSE 10
         END, category",
    )?;

    let rows = statement.query_map([], |row| row.get(0))?;

    let mut categories = Vec::new();
    for category in rows {
        categories.push(category?);
    }

    Ok(categories)
}

//MAYUSCULAS// CUENTA LOS ALIMENTOS DE CADA FUENTE PARA LA PANTALLA DE FUENTES //
pub fn source_counts(connection: &Connection) -> Result<Vec<(String, i64)>, DataError> {
    let mut statement = connection.prepare(
        "SELECT source, COUNT(*) FROM foods WHERE is_active = 1 GROUP BY source ORDER BY source",
    )?;

    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;

    let mut counts = Vec::new();
    for count in rows {
        counts.push(count?);
    }

    Ok(counts)
}

//MAYUSCULAS// CUENTA LOS ALIMENTOS QUE YA TIENEN MICRONUTRIENTES //
pub fn nutrient_food_count(connection: &Connection) -> Result<i64, DataError> {
    Ok(connection.query_row(
        "SELECT COUNT(DISTINCT food_id) FROM food_nutrients",
        [],
        |row| row.get(0),
    )?)
}

//MAYUSCULAS// BUSCA ALIMENTOS POR TEXTO Y CATEGORÍA USANDO EL NOMBRE NORMALIZADO //
pub fn search(
    connection: &Connection,
    query: &str,
    category: Option<&str>,
) -> Result<Vec<FoodRecord>, DataError> {
    let needle = normalize(query);
    let contains = format!("%{}%", escape_like(&needle));
    let prefix = format!("{}%", escape_like(&needle));

    let mut statement = connection.prepare(&format!(
        "SELECT {FOOD_COLUMNS} FROM foods
         WHERE is_active = 1 AND (?1 IS NULL OR category = ?1)
           AND (?2 = '' OR name_normalized LIKE ?3 ESCAPE '\\')
         ORDER BY CASE WHEN name_normalized LIKE ?4 ESCAPE '\\' THEN 0 ELSE 1 END,
                  name_normalized"
    ))?;

    let rows = statement.query_map(params![category, needle, contains, prefix], map_food)?;

    let mut foods = Vec::new();
    for food in rows {
        foods.push(food?);
    }

    Ok(foods)
}

//MAYUSCULAS// NEUTRALIZA LOS COMODINES DE LIKE PARA QUE SE BUSQUEN LITERALES //
fn escape_like(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

//MAYUSCULAS// RECUPERA UN ALIMENTO POR ID, O NADA SI YA NO EXISTE //
pub fn find(connection: &Connection, id: i64) -> Result<Option<FoodRecord>, DataError> {
    let mut statement =
        connection.prepare(&format!("SELECT {FOOD_COLUMNS} FROM foods WHERE id = ?1"))?;
    let mut rows = statement.query_map([id], map_food)?;

    match rows.next() {
        Some(food) => Ok(Some(food?)),
        None => Ok(None),
    }
}

//MAYUSCULAS// ÚLTIMOS ALIMENTOS REGISTRADOS, SIN REPETIR, PARA EL CHIP "RECIENTES" //
pub fn recent(connection: &Connection, limit: usize) -> Result<Vec<FoodRecord>, DataError> {
    let mut statement = connection.prepare(
        "SELECT f.id, f.name, f.category, f.source, f.portion_type, f.base_grams,
                f.calories, f.protein, f.carbs, f.fat, f.sodium, f.fiber
         FROM foods f
         JOIN (
             SELECT name, MAX(id) AS last_id
             FROM meal_entries
             GROUP BY name
             ORDER BY last_id DESC
             LIMIT ?1
         ) recent ON recent.name = f.name
         WHERE f.is_active = 1
         ORDER BY recent.last_id DESC",
    )?;

    let rows = statement.query_map([limit as i64], map_food)?;
    let mut foods = Vec::new();
    for food in rows {
        foods.push(food?);
    }

    Ok(foods)
}

//MAYUSCULAS// DESACTIVA UN ALIMENTO SIN BORRARLO PARA NO ROMPER HISTÓRICOS //
pub fn deactivate(connection: &Connection, id: i64) -> Result<usize, DataError> {
    let updated =
        connection.execute("UPDATE foods SET is_active = 0 WHERE id = ?1", params![id])?;

    Ok(updated)
}

//MAYUSCULAS// VARIANTES DE TAMAÑO DE UN ALIMENTO, DE MENOR A MAYOR //
pub fn variants(connection: &Connection, food_id: i64) -> Result<Vec<VariantRecord>, DataError> {
    let mut statement = connection.prepare(
        "SELECT id, size_label, multiplier FROM food_variants
         WHERE food_id = ?1 ORDER BY multiplier",
    )?;

    let rows = statement.query_map([food_id], |row| {
        Ok(VariantRecord {
            id: row.get(0)?,
            size_label: row.get(1)?,
            multiplier: row.get(2)?,
        })
    })?;

    let mut variants = Vec::new();
    for variant in rows {
        variants.push(variant?);
    }

    Ok(variants)
}

//MAYUSCULAS// MICRONUTRIENTES DE UN ALIMENTO POR CADA 100 G //
pub fn nutrients(connection: &Connection, food_id: i64) -> Result<Vec<NutrientRecord>, DataError> {
    let mut statement = connection.prepare(
        "SELECT nutrient, amount FROM food_nutrients
         WHERE food_id = ?1 AND amount > 0
         ORDER BY nutrient",
    )?;

    let rows = statement.query_map([food_id], |row| {
        Ok(NutrientRecord {
            nutrient: row.get(0)?,
            amount: row.get(1)?,
        })
    })?;

    let mut nutrients = Vec::new();
    for nutrient in rows {
        nutrients.push(nutrient?);
    }

    //MAYUSCULAS// ORDEN FIJO DE PRESENTACIÓN, INDEPENDIENTE DEL ALFABETO SQL //
    nutrients.sort_by_key(|nutrient| nutrient_rank(&nutrient.nutrient));

    Ok(nutrients)
}

//MAYUSCULAS// NOMBRE VISIBLE DE CADA MICRONUTRIENTE //
pub fn nutrient_label(code: &str) -> &'static str {
    match code {
        "vitamin_a" => "Vit. A",
        "vitamin_b12" => "Vit. B12",
        "vitamin_c" => "Vit. C",
        "vitamin_d" => "Vit. D",
        "folate" => "Folato",
        "calcium" => "Calcio",
        "iron" => "Hierro",
        "magnesium" => "Magnesio",
        "potassium" => "Potasio",
        "zinc" => "Zinc",
        _ => "Otro",
    }
}

//MAYUSCULAS// UNIDAD DE CADA MICRONUTRIENTE //
pub fn nutrient_unit(code: &str) -> &'static str {
    match code {
        "vitamin_a" | "vitamin_b12" | "vitamin_d" | "folate" => "µg",
        _ => "mg",
    }
}

//MAYUSCULAS// PRIORIDAD DE PRESENTACIÓN: VITAMINAS ANTES QUE MINERALES //
fn nutrient_rank(code: &str) -> u8 {
    match code {
        "vitamin_a" => 0,
        "vitamin_b12" => 1,
        "vitamin_c" => 2,
        "vitamin_d" => 3,
        "folate" => 4,
        "calcium" => 5,
        "iron" => 6,
        "magnesium" => 7,
        "potassium" => 8,
        "zinc" => 9,
        _ => 10,
    }
}

//MAYUSCULAS// CALCULA GRAMOS Y FACTOR DE MACROS SEGÚN EL TIPO DE PORCIÓN //
pub fn portion(portion_type: &str, base_grams: f64, amount: f64, multiplier: f64) -> Portion {
    let amount = finite_positive(amount, 0.0);
    let base_grams = finite_positive(base_grams, 100.0);
    let multiplier = finite_positive(multiplier, 1.0);

    match portion_type {
        "unit" => Portion {
            grams: amount * base_grams,
            factor: amount,
        },
        "size" => Portion {
            grams: amount * base_grams * multiplier,
            factor: amount * multiplier,
        },
        //MAYUSCULAS// "GRAMS" ES EL CASO POR DEFECTO: LA CANTIDAD YA ESTÁ EN GRAMOS //
        _ => Portion {
            grams: amount,
            factor: amount / 100.0,
        },
    }
}

//MAYUSCULAS// CONVIERTE UN ALIMENTO Y SU PORCIÓN EN UNA ENTRADA LISTA PARA GUARDAR //
pub fn to_input(food: &FoodRecord, amount: f64, multiplier: f64) -> FoodInput {
    let portion = portion(&food.portion_type, food.base_grams, amount, multiplier);

    FoodInput {
        name: food.name.clone(),
        grams: portion.grams,
        calories: food.calories * portion.factor,
        protein: food.protein * portion.factor,
        carbs: food.carbs * portion.factor,
        fat: food.fat * portion.factor,
        sodium: food.sodium * portion.factor,
        fiber: food.fiber * portion.factor,
    }
    .sanitized()
}

//MAYUSCULAS// TEXTO EN MINÚSCULAS Y SIN ACENTOS PARA COMPARAR NOMBRES //
pub fn normalize(text: &str) -> String {
    text.chars()
        .flat_map(|character| character.to_lowercase())
        .map(fold_accent)
        .collect()
}

//MAYUSCULAS// LLEVA LAS VOCALES ACENTUADAS Y LA Ñ A SU FORMA SIMPLE //
fn fold_accent(character: char) -> char {
    match character {
        'á' | 'à' | 'ä' | 'â' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        other => other,
    }
}

//MAYUSCULAS// UN VALOR NO FINITO O NEGATIVO SE SUSTITUYE POR EL RESPALDO //
fn finite_positive(value: f64, fallback: f64) -> f64 {
    if value.is_finite() && value >= 0.0 {
        value
    } else {
        fallback
    }
}

//MAYUSCULAS// CONVIERTE UNA FILA DE SQLITE EN UN ALIMENTO DEL CATÁLOGO //
fn map_food(row: &rusqlite::Row<'_>) -> rusqlite::Result<FoodRecord> {
    Ok(FoodRecord {
        id: row.get(0)?,
        name: row.get(1)?,
        category: row.get(2)?,
        source: row.get(3)?,
        portion_type: row.get(4)?,
        base_grams: row.get(5)?,
        calories: row.get(6)?,
        protein: row.get(7)?,
        carbs: row.get(8)?,
        fat: row.get(9)?,
        sodium: row.get(10)?,
        fiber: row.get(11)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::db;

    //MAYUSCULAS// ALIMENTO DE PRUEBA CON EL TIPO DE PORCIÓN INDICADO //
    fn food(portion_type: &str, base_grams: f64) -> FoodRecord {
        FoodRecord {
            id: 1,
            name: "Alimento".to_string(),
            category: "Proteínas".to_string(),
            source: "manual".to_string(),
            portion_type: portion_type.to_string(),
            base_grams,
            calories: 200.0,
            protein: 20.0,
            carbs: 10.0,
            fat: 5.0,
            sodium: 100.0,
            fiber: 2.0,
        }
    }

    fn connection() -> Connection {
        db::open_in_memory().expect("conexión en memoria")
    }

    #[test]
    fn diagnostico_aceite_15g() {
        let connection = connection();
        let foods = search(&connection, "Aceite de oliva", None).expect("búsqueda");
        let food = foods.first().expect("aceite");
        let input = to_input(food, 15.0, 1.0);
        println!(
            "DIAGNOSTICO {} tipo={} base={} base_kcal={} -> grams={} kcal={} P={} C={} G={}",
            food.name,
            food.portion_type,
            food.base_grams,
            food.calories,
            input.grams,
            input.calories,
            input.protein,
            input.carbs,
            input.fat
        );
        assert!((input.grams - 15.0).abs() < 1e-9);
        assert!((input.calories - 132.6).abs() < 1e-9);
    }

    #[test]
    fn diagnostico_tres_tipos_de_porcion() {
        let grams = to_input(&food("grams", 100.0), 150.0, 1.0);
        let unit = to_input(&food("unit", 50.0), 2.0, 1.0);
        let size = to_input(&food("size", 150.0), 2.0, 1.3);
        println!(
            "DIAG grams: {} g / {} kcal | unit: {} g / {} kcal | size: {} g / {} kcal",
            grams.grams, grams.calories, unit.grams, unit.calories, size.grams, size.calories
        );
        assert!((grams.calories - 300.0).abs() < 1e-9);
        assert!((unit.calories - 400.0).abs() < 1e-9);
        assert!((size.calories - 520.0).abs() < 1e-9);
    }

    //MAYUSCULAS// REGRESIÓN DEL BUG DE MACROS: NUNCA SE GUARDA EL VALOR BASE SIN ESCALAR //
    #[test]
    fn las_porciones_guardan_los_macros_escalados_en_los_tres_tipos() {
        let connection = connection();
        let oil = search(&connection, "Aceite de oliva", None)
            .expect("búsqueda")
            .into_iter()
            .next()
            .expect("aceite");

        //MAYUSCULAS// 15 G DE ACEITE (884 KCAL/100 G) DEBEN GUARDAR 132,6 KCAL, NO 884 //
        let oil_input = to_input(&oil, 15.0, 1.0);
        assert!((oil_input.grams - 15.0).abs() < 1e-9);
        assert!((oil_input.calories - 132.6).abs() < 1e-9);
        assert!((oil_input.fat - 15.0).abs() < 1e-9);

        //MAYUSCULAS// GRAMS, UNIT Y SIZE CON CASOS CONCRETOS Y DISTINTOS //
        let grams = to_input(&food("grams", 100.0), 75.0, 1.0);
        assert!((grams.grams - 75.0).abs() < 1e-9);
        assert!((grams.calories - 150.0).abs() < 1e-9);

        let unit = to_input(&food("unit", 60.0), 2.0, 1.0);
        assert!((unit.grams - 120.0).abs() < 1e-9);
        assert!((unit.calories - 400.0).abs() < 1e-9);

        let size = to_input(&food("size", 150.0), 2.0, 1.3);
        assert!((size.grams - 390.0).abs() < 1e-9);
        assert!((size.calories - 520.0).abs() < 1e-9);
    }

    //MAYUSCULAS// EL SOFT DELETE OCULTA DE LA BÚSQUEDA PERO CONSERVA EL REGISTRO //
    #[test]
    fn desactivar_un_alimento_lo_oculta_sin_borrarlo() {
        let connection = connection();
        let food = search(&connection, "Aceite de oliva", None)
            .expect("búsqueda")
            .into_iter()
            .next()
            .expect("aceite");

        let updated = deactivate(&connection, food.id).expect("desactivar");
        assert_eq!(updated, 1);

        let visible = search(&connection, "Aceite de oliva", None).expect("búsqueda");
        assert!(visible.is_empty());

        let stored = find(&connection, food.id).expect("búsqueda por id");
        assert!(stored.is_some());

        let categories = categories(&connection).expect("categorías");
        assert!(categories.contains(&food.category));
    }

    #[test]
    fn el_catalogo_tiene_al_menos_doscientos_alimentos() {
        let connection = connection();
        let foods = search(&connection, "", None).expect("búsqueda vacía");
        assert!(foods.len() >= 200, "solo hay {} alimentos", foods.len());
    }

    #[test]
    fn los_nombres_del_catalogo_son_unicos() {
        let connection = connection();
        let duplicates: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM (
                     SELECT name FROM foods GROUP BY name HAVING COUNT(*) > 1
                 )",
                [],
                |row| row.get(0),
            )
            .expect("duplicados");
        assert_eq!(duplicates, 0);
    }

    //MAYUSCULAS// LA COLUMNA GUARDADA DEBE SER IDÉNTICA A LA NORMALIZACIÓN DE RUST //
    #[test]
    fn los_nombres_normalizados_coinciden_con_rust() {
        let connection = connection();
        let mut statement = connection
            .prepare("SELECT name, name_normalized FROM foods")
            .expect("consulta");

        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .expect("filas");

        for row in rows {
            let (name, stored) = row.expect("fila");
            assert_eq!(stored, normalize(&name), "nombre mal normalizado: {name}");
        }
    }

    //MAYUSCULAS// LOS COMODINES DE SQLITE SE TRATAN COMO TEXTO LITERAL //
    #[test]
    fn la_busqueda_trata_los_comodines_como_texto() {
        let connection = connection();

        let percent = search(&connection, "%", None).expect("búsqueda");
        assert!(!percent.is_empty());
        assert!(percent.iter().all(|food| food.name.contains('%')));

        let lean = search(&connection, "90%", None).expect("búsqueda");
        assert_eq!(lean.len(), 1);
        assert_eq!(lean[0].name, "Carne molida 90% magra");

        assert!(search(&connection, "_", None).expect("búsqueda").is_empty());
    }

    //MAYUSCULAS// LOS INGREDIENTES GENÉRICOS DEBEN VENIR DE UNA TABLA PUBLICADA //
    //MAYUSCULAS// LOS PLATILLOS PREPARADOS SON ESTIMACIONES DE RECETA Y NO SE EXIGEN //
    #[test]
    fn las_fuentes_son_conocidas_y_los_ingredientes_tienen_referencia() {
        let connection = connection();
        let unknown: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE source NOT IN ('BEDCA', 'USDA', 'manual', 'receta')",
                [],
                |row| row.get(0),
            )
            .expect("fuentes desconocidas");
        assert_eq!(unknown, 0);

        let ingredients: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE category IN
                    ('Proteínas', 'Cereales', 'Verduras', 'Frutas', 'Lácteos', 'Legumbres')",
                [],
                |row| row.get(0),
            )
            .expect("ingredientes");

        let referenced: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods
                 WHERE source IN ('BEDCA', 'USDA') AND category IN
                    ('Proteínas', 'Cereales', 'Verduras', 'Frutas', 'Lácteos', 'Legumbres')",
                [],
                |row| row.get(0),
            )
            .expect("ingredientes con referencia");

        assert!(
            referenced * 100 >= ingredients * 80,
            "solo {referenced} de {ingredients} ingredientes tienen referencia"
        );
    }

    #[test]
    fn todos_los_tamanos_tienen_tres_variantes() {
        let connection = connection();
        let foods = search(&connection, "", None).expect("búsqueda vacía");

        for food in foods.iter().filter(|food| food.portion_type == "size") {
            let sizes = variants(&connection, food.id).expect("variantes");
            assert_eq!(sizes.len(), 3, "{} no tiene 3 tamaños", food.name);
            assert!(
                sizes
                    .iter()
                    .any(|size| (size.multiplier - 1.0).abs() < 1e-9)
            );
        }
    }

    #[test]
    fn la_busqueda_ignora_acentos_y_mayusculas() {
        let connection = connection();

        let platanos = search(&connection, "PLATANO", None).expect("búsqueda");
        assert!(platanos.iter().any(|food| food.name == "Plátano"));

        let jamon = search(&connection, "jamon", None).expect("búsqueda");
        assert!(jamon.iter().any(|food| food.name == "Jamón cocido"));
    }

    //MAYUSCULAS// LOS NOMBRES QUE EMPIEZAN POR EL TEXTO SALEN ANTES QUE LOS DEMÁS //
    #[test]
    fn la_busqueda_prioriza_coincidencias_al_inicio() {
        let connection = connection();

        let leches = search(&connection, "leche", None).expect("búsqueda");
        assert!(!leches.is_empty());
        assert!(
            normalize(&leches[0].name).starts_with("leche"),
            "el primero es {}",
            leches[0].name
        );
        assert!(leches.iter().any(|food| food.name == "Café con leche"));
    }

    #[test]
    fn la_busqueda_filtra_por_categoria() {
        let connection = connection();

        let fruits = search(&connection, "", Some("Frutas")).expect("filtro");
        assert!(!fruits.is_empty());
        assert!(fruits.iter().all(|food| food.category == "Frutas"));

        let empty = search(&connection, "pollo", Some("Frutas")).expect("filtro");
        assert!(empty.is_empty());
    }

    #[test]
    fn los_gramos_escalan_los_macros_por_ciento() {
        let portion = portion("grams", 100.0, 150.0, 1.0);
        assert!((portion.grams - 150.0).abs() < 1e-9);
        assert!((portion.factor - 1.5).abs() < 1e-9);

        let input = to_input(&food("grams", 100.0), 150.0, 1.0);
        assert!((input.calories - 300.0).abs() < 1e-9);
        assert!((input.protein - 30.0).abs() < 1e-9);
        assert!(input.is_valid());
    }

    #[test]
    fn las_unidades_usan_el_peso_de_una_unidad() {
        //MAYUSCULAS// DOS HUEVOS DE 50 G: 100 G Y MACROS DUPLICADOS //
        let portion = portion("unit", 50.0, 2.0, 1.0);
        assert!((portion.grams - 100.0).abs() < 1e-9);
        assert!((portion.factor - 2.0).abs() < 1e-9);

        let input = to_input(&food("unit", 50.0), 2.0, 1.0);
        assert!((input.calories - 400.0).abs() < 1e-9);
    }

    #[test]
    fn los_tamanos_multiplican_el_peso_base() {
        //MAYUSCULAS// HAMBURGUESA GRANDE: 150 G BASE POR 1.3 = 195 G //
        let portion = portion("size", 150.0, 1.0, 1.3);
        assert!((portion.grams - 195.0).abs() < 1e-9);
        assert!((portion.factor - 1.3).abs() < 1e-9);

        let input = to_input(&food("size", 150.0), 1.0, 1.3);
        assert!((input.calories - 260.0).abs() < 1e-9);
    }

    #[test]
    fn dos_porciones_de_tamano_suman_sus_macros() {
        //MAYUSCULAS// DOS HAMBURGUESAS MEDIANAS: 150 G BASE POR 2 = 300 G //
        let portion = portion("size", 150.0, 2.0, 1.0);
        assert!((portion.grams - 300.0).abs() < 1e-9);
        assert!((portion.factor - 2.0).abs() < 1e-9);
    }

    #[test]
    fn una_cantidad_cero_deja_los_macros_en_cero() {
        for portion_type in ["grams", "unit", "size"] {
            let portion = portion(portion_type, 150.0, 0.0, 1.3);
            assert!((portion.grams - 0.0).abs() < 1e-9);
            assert!((portion.factor - 0.0).abs() < 1e-9);

            let input = to_input(&food(portion_type, 150.0), 0.0, 1.3);
            assert!((input.calories - 0.0).abs() < 1e-9);
            assert!((input.protein - 0.0).abs() < 1e-9);
            assert!(input.is_valid());
        }
    }

    #[test]
    fn los_recientes_salen_del_historial_sin_repetirse() {
        let connection = connection();

        for (index, name) in [
            (0, "Aceite de oliva"),
            (0, "Plátano"),
            (1, "Aceite de oliva"),
        ] {
            connection
                .execute(
                    "INSERT INTO meal_entries
                     (date, meal_index, name, grams, calories, protein, carbs, fat, sodium, fiber)
                     VALUES ('2026-12-14', ?1, ?2, 100, 100, 1, 1, 1, 0, 0)",
                    rusqlite::params![index, name],
                )
                .expect("entrada de prueba");
        }

        let foods = recent(&connection, 10).expect("recientes");
        let names: Vec<&str> = foods.iter().map(|food| food.name.as_str()).collect();

        //MAYUSCULAS// LA ÚLTIMA VEZ USADO MANDA Y CADA NOMBRE APARECE UNA SOLA VEZ //
        assert_eq!(names, vec!["Aceite de oliva", "Plátano"]);
        assert_eq!(recent(&connection, 1).expect("límite").len(), 1);
    }

    //MAYUSCULAS// LOS MICRONUTRIENTES SALEN DE LA TABLA Y RESPETAN EL ORDEN DE PRESENTACIÓN //
    #[test]
    fn los_micronutrientes_salen_ordenados_por_prioridad() {
        let connection = connection();
        let espinaca = search(&connection, "Espinaca", None)
            .expect("búsqueda")
            .into_iter()
            .find(|food| food.name == "Espinaca")
            .expect("espinaca");

        let codes: Vec<String> = nutrients(&connection, espinaca.id)
            .expect("nutrientes")
            .into_iter()
            .map(|nutrient| nutrient.nutrient)
            .collect();

        assert_eq!(
            codes,
            vec!["vitamin_a", "vitamin_c", "folate", "calcium", "iron"]
        );

        assert_eq!(nutrient_label("iron"), "Hierro");
        assert_eq!(nutrient_unit("folate"), "µg");
        assert_eq!(nutrient_unit("calcium"), "mg");
    }

    //MAYUSCULAS// LOS CONTEOS DE LA PANTALLA DE FUENTES SUMAN EL CATÁLOGO ACTIVO //
    #[test]
    fn los_conteos_por_fuente_suman_el_catalogo() {
        let connection = connection();

        let counts = source_counts(&connection).expect("conteos");
        let total: i64 = counts.iter().map(|(_, count)| *count).sum();
        let active: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM foods WHERE is_active = 1",
                [],
                |row| row.get(0),
            )
            .expect("total activo");

        assert_eq!(total, active);
        assert!(
            counts
                .iter()
                .any(|(source, count)| source == "USDA" && *count > 0)
        );
        assert!(nutrient_food_count(&connection).expect("nutrientes") > 0);
    }

    //MAYUSCULAS// UN ALIMENTO SIN DATOS DEVUELVE UNA LISTA VACÍA, NO UN ERROR //
    #[test]
    fn un_alimento_sin_micronutrientes_devuelve_lista_vacia() {
        let connection = connection();
        let agua = search(&connection, "Vaso de agua", None)
            .expect("búsqueda")
            .into_iter()
            .find(|food| food.name == "Vaso de agua")
            .expect("agua");

        assert!(
            nutrients(&connection, agua.id)
                .expect("nutrientes")
                .is_empty()
        );
    }
}
