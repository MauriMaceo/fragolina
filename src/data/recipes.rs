//MAYUSCULAS// RECETAS CALCULADAS: PLATILLOS DEFINIDOS POR SUS INGREDIENTES //

use std::collections::BTreeMap;

use rusqlite::{Connection, params};

use super::DataError;

//MAYUSCULAS// INGREDIENTE DE UNA RECETA CON SU PESO EN GRAMOS POR RECETA COMPLETA //
pub struct Ingredient {
    pub name: &'static str,
    pub grams: f64,
}

//MAYUSCULAS// RECETA CON SU RENDIMIENTO, PORCIONES Y PESO SERVIDO TOTAL //
pub struct Recipe {
    pub name: &'static str,
    pub category: &'static str,
    pub portions: f64,
    pub served_grams: f64,
    pub ingredients: &'static [Ingredient],
}

//MAYUSCULAS// PROPORCIONES ESTÁNDAR DE COCINA MEXICANA; LOS MACROS NO SE ESCRIBEN //
//MAYUSCULAS// CADA VALOR SALE DE SUMAR LOS INGREDIENTES DEL CATÁLOGO (USDA/BEDCA) //
pub static RECIPES: &[Recipe] = &[
    Recipe {
        name: "Picadillo",
        category: "Mexicanos",
        portions: 4.0,
        served_grams: 960.0,
        ingredients: &[
            Ingredient {
                name: "Carne molida 90% magra",
                grams: 500.0,
            },
            Ingredient {
                name: "Papa",
                grams: 250.0,
            },
            Ingredient {
                name: "Zanahoria",
                grams: 120.0,
            },
            Ingredient {
                name: "Jitomate",
                grams: 200.0,
            },
            Ingredient {
                name: "Cebolla",
                grams: 100.0,
            },
            Ingredient {
                name: "Ajo",
                grams: 10.0,
            },
            Ingredient {
                name: "Aceite de girasol",
                grams: 20.0,
            },
            Ingredient {
                name: "Sal",
                grams: 3.0,
            },
        ],
    },
    Recipe {
        name: "Milanesa de res",
        category: "Mexicanos",
        portions: 4.0,
        served_grams: 752.0,
        ingredients: &[
            Ingredient {
                name: "Carne para milanesa",
                grams: 500.0,
            },
            Ingredient {
                name: "Pan molido",
                grams: 80.0,
            },
            Ingredient {
                name: "Huevo entero",
                grams: 100.0,
            },
            Ingredient {
                name: "Harina de trigo",
                grams: 30.0,
            },
            Ingredient {
                name: "Aceite de girasol",
                grams: 40.0,
            },
            Ingredient {
                name: "Sal",
                grams: 2.0,
            },
        ],
    },
    Recipe {
        name: "Pollo a la poblana",
        category: "Mexicanos",
        portions: 4.0,
        served_grams: 1200.0,
        ingredients: &[
            Ingredient {
                name: "Muslo de pollo sin piel",
                grams: 600.0,
            },
            Ingredient {
                name: "Crema mexicana",
                grams: 150.0,
            },
            Ingredient {
                name: "Elote",
                grams: 200.0,
            },
            Ingredient {
                name: "Chile poblano",
                grams: 200.0,
            },
            Ingredient {
                name: "Cebolla",
                grams: 100.0,
            },
            Ingredient {
                name: "Jitomate",
                grams: 150.0,
            },
            Ingredient {
                name: "Ajo",
                grams: 10.0,
            },
            Ingredient {
                name: "Aceite de girasol",
                grams: 15.0,
            },
            Ingredient {
                name: "Sal",
                grams: 3.0,
            },
        ],
    },
];

//MAYUSCULAS// SUMA LOS INGREDIENTES Y GUARDA CADA RECETA COMO UN ALIMENTO MÁS //
pub fn install(connection: &Connection) -> Result<(), DataError> {
    for recipe in RECIPES {
        install_recipe(connection, recipe)?;
    }

    Ok(())
}

