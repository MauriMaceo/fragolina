# LEVELUP.md — Hoja de ruta e hitos de Fragolina

Este documento ordena el crecimiento del proyecto. No describe cómo se programa
(eso está en [`SKILLS.md`](SKILLS.md)) ni cómo se ve (eso está en
[`UX-UI.md`](UX-UI.md)): describe **qué se construye, en qué orden y cuándo se
considera terminado**.

La procedencia de los datos y la metodología de las recetas viven en
[`DATA.md`](DATA.md). El contexto operativo para agentes vive en
[`AGENTS.md`](AGENTS.md).

---

## 1. Reglas del juego

1. **Un hito, un bloque de trabajo.** No se mezclan hitos en el mismo commit.
2. **Nada se cierra sin verificación.** Un hito termina cuando pasa el checklist
   de la sección 5 y `AGENTS.md` §3 refleja el nuevo estado.
3. **Los hitos no se renumeran ni se borran.** Si algo se descarta, se marca
   como `Descartado` con el motivo. Los sub-hitos (3A, 3B) sí pueden añadirse.
4. **El APK nunca se versiona.** Vive en `target/release/apk/fragolina.apk`; los
   releases de GitHub adjuntan el binario, no el repositorio.
5. **La filosofía no se negocia:** sin red, sin cuentas, sin telemetría, sin
   SDKs de terceros. Cualquier hito que la rompa se rechaza.
6. **La confianza manda sobre el conteo.** Es preferible un catálogo de 500
   alimentos verificados que 2 000 nombres sin traducir ni revisar.

---

## 2. Estado actual

| Dato | Valor |
|---|---|
| Versión de la app | `0.3.1` (`version-name` en `Cargo.toml`) |
| Versión del esquema | `12` (`PRAGMA user_version`) |
| Catálogo | 529 alimentos activos |
| Recetas calculadas | 3 (picadillo, milanesa de res, pollo a la poblana) |
| Micronutrientes | 10 nutrientes en 38 alimentos |
| Fuentes | USDA 179 · BEDCA 151 · recetas 3 · estimaciones 196 |
| Tests | 120 en verde (incluye tecleo real en el buscador) |
| APK | 9,39 MB · `apksigner verify` → `Verifies` |
| Último hito cerrado | **M2 — Datos y confianza** |
| Hito en curso | **M3 — Catálogo masivo con recetas trazables** |

---

## 3. Hitos

### M0 · Fundaciones — ✅ Cerrado

**Objetivo:** una app que se abre, registra alimentos y persiste.

- Splash, pantalla principal, configuración y detalle de comida.
- SQLite con `app_state`, `meal_entries` y catálogo sembrado.
- Motor de feedback OMS/FAO, perfil y metas personalizadas.
- Calendario de días pasados y resumen de solo lectura.

**Criterio de cierre:** APK firmado que arranca, guarda y recupera datos.

---

### M1 · Catálogo y búsqueda — ✅ Cerrado

**Objetivo:** elegir alimentos rápido, sin teclear macros.

- Catálogo con `source`, `portion_type` y variantes de tamaño.
- Búsqueda sin acentos ni mayúsculas, con prioridad por prefijo.
- Chip "Recientes" alimentado por el historial.
- Categoría **Mexicanos** con antojitos por pieza.

**Criterio de cierre:** encontrar un platillo mexicano en dos toques.

---

### M2 · Datos y confianza — ✅ Cerrado

**Objetivo:** que el usuario pueda comprobar de dónde sale cada número.

- Pantalla **Fuentes de datos** accesible desde Configuración, con conteos
  reales por fuente, licencia y descripción.
- Tabla `food_nutrients` con vitaminas y minerales por 100 g.
- Línea de micronutrientes en la ficha del buscador.
- Etiqueta de fuente en cada fila del buscador.
- Se elimina el alta manual: el usuario solo ajusta la porción.

**Criterio de cierre:** cualquier valor mostrado se puede rastrear a una fuente
declarada dentro de la app.

---

### M3 · Catálogo masivo con recetas trazables — ⏳ En curso

**Objetivo:** crecer en alimentos y platillos sin sacrificar la trazabilidad.

#### 3A · Recetas calculadas — ✅ Cerrado

