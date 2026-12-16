# SKILLS.md — Buenas prácticas de Rust y Slint para Fragolina

Este documento define las convenciones obligatorias de código. OpenCode debe leerlo antes de generar o modificar cualquier archivo.

**Mapa:** comentarios · Rust · Slint · TOML · Git · prohibiciones · checklist ·
lecciones de Slint · datos y recetas.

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

---

## 8. Lecciones aprendidas de Slint (obligatorio leer antes de tocar UI)

### 8.1 `HorizontalLayout` con spacing fijo requiere `alignment: start`
Por defecto, `HorizontalLayout` tiene `alignment: stretch`, que reparte el espacio sobrante entre los ítems. Si se declara `spacing: 2px` pero los ítems no tienen stretch, el spacing real es `2px + espacio_sobrante / num_ítems`. Para spacing fijo real, SIEMPRE poner `alignment: start`.

### 8.2 `visible: false` dentro de `for` no elimina la celda
En Slint 1.18.1, `visible: false` oculta el elemento pero deja su celda en el layout, ocupando altura y spacing. Para filtrar ítems, iterar solo los visibles (`for i in root.visibles : Element { ... modelo[i] ... }`) o pre-filtrar el modelo en Rust. El `if` a nivel de elemento elimina la celda, pero NO se puede anidar `for … : if … : Element` (el parser exige un elemento tras `for … :`).

### 8.3 Pre-filtrar en Rust para layouts complejos
Si un `for` filtra por índice y el layout padre tiene múltiples celdas, pre-filtrar el modelo en Rust (como `MealRow.entries` y `MealRow.messages`). Es más robusto y testeable.

### 8.4 Un componente, un estilo
Si el mismo tipo de UI aparece en dos pantallas (feedback, cards, botones), extraer un componente único. Mantener dos copias garantiza que se desincronicen.

### 8.5 Tests para lógica de UI crítica
`fill_ratio`, cálculo de totales, filtrado de mensajes: siempre con tests. El bug de huecos invisibles podría haber pasado tests de Rust pero no tests visuales; por eso conviene testear la lógica pura y verificar visualmente lo demás.

### 8.6 Scrollbar custom
`ScrollView` en Slint 1.18.1 no expone propiedades para personalizar la scrollbar (radio, color, ancho): la barra nativa es privada del estilo. Para estética propia, usar `StyledScrollView` (`ui/components/styled_scrollbar.slint`), que envuelve el `ScrollView` nativo con ambas políticas en `always-off` y dibuja una barra custom superpuesta. Aplicar SIEMPRE `StyledScrollView`, nunca `ScrollView` directo.

Notas de implementación del componente:
- `@children` solo puede aparecer una vez por componente: va únicamente dentro del `ScrollView` interno.
- Los `Timer` se identifican con `nombre := Timer { ... }`; `id: nombre;` no compila.
- El `TouchArea` de arrastre cubre todo el track (20px de ancho): dentro de sus límites recibe los movimientos con el botón pulsado; fuera de ellos deja de recibirlos.
- El signo del arrastre es `start-content - delta * (maximum / (track - handle))`: restar, porque `content-y` es negativo y arrastrar hacia abajo debe aumentar `-content-y`.

### 8.7 Búsqueda: debounce y lista acotada
Nunca se reconstruye una lista larga en cada tecla. El buscador usa un `Timer`
de 180 ms que lanza la consulta cuando el usuario deja de escribir y la lista se
recorta a 60 filas con un pie "Mostrando 60 de N". Medido en release: abrir el
diálogo pasó de ~437 ms a ~3 ms y filtrar tarda menos de 1 ms. Si algún día hace
falta mostrar cientos de filas, usar `ListView` (virtualizado), no un `for`
dentro de `ScrollView`.

---

## 9. Datos y recetas (obligatorio antes de tocar el catálogo)

La procedencia completa y la metodología viven en [`DATA.md`](DATA.md). Estas
son las reglas de código que no se pueden saltar. **El catálogo y el recetario
están cerrados:** se aplican al mantener lo existente, no para ampliarlo.

### 9.1 Ningún macro se teclea en la interfaz
El usuario solo ajusta la porción. Todo valor nutricional sale de `foods` o de
una receta calculada en `src/data/recipes.rs`.

### 9.2 Los ingredientes vienen de USDA o BEDCA
Todo ingrediente de una receta debe existir en el catálogo con
`source = 'USDA'` o `source = 'BEDCA'`. Si alguna vez se corrige una receta y
falta un ingrediente, se añade en una semilla SQL nueva con su FDC ID
documentado en `DATA.md`. No se añaden recetas nuevas.

### 9.3 Una receta es ingredientes + gramos
```rust
Recipe {
    name: "Picadillo",
    category: "Mexicanos",
    portions: 4.0,
    served_grams: 960.0,
    ingredients: &[Ingredient { name: "Carne molida 90% magra", grams: 500.0 }],
}
```
Los macros, el sodio, la fibra y los micronutrientes se suman al migrar. Una
receta nunca lleva `calories` escrita a mano.

### 9.4 Cobertura completa o nada
Un nutriente de receta solo se publica si **todos** los ingredientes tienen dato
para ese nutriente (`Totals::coverage`). Si falta uno, se omite. Hay un test que
lo impide.

### 9.5 Nunca una receta como ingrediente de otra
El test `todos_los_ingredientes_existen` falla si un ingrediente tiene
`source = 'receta'`. Dos recetas con el mismo nombre producen una fila
sobrescrita y macros sin sentido.

### 9.6 Cambios de datos siempre con tests
- `cargo test recipes` valida ingredientes, porciones, rangos de cocina,
  cobertura y idempotencia.
- `cargo test` completo debe quedar en verde antes del commit.
- Revisar la ficha con el render headless:
  `PREVIEW_PICK="Nombre" cargo run --example preview -- search 412 892 salida.ppm --demo`.