//MAYUSCULAS// CALCULA UNA RECETA Y LA ESCRIBE CON LA FUENTE "RECETA" //
fn install_recipe(connection: &Connection, recipe: &Recipe) -> Result<(), DataError> {
    let totals = totals(connection, recipe)?;
    let portions = if recipe.portions > 0.0 {
        recipe.portions
    } else {
        1.0
    };
    let base_grams = if recipe.served_grams > 0.0 {
        recipe.served_grams / portions
    } else {
        totals.grams / portions
    };

    connection.execute(
        "INSERT INTO foods
            (name, category, source, is_active, portion_type, base_grams,
             calories, protein, carbs, fat, sodium, fiber)
         VALUES (?1, ?2, 'receta', 1, 'unit', ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(name) DO UPDATE SET
            category = excluded.category,
            source = excluded.source,
            is_active = 1,
            portion_type = excluded.portion_type,
            base_grams = excluded.base_grams,
            calories = excluded.calories,
            protein = excluded.protein,
            carbs = excluded.carbs,
            fat = excluded.fat,
            sodium = excluded.sodium,
            fiber = excluded.fiber",
        params![
            recipe.name,
            recipe.category,
            base_grams,
            totals.calories / portions,
            totals.protein / portions,
            totals.carbs / portions,
            totals.fat / portions,
            totals.sodium / portions,
            totals.fiber / portions,
        ],
    )?;

    let food_id: i64 = connection.query_row(
        "SELECT id FROM foods WHERE name = ?1",
        [recipe.name],
        |row| row.get(0),
    )?;

    connection.execute("DELETE FROM food_nutrients WHERE food_id = ?1", [food_id])?;

    for (nutrient, amount) in &totals.nutrients {
        //MAYUSCULAS// SOLO SE PUBLICA UN NUTRIENTE SI TODOS LOS INGREDIENTES LO TIENEN //
        //MAYUSCULAS// SI FALTA UNO, EL TOTAL SERÍA UNA SUBESTIMACIÓN ENGAÑOSA //
        let covered = totals.coverage.get(nutrient).copied().unwrap_or(0);
        let per_100 = amount / totals.grams * 100.0;
        if per_100 > 0.0 && covered == recipe.ingredients.len() {
            connection.execute(
                "INSERT OR REPLACE INTO food_nutrients (food_id, nutrient, amount)
                 VALUES (?1, ?2, ?3)",
                params![food_id, nutrient, per_100],
            )?;
        }
    }

    Ok(())
}

//MAYUSCULAS// SUMA MACROS Y MICRONUTRIENTES DE TODOS LOS INGREDIENTES //
fn totals(connection: &Connection, recipe: &Recipe) -> Result<Totals, DataError> {
    let mut totals = Totals::default();

    for ingredient in recipe.ingredients {
        let factor = ingredient.grams / 100.0;
        let (calories, protein, carbs, fat, sodium, fiber, food_id): (
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            i64,
        ) = connection.query_row(
            "SELECT calories, protein, carbs, fat, sodium, fiber, id
             FROM foods WHERE name = ?1 AND is_active = 1",
            [ingredient.name],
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

        totals.calories += calories * factor;
        totals.protein += protein * factor;
        totals.carbs += carbs * factor;
        totals.fat += fat * factor;
        totals.sodium += sodium * factor;
        totals.fiber += fiber * factor;
        totals.grams += ingredient.grams;

        let mut statement =
            connection.prepare("SELECT nutrient, amount FROM food_nutrients WHERE food_id = ?1")?;
        let rows = statement.query_map([food_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)?))
        })?;

        for row in rows {
            let (nutrient, amount) = row?;
            *totals.nutrients.entry(nutrient.clone()).or_insert(0.0) += amount * factor;
            *totals.coverage.entry(nutrient).or_insert(0) += 1;
        }
    }

    Ok(totals)
}

//MAYUSCULAS// ACUMULADOR DE UNA RECETA COMPLETA, ANTES DE DIVIDIR EN PORCIONES //
#[derive(Default)]
struct Totals {
    calories: f64,
    protein: f64,
    carbs: f64,
    fat: f64,
    sodium: f64,
    fiber: f64,
    grams: f64,
    nutrients: BTreeMap<String, f64>,
    coverage: BTreeMap<String, usize>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::db;

    //MAYUSCULAS// CONEXIÓN EN MEMORIA CON TODAS LAS MIGRACIONES APLICADAS //
    fn connection() -> Connection {
        db::open_in_memory().expect("conexión en memoria")
    }

