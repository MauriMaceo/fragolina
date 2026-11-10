# SKILLS.md — Buenas prácticas de Rust y Slint para Fragolina

Este documento define las convenciones obligatorias de código. OpenCode debe leerlo antes de generar o modificar cualquier archivo.

---

## 1. Estilo de comentarios (obligatorio)

Todos los comentarios en Rust, Slint, TOML y scripts deben seguir el formato:

```rust
//MAYUSCULAS// DESCRIPCIÓN BREVE EN MAYÚSCULAS //

Reglas:

    Siempre en MAYÚSCULAS.

    Entre // y // con un espacio después de la primera barra doble.

    Una sola línea. Si se necesita más contexto, usar varias líneas consecutivas con el mismo formato.

    No usar /// (doc comments) para comentarios internos; reservar /// solo para documentación pública de API.

Ejemplos válidos:
rust

//MAYUSCULAS// ABRE CONEXIÓN A SQLITE EN MODO WAL //
let conn = Connection::open("fragolina.db")?;

//MAYUSCULAS// VALIDA QUE EL NÚMERO DE COMIDAS ESTÉ ENTRE 1 Y 7 //
if meals < 1 || meals > 7 { return Err(Error::InvalidMeals); }

Ejemplo inválido:
rust

// abre conexión
let conn = Connection::open("fragolina.db")?;

2. Rust
2.1 Formato y lints

    cargo fmt antes de cada commit. El CI falla si cargo fmt --check no pasa.

    cargo clippy -- -D warnings. Cualquier warning es error.

    No usar #[allow(...)] sin un comentario //MAYUSCULAS// JUSTIFICACIÓN: ... // que explique por qué.

2.2 Manejo de errores

    Nunca unwrap() ni expect() en código de producción (solo en tests).

    Usar ? y un tipo de error propio con thiserror.

    Definir errores por capa: DomainError, DataError, UiError.

2.3 Arquitectura de capas
text

src/
├── lib.rs              # Entry point (mínimo)
├── domain/             # Lógica pura, sin Slint ni rusqlite
├── data/               # Implementación SQLite
└── ui/                 # Puente Slint ↔ dominio

    domain/ no importa slint ni rusqlite.

    data/ no importa slint.

    ui/ es la única capa que conoce Slint.

2.4 Nombres

    snake_case para funciones, variables y módulos.

    PascalCase para structs, enums y traits.

    SCREAMING_SNAKE_CASE para constantes.

    Nombres descriptivos; evitar x, tmp, data.

2.5 Tests

    Tests unitarios en el mismo archivo con #[cfg(test)] mod tests.

    Tests de integración en tests/.

    cargo test debe pasar antes de commit.

3. Slint
3.1 Estructura de archivos
text

ui/
├── main.slint          # Ventana principal y transiciones
├── screens/
│   ├── splash.slint
│   └── main_screen.slint
└── components/         # Componentes reutilizables

3.2 Imports

    Importar explícitamente solo los widgets usados:
    slint

    import { Button, VerticalBox } from "std-widgets.slint";

    Text, Rectangle, VerticalLayout, HorizontalLayout no requieren import.

3.3 Layout y centrado

    Para centrar contenido en una ventana: VerticalLayout { alignment: center; }.

    Para centrar texto: horizontal-alignment: center; y vertical-alignment: center;.

    Evitar posiciones absolutas (x, y) salvo en animaciones.

3.4 Estados y animaciones

    Preferir states y transitions sobre callbacks manuales para cambios de UI.

    Usar animate en propiedades numéricas y de color.

    Para animaciones continuas, usar animation-tick() dentro de una expresión.

    Detener Timer con running: false cuando no se necesite.

3.5 Rendimiento

    No recrear modelos VecModel en cada tick.

    Evitar for dentro de Path; usar hijos fijos.

    No usar debug() en producción; solo durante desarrollo.

3.6 Comentarios

    Mismo formato que Rust: //MAYUSCULAS// DESCRIPCIÓN //.

4. TOML (Cargo.toml, .cargo/config.toml)

    Un solo bloque [package].

    Comentarios con # en MAYÚSCULAS:
    toml

    # MAYUSCULAS: CONFIGURACIÓN DE FIRMA RELEASE
    [package.metadata.android.signing.release]

    No duplicar secciones. Verificar con grep -c "^\[package\]" tras editar.

5. Git

    Commits en presente, descriptivos:

        Agrego pantalla de selección de comidas

        Corrijo centrado del título en splash

    Un commit = un cambio lógico.

    No commitear target/, *.apk, *.jks, *.so.

    Sí commitear Cargo.lock (es una app, no una librería).

6. Prohibiciones

    ❌ Dependencias de red (reqwest, hyper, tokio con features de red).

    ❌ SDKs de analytics, ads, crash reporting.

    ❌ WebView para la UI.

    ❌ Lógica de negocio en lib.rs o en .slint.

    ❌ unwrap() en producción.

    ❌ Comentarios sin el formato //MAYUSCULAS//.

    ❌ Cambiar versiones de crates sin verificar en crates.io.

7. Checklist antes de cada commit
bash

cargo fmt
cargo clippy -- -D warnings
cargo test
cargo apk2 build --target aarch64-linux-android --release

Si los cuatro pasan, el commit es válido.
