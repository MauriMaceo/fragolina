-- MAYUSCULAS // MICRONUTRIENTES POR 100 G DE ALIMENTO (NO POR PORCIÓN) //
-- MAYUSCULAS // SE ENLAZAN POR NOMBRE PARA NO DEPENDER DE IDS FIJOS //
-- MAYUSCULAS // UNIDADES: VITAMINAS A/D/B12 Y FOLATO EN µG; C, HIERRO, CALCIO, POTASIO Y MAGNESIO EN MG //

-- MAYUSCULAS // FRUTAS Y VERDURAS: VITAMINA C, FOLATO Y POTASIO //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 53.0 FROM foods WHERE name = 'Naranja';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 30.0 FROM foods WHERE name = 'Naranja';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 40.0 FROM foods WHERE name = 'Naranja';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 181.0 FROM foods WHERE name = 'Naranja';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 59.0 FROM foods WHERE name = 'Fresa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 24.0 FROM foods WHERE name = 'Fresa';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 153.0 FROM foods WHERE name = 'Fresa';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 228.0 FROM foods WHERE name = 'Guayaba';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 417.0 FROM foods WHERE name = 'Guayaba';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 49.0 FROM foods WHERE name = 'Guayaba';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 61.0 FROM foods WHERE name = 'Papaya';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 47.0 FROM foods WHERE name = 'Papaya';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 37.0 FROM foods WHERE name = 'Papaya';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 358.0 FROM foods WHERE name = 'Plátano';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 8.7 FROM foods WHERE name = 'Plátano';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 485.0 FROM foods WHERE name = 'Aguacate';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 81.0 FROM foods WHERE name = 'Aguacate';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 4.6 FROM foods WHERE name = 'Manzana';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 107.0 FROM foods WHERE name = 'Manzana';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 36.7 FROM foods WHERE name = 'Melón';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 169.0 FROM foods WHERE name = 'Melón';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 89.0 FROM foods WHERE name = 'Brócoli';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 63.0 FROM foods WHERE name = 'Brócoli';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 47.0 FROM foods WHERE name = 'Brócoli';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 0.73 FROM foods WHERE name = 'Brócoli';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 469.0 FROM foods WHERE name = 'Espinaca';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 28.0 FROM foods WHERE name = 'Espinaca';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 2.71 FROM foods WHERE name = 'Espinaca';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 99.0 FROM foods WHERE name = 'Espinaca';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 194.0 FROM foods WHERE name = 'Espinaca';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 835.0 FROM foods WHERE name = 'Zanahoria';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 320.0 FROM foods WHERE name = 'Zanahoria';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_c', 25.0 FROM foods WHERE name = 'Chile jalapeño';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 51.0 FROM foods WHERE name = 'Chile jalapeño';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 164.0 FROM foods WHERE name = 'Nopal';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 85.0 FROM foods WHERE name = 'Nopal';

-- MAYUSCULAS // LÁCTEOS Y HUEVO: CALCIO, VITAMINA D Y B12 //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 113.0 FROM foods WHERE name = 'Leche entera';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_d', 1.3 FROM foods WHERE name = 'Leche entera';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 0.45 FROM foods WHERE name = 'Leche entera';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 132.0 FROM foods WHERE name = 'Leche entera';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 220.0 FROM foods WHERE name = 'Queso panela';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 180.0 FROM foods WHERE name = 'Queso panela';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 520.0 FROM foods WHERE name = 'Queso oaxaca';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 210.0 FROM foods WHERE name = 'Queso oaxaca';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 110.0 FROM foods WHERE name = 'Yogurt griego';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 0.5 FROM foods WHERE name = 'Yogurt griego';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 0.89 FROM foods WHERE name = 'Huevo entero';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_d', 2.0 FROM foods WHERE name = 'Huevo entero';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 1.75 FROM foods WHERE name = 'Huevo entero';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 47.0 FROM foods WHERE name = 'Huevo entero';

-- MAYUSCULAS // CARNES, PESCADOS Y MARISCOS: HIERRO, ZINC Y B12 //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 2.6 FROM foods WHERE name = 'Carne de res';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 4.8 FROM foods WHERE name = 'Carne de res';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 2.6 FROM foods WHERE name = 'Carne de res';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 1.9 FROM foods WHERE name = 'Pollo asado';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 0.3 FROM foods WHERE name = 'Pollo asado';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 4970.0 FROM foods WHERE name = 'Hígado de res';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 59.3 FROM foods WHERE name = 'Hígado de res';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 4.9 FROM foods WHERE name = 'Hígado de res';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'zinc', 4.0 FROM foods WHERE name = 'Hígado de res';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_a', 3296.0 FROM foods WHERE name = 'Hígado de pollo';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 16.6 FROM foods WHERE name = 'Hígado de pollo';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 9.0 FROM foods WHERE name = 'Hígado de pollo';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 588.0 FROM foods WHERE name = 'Hígado de pollo';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_d', 11.0 FROM foods WHERE name = 'Salmón';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 3.2 FROM foods WHERE name = 'Salmón';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 382.0 FROM foods WHERE name = 'Sardinas en lata';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_d', 4.8 FROM foods WHERE name = 'Sardinas en lata';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 8.9 FROM foods WHERE name = 'Sardinas en lata';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 9.4 FROM foods WHERE name = 'Atún en agua';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 237.0 FROM foods WHERE name = 'Atún en agua';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'vitamin_b12', 1.1 FROM foods WHERE name = 'Camarón';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 259.0 FROM foods WHERE name = 'Camarón';

-- MAYUSCULAS // LEGUMBRES, SEMILLAS Y SOJA: HIERRO Y FOLATO VEGETAL //
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 2.1 FROM foods WHERE name = 'Frijoles negros refritos';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 149.0 FROM foods WHERE name = 'Frijoles negros refritos';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 355.0 FROM foods WHERE name = 'Frijoles negros refritos';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 70.0 FROM foods WHERE name = 'Frijoles negros refritos';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 3.3 FROM foods WHERE name = 'Lentejas cocidas';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 181.0 FROM foods WHERE name = 'Lentejas cocidas';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'potassium', 369.0 FROM foods WHERE name = 'Lentejas cocidas';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 2.9 FROM foods WHERE name = 'Garbanzos cocidos';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 172.0 FROM foods WHERE name = 'Garbanzos cocidos';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 48.0 FROM foods WHERE name = 'Garbanzos cocidos';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 1.5 FROM foods WHERE name = 'Habas cocidas';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'folate', 104.0 FROM foods WHERE name = 'Habas cocidas';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 269.0 FROM foods WHERE name = 'Almendras';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 270.0 FROM foods WHERE name = 'Almendras';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 3.7 FROM foods WHERE name = 'Almendras';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 631.0 FROM foods WHERE name = 'Semillas de chía';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 7.7 FROM foods WHERE name = 'Semillas de chía';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 335.0 FROM foods WHERE name = 'Semillas de chía';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 975.0 FROM foods WHERE name = 'Semillas de sésamo';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 14.6 FROM foods WHERE name = 'Semillas de sésamo';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'magnesium', 351.0 FROM foods WHERE name = 'Semillas de sésamo';

INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'calcium', 350.0 FROM foods WHERE name = 'Tofu firme';
INSERT OR IGNORE INTO food_nutrients (food_id, nutrient, amount)
SELECT id, 'iron', 5.4 FROM foods WHERE name = 'Tofu firme';