    //MAYUSCULAS// TODOS LOS INGREDIENTES DEBEN EXISTIR EN EL CATÁLOGO //
    #[test]
    fn todos_los_ingredientes_existen() {
        let connection = connection();

        for recipe in RECIPES {
            for ingredient in recipe.ingredients {
                let (count, source): (i64, String) = connection
                    .query_row(
                        "SELECT COUNT(*), COALESCE(MAX(source), '') FROM foods
                         WHERE name = ?1 AND is_active = 1",
                        [ingredient.name],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .expect("ingrediente");
                assert_eq!(count, 1, "falta el ingrediente {}", ingredient.name);
                assert_ne!(
                    source, "receta",
                    "{} no puede ser ingrediente de sí mismo",
                    ingredient.name
                );
            }
        }
    }

    //MAYUSCULAS// CADA RECETA QUEDA COMO UNA PORCIÓN DE PESO FIJO Y FUENTE PROPIA //
    #[test]
    fn las_recetas_quedan_como_porciones_calculadas() {
        let connection = connection();

        for recipe in RECIPES {
            let (source, portion_type, base_grams, calories): (String, String, f64, f64) =
                connection
                    .query_row(
                        "SELECT source, portion_type, base_grams, calories
                         FROM foods WHERE name = ?1",
                        [recipe.name],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                    )
                    .expect("receta");

            assert_eq!(
                source, "receta",
                "{} no tiene fuente de receta",
                recipe.name
            );
            assert_eq!(portion_type, "unit", "{} no es porción", recipe.name);
            assert!(
                (base_grams - recipe.served_grams / recipe.portions).abs() < 1e-9,
                "{} tiene un peso de porción distinto",
                recipe.name
            );
            assert!(calories > 0.0, "{} no tiene calorías", recipe.name);
        }
    }

    //MAYUSCULAS// EL PICADILLO DEBE QUEDAR EN UN RANGO DE COCINA CREÍBLE //
    #[test]
    fn el_picadillo_suma_sus_ingredientes() {
        let connection = connection();
        let (calories, protein, carbs, fat): (f64, f64, f64, f64) = connection
            .query_row(
                "SELECT calories, protein, carbs, fat FROM foods WHERE name = 'Picadillo'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("picadillo");

        assert!((330.0..=370.0).contains(&calories), "{calories} kcal");
        assert!((25.0..=30.0).contains(&protein), "{protein} g de proteína");
        assert!((15.0..=22.0).contains(&carbs), "{carbs} g de carbohidratos");
        assert!((15.0..=20.0).contains(&fat), "{fat} g de grasa");
    }

    //MAYUSCULAS// NUNCA SE PUBLICA UN NUTRIENTE CON COBERTURA PARCIAL //
    #[test]
    fn las_recetas_solo_publican_nutrientes_completos() {
        let connection = connection();

        for recipe in RECIPES {
            let totals = totals(&connection, recipe).expect("totales");
            let mut statement = connection
                .prepare(
                    "SELECT nutrient FROM food_nutrients
                     WHERE food_id = (SELECT id FROM foods WHERE name = ?1)",
                )
                .expect("consulta");

            let rows = statement
                .query_map([recipe.name], |row| row.get::<_, String>(0))
                .expect("nutrientes");

            for row in rows {
                let nutrient = row.expect("nutriente");
                let covered = totals.coverage.get(&nutrient).copied().unwrap_or(0);
                assert_eq!(
                    covered,
                    recipe.ingredients.len(),
                    "{} publica {nutrient} con cobertura incompleta",
                    recipe.name
                );
            }
        }
    }

    //MAYUSCULAS// REPETIR LA MIGRACIÓN NO DUPLICA NI ALTERA LAS RECETAS //
    #[test]
    fn las_recetas_son_idempotentes() {
        let connection = connection();
        let (before_foods, before_nutrients, before_calories): (i64, i64, f64) = (
            connection
                .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
                .expect("alimentos"),
            connection
                .query_row("SELECT COUNT(*) FROM food_nutrients", [], |row| row.get(0))
                .expect("nutrientes"),
            connection
                .query_row(
                    "SELECT calories FROM foods WHERE name = 'Picadillo'",
                    [],
                    |row| row.get(0),
                )
                .expect("calorías"),
        );

        db::migrate(&connection).expect("segunda migración");

        let (after_foods, after_nutrients, after_calories): (i64, i64, f64) = (
            connection
                .query_row("SELECT COUNT(*) FROM foods", [], |row| row.get(0))
                .expect("alimentos"),
            connection
                .query_row("SELECT COUNT(*) FROM food_nutrients", [], |row| row.get(0))
                .expect("nutrientes"),
            connection
                .query_row(
                    "SELECT calories FROM foods WHERE name = 'Picadillo'",
                    [],
                    |row| row.get(0),
                )
                .expect("calorías"),
        );

        assert_eq!(before_foods, after_foods);
        assert_eq!(before_nutrients, after_nutrients);
        assert!((before_calories - after_calories).abs() < 1e-9);
    }
}
