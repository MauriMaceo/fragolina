-- MAYUSCULAS // MIGRACIÓN V10: COCINA MEXICANA POR REGIONES, BÁSICOS Y BEBIDAS //
-- MAYUSCULAS // SE INSERTA POR NOMBRE; EL UNIQUE DE FOODS EVITA DUPLICADOS //
-- MAYUSCULAS // MACROS POR 100 G (GRAMS), POR PIEZA (UNIT) O POR PORCIÓN BASE (SIZE) //

-- MAYUSCULAS // PRIMERO AGRUPA LOS PLATILLOS MEXICANOS EN SU PROPIA CATEGORÍA //
UPDATE foods SET category = 'Mexicanos'
WHERE category = 'Comidas' AND name IN (
    'Enchiladas', 'Enchiladas verdes', 'Chilaquiles', 'Chilaquiles verdes', 'Chilaquiles rojos',
    'Pozole', 'Pozole rojo', 'Mole poblano', 'Tamal verde', 'Tamal rojo', 'Tamal dulce',
    'Sope', 'Huarache', 'Tlacoyo', 'Gordita', 'Tostada mexicana', 'Flauta', 'Huevos rancheros',
    'Huevos a la mexicana', 'Molletes', 'Chile relleno', 'Enfrijoladas', 'Entomatadas',
    'Tortas ahogadas', 'Tacos dorados', 'Menudo', 'Esquites', 'Bistec a la mexicana',
    'Tinga de pollo', 'Picadillo', 'Birria', 'Tlayuda', 'Pambazo', 'Aguachile', 'Ceviche',
    'Coctel de camarón', 'Sopa de tortilla', 'Crema de elote', 'Caldo de res', 'Caldo de pollo',
    'Picadas de frijol', 'Picadas de salsa', 'Picadas de queso', 'Enchiladas de pollo',
    'Enchiladas de queso', 'Huevos en salsa roja', 'Huevos en salsa verde', 'Tacos al pastor',
    'Taco de carne', 'Quesadilla', 'Torta de jamón'
);

-- MAYUSCULAS // MOLES, BARBACOA, CEMITAS Y TORTAS DE LA CALLE //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Mole verde', 'Mexicanos', 'manual', 'grams', 100, 190, 7.0, 12.0, 13.0, 420, 2.2),
    ('Mole almendrado', 'Mexicanos', 'manual', 'grams', 100, 230, 7.0, 16.0, 16.0, 400, 2.0),
    ('Mole de olla', 'Mexicanos', 'manual', 'grams', 100, 90, 8.0, 6.0, 4.0, 380, 1.2),
    ('Mole negro', 'Mexicanos', 'manual', 'grams', 100, 240, 6.0, 18.0, 16.0, 380, 2.5),
    ('Barbacoa de borrego', 'Mexicanos', 'manual', 'grams', 100, 250, 22.0, 1.0, 17.0, 400, 0.0),
    ('Barbacoa de res', 'Mexicanos', 'manual', 'grams', 100, 210, 24.0, 1.0, 12.0, 380, 0.0),
    ('Consomé de barbacoa', 'Mexicanos', 'manual', 'unit', 250, 120, 10.0, 5.0, 6.0, 700, 0.5),
    ('Cemita', 'Mexicanos', 'manual', 'unit', 220, 560, 24.0, 55.0, 26.0, 900, 2.5),
    ('Torta de milanesa', 'Mexicanos', 'manual', 'unit', 210, 520, 22.0, 50.0, 24.0, 850, 2.5),
    ('Torta de pierna', 'Mexicanos', 'manual', 'unit', 190, 450, 20.0, 48.0, 19.0, 800, 2.2),
    ('Torta cubana', 'Mexicanos', 'manual', 'unit', 280, 750, 32.0, 60.0, 42.0, 1400, 3.0),
    ('Torta de pollo', 'Mexicanos', 'manual', 'unit', 200, 430, 24.0, 46.0, 16.0, 780, 2.4);

