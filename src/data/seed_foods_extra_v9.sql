-- MAYUSCULAS // MIGRACIÓN V9: ANTOJITOS MEXICANOS POR PIEZA Y PRODUCTOS COMERCIALES //
-- MAYUSCULAS // SE INSERTAN POR NOMBRE; EL UNIQUE DE FOODS EVITA DUPLICADOS //
-- MAYUSCULAS // LAS PORCIONES "SIZE" LLEVAN TRES VARIANTES: 0.5, 1.0 Y 2.0 //

INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Picadas de frijol', 'Comidas', 'manual', 'unit', 50, 95, 4.5, 12.0, 3.5, 180, 2.5),
    ('Picadas de salsa', 'Comidas', 'manual', 'unit', 45, 75, 2.8, 10.0, 2.8, 160, 1.8),
    ('Picadas de queso', 'Comidas', 'manual', 'unit', 50, 110, 4.8, 11.0, 5.0, 200, 1.5),
    ('Enchiladas de pollo', 'Comidas', 'manual', 'unit', 100, 165, 10.0, 15.0, 7.0, 380, 2.0),
    ('Enchiladas de queso', 'Comidas', 'manual', 'unit', 90, 150, 7.0, 15.0, 7.0, 350, 1.8),
    ('Huevos en salsa roja', 'Comidas', 'manual', 'size', 200, 280, 17.0, 8.0, 19.0, 520, 2.0),
    ('Huevos en salsa verde', 'Comidas', 'manual', 'size', 200, 270, 17.0, 7.0, 19.0, 500, 2.2),
    ('Oreja de pan dulce', 'Snacks', 'manual', 'unit', 45, 180, 3.0, 22.0, 9.0, 150, 0.8),
    ('Nutella', 'Comerciales', 'manual', 'size', 15, 81, 1.0, 8.6, 4.6, 6, 0.8),
    ('Crema de cacahuate', 'Comerciales', 'USDA', 'size', 16, 94, 3.6, 3.2, 8.0, 60, 1.2),
    ('Zucaritas', 'Comerciales', 'USDA', 'size', 40, 150, 1.6, 36.0, 0.4, 140, 1.2),
    ('Cheerios', 'Comerciales', 'USDA', 'size', 30, 110, 3.2, 22.0, 1.9, 140, 2.8),
    ('Corn Flakes', 'Comerciales', 'USDA', 'size', 30, 110, 2.4, 25.0, 0.3, 200, 0.8),
    ('Choco Krispis', 'Comerciales', 'USDA', 'size', 40, 155, 1.8, 36.0, 0.8, 160, 1.0),
    ('Special K', 'Comerciales', 'USDA', 'size', 40, 145, 5.6, 33.0, 0.5, 180, 1.2);

-- MAYUSCULAS // HUEVOS EN SALSA: LA PORCIÓN BASE SON DOS HUEVOS //
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 huevo', 0.5 FROM foods WHERE name = 'Huevos en salsa roja';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 huevos', 1.0 FROM foods WHERE name = 'Huevos en salsa roja';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '3 huevos', 1.5 FROM foods WHERE name = 'Huevos en salsa roja';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 huevo', 0.5 FROM foods WHERE name = 'Huevos en salsa verde';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 huevos', 1.0 FROM foods WHERE name = 'Huevos en salsa verde';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '3 huevos', 1.5 FROM foods WHERE name = 'Huevos en salsa verde';

-- MAYUSCULAS // CREMAS Y MERMELADAS: CUCHARADAS DE 15 A 20 G //
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 cucharada', 1.0 FROM foods WHERE name = 'Nutella';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 cucharadas', 2.0 FROM foods WHERE name = 'Nutella';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '3 cucharadas', 3.0 FROM foods WHERE name = 'Nutella';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 cucharada', 1.0 FROM foods WHERE name = 'Crema de cacahuate';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 cucharadas', 2.0 FROM foods WHERE name = 'Crema de cacahuate';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '3 cucharadas', 3.0 FROM foods WHERE name = 'Crema de cacahuate';

-- MAYUSCULAS // CEREALES COMERCIALES: LA PORCIÓN BASE ES UNA TAZA //
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '½ taza', 0.5 FROM foods WHERE name = 'Zucaritas';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 taza', 1.0 FROM foods WHERE name = 'Zucaritas';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 tazas', 2.0 FROM foods WHERE name = 'Zucaritas';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '½ taza', 0.5 FROM foods WHERE name = 'Cheerios';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 taza', 1.0 FROM foods WHERE name = 'Cheerios';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 tazas', 2.0 FROM foods WHERE name = 'Cheerios';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '½ taza', 0.5 FROM foods WHERE name = 'Corn Flakes';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 taza', 1.0 FROM foods WHERE name = 'Corn Flakes';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 tazas', 2.0 FROM foods WHERE name = 'Corn Flakes';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '½ taza', 0.5 FROM foods WHERE name = 'Choco Krispis';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 taza', 1.0 FROM foods WHERE name = 'Choco Krispis';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 tazas', 2.0 FROM foods WHERE name = 'Choco Krispis';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '½ taza', 0.5 FROM foods WHERE name = 'Special K';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '1 taza', 1.0 FROM foods WHERE name = 'Special K';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, '2 tazas', 2.0 FROM foods WHERE name = 'Special K';