- Motor de recetas en `src/data/recipes.rs`: ingredientes + gramos → macros,
  sodio, fibra y micronutrientes.
- Primer recetario: **picadillo**, **milanesa de res** y **pollo a la poblana**.
- Regla de cobertura: un micronutriente solo se publica si **todos** los
  ingredientes lo tienen; si falta uno, se omite.
- Ingredientes nuevos con FDC ID documentado en [`DATA.md`](DATA.md).
- Pantalla de fuentes separa **recetas calculadas** de **platillos estimados**.

**Criterio de cierre:** cada platillo nuevo se puede reconstruir a partir de sus
ingredientes y las tablas USDA/BEDCA.

#### 3B · Importador curado — ⏳ Abierto

- Descargar USDA FoodData Central solo en el equipo de desarrollo.
- Filtrar categorías genéricas y descartar alimentos branded.
- Diccionario de traducción revisado; **nada se importa sin nombre verificado**.
- Deduplicar por `name_normalized` contra el catálogo actual.
- Generar una semilla SQL versionada y tests de integridad.

**Criterio de cierre:** **500 alimentos nuevos verificados**, búsqueda < 100 ms
en el dispositivo y APK < 9,8 MB.

#### Recetario prioritario

| Platillo | Estado |
|---|---|
| Picadillo | ✅ |
| Milanesa de res | ✅ |
| Pollo a la poblana | ✅ |
| Chiles rellenos | ⏳ |
| Tinga de pollo | ⏳ |
| Pollo enchilado | ⏳ |
| Albóndigas en chipotle | ⏳ |

Cada uno se añade con receta desglosada, no con macros estimados.

---

### M4 · Búsqueda inteligente — ⏳ Pendiente

**Objetivo:** que buscar se sienta como recordar, no como escribir.

- Alias mexicanos: jitomate/tomate, elote/maíz, palta/aguacate, plátano macho.
- Plurales y diminutivos: "gorditas" encuentra "Gordita".
- Parser determinista sobre FTS5, sin modelos ni red.
- Chip "Frecuentes" además de "Recientes".

**Criterio de cierre:** cinco búsquedas coloquiales encuentran su alimento en el
primer resultado.

---

### M5 · Micronutrientes completos — ⏳ Pendiente

**Objetivo:** que las vitaminas y minerales sean la norma, no la excepción.

- Cobertura ≥ 80 % del catálogo con al menos cuatro nutrientes.
- Porcentaje del valor diario de referencia junto a cada cifra.
- Detalle de nutrientes en la pantalla de comida, plegado por defecto.

**Criterio de cierre:** abrir diez alimentos al azar y que nueve muestren
micronutrientes.

---

### M6 · Primer release público — ⏳ Pendiente

**Objetivo:** publicar Fragolina como algo instalable y presentable.

- Capturas reales de las seis pantallas principales.
- `version-name` `1.0.0` y `version-code` incrementado.
- Tag `v1.0.0`, GitHub Release con el APK adjunto y notas de versión.
- README con instrucciones de instalación y política de privacidad.

**Criterio de cierre:** un desconocido descarga el APK desde GitHub, lo instala
y registra su primer día sin ayuda.

---

### M7 · SLM opcional — ⏳ Pendiente

**Objetivo:** estimar macros de un platillo escrito a mano, siempre offline.

- Solo si M3–M6 están cerrados y el APK sigue por debajo del umbral.
- Modelo empaquetado, sin descargas, con opción de desactivarlo.

**Criterio de cierre:** el modelo cabe en el presupuesto de tamaño y no degrada
el arranque.

---

## 4. Decisiones registradas

| Fecha | Decisión | Motivo |
|---|---|---|
| 2026-12-14 | Cerrar M2 y publicar `v0.2.0` | Pantalla de fuentes + etiqueta de origen listas y verificadas |
| 2026-12-14 | Importador **curado**, no volcado masivo | Traducir 7 793 nombres de USDA sin revisión habría roto la confianza |
| 2026-12-14 | Bajar el objetivo de M3B de 2 000 a 500 alimentos | 500 nombres verificados valen más que 2 000 arbitrarios |
| 2026-12-15 | Platillos mexicanos con **receta desglosada** | Permite recalcular macros y micronutrientes desde USDA/BEDCA |
| 2026-12-15 | Buscador con debounce de 180 ms y tope de 60 filas | Reconstruir 529 filas por tecla bloqueaba el teclado; ahora abrir tarda ~3 ms |
| 2026-12-15 | Nutrientes de receta solo con cobertura completa | Evitar subestimaciones silenciosas por ingredientes sin dato |

