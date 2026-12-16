# LEVELUP.md — Hoja de ruta e hitos de Fragolina

Este documento ordena el trabajo del proyecto: qué existe, cómo se cerró cada
hito y qué reglas rigen las versiones. **El alcance está cerrado:** no hay hitos
de crecimiento pendientes. No describe cómo se programa (eso está en
[`SKILLS.md`](SKILLS.md)) ni cómo se ve (eso está en [`UX-UI.md`](UX-UI.md)).

La procedencia de los datos vive en [`DATA.md`](DATA.md). El contexto operativo
para agentes vive en [`AGENTS.md`](AGENTS.md).

---

## 1. Reglas del juego

1. **Un hito, un bloque de trabajo.** No se mezclan hitos en el mismo commit.
2. **Nada se cierra sin verificación.** Un hito termina cuando pasa el checklist
   de la sección 5 y `AGENTS.md` §3 refleja el nuevo estado.
3. **Los hitos no se renumeran ni se borran.** Si algo se descarta, se marca
   como `Descartado` con el motivo. El alcance cerrado no admite hitos nuevos.
4. **El APK nunca se versiona.** Vive en `target/release/apk/fragolina.apk`; los
   releases de GitHub adjuntan el binario, no el repositorio.
5. **La filosofía no se negocia:** sin red, sin cuentas, sin telemetría, sin
   SDKs de terceros. Cualquier hito que la rompa se rechaza.
6. **La confianza manda sobre el conteo.** Es preferible un catálogo de 500
   alimentos verificados que 2 000 nombres sin traducir ni revisar.
7. **El alcance está cerrado.** Fragolina ya hace lo que tiene que hacer. No se
   añaden recetas, funciones ni hitos de crecimiento: solo se corrigen fallos y
   se mantiene lo que existe. Si algo no está pedido, no se construye.

---

## 2. Estado actual

| Dato | Valor |
|---|---|
| Versión de la app | `0.5.4` (`version-name` en `Cargo.toml`) |
| Versión del esquema | `13` (`PRAGMA user_version`) |
| Catálogo | 527 alimentos activos |
| Recetas | 0 (las tres calculadas se retiraron en la v0.4.0) |
| Micronutrientes | 10 nutrientes en 38 alimentos |
| Fuentes | USDA 179 · BEDCA 151 · estimaciones 197 |
| Tests | 116 en verde (incluye tecleo real en el buscador) |
| APK | 9,38 MB · `apksigner verify` → `Verifies` |
| Último hito cerrado | **M3 — Catálogo y recetas trazables** (recetas retiradas en la v0.4.0) |
| Hito en curso | **Ninguno: el alcance está cerrado** |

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

### M3 · Catálogo y recetas trazables — ✅ Cerrado y retirado

**Objetivo:** probar platillos calculados a partir de sus ingredientes. Se cerró
con tres recetas y en la `v0.4.0` se retiraron: el proyecto no busca recetas.

#### 3A · Recetas calculadas — ❌ Retirado en la v0.4.0

- El motor `src/data/recipes.rs` se eliminó.
- Las tres recetas (picadillo, milanesa de res y pollo a la poblana) quedan
  desactivadas en el catálogo por la migración v13. El historial de comidas
  conserva sus propios macros.
- La metodología y la regla de cobertura se conservan en [`DATA.md`](DATA.md)
  solo como referencia histórica.

#### 3B · Importador curado — ❌ Descartado

Se descarta. Ampliar el catálogo con un importador de USDA implicaba traducción
revisada, deduplicación y mantenimiento continuo, y el autor no busca ese
crecimiento. El catálogo se queda como está: 527 alimentos.

---

### M4 · Búsqueda inteligente — ❌ Descartado

**Motivo:** la búsqueda actual (sin acentos, por prefijo, con "Recientes") cubre
el uso real. Alias mexicanos, FTS5 y "Frecuentes" son funciones nuevas que nadie
pidió; quedan fuera de alcance.

---

### M5 · Micronutrientes completos — ❌ Descartado

**Motivo:** los micronutrientes ya se muestran donde hay dato. Perseguir una
cobertura del 80 % obligaría a ampliar el catálogo, y el catálogo está cerrado.

---

### M6 · Releases públicas — ✅ Cubierto

La app se publica como serie `0.x` en GitHub Releases, con el APK firmado
adjunto y notas en español. No hay un `1.0.0` planificado ni una campaña de
capturas pendiente: si se publica una versión nueva, es porque corrigió algo.

**Criterio de cierre:** cualquiera descarga el APK desde GitHub, lo instala y
registra su primer día sin ayuda.

---

### M7 · SLM opcional — ❌ Descartado

**Motivo:** estimar macros con un modelo empaquetado añade peso, complejidad y
una superficie de error que el autor no busca. El usuario nunca teclea macros:
elige del catálogo. No se implementará.

---

## 4. Decisiones registradas