-- MAYUSCULAS // GORDITAS Y EMPANADAS POR PIEZA //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Gordita de chicharrón', 'Mexicanos', 'manual', 'unit', 110, 280, 8.0, 30.0, 14.0, 480, 1.8),
    ('Gordita de queso', 'Mexicanos', 'manual', 'unit', 100, 260, 9.0, 27.0, 13.0, 430, 1.2),
    ('Gordita de picadillo', 'Mexicanos', 'manual', 'unit', 115, 300, 10.0, 28.0, 16.0, 500, 1.6),
    ('Gordita de frijol', 'Mexicanos', 'manual', 'unit', 110, 240, 8.0, 33.0, 8.0, 400, 3.0),
    ('Empanada de queso', 'Mexicanos', 'manual', 'unit', 70, 250, 7.0, 26.0, 13.0, 380, 1.0),
    ('Empanada de papa', 'Mexicanos', 'manual', 'unit', 75, 210, 4.0, 30.0, 8.0, 350, 1.5),
    ('Empanada de picadillo', 'Mexicanos', 'manual', 'unit', 80, 240, 8.0, 27.0, 11.0, 420, 1.4),
    ('Empanada de amarillo', 'Mexicanos', 'manual', 'unit', 80, 230, 7.0, 26.0, 11.0, 450, 1.2),
    ('Empanada de plátano', 'Mexicanos', 'manual', 'unit', 80, 260, 3.0, 40.0, 10.0, 200, 1.8),
    ('Empanada de piña', 'Mexicanos', 'manual', 'unit', 80, 250, 2.5, 42.0, 9.0, 180, 1.6),
    ('Bocoles', 'Mexicanos', 'manual', 'unit', 60, 170, 4.0, 24.0, 6.0, 320, 1.2);

-- MAYUSCULAS // HUEVOS EN TODAS SUS VERSIONES CASERAS //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Huevo estrellado', 'Mexicanos', 'manual', 'unit', 55, 95, 6.5, 0.4, 7.5, 170, 0.0),
    ('Huevo cocido', 'Mexicanos', 'BEDCA', 'unit', 50, 78, 6.3, 0.6, 5.3, 62, 0.0),
    ('Huevo revuelto', 'Mexicanos', 'manual', 'grams', 100, 150, 10.0, 1.6, 11.0, 150, 0.0),
    ('Huevos con salchicha', 'Mexicanos', 'manual', 'unit', 180, 340, 18.0, 4.0, 28.0, 780, 0.0),
    ('Huevos con longaniza', 'Mexicanos', 'manual', 'unit', 180, 390, 19.0, 5.0, 33.0, 850, 0.0),
    ('Huevos con frijoles', 'Mexicanos', 'manual', 'unit', 250, 340, 20.0, 18.0, 21.0, 600, 4.5),
    ('Huevos motuleños', 'Mexicanos', 'manual', 'unit', 300, 520, 24.0, 45.0, 27.0, 1100, 4.0),
    ('Huevos divorciados', 'Mexicanos', 'manual', 'unit', 280, 420, 21.0, 25.0, 26.0, 900, 2.5),
    ('Huevos al albañil', 'Mexicanos', 'manual', 'unit', 250, 400, 19.0, 10.0, 31.0, 800, 1.5),
    ('Machaca con huevo', 'Mexicanos', 'manual', 'unit', 150, 300, 22.0, 4.0, 21.0, 700, 0.5);

-- MAYUSCULAS // TAMALES, TACOS, TOSTADAS Y ANTOJITOS DE MAÍZ //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Tamal de rajas', 'Mexicanos', 'manual', 'unit', 150, 300, 8.0, 32.0, 16.0, 500, 3.0),
    ('Tamal oaxaqueño', 'Mexicanos', 'manual', 'unit', 200, 420, 12.0, 45.0, 22.0, 700, 3.5),
    ('Tamal de elote', 'Mexicanos', 'manual', 'unit', 120, 260, 5.0, 38.0, 10.0, 300, 2.5),
    ('Tamal de mole', 'Mexicanos', 'manual', 'unit', 160, 340, 10.0, 36.0, 18.0, 600, 3.0),
    ('Taco de canasta', 'Mexicanos', 'manual', 'unit', 45, 110, 4.0, 13.0, 5.0, 220, 1.0),
    ('Taco de suadero', 'Mexicanos', 'manual', 'unit', 60, 130, 7.0, 12.0, 7.0, 260, 0.5),
    ('Taco de tripa', 'Mexicanos', 'manual', 'unit', 60, 140, 8.0, 12.0, 7.5, 280, 0.5),
    ('Taco de barbacoa', 'Mexicanos', 'manual', 'unit', 60, 125, 8.0, 12.0, 6.0, 250, 0.6),
    ('Taco de guisado', 'Mexicanos', 'manual', 'unit', 70, 150, 7.0, 15.0, 7.0, 300, 1.0),
    ('Taco de pescado', 'Mexicanos', 'manual', 'unit', 90, 180, 9.0, 18.0, 8.0, 320, 1.2),
    ('Tostada de tinga', 'Mexicanos', 'manual', 'unit', 70, 170, 7.0, 18.0, 8.0, 350, 1.2),
    ('Tostada de ceviche', 'Mexicanos', 'manual', 'unit', 80, 150, 9.0, 18.0, 4.5, 380, 1.0),
    ('Tostada de pata', 'Mexicanos', 'manual', 'unit', 70, 190, 10.0, 16.0, 9.0, 400, 1.0),
    ('Sincronizada', 'Mexicanos', 'manual', 'unit', 150, 430, 20.0, 32.0, 25.0, 900, 1.8),
    ('Quesadilla de chicharrón', 'Mexicanos', 'manual', 'unit', 90, 260, 10.0, 25.0, 14.0, 450, 1.2),
    ('Quesadilla de flor de calabaza', 'Mexicanos', 'manual', 'unit', 90, 210, 9.0, 24.0, 9.0, 350, 1.5),
    ('Enchiladas suizas', 'Mexicanos', 'manual', 'unit', 110, 190, 9.0, 15.0, 11.0, 400, 1.5),
    ('Chiles en nogada', 'Mexicanos', 'manual', 'unit', 220, 480, 18.0, 30.0, 32.0, 700, 4.0);

