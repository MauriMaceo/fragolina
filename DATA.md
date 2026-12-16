# DATA.md — Procedencia y calidad de los datos

Este documento explica **de dónde sale cada número** que muestra Fragolina y
qué reglas se siguieron para añadir alimentos sin romper la confianza del
usuario. El catálogo y el recetario están cerrados: esto documenta lo que existe,
no un plan de crecimiento.

Regla de oro: **ningún macro se inventa y ningún valor se teclea a mano en la
interfaz.** Todo alimento pertenece al catálogo, declara una fuente y se puede
rastrear.

---

## 1. Jerarquía de fuentes

| Fuente | Licencia | Qué aporta | Dónde vive |
|---|---|---|---|
| **USDA FoodData Central** | Dominio público (CC0) | Alimentos genéricos, cortes de carne, pescados, cereales y productos básicos por 100 g | `seed_foods*.sql`, `seed_ingredients_v12.sql` |
| **BEDCA** | Uso libre citando la fuente | Alimentos españoles y mediterráneos, cocidos y genéricos | `seed_foods.sql` |
| **Recetas calculadas** | Cálculo propio sobre USDA y BEDCA | Platillos con receta desglosada: ingredientes + gramos | `src/data/recipes.rs` |
| **Platillos estimados** | Elaboración propia del proyecto | Antojitos y platillos regionales sin receta desglosada; valores orientativos | `seed_foods_extra*.sql`, `seed_foods_v10.sql` |

La app muestra esta misma jerarquía en **Configuración → Fuentes de datos**, con
el conteo real de alimentos por fuente.

### Etiquetas que ve el usuario

| `source` en SQLite | Etiqueta en el buscador |
|---|---|
| `USDA` | USDA |
| `BEDCA` | BEDCA |
| `receta` | receta calculada |
| `manual` | estimación |

---

## 2. Reglas de calidad

1. **Ingredientes genéricos con tabla publicada.** Proteínas, cereales, verduras,
   frutas, lácteos y legumbres deben venir de USDA o BEDCA. Un test exige que al
   menos el 80 % los tenga.
2. **Los platillos no se inventan.** Los que existen se añadieron de una de dos
   formas:
   - **Receta calculada:** se declaran ingredientes y gramos; los macros se suman
     de las tablas. Es la vía que se usó para el recetario.
   - **Estimación:** solo cuando no existe una receta estándar defendible. Se
     marca como `manual` y la app lo dice.
   No se añadirán platillos nuevos: el recetario se queda en tres recetas.
3. **Micronutrientes sin falsa precisión.** Un nutriente de una receta solo se
   publica si **todos** sus ingredientes tienen dato para ese nutriente. Si falta
   uno, se omite en lugar de publicar una subestimación.
4. **Sin duplicados.** El nombre es único y la búsqueda usa `name_normalized`
   (minúsculas y sin acentos) para detectar colisiones.
5. **Cada cambio de datos pasa por tests.** Si una receta o un ingrediente se
   rompe, `cargo test` falla antes de llegar al APK.

---

## 3. Recetas calculadas

### Cómo funciona

Cada receta vive en `src/data/recipes.rs` como una lista de ingredientes con su
peso en gramos para la receta completa:

```rust
Recipe {
    name: "Pollo a la poblana",
    category: "Mexicanos",
    portions: 4.0,
    served_grams: 1200.0,
    ingredients: &[
        Ingredient { name: "Muslo de pollo sin piel", grams: 600.0 },
        Ingredient { name: "Crema mexicana", grams: 150.0 },
        Ingredient { name: "Elote", grams: 200.0 },
        Ingredient { name: "Chile poblano", grams: 200.0 },
        // ...
    ],
}
```

Al migrar la base de datos:

1. Se lee el valor por 100 g de cada ingrediente desde `foods`.
2. Se multiplica por `gramos / 100` y se suman macros, sodio, fibra y
   micronutrientes.
3. Se divide entre `portions` para obtener los valores de **una porción**.
4. Se guarda el platillo con `source = 'receta'`, `portion_type = 'unit'` y
   `base_grams = served_grams / portions`.

El peso servido refleja la merma de cocción; los macros no cambian con el agua
evaporada, solo el peso de la porción.

### Recetas publicadas