### Descartados

| Idea | Motivo |
|---|---|
| API de terceros para macros | Rompe el requisito de funcionamiento sin red |
| Edición libre de macros | Los datos deben venir del catálogo, no del usuario |
| Analítica o crash reporting | Prohibido por la filosofía del proyecto |
| Importar USDA en inglés sin traducir | Inaceptable para una app enfocada a México |
| Traducción automática sin revisión | Un nombre mal traducido es peor que no tener el alimento |

---

## 5. Convención de commits

Formato: `tipo(alcance): resumen en presente`

| Tipo | Uso |
|---|---|
| `feat` | Funcionalidad nueva visible para el usuario |
| `fix` | Corrección de un fallo |
| `data` | Cambios de catálogo, migraciones, recetas o semillas |
| `ui` | Cambios visuales sin lógica nueva |
| `perf` | Rendimiento o tamaño del APK |
| `docs` | Documentación |
| `test` | Pruebas |
| `chore` | Build, dependencias, scripts o releases |

Ejemplo:

```text
data(recetas): calculo picadillo, milanesa y pollo a la poblana

- Ingredientes con FDC ID y gramos por receta.
- Nutrientes solo con cobertura completa.
- Pantalla de fuentes separa recetas de estimaciones.
```

Reglas:

- Un commit = un tema. Si el mensaje necesita "y también", son dos commits.
- El cuerpo explica el **porqué**, no repite el diff.
- Nunca se commitean `target/`, `*.apk`, `*.jks`, `*.so` ni `signing.env`.

---

## 6. Checklist de cierre de hito

Antes de dar un hito por cerrado:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
PKG_CONFIG_PATH=$PWD/target/fontconfig/lib/pkgconfig cargo test
./scripts/build-release.sh
$ANDROID_HOME/build-tools/35.0.0/apksigner verify target/release/apk/fragolina.apk
```

Y además:

- [ ] Render de las pantallas tocadas (`examples/preview.rs`).
- [ ] `AGENTS.md` §3 actualizado con el estado real.
- [ ] Tabla de la sección 2 de este archivo actualizada.
- [ ] `DATA.md` actualizado si cambian fuentes o recetas.
- [ ] Commit con la convención de la sección 5.
- [ ] Tag y release si el hito cambia lo que el usuario ve.

---

## 7. Versiones y tags

- Mientras no exista release público: `0.x.y`; la `x` sube con cada hito visible
  y la `y` con correcciones.
- A partir de M6: `1.0.0` y después semver estricto.
- Cada tag es anotado (`git tag -a v0.3.0 -m "..."`) y lleva su release en GitHub
  con el APK adjunto y notas en español.
- `version-code` en `Cargo.toml` se incrementa siempre que se publique un APK;
  Android no reinstala un código repetido.

---

## 8. Bitácora

| Fecha | Versión / cambio | Qué dejó |
|---|---|---|
| 2026-12-14 | `v0.2.0` | Pantalla de fuentes, etiqueta de origen en el buscador y micronutrientes |
| 2026-12-15 | Esquema `v11` | `name_normalized` + índice; búsqueda filtrada en SQL |
| 2026-12-15 | `v0.3.0` | Recetas calculadas y recetario inicial con trazabilidad |
| 2026-12-15 | `v0.3.1` | Buscador fluido: debounce, tope de 60 filas y foco reintentado al abrir |

---

## 9. Próximos pasos inmediatos

1. Añadir **chiles rellenos** y **tinga de pollo** con receta desglosada.
2. Arrancar M3B: diccionario de traducción y primer lote de USDA verificado.
3. Revisar la cobertura de micronutrientes de los ingredientes de receta.
4. Confirmar en dispositivo que el teclado del buscador escribe sin tirones y que
   el pie "Mostrando 60 de N" aparece al desplazarse.
5. Preparar capturas reales para M4 y el primer release público.
