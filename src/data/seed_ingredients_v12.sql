-- MAYUSCULAS // MIGRACIÓN V12: INGREDIENTES QUE FALTABAN PARA LAS RECETAS //
-- MAYUSCULAS // VALORES POR 100 G TOMADOS DE USDA FOODDATA CENTRAL (CC0) //
-- MAYUSCULAS // PAPA: FDC 170026 · CHILE POBLANO: FDC 2747662 (FOUNDATION) //
-- MAYUSCULAS // PAN MOLIDO: FDC 174928 · CARNE PARA MILANESA: FDC 171816 //
-- MAYUSCULAS // EL UNIQUE DE NAME HACE LA INSERCIÓN IDEMPOTENTE //

INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Papa', 'Verduras', 'USDA', 'grams', 100, 77, 2.05, 17.49, 0.09, 6, 2.1),
    ('Chile poblano', 'Verduras', 'USDA', 'grams', 100, 28, 1.43, 5.14, 0.19, 0, 2.07),
    ('Pan molido', 'Cereales', 'USDA', 'grams', 100, 395, 13.35, 71.98, 5.3, 732, 4.5),
    ('Carne para milanesa', 'Proteínas', 'USDA', 'grams', 100, 135, 22.91, 0.0, 4.09, 61, 0.0);

-- MAYUSCULAS // MICRONUTRIENTES DE LA PAPA (FDC 170026) //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 19.7 FROM foods WHERE name = 'Papa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 425 FROM foods WHERE name = 'Papa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 23 FROM foods WHERE name = 'Papa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 0.81 FROM foods WHERE name = 'Papa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 15 FROM foods WHERE name = 'Papa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 12 FROM foods WHERE name = 'Papa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 0.3 FROM foods WHERE name = 'Papa';

-- MAYUSCULAS // MICRONUTRIENTES DEL CHILE POBLANO (FDC 2747662) //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 128.4 FROM foods WHERE name = 'Chile poblano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 191.6 FROM foods WHERE name = 'Chile poblano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 10.73 FROM foods WHERE name = 'Chile poblano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 0.1171 FROM foods WHERE name = 'Chile poblano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 26.05 FROM foods WHERE name = 'Chile poblano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 8.366 FROM foods WHERE name = 'Chile poblano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 0.1284 FROM foods WHERE name = 'Chile poblano';

-- MAYUSCULAS // MICRONUTRIENTES DEL PAN MOLIDO (FDC 174928) //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 0.35 FROM foods WHERE name = 'Pan molido';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 107 FROM foods WHERE name = 'Pan molido';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 183 FROM foods WHERE name = 'Pan molido';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 4.83 FROM foods WHERE name = 'Pan molido';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 43 FROM foods WHERE name = 'Pan molido';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 196 FROM foods WHERE name = 'Pan molido';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 1.45 FROM foods WHERE name = 'Pan molido';

-- MAYUSCULAS // MICRONUTRIENTES DE LA MILANESA DE RES (FDC 171816) //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 1.62 FROM foods WHERE name = 'Carne para milanesa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 13 FROM foods WHERE name = 'Carne para milanesa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 20 FROM foods WHERE name = 'Carne para milanesa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 1.99 FROM foods WHERE name = 'Carne para milanesa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 25 FROM foods WHERE name = 'Carne para milanesa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 362 FROM foods WHERE name = 'Carne para milanesa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 4.36 FROM foods WHERE name = 'Carne para milanesa';