-- MAYUSCULAS // GUISOS Y CALDOS REGIONALES //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Pozole verde', 'Mexicanos', 'manual', 'grams', 100, 115, 7.0, 11.0, 5.0, 380, 2.0),
    ('Frijoles de la olla', 'Mexicanos', 'manual', 'grams', 100, 110, 7.0, 19.0, 0.5, 300, 6.0),
    ('Discada', 'Mexicanos', 'manual', 'grams', 100, 230, 15.0, 8.0, 16.0, 500, 1.0),
    ('Tikin xic', 'Mexicanos', 'manual', 'grams', 100, 150, 22.0, 2.0, 6.0, 600, 0.5),
    ('Pescado a la veracruzana', 'Mexicanos', 'manual', 'grams', 100, 140, 18.0, 4.0, 5.5, 450, 0.8),
    ('Arroz a la mexicana', 'Mexicanos', 'manual', 'grams', 100, 180, 4.0, 28.0, 6.0, 400, 1.2),
    ('Caldo tlalpeño', 'Mexicanos', 'manual', 'unit', 300, 220, 16.0, 14.0, 10.0, 900, 2.0);

-- MAYUSCULAS // LA CECINA ES UN INGREDIENTE, NO UN PLATILLO TERMINADO //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Cecina de res', 'Proteínas', 'manual', 'grams', 100, 180, 30.0, 0.0, 6.5, 900, 0.0);

-- MAYUSCULAS // PAPAS, HAMBURGUESAS Y PIZZA POR PORCIÓN REAL //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Puré de papas', 'Comidas', 'manual', 'grams', 100, 110, 2.0, 17.0, 4.0, 320, 1.6),
    ('Papas gajo', 'Comidas', 'manual', 'grams', 100, 190, 2.6, 25.0, 9.0, 400, 2.2),
    ('Papas a la francesa', 'Comidas', 'USDA', 'grams', 100, 312, 3.4, 41.0, 15.0, 210, 3.8),
    ('Hamburguesa con queso', 'Comidas', 'manual', 'unit', 180, 520, 27.0, 38.0, 28.0, 900, 2.0),
    ('Hamburguesa de pollo', 'Comidas', 'manual', 'unit', 170, 430, 25.0, 38.0, 18.0, 800, 2.0),
    ('Pizza de queso', 'Comidas', 'manual', 'size', 100, 250, 11.0, 30.0, 9.5, 550, 2.2),
    ('Pizza de pepperoni', 'Comidas', 'USDA', 'size', 100, 290, 12.0, 31.0, 13.0, 700, 2.2),
    ('Pizza hawaiana', 'Comidas', 'manual', 'size', 100, 240, 10.0, 30.0, 8.5, 520, 1.8),
    ('Pizza vegetariana', 'Comidas', 'manual', 'size', 100, 220, 9.0, 29.0, 7.5, 480, 2.6);

-- MAYUSCULAS // VERDURAS DE TODOS LOS DÍAS //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Papas hervidas', 'Verduras', 'USDA', 'grams', 100, 87, 1.9, 20.0, 0.1, 4, 1.8),
    ('Papas cambray', 'Verduras', 'USDA', 'grams', 100, 90, 2.5, 19.0, 0.3, 6, 2.0),
    ('Zanahoria cocida', 'Verduras', 'USDA', 'grams', 100, 35, 0.8, 8.2, 0.2, 58, 2.8);

