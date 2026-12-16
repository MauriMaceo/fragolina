# AGENTS.md — Contexto operativo del proyecto Fragolina

Este documento es la fuente de verdad **operativa** para cualquier agente
(OpenCode u otro) que trabaje en el repositorio. Debe leerse completo antes de
tocar código.

**Mapa de documentación:**

| Documento | Contenido |
|---|---|
| `README.md` | Cara pública, instalación y resumen de features |
| `AGENTS.md` | Este documento: stack, estado, estructura, build, trampas y protocolo |
| `LEVELUP.md` | Hoja de ruta, hitos, decisiones, versiones y convención de commits |
| `DATA.md` | Procedencia de datos y reglas de calidad |
| `SKILLS.md` | Convenciones de código Rust y Slint (obligatorio) |
| `UX-UI.md` | Convenciones visuales y gotchas de Slint (obligatorio) |

La hoja de ruta **no se duplica aquí**: vive en `LEVELUP.md`. Este documento
describe el estado real y cómo trabajar sin romperlo.

---

## 1. Qué es Fragolina

Aplicación Android de registro de alimentos y cálculo de macros diarios.

**Filosofía no negociable:**
- 100% offline. Sin llamadas a red, sin cuentas, sin telemetría.
- Sin anuncios. Cero SDKs de terceros.
- Ligera. APK actual: 9.38 MB. Objetivo: no superar los 10 MB.
- Rust puro. UI, lógica y datos en un solo lenguaje.
- **Alcance cerrado.** No se añaden recetas, alimentos ni funciones nuevas. Solo se corrigen fallos y se mantiene lo que ya existe.

**Nombre:** "Fragolina" (diminutivo italiano de fresa). Es intencional: cálido, memorable, sin connotaciones de fitness genérico.

---

## 2. Stack

| Pieza | Tecnología | Versión |
|---|---|---|
| Lenguaje | Rust | 1.99+ (edition 2024) |
| UI | Slint | 1.18.1 |
| DB local | SQLite vía `rusqlite` (feature `bundled`) | 0.32 |
| Build Android | `cargo-apk2` | 1.5.0 |
| Target | `aarch64-linux-android` | — |
| Min SDK | 26 (Android 8.0) | — |
| Target SDK | 35 | — |

**No cambiar estas decisiones sin discutirlo primero.**

---

## 3. Estado actual