| Platillo | Porciones | Peso porción | Ingredientes principales |
|---|---|---|---|
| **Picadillo** | 4 | 240 g | Carne molida 90 %, papa, zanahoria, jitomate, cebolla, ajo, aceite, sal |
| **Milanesa de res** | 4 | 188 g | Carne para milanesa, pan molido, huevo, harina, aceite, sal |
| **Pollo a la poblana** | 4 | 300 g | Muslo de pollo, crema mexicana, elote, chile poblano, cebolla, jitomate, ajo, aceite, sal |

### Reglas del recetario (cerrado)

El recetario **no crece**. Las tres recetas publicadas se conservan y se
mantienen, pero no se añaden platillos nuevos. Estas son las reglas con las que
se construyeron y que cualquier corrección debe respetar:

1. **Todos** los ingredientes existen en el catálogo con fuente USDA o BEDCA.
2. La receta vive en `src/data/recipes.rs` con proporciones de cocina estándar
   (no “a ojo”: gramos concretos).
3. `cargo test` verifica que:
   - todos los ingredientes existen y no son otra receta;
   - la porción y la fuente son correctas;
   - los macros caen en un rango de cocina creíble;
   - los nutrientes publicados tienen cobertura completa;
   - migrar dos veces no duplica ni altera nada.
4. Cualquier cambio visual se revisa con el render headless:
   `PREVIEW_PICK="Nombre del platillo" cargo run --example preview -- search ...`.
5. Si se corrige una receta, se actualiza la tabla de este documento y la
   sección 3 de `AGENTS.md`.

---

## 4. Ingredientes añadidos en la v12

Todos son USDA FoodData Central. Los valores son por 100 g.

| Alimento | FDC ID | kcal | Proteína | Carbos | Grasa | Sodio | Fibra |
|---|---|---:|---:|---:|---:|---:|---:|
| Papa | 170026 | 77 | 2,05 | 17,49 | 0,09 | 6 | 2,1 |
| Chile poblano | 2747662 | 28¹ | 1,43 | 5,14 | 0,19 | 0 | 2,07 |
| Pan molido | 174928 | 395 | 13,35 | 71,98 | 5,3 | 732 | 4,5 |
| Carne para milanesa | 171816 | 135 | 22,91 | 0 | 4,09 | 61 | 0 |

¹ La energía del chile poblano se calcula con 4/4/9 a partir de sus macros, porque
la ficha de Foundation no trae el campo de energía.

Micronutrientes cargados: vitamina C, folato, calcio, hierro, magnesio, potasio y
zinc de cada ingrediente, según la misma ficha de USDA. Se almacenan en
`food_nutrients` por 100 g.

---

## 5. Importador curado (M3B) — descartado

Se evaluó un **importador curado** de USDA para crecer el catálogo. **No se
implementará**: exigía descargar el volcado en el equipo de desarrollo, filtrar
categorías, traducir nombres con un diccionario revisado y deduplicar de forma
continua. El autor no busca ese crecimiento; el catálogo se queda en 529
alimentos.

Se deja constancia técnica de lo que implicaba, sin que sea trabajo pendiente:

1. El volcado de USDA se descarga **solo en el equipo de desarrollo**; el APK no
   descarga nada.
2. Un script filtraría categorías genéricas y descartaría alimentos branded.
3. Los nombres se traducirían con un diccionario revisado. **Nada se importaría
   sin nombre verificado.**
4. Se deduplicaría contra el catálogo con `name_normalized`.
5. El resultado sería una semilla SQL versionada con tests de integridad.

La confianza vale más que el conteo: el listón era **500 alimentos verificados**,
no 2 000 nombres arbitrarios.

---

## 6. Verificación rápida

```bash
cargo test recipes
cargo test las_fuentes_son_conocidas_y_los_ingredientes_tienen_referencia
cargo test los_nombres_normalizados_coinciden_con_rust
```

Y en la app:

- **Configuración → Fuentes de datos** debe sumar el total del catálogo.
- La ficha de una receta debe decir **“receta calculada”**.
- Los platillos sin receta desglosada deben decir **“estimación”**.

---

## 7. Licencias y atribución

- **USDA FoodData Central:** datos de dominio público (CC0). Se cita la fuente
  dentro de la app.
- **BEDCA:** uso libre citando la fuente. Se cita dentro de la app.
- **Recetas y estimaciones:** elaboración propia del proyecto; no reproducen
  texto de terceros.
