# AGENTS.md — Contexto del proyecto Fragolina

Este documento es la fuente de verdad para cualquier agente (OpenCode u otro) que trabaje en el repositorio. Debe leerse completo antes de tocar código. Las convenciones de código están en `SKILLS.md` y son de obligado cumplimiento.

---

## 1. Qué es Fragolina

Aplicación Android de registro de alimentos y cálculo de macros diarios.

**Filosofía no negociable:**
- 100% offline. Sin llamadas a red, sin cuentas, sin telemetría.
- Sin anuncios. Cero SDKs de terceros.
- Ligera. APK actual: ~7.3 MB. Objetivo: mantener < 10 MB.
- Rust puro. UI, lógica y datos en un solo lenguaje.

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

- ✅ Splash screen con glitch retrofuture (3 s)
- ✅ Pantalla principal rediseñada: header con ⚙️, resumen del día, cards de comidas
- ✅ Pantalla de Configuración: chips 1-7, campos editables de nombre
- ✅ Componente reutilizable meal_card.slint
- ✅ Safe area top y bottom compensados (safe-area-insets de Slint 1.18.1)
- ✅ Separación de capas: src/domain/state.rs, src/ui/bridge.rs, src/lib.rs mínimo
- ✅ Nombres por defecto: Comida 1, Comida 2, Comida 3; nuevas: Comida N
- ✅ Recuperación de nombres editados al reducir y volver a crecer
- ⏳ Pendiente: persistencia de AppState (hoy se pierde al cerrar la app)
- ⏳ Pendiente: fecha en la pantalla principal
- ⏳ Pendiente: objetivos de macros en Configuración
- ⏳ Pendiente: botón "+" funcional con entrada manual
- ⏳ Pendiente: integración SQLite (esquema `foods`, `meal_entries`, `goals`)
- ⏳ Pendiente: catálogo de alimentos (Open Food Facts)

**Antes de decir "funciona", verificar que existe `target/release/apk/fragolina.apk` y que `apksigner verify` devuelve `Verifies`.**

---

## 4. Estructura del proyecto

fragolina/
├── Cargo.toml # Dependencias + config Android + signing
├── Cargo.lock # Versiones exactas (SÍ se commitea)
├── build.rs # Compila ui/main.slint a Rust
├── .cargo/
│ └── config.toml # Linker + env vars para cargo
├── .gitignore # /target, *.apk, *.so
├── AGENTS.md # Este documento
├── SKILLS.md # Convenciones de código
├── src/
│ ├── lib.rs # Entry point android_main
│ ├── domain/ # Lógica pura (futuro)
│ ├── data/ # SQLite (futuro)
│ └── ui/ # Puente Slint (futuro)
└── ui/
├── main.slint # Ventana y transiciones
├── screens/
│ ├── splash.slint
│ └── main_screen.slint
└── components/
text


---

## 5. Comandos de build

# Desarrollo en escritorio (ciclo rápido)
cargo run

# Build Android release (genera APK firmado)
cargo apk2 build --target aarch64-linux-android --release

# Instalar y lanzar en dispositivo
cargo apk2 run --target aarch64-linux-android --release

# Verificar APK
$ANDROID_HOME/build-tools/35.0.0/apksigner verify --verbose target/release/apk/fragolina.apk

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

Si falla con keystore password was incorrect, no se puede recuperar: recrear keystore y actualizar Cargo.toml con sed.

#7. Diseño de UI (referencia)
7.1 Splash screen

    Duración: 3 segundos exactos (Timer { interval: 3s; }).

    Fondo negro puro (#000000).

    Texto principal: "Fragolina" en fuente monoespaciada, cian neón (#00ffcc).

    Subtítulo: "Tu diario de macros, offline" en #66ffcc, tamaño menor.

    Efecto glitch: animación de opacidad continua con animation-tick().

    Al terminar, transición a la pantalla principal.

7.2 Pantalla principal

    Fondo crema muy claro (#fdf6f0).

    Título "Fragolina" en #2d2d2d, font-weight: 700.

    Selector de comidas: 1 a 7, con botones segmentados (44x44 px).

    Botón principal: "Añadir comida", height: 48px, primary: true.

    Espaciado: padding: 40px, spacing: 24px.

    Estilo: moderno, intuitivo, con jerarquía tipográfica clara.

#8. Roadmap inmediato

1. ✅ Splash screen con glitch retrofuture (completado)
2. ✅ Pantalla principal con cards de comidas y Configuración (completado)
3. ⏳ Persistencia de AppState en filesDir (JSON o SQLite)
4. ⏳ Fecha en pantalla principal
5. ⏳ Objetivos de macros en Configuración
6. ⏳ Botón "+" con entrada manual + SQLite
7. ⏳ Catálogo de alimentos (Open Food Facts empaquetado)
8. ⏳ README con screenshots + GitHub Release del APK


#9. Prohibiciones

    ❌ Dependencias de red.

    ❌ SDKs de analytics, ads, crash reporting.

    ❌ WebView para la UI.

    ❌ Lógica de negocio en lib.rs o en .slint.

    ❌ unwrap() en producción.

    ❌ Comentarios sin formato //MAYUSCULAS//.

    ❌ Cambiar versiones de crates sin verificar en crates.io.

    ❌ Commitear target/, *.apk, *.jks, *.so.

# 10. Cómo debe trabajar un agente

    Leer AGENTS.md (este archivo) completo.

    Leer SKILLS.md completo.

    Verificar el estado actual con git log --oneline y git status.

    Si el estado no coincide con la sección 3, actualizar este documento antes de continuar.

    Implementar cambios siguiendo SKILLS.md.

    Verificar con cargo fmt, cargo clippy, cargo test, cargo apk2 build.

    Actualizar la sección 3 (Estado actual) tras cada avance significativo.

    Hacer commit con mensaje descriptivo en presente.