-- MAYUSCULAS // BEBIDAS ALCOHÓLICAS Y AGUAS TRADICIONALES //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Tequila', 'Bebidas', 'USDA', 'unit', 35, 81, 0.0, 0.0, 0.0, 0, 0.0),
    ('Mezcal', 'Bebidas', 'USDA', 'unit', 35, 80, 0.0, 0.0, 0.0, 0, 0.0),
    ('Pulque', 'Bebidas', 'manual', 'unit', 250, 90, 1.0, 12.0, 0.0, 10, 0.5),
    ('Tepache', 'Bebidas', 'manual', 'unit', 250, 60, 0.2, 15.0, 0.0, 5, 0.2),
    ('Cerveza oscura', 'Bebidas', 'USDA', 'unit', 355, 155, 1.6, 13.0, 0.0, 14, 0.0),
    ('Margarita', 'Bebidas', 'manual', 'unit', 200, 250, 0.3, 25.0, 0.0, 10, 0.1),
    ('Piña colada', 'Bebidas', 'manual', 'unit', 250, 290, 1.0, 40.0, 11.0, 20, 0.5),
    ('Sangría', 'Bebidas', 'manual', 'unit', 200, 170, 0.4, 20.0, 0.0, 10, 0.1),
    ('Cuba libre', 'Bebidas', 'manual', 'unit', 250, 180, 0.2, 22.0, 0.0, 10, 0.0),
    ('Gin tonic', 'Bebidas', 'manual', 'unit', 250, 170, 0.0, 18.0, 0.0, 15, 0.0),
    ('Café de olla', 'Bebidas', 'manual', 'unit', 250, 60, 0.5, 13.0, 0.5, 10, 0.0),
    ('Champurrado', 'Bebidas', 'manual', 'unit', 250, 200, 4.0, 32.0, 6.0, 120, 1.0),
    ('Licuado de fresa', 'Bebidas', 'manual', 'unit', 300, 210, 6.0, 34.0, 5.0, 90, 1.2),
    ('Bebida energética', 'Bebidas', 'manual', 'unit', 250, 110, 0.0, 28.0, 0.0, 200, 0.0),
    ('Refresco de naranja', 'Bebidas', 'USDA', 'unit', 355, 160, 0.0, 41.0, 0.0, 50, 0.0),
    ('Agua tónica', 'Bebidas', 'USDA', 'unit', 355, 125, 0.0, 32.0, 0.0, 40, 0.0);

-- MAYUSCULAS // DULCES SENCILLOS DEL DÍA A DÍA //
INSERT OR IGNORE INTO foods
    (name, category, source, portion_type, base_grams, calories, protein, carbs, fat, sodium, fiber)
VALUES
    ('Gelatina sin azúcar', 'Snacks', 'manual', 'grams', 100, 20, 1.2, 0.5, 0.0, 60, 0.0),
    ('Dona glaseada', 'Snacks', 'USDA', 'unit', 60, 250, 3.0, 30.0, 13.0, 250, 0.8);

-- MAYUSCULAS // LA GELATINA GENÉRICA YA LLEVABA AZÚCAR: SE NOMBRA EXPLÍCITA //
UPDATE foods SET name = 'Gelatina con azúcar' WHERE name = 'Gelatina';

-- MAYUSCULAS // PIZZA: LA BASE ES UNA REBANADA MEDIANA DE 100 G //
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Chica', 0.8 FROM foods WHERE name = 'Pizza de queso';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Mediana', 1.0 FROM foods WHERE name = 'Pizza de queso';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Grande', 1.4 FROM foods WHERE name = 'Pizza de queso';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Chica', 0.8 FROM foods WHERE name = 'Pizza de pepperoni';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Mediana', 1.0 FROM foods WHERE name = 'Pizza de pepperoni';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Grande', 1.4 FROM foods WHERE name = 'Pizza de pepperoni';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Chica', 0.8 FROM foods WHERE name = 'Pizza hawaiana';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Mediana', 1.0 FROM foods WHERE name = 'Pizza hawaiana';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Grande', 1.4 FROM foods WHERE name = 'Pizza hawaiana';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Chica', 0.8 FROM foods WHERE name = 'Pizza vegetariana';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Mediana', 1.0 FROM foods WHERE name = 'Pizza vegetariana';
INSERT OR IGNORE INTO food_variants (food_id, size_label, multiplier)
SELECT id, 'Grande', 1.4 FROM foods WHERE name = 'Pizza vegetariana';