| Fecha | Decisión | Motivo |
|---|---|---|
| 2026-12-14 | Cerrar M2 y publicar `v0.2.0` | Pantalla de fuentes + etiqueta de origen listas y verificadas |
| 2026-12-14 | Importador **curado**, no volcado masivo | Traducir 7 793 nombres de USDA sin revisión habría roto la confianza |
| 2026-12-14 | Bajar el objetivo de M3B de 2 000 a 500 alimentos | 500 nombres verificados valen más que 2 000 arbitrarios (M3B se descartó después) |
| 2026-12-15 | Platillos mexicanos con **receta desglosada** | Permite recalcular macros y micronutrientes desde USDA/BEDCA |
| 2026-12-15 | Buscador con debounce de 180 ms y tope de 60 filas | Reconstruir 527 filas por tecla bloqueaba el teclado; ahora abrir tarda ~3 ms |
| 2026-12-15 | Nutrientes de receta solo con cobertura completa | Evitar subestimaciones silenciosas por ingredientes sin dato |
| 2026-12-15 | **Cerrar el alcance**: no se añaden recetas ni funciones | El autor no busca ampliar la app; cada función nueva es peso y mantenimiento que nadie pidió |
| 2026-12-15 | **Retirar las recetas calculadas** en la `v0.4.0` | Tampoco las existentes forman parte del alcance; el catálogo basta |

### Descartados

| Idea | Motivo |
|---|---|
| API de terceros para macros | Rompe el requisito de funcionamiento sin red |
| Edición libre de macros | Los datos deben venir del catálogo, no del usuario |
| Analítica o crash reporting | Prohibido por la filosofía del proyecto |
| Importar USDA en inglés sin traducir | Inaceptable para una app enfocada a México |
| Traducción automática sin revisión | Un nombre mal traducido es peor que no tener el alimento |
| Recetario calculado o ampliado | Las tres recetas se retiraron en la `v0.4.0`; no forman parte del alcance |
| Importador curado de USDA (M3B) | Exige traducción y mantenimiento continuo; el catálogo se queda en 527 alimentos |
| Alias mexicanos, FTS5 y chip "Frecuentes" (M4) | La búsqueda actual cubre el uso real; no se añaden funciones nuevas |
| Cobertura forzada del 80 % de micronutrientes (M5) | Obligaría a ampliar el catálogo, que está cerrado |
| SLM empaquetado (M7) | Peso y complejidad que el autor no busca; el usuario elige del catálogo |

---

## 5. Convención de commits

Formato: `tipo(alcance): resumen en presente`

| Tipo | Uso |
|---|---|
| `feat` | Funcionalidad nueva visible para el usuario |
| `fix` | Corrección de un fallo |
| `data` | Cambios de catálogo, migraciones, semillas o datos |
| `ui` | Cambios visuales sin lógica nueva |
| `perf` | Rendimiento o tamaño del APK |
| `docs` | Documentación |
| `test` | Pruebas |
| `chore` | Build, dependencias, scripts o releases |

Ejemplo:

```text
data(migración): retiro las recetas calculadas del catálogo

- La migración v13 desactiva las tres filas de origen "receta".
- Se elimina el motor src/data/recipes.rs y sus tests.
- Las entradas del historial conservan sus propios macros.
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
- [ ] `DATA.md` actualizado si cambian fuentes o datos.
- [ ] Commit con la convención de la sección 5.
- [ ] Tag y release si el hito cambia lo que el usuario ve.

---

## 7. Versiones y tags

- La serie se queda en `0.x.y`: la `x` sube con cada cambio visible y la `y` con
  correcciones. **No hay un `1.0.0` planificado.**
- Cada tag es anotado (`git tag -a v0.3.1 -m "..."`) y lleva su release en GitHub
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
| 2026-12-15 | Esquema `v13` | Las recetas calculadas se desactivan y el motor desaparece |
| 2026-12-15 | `v0.4.0` | Se retiran las recetas; el catálogo queda en 527 alimentos |
| 2026-12-15 | `v0.5.0` | Configuración por secciones: comidas, perfil, estilo de vida, meta y privacidad |
| 2026-12-15 | `v0.5.1` | Las cards de comida igualan el ancho del resumen y se distinguen como secundarias |
| 2026-12-15 | `v0.5.2` | Resumen y comidas comparten X, ancho y sombra; el scroll libera su margen |
| 2026-12-15 | `v0.5.3` | El resumen usa todo el ancho y se separa más de las comidas |
| 2026-12-16 | `v0.5.4` | El buscador muestra y filtra lo que el teclado compone (`preedit-text`) |

---

## 9. Próximos pasos inmediatos

No hay trabajo de crecimiento planificado. Solo queda verificar y corregir:

1. Confirmar en dispositivo que el teclado del buscador muestra lo que se escribe
   y filtra el catálogo mientras se compone la palabra (v0.5.4). Si un teclado
   sigue sin mostrar el texto, el siguiente paso es vendorizar el backend
   Android con el fix upstream `slint-ui/slint#14216` (no está en 1.19.1).
2. Verificación visual en dispositivo del sizing de las cards, la persistencia y
   el feedback.
3. Corregir únicamente lo que se reporte como fallo. **No se añaden recetas,
   alimentos ni funciones.**
