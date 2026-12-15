-- MAYUSCULAS // MIGRACIÓN V8: ALIMENTOS ADICIONALES DEL MERCADO MEXICANO //
-- MAYUSCULAS // SE INSERTAN POR NOMBRE; EL UNIQUE DE FOODS EVITA DUPLICADOS //
-- MAYUSCULAS // MACROS POR 100 G, POR UNIDAD O POR PORCIÓN BASE (SIZE) //

INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Ejote', 'Verduras', 'USDA', 'grams', 100, 31, 1.8, 7.0, 0.2, 6, 3.4),
    ('Chícharo', 'Verduras', 'USDA', 'grams', 100, 81, 5.4, 14.5, 0.4, 5, 5.7),
    ('Betabel', 'Verduras', 'USDA', 'grams', 100, 43, 1.6, 9.6, 0.2, 78, 2.8),
    ('Jitomate', 'Verduras', 'USDA', 'grams', 100, 18, 0.9, 3.9, 0.2, 5, 1.2),
    ('Tomatillo', 'Verduras', 'USDA', 'grams', 100, 32, 1.0, 5.8, 1.0, 1, 1.9),
    ('Zapote negro', 'Frutas', 'USDA', 'grams', 100, 92, 1.0, 23.0, 0.3, 10, 4.0),
    ('Guanábana', 'Frutas', 'USDA', 'grams', 100, 66, 1.0, 16.8, 0.3, 14, 3.3),
    ('Higo fresco', 'Frutas', 'USDA', 'grams', 100, 74, 0.8, 19.2, 0.3, 1, 2.9),
    ('Coco fresco', 'Frutas', 'USDA', 'grams', 100, 354, 3.3, 15.2, 33.5, 20, 9.0),
    ('Toronja', 'Frutas', 'USDA', 'unit', 250, 80, 1.5, 20.0, 0.2, 0, 5.0),
    ('Cebada cocida', 'Cereales', 'USDA', 'grams', 100, 123, 2.3, 28.2, 0.4, 4, 3.8),
    ('Palomitas', 'Cereales', 'USDA', 'grams', 100, 387, 12.9, 77.8, 4.5, 8, 14.5),
    ('Amaranto', 'Cereales', 'USDA', 'grams', 100, 371, 13.6, 65.0, 7.0, 4, 6.7),
    ('Tortilla de nopal', 'Cereales', 'manual', 'unit', 30, 40, 2.0, 7.0, 0.5, 60, 2.5),
    ('Galleta de arroz', 'Cereales', 'USDA', 'unit', 9, 35, 0.7, 7.3, 0.3, 30, 0.3),
    ('Tofu firme', 'Proteínas', 'USDA', 'grams', 100, 144, 17.3, 2.8, 8.7, 14, 2.3),
    ('Tempeh', 'Proteínas', 'USDA', 'grams', 100, 192, 20.3, 7.6, 10.8, 9, 0.0),
    ('Proteína de suero', 'Proteínas', 'manual', 'grams', 100, 400, 80.0, 8.0, 6.0, 300, 0.0),
    ('Leche de almendras', 'Lácteos', 'USDA', 'grams', 100, 17, 0.6, 0.6, 1.2, 60, 0.3),
    ('Leche de soya', 'Lácteos', 'USDA', 'grams', 100, 54, 3.3, 6.3, 1.8, 51, 0.6),
    ('Queso panela', 'Lácteos', 'manual', 'grams', 100, 230, 18.0, 2.0, 17.0, 500, 0.0),
    ('Queso oaxaca', 'Lácteos', 'manual', 'grams', 100, 290, 21.0, 2.0, 22.0, 700, 0.0),
    ('Yogur griego natural', 'Lácteos', 'USDA', 'grams', 100, 97, 9.0, 3.6, 5.0, 35, 0.0),
    ('Chocolate negro', 'Snacks', 'USDA', 'grams', 100, 598, 7.8, 45.9, 42.6, 20, 10.9),
    ('Mazapán', 'Snacks', 'manual', 'unit', 30, 130, 3.0, 18.0, 5.0, 40, 1.0),
    ('Churro', 'Snacks', 'manual', 'unit', 40, 150, 2.0, 18.0, 7.5, 90, 0.5),
    ('Concha', 'Snacks', 'manual', 'unit', 60, 220, 4.0, 37.0, 6.0, 180, 1.0),
    ('Flan', 'Snacks', 'manual', 'unit', 120, 190, 5.0, 30.0, 6.0, 100, 0.0),
    ('Tlayuda', 'Comidas', 'manual', 'size', 250, 620, 24.0, 60.0, 32.0, 1200, 6.0),
    ('Pambazo', 'Comidas', 'manual', 'size', 200, 520, 18.0, 55.0, 26.0, 1100, 4.0),
    ('Aguachile', 'Comidas', 'manual', 'size', 200, 180, 24.0, 8.0, 6.0, 700, 1.0),
    ('Ceviche', 'Comidas', 'manual', 'size', 200, 200, 22.0, 10.0, 8.0, 650, 1.5),
    ('Coctel de camarón', 'Comidas', 'manual', 'size', 250, 210, 20.0, 15.0, 8.0, 800, 2.0),
    ('Sopa de tortilla', 'Comidas', 'manual', 'size', 300, 260, 10.0, 28.0, 12.0, 900, 3.0),
    ('Crema de elote', 'Comidas', 'manual', 'size', 250, 230, 7.0, 24.0, 12.0, 700, 2.0),
    ('Caldo de res', 'Comidas', 'manual', 'size', 350, 280, 22.0, 12.0, 15.0, 800, 2.0),
    ('Caldo de pollo', 'Comidas', 'manual', 'size', 350, 220, 20.0, 10.0, 10.0, 750, 1.5),
    ('Café americano', 'Bebidas', 'USDA', 'unit', 240, 5, 0.3, 0.0, 0.0, 5, 0.0),
    ('Agua de tamarindo', 'Bebidas', 'manual', 'unit', 250, 90, 0.2, 22.0, 0.0, 10, 0.5),
    ('Agua de limón', 'Bebidas', 'manual', 'unit', 250, 60, 0.1, 15.0, 0.0, 5, 0.3),
    ('Licuado de plátano', 'Bebidas', 'manual', 'unit', 300, 210, 6.0, 34.0, 5.0, 120, 2.0),
    ('Leche de coco', 'Bebidas', 'manual', 'grams', 100, 230, 2.3, 5.5, 23.8, 15, 2.2),
    ('Catsup', 'Condimentos', 'USDA', 'grams', 100, 101, 1.0, 25.8, 0.1, 907, 0.3),
    ('Mermelada de fresa', 'Condimentos', 'USDA', 'grams', 100, 250, 0.4, 62.0, 0.1, 32, 1.0);

INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Pequeña', 0.7 FROM foods
WHERE name IN ('Tlayuda',
               'Pambazo',
               'Aguachile',
               'Ceviche',
               'Coctel de camarón',
               'Sopa de tortilla',
               'Crema de elote',
               'Caldo de res',
               'Caldo de pollo');
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Mediana', 1.0 FROM foods
WHERE name IN ('Tlayuda',
               'Pambazo',
               'Aguachile',
               'Ceviche',
               'Coctel de camarón',
               'Sopa de tortilla',
               'Crema de elote',
               'Caldo de res',
               'Caldo de pollo');
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Grande', 1.4 FROM foods
WHERE name IN ('Tlayuda',
               'Pambazo',
               'Aguachile',
               'Ceviche',
               'Coctel de camarón',
               'Sopa de tortilla',
               'Crema de elote',
               'Caldo de res',
               'Caldo de pollo');