- ✅ Splash screen de 3 s con logo SVG de fresa **estilo sticker** con forma de culo (dos lóbulos redondeados y grieta central en Y), cuerpo `#f9464f`, contorno `#17151f` grueso, 10 semillas amarillas y 5 hojas verdes a 96px; vectorizado desde `logo/LOGO.jpeg`; título "Fragolina" en Press Start 2P 24px `#00ff88` con **glitch RGB animado** (canales cian y magenta desplazados por Timer, patrón casi siempre en 0), scanlines CRT y glow estático; subtítulo en monospace `#ffffff`; fondo negro
- ✅ Ícono de launcher Android propio: `res/mipmap-*/ic_launcher.png` (48/72/96/144/192) + foreground adaptativo (108/162/216/324/432) y `res/mipmap-anydpi-v26/ic_launcher.xml` con fondo `#ede4f5`; declarado con `resources = "res"` e `icon = "@mipmap/ic_launcher"`
- ✅ Pantalla principal: header con spacer izquierdo de 88px (equilibra calendario + ⚙️), fecha larga centrada ("Sábado 14 de noviembre de 2026"), saludo opcional; la fresa ya no aparece en el header; resumen del día y cards de comidas editables solo para hoy
- ✅ Cards de comida con la misma X que la card de resumen y con el mismo sombreado; se distinguen como secundarias por el fondo `#faf7fd` y dejan libre el gutter del scroll, así que son 32px más angostas
- ✅ La card de resumen no scrollea y ocupa todo el ancho hasta el margen derecho, con 20px de separación con lo siguiente (8px más que entre comidas)
- ✅ Cards de comida con dos tamaños fijos (72px vacía / 140px con alimentos), máx. 3 alimentos + "+N más"
- ✅ Barras de macros con `fill_ratio` (progreso hacia metas calculadas desde el perfil: Mifflin-St Jeor)
- ✅ Pantalla de Configuración reorganizada en tarjetas por sección: **Comidas** (chips 1-7 y campos de nombre numerados), **Tu perfil**, **Estilo de vida**, **Tu meta diaria** y **Datos y privacidad**; las tarjetas comparten la X del botón Guardar y el botón queda fijo abajo
- ✅ Componente reutilizable `meal_card.slint`
- ✅ Safe area top y bottom compensados (`safe-area-insets` de Slint 1.18.1)
- ✅ Separación de capas: `src/domain/state.rs`, `src/ui/bridge.rs`, `src/lib.rs` mínimo
- ✅ Nombres por defecto: Comida 1, Comida 2, Comida 3; nuevas: Comida N
- ✅ Recuperación de nombres editados al reducir y volver a crecer
- ✅ Persistencia en SQLite (`app_state` + `meal_entries`, escritura inmediata en cada cambio)
- ✅ Fecha activa en el header de la pantalla principal
- ✅ Calendario de días pasados (migración v7, `app_state.install_date` con backfill a hoy): cards 88/96 px desde ayer hasta `install_date` o los últimos 90 días, con totales, comidas y alimentos; días sin registros incluidos
- ✅ DaySummaryScreen de solo lectura: totales del día sin barras ni feedback, cards de comida con sus alimentos y macros, sin botones de edición; conserva las comidas inactivas y oculta las vacías
- ✅ MealDetailScreen con lista de alimentos y feedback; el ajuste de porción recalcula los macros sin editarlos
- ✅ AddFoodDialog, EditFoodDialog, DeleteConfirm
- ✅ Motor de reglas Capa 1 OMS/FAO (6 reglas, por comida y por día)
- ✅ FeedbackList unificado y adaptativo: completo en MainScreen y en MealDetailScreen, sin tope de altura ni scroll interno; 0 mensajes no se renderiza y la altura crece con el contenido
- ✅ StyledScrollView con barra custom redondeada (6px, radio 3px, #7c5cbf con fade), gutter configurable (16 px por defecto; 24 px en MainScreen, Settings, buscador y calendario) + 8 px de padding interno = 32 px; `x: 0` evita que el ScrollView nativo se centre y desplace el contenido a la derecha
- ✅ Tema único **Morado elegante** en `ui/theme.slint`: fondo lavanda `#ede4f5`, tarjetas blancas, cards secundarias `#faf7fd`, acento morado `#7c5cbf`, radios de 16/12/8 px y sombras sutiles; la columna `app_state.theme` se conserva con `DEFAULT 1` pero ya no se lee ni se escribe
- ✅ Fuente Press Start 2P solo en el splash; el resto de la UI usa la tipografía del sistema con barras de macros continuas de 6 px
- ✅ Overlay CRT `Scanlines` (40 líneas) solo en el splash, junto al glitch RGB
- ✅ Renderizador headless `examples/preview.rs` (renderer software de Slint, sin emulador): captura `main`, `splash`, `meal`, `summary`, `calendar`, `settings`, `sources`, `search`, `form` y los modales; `PREVIEW_PICK=texto` abre la ficha de un alimento concreto
- ✅ Catálogo de 527 alimentos activos con columna `source` (BEDCA 151 / USDA 179 / estimaciones 197) y búsqueda predictiva (sin acentos ni mayúsculas, prioriza los nombres que empiezan por el texto), 3 tipos de porción (`grams`/`unit`/`size`) y 159 variantes de tamaño; cada fila del buscador muestra su fuente ("BEDCA", "USDA" o "estimación")
- ✅ Buscador fluido con **debounce de 180 ms** (la consulta corre cuando el usuario deja de escribir) y **tope de 60 filas** con pie "Mostrando 60 de N"; abrir el diálogo pasó de ~437 ms a ~3 ms en el render de prueba y filtrar tarda <1 ms
- ✅ Prueba de integración `tests/search_input.rs`: simula teclado real, filtra el catálogo, elige un alimento y confirma que queda guardado en la comida (117 tests en verde)
- ✅ El buscador muestra y filtra lo que el teclado de Android compone: el texto efectivo es `search-field.text + search-field.preedit-text`, un `Timer` de vigilancia (250 ms) consulta si cambió y re-arma el foco si Android lo suelta; el reintento de foco solo actúa con el campo vacío. Prueba `tests/search_ime.rs` con backend de tiempo simulado: compone "pollo" sin `edited`, filtra a 14 resultados y al confirmar deja "pollo " en el campo
- ✅ Chip "Recientes" en el buscador: los últimos alimentos registrados salen del historial de `meal_entries` y se filtran también por texto
- ✅ Columna `foods.name_normalized` (migración v11) con índice: la búsqueda filtra en SQL sin renormalizar cada fila
- ✅ Migración v8 (`seed_foods_extra.sql`): añade 44 alimentos sin tocar los existentes, idempotente por el `UNIQUE(name)`
- ✅ Migración v9 (`seed_foods_extra_v9.sql`): picadas, enchiladas por pieza, huevos en salsa roja/verde, Nutella, crema de cacahuate, Zucaritas, Cheerios, Corn Flakes, Choco Krispis y Special K con porciones por cucharada o taza
- ✅ Migración v10 (`seed_foods_v10.sql`): categoría **Mexicanos** con 109 platillos por pieza (moles, barbacoa, cemitas y tortas, gorditas, empanadas, bocoles, huevos, tamales, tacos, tostadas, sincronizadas, chiles en nogada, caldos); papas en todas sus formas, hamburguesas con queso y de pollo, cuatro pizzas con rebanada chica/mediana/grande, bebidas alcohólicas y aguas tradicionales, gelatina con y sin azúcar
- ✅ Migración v12 (`seed_ingredients_v12.sql`): ingredientes USDA que faltaban (papa, chile poblano, pan molido, carne para milanesa), con FDC ID documentado en `DATA.md`
- ✅ Migración v13: retira del catálogo las tres recetas calculadas (picadillo, milanesa de res y pollo a la poblana) y borra el motor `src/data/recipes.rs`; las filas se desactivan, no se borran, para no tocar el historial
- ✅ La pantalla de fuentes muestra el conteo real de USDA, BEDCA, estimaciones propias y micronutrientes
- ✅ Pantalla **Fuentes de datos** (`ui/screens/sources.slint`): se abre desde Configuración y muestra cada fuente con su licencia, su descripción y el conteo real de alimentos; el pie indica versión, tamaño del catálogo y modo sin conexión
- ✅ Micronutrientes (migración v10, tabla `food_nutrients`): vitaminas A, B12, C y D, folato, calcio, hierro, magnesio, potasio y zinc por cada 100 g; la ficha del buscador muestra los cuatro primeros con su unidad
- ✅ Vista previa en vivo de la porción en FoodSearchDialog ("15 g → 133 kcal · 0 P · 0 C · 15 G") calculada en Rust y validación inline de la cantidad
- ✅ Eliminación lógica de alimentos del catálogo (`is_active`, migración v5) con long-press + confirmación; los históricos de `meal_entries` no se tocan
- ✅ El usuario nunca teclea macros: se elimina "Crear alimento personalizado" (todo sale del catálogo) y "Editar" solo ajusta la porción en gramos, recalculando los macros desde la entrada guardada
- ⚠️ Deuda técnica: `detached_names` se sobrescribe en cada reducción; reducir dos veces puede perder nombres históricos (fallback "Comida N"). No tocar por ahora.
- ⏳ Pendiente: verificación visual en dispositivo del sizing de cards, persistencia y feedback
- ✅ Perfil de usuario (Capa 2) y metas personalizadas (Capa 3) con cálculo en vivo y guardado automático
- ✅ Nombre opcional del usuario (migración v6, columna `user_profile.name`): campo en Settings y saludo "Hola, {nombre}" bajo la fecha solo si no está vacío
- 🚫 **Alcance cerrado:** no queda ninguna receta en el catálogo (las tres calculadas se retiraron en la v13). Tampoco se añaden el importador curado de USDA, ni parser FTS5, ni SLM, ni funciones nuevas. Solo correcciones y mantenimiento.
- 📌 APK 0.5.4: 9.39 MB (9.385.364 bytes) y `apksigner verify` devuelve `Verifies`. El catálogo sigue en 527 alimentos y el APK no supera el umbral de 9.5 MB. Próximo paso si vuelve a subir: `opt-level = "z"` o revisar dependencias. (`cargo-apk2` 1.5.0 emite el paquete `rust.fragolina` con `versionCode` derivado del semver y `minSdk 24`; `package-name`, `version-code` y `min-sdk-version` de `Cargo.toml` no se aplican.)

**Antes de decir "funciona", verificar que existe `target/release/apk/fragolina.apk` y que `apksigner verify` devuelve `Verifies`.**

---

## 4. Estructura del proyecto

```text
fragolina/
├── Cargo.toml            # Dependencias + config Android (sin credenciales)
├── Cargo.lock            # Versiones exactas (SÍ se commitea)
├── build.rs              # Compila ui/main.slint a Rust
├── README.md             # Cara pública del proyecto
├── LICENSE               # Licencia del código
├── .cargo/
│   └── config.toml       # Linker + env vars para cargo
├── .gitignore            # /target, *.apk, *.so, *.jks, signing.env
├── scripts/
│   └── build-release.sh  # Build firmado; lee ~/.config/fragolina/signing.env
├── AGENTS.md             # Este documento
├── LEVELUP.md            # Hoja de ruta, hitos y convención de commits
├── DATA.md               # Procedencia de datos y reglas de calidad
├── SKILLS.md             # Convenciones de código
├── UX-UI.md              # Convenciones visuales
├── src/
│   ├── lib.rs            # Entry point android_main
│   ├── domain/           # Estado, modelos, fechas, feedback y objetivos
│   ├── data/             # SQLite: db.rs, repositories.rs, catalog.rs, seed_*.sql
│   └── ui/               # bridge.rs: puente entre Slint y el dominio
├── res/                  # Recursos Android del launcher
│   ├── values/colors.xml # ic_launcher_background = #ede4f5
│   ├── mipmap-*/ic_launcher.png            # Icono legacy 48/72/96/144/192 px
│   ├── mipmap-*/ic_launcher_foreground.png # Capa frontal adaptativa 108/162/216/324/432 px
│   └── mipmap-anydpi-v26/ic_launcher.xml   # Adaptive icon (API 26+)
└── ui/
    ├── main.slint        # Ventana, diálogos y transiciones
    ├── theme.slint       # Paleta única Morado elegante
    ├── models.slint      # Structs compartidos (entradas, comidas, catálogo)
    ├── screens/
    │   ├── splash.slint
    │   ├── main_screen.slint
    │   ├── calendar_screen.slint     # Días pasados con totales
    │   ├── day_summary_screen.slint  # Resumen read-only de un día
    │   ├── meal_detail.slint
    │   ├── sources.slint             # Fuentes de los macros y micronutrientes
    │   └── settings.slint
    ├── assets/
    │   └── strawberry.svg # Logo sticker vectorizado (256×256: contorno negro, cuerpo rojo y semillas)
    ├── fonts/
    │   ├── PressStart2P-Regular.ttf # Fuente retro embebida (OFL)
    │   └── OFL.txt
    └── components/
        ├── food_search_dialog.slint  # Búsqueda predictiva + porción
        ├── food_form_dialog.slint    # Alta/edición manual
        ├── styled_scrollbar.slint
        ├── scanlines.slint           # Overlay CRT
        └── ... # Cards, barras, feedback, botones y confirmación
```


---

## 5. Comandos de build

```bash
# Build Android release (genera APK firmado)
# Las credenciales se cargan desde ~/.config/fragolina/signing.env
./scripts/build-release.sh

# Instalar y lanzar en dispositivo (build de depuración, keystore del NDK)
cargo apk2 run --target aarch64-linux-android --release

# Verificar APK
$ANDROID_HOME/build-tools/35.0.0/apksigner verify --verbose target/release/apk/fragolina.apk
```

No existe `cargo run`: el crate es solo `cdylib` y no hay binario de escritorio.

#6. Trampas conocidas (no repetir)
6.1 Edición de archivos de configuración

Nunca usar nano para pegar debajo del contenido existente. Causa duplicados que TOML rechaza (duplicate key). Siempre sobrescribir con heredoc; si el contenido es largo, dividir en bloques con cat >> y verificar con grep tras cada bloque.
6.2 ~/.bashrc

No pegar el prompt (usuario@host:~$) en el archivo. Verificar con grep -n "usuario@" ~/.bashrc — debe salir vacío.
6.3 Versiones de crates

Usar solo versiones que existan en crates.io. Verificar antes de editar Cargo.toml.
6.4 Widgets de Slint

Button, CheckBox, Slider requieren import { ... } from "std-widgets.slint";.
6.5 Activity en Cargo.toml

Debe ir bajo [package.metadata.android.application].
6.6 Linker

Debe coincidir con min-sdk-version (26 → android26-clang). Configurado en .cargo/config.toml.
6.7 Contraseña del keystore

El keystore y su contraseña NO se versionan. `cargo-apk2` los lee de `CARGO_APK_RELEASE_KEYSTORE` y `CARGO_APK_RELEASE_KEYSTORE_PASSWORD`; `scripts/build-release.sh` las carga desde `~/.config/fragolina/signing.env` (chmod 600). Si falla con keystore password was incorrect, no se puede recuperar: recrear keystore y actualizar ese archivo privado.

#7. Diseño de UI (referencia)

Ver UX-UI.md para convenciones visuales, paleta, tipografía, spacing,
componentes y gotchas de Slint. Este documento es la fuente de verdad.

- Scrollbar: ver sección "Scrollbar" en UX-UI.md. Componente único `StyledScrollView`.

## 8. Hito actual y próximos pasos

La hoja de ruta completa, con criterios de cierre, decisiones y bitácora, vive en
[`LEVELUP.md`](LEVELUP.md). No se duplica aquí.

- **Último hito cerrado:** M3 — Catálogo y recetas trazables. Las recetas se
  retiraron en la `v0.4.0`; el catálogo se queda en 527 alimentos.
- **Hito en curso:** ninguno. **El alcance está cerrado.**
- **Descartado de forma explícita:** importador curado de USDA (3B), búsqueda
  con alias/FTS5 (M4), cobertura forzada de micronutrientes (M5) y SLM (M7).
- **Recetario:** retirado. No hay recetas en la app ni se van a añadir.
- **Próximos pasos:** solo verificar en dispositivo y corregir fallos
  reportados. Ninguna función nueva.

La app está enfocada al mercado mexicano. La base actual combina BEDCA, USDA y
estimaciones propias; la metodología y las licencias están en [`DATA.md`](DATA.md).

---

## 9. Prohibiciones

    ❌ Dependencias de red.

    ❌ SDKs de analytics, ads, crash reporting.

    ❌ WebView para la UI.

    ❌ Lógica de negocio en lib.rs o en .slint.

    ❌ unwrap() en producción.

    ❌ Comentarios sin formato //MAYUSCULAS//.

    ❌ Cambiar versiones de crates sin verificar en crates.io.

    ❌ Commitear target/, *.apk, *.jks, *.so.
    ❌ Commitear contraseñas, keystores o rutas de firma: van en ~/.config/fragolina/signing.env.

# 10. Cómo debe trabajar un agente

    Leer AGENTS.md (este archivo) completo.

    Leer SKILLS.md completo.

    Leer LEVELUP.md y comprobar en qué hito se está trabajando.

    Leer DATA.md antes de tocar catálogo, datos o fuentes.

    Verificar el estado actual con git log --oneline y git status.

    Si el estado no coincide con la sección 3, actualizar este documento antes de continuar.

    Implementar cambios siguiendo SKILLS.md.

    Verificar con cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test y ./scripts/build-release.sh.

    Actualizar la sección 3 (Estado actual), la tabla de LEVELUP.md y DATA.md si cambian fuentes o datos.

    Hacer commit con mensaje descriptivo en presente siguiendo la convención de LEVELUP.md §5.
