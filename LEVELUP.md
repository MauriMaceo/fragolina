# LEVELUP.md — Hoja de ruta e hitos de Fragolina

Este documento ordena el crecimiento del proyecto. No describe cómo se programa
(eso está en `SKILLS.md`) ni cómo se ve (eso está en `UX-UI.md`): describe **qué
se construye, en qué orden y cuándo se considera terminado**.

Un hito cerrado se convierte en uno o varios commits y, si cambia lo que el
usuario ve, en un tag de git y una entrada de release en GitHub.

---

## 1. Reglas del juego

1. **Un hito, un bloque de trabajo.** No se mezclan hitos en el mismo commit.
2. **Nada se cierra sin verificación.** Un hito termina cuando pasa el checklist
   de la sección 5 y `AGENTS.md` §3 refleja el nuevo estado.
3. **Los hitos no se renumeran ni se borran.** Si algo se descarta, se marca
   como `Descartado` con el motivo.
4. **El APK nunca se versiona.** Vive en `target/release/apk/fragolina.apk`; los
   releases de GitHub adjuntan el binario, no el repositorio.
5. **La filosofía no se negocia:** sin red, sin cuentas, sin telemetría, sin
   SDKs de terceros. Cualquier hito que la rompa se rechaza.

---

## 2. Estado actual

| Dato | Valor |
|---|---|
| Versión de la app | `0.2.0` (`version-name` en `Cargo.toml`) |
| Versión del esquema | `11` (`PRAGMA user_version`) |
| Catálogo | 523 alimentos · 159 variantes de porción |
| Micronutrientes | 10 nutrientes en 34 alimentos |
| Fuentes | USDA 175 · BEDCA 151 · elaboración propia 197 |
| Tests | 114 en verde |
| APK | 9.38 MB · `apksigner verify` → `Verifies` |
| Último hito cerrado | **M2 — Datos y confianza** |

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
- Se elimina el alta manual: el usuario solo ajusta la porción y los macros se
  recalculan desde el registro guardado.

**Criterio de cierre:** cualquier valor mostrado se puede rastrear a una fuente
declarada dentro de la app.

---

### M3 · Catálogo masivo — ⏳ Abierto

**Objetivo:** pasar de cientos a miles de alimentos sin teclear uno por uno.

- Script offline en `tools/` que convierte un volcado oficial en un TSV compacto
  (`ui/assets/catalog_core.tsv`), versionado; el volcado original no se commitea.
- Importación de **USDA FoodData Central** (dominio público, CC0) para alimentos
  genéricos.
- Evaluación de **Open Food Facts** filtrado a México para marcas; solo si se
  acepta la licencia ODbL y se añade atribución visible.
- Columna `name_normalized` con índice para no recorrer miles de filas por tecla.
- Deduplicación por nombre normalizado contra el catálogo curado.

**Criterio de cierre:** catálogo ≥ 2 000 alimentos, búsqueda < 100 ms en el
dispositivo y APK < 9.8 MB.

**Riesgo:** los nombres en inglés de USDA no sirven tal cual; se importan solo
categorías con nombre neutro o se traducen por lotes.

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

### Descartados

| Idea | Motivo |
|---|---|
| API de terceros para macros | Rompe el requisito de funcionamiento sin red |
| Edición libre de macros | Los datos deben venir del catálogo, no del usuario |
| Analítica o crash reporting | Prohibido por la filosofía del proyecto |

---

## 4. Convención de commits

Formato: `tipo(alcance): resumen en presente`

| Tipo | Uso |
|---|---|
| `feat` | Funcionalidad nueva visible para el usuario |
| `fix` | Corrección de un fallo |
| `data` | Cambios de catálogo, migraciones o semillas |
| `ui` | Cambios visuales sin lógica nueva |
| `perf` | Rendimiento o tamaño del APK |
| `docs` | Documentación |
| `test` | Pruebas |
| `chore` | Build, dependencias, scripts |

Ejemplo:

```text
data(catálogo): añado cocina regional mexicana por pieza

- Migración v10 con 89 alimentos y 12 variantes.
- Categoría Mexicanos al inicio de los chips.
```

Reglas:

- Un commit = un tema. Si el mensaje necesita "y también", son dos commits.
- El cuerpo explica el **porqué**, no repite el diff.
- Nunca se commitean `target/`, `*.apk`, `*.jks`, `*.so` ni `signing.env`.

---

## 5. Checklist de cierre de hito

Antes de dar un hito por cerrado:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
./scripts/build-release.sh
$ANDROID_HOME/build-tools/35.0.0/apksigner verify target/release/apk/fragolina.apk
```

Y además:

- [ ] Render de las pantallas tocadas (`examples/preview.rs`).
- [ ] `AGENTS.md` §3 actualizado con el estado real.
- [ ] Tabla de la sección 2 de este archivo actualizada.
- [ ] Commit con la convención de la sección 4.
- [ ] Tag y release si el hito cambia lo que el usuario ve.

---

## 6. Versiones y tags

- Mientras no exista release público: `0.x.y`, subiendo la `x` en cada hito
  visible y la `y` en correcciones.
- A partir de M6: `1.0.0` y después semver estricto.
- Cada tag es anotado (`git tag -a v0.2.0 -m "..."`) y lleva su release en
  GitHub con el APK adjunto y las notas en español.
- `version-code` en `Cargo.toml` se incrementa siempre que se publique un APK;
  Android no reinstala un código repetido.

---

## 7. Bitácora

| Hito | Estado | Qué dejó |
|---|---|---|
| M0 · Fundaciones | ✅ | App funcional con SQLite, feedback y metas |
| M1 · Catálogo y búsqueda | ✅ | 523 alimentos, recientes, porciones y Mexicanos |
| M2 · Datos y confianza | ✅ | Pantalla de fuentes, micronutrientes y macros fijos; release v0.2.0 publicado |
| M3 · Catálogo masivo | ⏳ | Siguiente paso |
| M4 · Búsqueda inteligente | ⏳ | — |
| M5 · Micronutrientes completos | ⏳ | — |
| M6 · Primer release público | ⏳ | — |
| M7 · SLM opcional | ⏳ | — |
