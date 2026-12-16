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

Estas cinco reglas no se negocian:

1. **100 % offline.** La app no abre un socket. No hay cuentas, ni sincronización,
   ni telemetría.
2. **Cero anuncios.** Ningún SDK publicitario, de analytics o de crash reporting.
3. **Ligera.** El APK ronda los 9,4 MB y el objetivo es no pasar de 10 MB.
4. **Rust puro.** Interfaz, lógica y datos en un solo lenguaje.
5. **Alcance cerrado.** Fragolina ya hace lo que tiene que hacer. No se añaden
   recetas ni funciones nuevas: solo se corrigen fallos y se mantiene lo que hay.

## Documentación

| Documento | Para qué sirve |
|---|---|
| [`AGENTS.md`](AGENTS.md) | Contexto operativo: stack, estado, estructura, trampas y protocolo de trabajo |
| [`LEVELUP.md`](LEVELUP.md) | Hoja de ruta: hitos, criterios de cierre, versiones y convención de commits |
| [`DATA.md`](DATA.md) | Procedencia de los datos, recetas calculadas y reglas de calidad |
| [`SKILLS.md`](SKILLS.md) | Convenciones de código Rust y Slint |
| [`UX-UI.md`](UX-UI.md) | Paleta, tipografía, componentes y gotchas visuales |

## Estado actual

| Área | Estado |
|---|---|
| Splash con logo propio y glitch RGB | ✅ |
| Ícono de launcher (legacy + adaptativo) | ✅ |
| Tema **Morado elegante** en toda la app | ✅ |
| Pantalla principal con fecha larga y resumen del día | ✅ |
| Cards de comida (1–7 comidas, nombres editables) | ✅ |
| Barras de macros con progreso hacia metas | ✅ |
| Perfil de usuario y metas personalizadas (Mifflin-St Jeor) | ✅ |
| Detalle de comida con lista de alimentos | ✅ |
| Motor de reglas OMS/FAO (feedback por comida y por día) | ✅ |
| Catálogo de 529 alimentos con búsqueda predictiva y recientes | ✅ |
| Buscador fluido: espera a que dejes de escribir y limita la lista a 60 resultados | ✅ |
| Tres tipos de porción y variantes de tamaño | ✅ |
| Vista previa en vivo de la porción y validación inline | ✅ |
| Cocina regional mexicana por pieza (moles, gorditas, empanadas, tamales) | ✅ |
| Recetas calculadas con ingredientes trazables (picadillo, milanesa, pollo a la poblana) | ✅ |
| Micronutrientes por 100 g (vitaminas y minerales) | ✅ |
| Pantalla de fuentes con licencia y conteo por origen de datos | ✅ |
| Macros fijados por el catálogo: el usuario solo ajusta la porción | ✅ |
| Calendario de días pasados y resumen de solo lectura | ✅ |
| Persistencia inmediata en SQLite | ✅ |
| APK firmado descargable desde GitHub Releases (serie `0.x`) | ✅ |
| Verificación visual en dispositivo (cards, persistencia, feedback) | ⏳ |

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
cargo clippy --all-targets -- -D warnings
PKG_CONFIG_PATH=$PWD/target/fontconfig/lib/pkgconfig cargo test
apksigner verify target/release/apk/fragolina.apk
```

`cargo test` necesita `fontconfig` en el host.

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
├── AGENTS.md             # Contexto operativo para agentes
├── LEVELUP.md            # Hoja de ruta e hitos
├── DATA.md               # Procedencia de datos y recetas
├── SKILLS.md             # Convenciones de código
├── UX-UI.md              # Convenciones visuales
├── src/
│   ├── lib.rs            # Punto de entrada de Android
│   ├── domain/           # Estado, perfiles, metas, fechas y reglas OMS/FAO
│   ├── data/             # SQLite, catálogo, recetas y semillas
│   └── ui/               # Puente entre Slint y el dominio
├── ui/
│   ├── main.slint        # Ventana, diálogos y transiciones
│   ├── theme.slint       # Paleta Morado elegante
│   ├── models.slint      # Structs compartidos
│   ├── screens/          # Splash, principal, calendario, detalle, fuentes, ajustes
│   ├── components/       # Cards, barras, buscador, scrollbar, diálogos
│   ├── assets/           # Logo de la fresa (SVG)
│   └── fonts/            # Press Start 2P (SIL Open Font License)
```

`examples/preview.rs` dibuja la interfaz real con el renderer software de Slint,
sin emulador ni servidor gráfico. Sirve para revisar cambios visuales:

```bash
cargo run --example preview -- main 412 892 salida.ppm --demo
```

## Datos y licencias

- **Valores nutricionales:** USDA FoodData Central (dominio público, CC0) y
  BEDCA (uso libre citando la fuente). Los platillos con receta desglosada se
  calculan sumando esos ingredientes; el resto se marca como estimación.
- **Metodología completa:** [`DATA.md`](DATA.md).
- **Tipografía:** Press Start 2P, SIL Open Font License (`ui/fonts/OFL.txt`).
- **Logo:** dibujado para el proyecto.
- **Sin dependencias de red:** la app no consulta ningún servicio en tiempo de
  ejecución.

## Roadmap

La hoja de ruta completa vive en [`LEVELUP.md`](LEVELUP.md). Resumen:

1. ✅ Fundaciones (app, SQLite, feedback, metas)
2. ✅ Catálogo y búsqueda (529 alimentos, recientes, porciones)
3. ✅ Datos y confianza (pantalla de fuentes y micronutrientes)
4. ✅ Catálogo y recetas trazables (tres recetas calculadas)

**El alcance está cerrado.** No hay hitos de crecimiento pendientes: no se
añadirán más recetas, más alimentos ni funciones nuevas. El proyecto se mantiene
con correcciones y mantenimiento de lo que ya existe.

## Licencia

Por ahora el proyecto **no tiene licencia**: todos los derechos están reservados
(ver `LICENSE`). Esto puede cambiar más adelante; si cambia, quedará reflejado en
ese archivo y en el historial de git.

Los recursos de terceros conservan sus propias licencias: la tipografía Press
Start 2P es SIL OFL 1.1 y las dependencias de Rust mantienen las suyas.

---

Hecho con cariño y sin prisa. 🍓
