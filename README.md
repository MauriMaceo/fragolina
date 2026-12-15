<div align="center">

<img src="ui/assets/strawberry.svg" width="128" alt="Logo de Fragolina: una fresa estilo sticker">

# Fragolina

**Diario de alimentos y macros para Android. 100 % offline.**

Sin cuentas, sin anuncios, sin telemetría y sin dependencias de red.

</div>

---

## Qué es

Fragolina registra lo que comes y calcula tus macros del día. Está pensada para
usarse en el súper, en la cocina o en la calle: abre, anota, cierra. Nada sale
del teléfono.

Está escrita íntegramente en Rust con [Slint](https://slint.dev) para la interfaz
y SQLite para los datos. No hay WebView, no hay JavaScript y no hay SDKs de
terceros.

## Filosofía

Estas cuatro reglas no se negocian:

1. **100 % offline.** La app no abre un socket. No hay cuentas, ni sincronización,
   ni telemetría.
2. **Cero anuncios.** Ningún SDK publicitario, de analytics o de crash reporting.
3. **Ligera.** El APK pesa ~9 MB y el objetivo es no pasar de 10 MB.
4. **Rust puro.** Interfaz, lógica y datos en un solo lenguaje.

## Estado actual

| Área | Estado |
|---|---|
| Splash con logo propio | ✅ |
| Ícono de launcher (legacy + adaptativo) | ✅ |
| Interfaz retro glitch (paleta neón, tipografía pixel, scanlines) | ✅ |
| Pantalla principal con fecha larga y resumen del día | ✅ |
| Cards de comida (1–7 comidas, nombres editables) | ✅ |
| Barras de macros con progreso hacia metas | ✅ |
| Perfil de usuario y metas personalizadas (Mifflin-St Jeor) | ✅ |
| Detalle de comida con lista de alimentos | ✅ |
| Motor de reglas OMS/FAO (feedback por comida y por día) | ✅ |
| Catálogo de 523 alimentos con búsqueda predictiva y recientes | ✅ |
| Tres tipos de porción (gramos, unidad, tamaño) y 159 variantes | ✅ |
| Vista previa en vivo de la porción y validación inline | ✅ |
| Cocina regional mexicana por pieza (moles, gorditas, empanadas, tamales) | ✅ |
| Micronutrientes por 100 g (vitaminas y minerales) | ✅ |
| Pantalla de fuentes con licencia y conteo por origen de datos | ✅ |
| Macros fijados por el catálogo: el usuario solo ajusta la porción | ✅ |
| Calendario de días pasados y resumen de solo lectura | ✅ |
| Persistencia inmediata en SQLite | ✅ |
| Parser determinista FTS5 | ⏳ |
| Importación de un volcado con licencia libre (USDA / Open Food Facts) | ⏳ |
| Capturas y primer release público | ⏳ |

## Stack

| Pieza | Tecnología |
|---|---|
| Lenguaje | Rust (edition 2024) |
| Interfaz | Slint 1.18 |
| Base de datos | SQLite vía `rusqlite` (feature `bundled`) |
| Empaquetado | `cargo-apk2` 1.5 |
| Target | `aarch64-linux-android` |
| Android mínimo | API 26 (Android 8.0) |
| Android objetivo | API 35 |

## Compilar

### Requisitos

- Rust estable con soporte de edition 2024 (1.85 o superior).
- Android SDK 35 y NDK 27.
- `cargo-apk2` instalado: `cargo install cargo-apk2 --version 1.5.0`.
- El target de Rust: `rustup target add aarch64-linux-android`.

### 1. Ajustar las rutas del NDK

`.cargo/config.toml` apunta a una instalación concreta del SDK. Cambia las tres
rutas (`ANDROID_NDK_ROOT`, `ANDROID_HOME` y el `linker`) para que coincidan con
la tuya:

```toml
[env]
ANDROID_NDK_ROOT = "/ruta/a/Android/Sdk/ndk/27.2.12479018"
ANDROID_HOME = "/ruta/a/Android/Sdk"

[target.aarch64-linux-android]
linker = "/ruta/a/Android/Sdk/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang"
```

### 2. Configurar la firma

Las credenciales del keystore **no están en el repositorio** y no deben estarlo.
`cargo-apk2` las lee de dos variables de entorno; el script de build las carga
desde un archivo privado:

```bash
mkdir -p ~/.config/fragolina
cat > ~/.config/fragolina/signing.env <<'EOF'
export CARGO_APK_RELEASE_KEYSTORE="$HOME/.android/mi-keystore.jks"
export CARGO_APK_RELEASE_KEYSTORE_PASSWORD="mi-contraseña"
EOF
chmod 600 ~/.config/fragolina/signing.env
```

Si todavía no tienes un keystore:

```bash
keytool -genkeypair -v \
  -keystore ~/.android/fragolina-release.jks \
  -alias fragolina -keyalg RSA -keysize 2048 -validity 10000
```

### 3. Compilar el APK

```bash
./scripts/build-release.sh
```

El resultado queda en `target/release/apk/fragolina.apk`. Para instalarlo:

```bash
adb install -r target/release/apk/fragolina.apk
```

> Los builds de depuración (`cargo apk2 run`) usan el keystore de depuración del
> NDK y no necesitan este paso.

### Verificación

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
apksigner verify target/release/apk/fragolina.apk
```

`cargo test` necesita `fontconfig` en el host:

```bash
PKG_CONFIG_PATH=$PWD/target/fontconfig/lib/pkgconfig cargo test
```

## Estructura

```text
fragolina/
├── Cargo.toml            # Dependencias y configuración Android
├── build.rs              # Compila la interfaz Slint
├── .cargo/config.toml    # Linker y entorno del NDK
├── scripts/
│   └── build-release.sh  # Build firmado con credenciales externas
├── res/                  # Recursos Android (ícono del launcher)
├── examples/
│   └── preview.rs        # Render headless de la UI (sin emulador)
├── src/
│   ├── lib.rs            # Punto de entrada de Android
│   ├── domain/           # Estado, perfiles, metas, fechas y reglas OMS/FAO
│   ├── data/             # SQLite, repositorios, catálogo y semilla
│   └── ui/               # Puente entre Slint y el dominio
└── ui/
    ├── main.slint        # Ventana, diálogos y transiciones
    ├── theme.slint       # Paleta retro glitch (morado nocturno + neón)
    ├── models.slint      # Structs compartidos
    ├── screens/          # Splash, principal, calendario, detalle, ajustes
    ├── components/       # Cards, barras, buscador, scrollbar, diálogos
    ├── assets/           # Logo de la fresa (SVG)
    └── fonts/            # Press Start 2P (SIL Open Font License)
```

`examples/preview.rs` dibuja la interfaz real con el renderer software de Slint,
sin emulador ni servidor gráfico. Sirve para revisar cambios visuales:

```bash
cargo run --example preview -- main 412 892 salida.ppm --demo
```

## Datos y licencias

- **Valores nutricionales:** el catálogo semilla parte de
  [BEDCA](https://www.bedca.net) (Base de Datos Española de Composición de
  Alimentos) y de la base pública del
  [USDA FoodData Central](https://fdc.nal.usda.gov), con valores redondeados.
  La sustitución por una base con licencia explícitamente libre y orientada al
  mercado mexicano es el siguiente paso del proyecto.
- **Tipografía:** Press Start 2P, distribuida bajo SIL Open Font License
  (`ui/fonts/OFL.txt`).
- **Logo:** dibujado para el proyecto.
- **Sin dependencias de red:** la app no consulta ningún servicio en tiempo de
  ejecución.

## Roadmap

La hoja de ruta completa, con hitos, criterios de cierre y convención de commits,
vive en [`LEVELUP.md`](LEVELUP.md). Resumen:

1. ✅ Fundaciones (app, SQLite, feedback, metas)
2. ✅ Catálogo y búsqueda (523 alimentos, recientes, porciones)
3. ✅ Datos y confianza (pantalla de fuentes y micronutrientes)
4. ⏳ Catálogo masivo (USDA / Open Food Facts, importación offline)
5. ⏳ Búsqueda inteligente (alias mexicanos y FTS5)
6. ⏳ Micronutrientes completos
7. ⏳ Primer release público del APK

## Licencia

Por ahora el proyecto **no tiene licencia**: todos los derechos están reservados
(ver `LICENSE`). Esto puede cambiar más adelante; si cambia, quedará reflejado en
ese archivo y en el historial de git.

Los recursos de terceros conservan sus propias licencias: la tipografía Press
Start 2P es SIL OFL 1.1 y las dependencias de Rust mantienen las suyas.

---

Hecho con cariño y sin prisa. 🍓
