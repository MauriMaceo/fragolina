# DATA.md — Procedencia y calidad de los datos

Este documento explica **de dónde sale cada número** que muestra Fragolina y
qué reglas se siguieron para añadir alimentos sin romper la confianza del
usuario. El catálogo está cerrado: esto documenta lo que existe, no un plan de
crecimiento.

Regla de oro: **ningún macro se inventa y ningún valor se teclea a mano en la
interfaz.** Todo alimento pertenece al catálogo, declara una fuente y se puede
rastrear.

---

## 1. Jerarquía de fuentes

| Fuente | Licencia | Qué aporta | Dónde vive |
|---|---|---|---|
| **USDA FoodData Central** | Dominio público (CC0) | Alimentos genéricos, cortes de carne, pescados, cereales y productos básicos por 100 g | `seed_foods*.sql`, `seed_ingredients_v12.sql` |
| **BEDCA** | Uso libre citando la fuente | Alimentos españoles y mediterráneos, cocidos y genéricos | `seed_foods.sql` |
| **Platillos estimados** | Elaboración propia del proyecto | Antojitos y platillos regionales sin receta desglosada; valores orientativos | `seed_foods_extra*.sql`, `seed_foods_v10.sql` |

La app muestra esta misma jerarquía en **Configuración → Fuentes de datos**, con
el conteo real de alimentos por fuente.

Las **recetas calculadas** (picadillo, milanesa de res y pollo a la poblana)
existieron hasta la `v0.3.1` y se retiraron en la `v0.4.0` con la migración v13.
Ya no forman parte del catálogo y no se añadirán nuevas.

### Etiquetas que ve el usuario

| `source` en SQLite | Etiqueta en el buscador |
|---|---|
| `USDA` | USDA |
| `BEDCA` | BEDCA |
| `manual` | estimación |

---

## 2. Reglas de calidad

1. **Ingredientes genéricos con tabla publicada.** Proteínas, cereales, verduras,
   frutas, lácteos y legumbres deben venir de USDA o BEDCA. Un test exige que al
   menos el 80 % los tenga.
2. **Los platillos preparados son estimaciones.** Los antojitos y platillos
   regionales se marcan como `manual` y la app lo dice. No se añaden platillos
   nuevos: el catálogo está cerrado.
3. **Micronutrientes sin falsa precisión.** Un nutriente solo se publica cuando
   su fuente lo trae completo. Si falta, se omite en lugar de publicar una
   subestimación.
4. **Sin duplicados.** El nombre es único y la búsqueda usa `name_normalized`
   (minúsculas y sin acentos) para detectar colisiones.
5. **Cada cambio de datos pasa por tests.** Si un alimento o un ingrediente se
   rompe, `cargo test` falla antes de llegar al APK.

---

## 3. Ingredientes añadidos en la v12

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

## 4. Importador curado (M3B) — descartado

Se evaluó un **importador curado** de USDA para crecer el catálogo. **No se
implementará**: exigía descargar el volcado en el equipo de desarrollo, filtrar
categorías, traducir nombres con un diccionario revisado y deduplicar de forma
continua. El autor no busca ese crecimiento; el catálogo se queda en 527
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

## 5. Verificación rápida

```bash
cargo test la_migracion_v13_retira_las_recetas
cargo test las_fuentes_son_conocidas_y_los_ingredientes_tienen_referencia
cargo test los_nombres_normalizados_coinciden_con_rust
```

Y en la app:

- **Configuración → Fuentes de datos** debe sumar el total del catálogo.
- Ningún resultado del buscador debe decir “receta calculada”.
- Los platillos sin receta desglosada deben decir **“estimación”**.

---

## 6. Licencias y atribución

- **USDA FoodData Central:** datos de dominio público (CC0). Se cita la fuente
  dentro de la app.
- **BEDCA:** uso libre citando la fuente. Se cita dentro de la app.
- **Estimaciones:** elaboración propia del proyecto; no reproducen texto de
  terceros.
