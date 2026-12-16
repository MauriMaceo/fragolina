# UX-UI.md — Convenciones visuales y de interacción de Fragolina

**Mapa:** Filosofía · Paleta · Tipografía · Espaciado · Componentes ·
Layout y gotchas de Slint · Perfil y metas · Render de revisión · Qué funciona ·
Qué evitar.

## Filosofía
- **Morado elegante**: fondo lavanda, cards blancas y acento morado. Serio y
  legible, sin ruido.
- Jerarquía por tamaño y peso tipográfico, no por sombras ni bordes gruesos.
- La única pieza "glitch" es el splash de arranque; el resto de la app es sobrio.
- Espaciado generoso pero no excesivo; esquinas suaves y sombras muy sutiles.

## Paleta

Fuente única de verdad: `ui/theme.slint` (global `Palette`). Ningún color suelto
fuera de ese archivo, salvo los del logo y del splash.

| Rol | Color | Uso |
|---|---|---|
| Fondo app | `#ede4f5` | Fondo general lavanda |
| Card | `#ffffff` | Cards de comida, resumen, feedback, modales |
| Texto primario | `#2d2d2d` | Títulos y valores |
| Texto secundario | `#666666` | Labels, detalles |
| Acento | `#7c5cbf` | Acción principal, barras, selección |
| Acento suave | `#d9cceb` | Bordes de cards, campos y botones |
| Acento deshabilitado | `#c9b8e6` | Botones y estados deshabilitados |
| Success | `#7cc576` | Feedback bueno y barras al 100 % |
| Warning | `#7c5cbf` | Feedback de aviso |
| Danger | `#b23a48` | Borrar y errores |
| Danger suave | `#fdecee` | Fondo del botón de borrar |
| Neutral | `#6b6b6b` | Feedback neutro |
| Sobre acento | `#ffffff` | Texto sobre morado |
| Radio card | `16px` | Cards, modales, tarjetas |
| Radio control | `12px` | Botones, filas internas |
| Radio campo | `8px` | Campos de texto |

Reglas de color:
- Las sombras son **muy sutiles**: `#00000008` con blur 4 px y offset-y 2 px.
- Los bordes visibles son de **1 px** `accent-soft`; no aportan jerarquía por sí
  solos.
- El morado es el único acento de la app; el splash usa su propia paleta neón.

## Tipografía
- Texto normal del sistema (sans-serif). La app no importa fuentes fuera del
  splash.
- Títulos de pantalla: 20 px / 700.
- Títulos de card: 16 px / 600.
- Cuerpo y filas: 14–15 px.
- Detalles y macros: 11–12 px.
- Monoespaciada solo en el subtítulo del splash.
- **Press Start 2P** (OFL, en `ui/fonts/`) se embebe únicamente para el título del
  splash, a 24 px.

## Espaciado
- Padding de pantalla: 16 px horizontal.
- Separación entre cards: 12 px.
- Padding interior de card: 12–16 px.
- Safe area top/bottom respetada en todas las pantallas:
  `padding-top: max(16px, safe-area-top)`.

## Componentes

### Logo (`ui/assets/strawberry.svg`)
- Fresa **estilo sticker** vectorizada desde `logo/LOGO.jpeg`: silueta acorazonada
  con dos lóbulos redondeados (nalgas) y una grieta central en Y que se nota
  incluso a 96 px. Graciosa y reconocible, sin caer en lo obsceno.
- La grieta baja desde arriba y se abre en dos ramas en el centro; el cuerpo se
  parte en una nalga grande y otra más alta, con brillos suaves y sombra interior.
- Plano y de trazo grueso: cuerpo `#f9464f`, contorno `#17151f`, semillas
  amarillas `#ffd23f` con brillo y contorno negro.
- 10 semillas, 5 hojas verdes `#8ee06a` con nervaduras y tallo curvado.
- Fondo transparente (el JPG original tiene fondo blanco). Se usa a 96 px en el
  splash y como origen del icono del launcher.
- Los entregables con nombre `LOGO.svg` / `LOGO.png` viven en `logo/` junto al
  `LOGO.jpeg` original (carpeta local, no versionada por ahora).

### SplashScreen
- Fondo negro puro `#000000`, timer de 3 s y transición limpia.
- Logo a 96×96 px centrado.
- Título "Fragolina" en Press Start 2P 24 px `#00ff88` con **glitch RGB**:
  canales cian `#00e5ff` y magenta `#ff2e88` al 85 % desplazados ±1–3 px, más un
  halo verde al 30 % detrás.
- El desplazamiento cambia cada 110 ms con un `Timer` y un patrón que casi
  siempre vale 0 (`[0, 0, 0, 2, 0, -1, 0, 0, 3, 0, -2, 0]`): se nota el glitch,
  no distrae.
- Líneas CRT `Scanlines` (40 líneas, `#ffffff06`) solo sobre el splash.
- Subtítulo "Tu diario de macros" en monospace 14 px blanco.

### Overlay CRT (`Scanlines`)
- Componente `ui/components/scanlines.slint`, 40 líneas de 1 px al 2 % de blanco.
- Se dibuja **solo en el splash**, encima del logo y del título.
- No intercepta toques: es puramente decorativo.

### Resumen del día (MainScreen)
- Card blanca `bg-card` con radio 16 px y sombra `#00000014` (blur 10, offset-y 3).
- Ocupa todo el ancho hasta el margen derecho (16 px), porque no tiene scroll.
- Deja **20 px** con lo siguiente: 8 px más que los 12 px entre comidas.

### Card de comida (MainScreen)
- Dos tamaños SOLO: vacía (72 px) y con alimentos (140 px).
- Vacía: nombre + "Sin alimentos" en cursiva + "Editar ›".
- Con alimentos: nombre + máx. 3 alimentos + "+N más" si aplica.
- **Secundaria**: fondo `bg-card-muted` (`#faf7fd`), radio 16 px y la misma
  sombra suave que el resumen; solo el tono la distingue.
- Misma X que el resumen (16 px), pero 32 px más angosta: deja libre el gutter
  de 24 + 8 px del scroll a la derecha.
- Alimentos con prefijo "- " y texto elidido; toda la card es tocable (navega al
  detalle).

### Barra de macros (`macro_bar.slint`)
- Etiqueta a la izquierda (64 px fijos, 14 px `text-secondary`), barra central de
  6 px con radio 3 px sobre `accent-soft` y valor a la derecha (108 px, 12 px).
- El relleno es continuo en `accent` y cambia a `success` al llegar al 100 %.
- `ratio = fill_ratio(valor, meta)` con clamp 0..1; la meta sale del perfil
  (Mifflin-St Jeor + actividad + objetivo).

### Box de feedback (MainScreen y MealDetailScreen)
- Componente único `feedback_list.slint`.
- Fondo `bg-card`, radio 12 px, padding 12 px, spacing 4 px y borde izquierdo de
  3 px del color del nivel.
- Iconos: ✓ (Good), ⚠ (Warning), • (Neutral).
- Título 13 px / 600 con el color del nivel; detalle 11 px `text-secondary`.
- Sin tope de altura ni scroll interno: 0 mensajes no se renderiza y la altura
  crece con el contenido (`vertical-stretch: 0`).
- En MainScreen vive en su propia card, separada del resumen del día.

### Header de MainScreen
- `[spacer 88px] [fecha larga + saludo opcional] [📅] [⚙]`, 56/64 px de alto.
  La fresa no aparece en el header.
- El spacer izquierdo mide 88 px para igualar el bloque derecho (calendario 40 +
  8 + engranaje 40): la fecha queda en el centro real de la pantalla.
- Fecha completa: "Sábado 14 de noviembre de 2026", `wrap: word-wrap`.
- El icono de calendario se dibuja con `Rectangle`s, sin emoji. El engranaje sí
  es un glifo.
- No hay flechas prev/next ni tira semanal: el historial vive en CalendarScreen.
- El resumen llega al margen derecho (16 px) porque no scrollea; el feedback y
  las comidas dejan libre el gutter y comparten la X izquierda con el resumen.
  La cabecera ocupa todo el ancho.

### Icono de launcher
- SVG fuente `ui/assets/strawberry.svg` (el mismo arte del splash).
- Legacy: `res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/ic_launcher.png` a
  48/72/96/144/192 px sobre fondo redondeado `#ede4f5` (radio 22 %).
- Adaptativo (API 26+): `res/mipmap-anydpi-v26/ic_launcher.xml` con `foreground`
  = `ic_launcher_foreground.png` (108/162/216/324/432 px, fresa centrada sobre
  transparencia, escalada para que su punto más lejano quepa en el círculo seguro
  de 66 dp) y `background` = `@color/ic_launcher_background` (`#ede4f5` en
  `res/values/colors.xml`).
- PNG generados con `LANCZOS` desde un render de 1024 px, en paleta de 64 colores
  (~100 KB en total).
- Metadatos en `Cargo.toml`: `resources = "res"` en `[package.metadata.android]`
  e `icon = "@mipmap/ic_launcher"` en `[package.metadata.android.application]`.

### CalendarScreen
- Header de 56 px: botón de volver circular de 40 px (radio 20 px, borde 1 px
  `accent-soft`) y título "Calendario" 20 px / 700.
- Lista vertical en `StyledScrollView`: una card por día, del más reciente (ayer)
  al más antiguo.
- Rango: desde `install_date` hasta ayer; techo de los últimos 90 días.
- Card: radio 16 px, fondo `bg-card`, sombra sutil, 88 px sin registros / 96 px
  con registros.
- Línea 1: "Vie 14 nov" (`text-primary`, 16 px, 600).
- Línea 2: "1,240 kcal · 75 P · 90 C · 45 G" o "Sin registros"
  (`text-secondary`, 14 px).
- Línea 3, solo con registros: "3 comidas · 8 alimentos" (`text-secondary`, 12 px).
- Toda la card es tocable y abre DaySummaryScreen; los días vacíos también.
- Instalación de hoy: estado vacío "Aún no hay días anteriores" en una card de
  104 px de alto (no se come la pantalla).

### DaySummaryScreen
- Header `← Vie 14 nov` de 56 px, sin ⚙️.
- Card de totales con cifra a 24 px / 700 y macros en vertical, sin barras de
  progreso.
- Una card read-only por comida con al menos una entry: nombre, alimentos y
  totales "320 kcal · 18 P · 30 C · 12 G".
- Las comidas vacías se ocultan; las inactivas se conservan con su nombre.
- Las cards no se estiran: el `VerticalLayout` usa `alignment: start`.
- Sin feedback nutricional y sin botones de editar/añadir/eliminar.
- Día sin entries: "Sin registros para este día" en una card de 104 px.
- Volver regresa a CalendarScreen, no a MainScreen.

### SourcesScreen (fuentes de datos)
- Pantalla de solo lectura que se abre encima de Configuración, sin animación de
  fondo: fondo `bg-app` y cabecera con el mismo botón "←" de las demás pantallas.
- Primera tarjeta: compromiso de privacidad ("Sin conexión y sin cuentas").
- Una tarjeta por fuente con nombre, conteo real a la derecha, licencia en
  `accent` y descripción en `text-secondary`.
- Una tarjeta de **platillos estimados** aclara que son orientativos y que no
  tienen receta desglosada.
- Cierra con una tarjeta explicativa sobre cómo leer los platillos y un pie con
  versión, tamaño del catálogo y modo sin conexión.

### Fila de alimento (MealDetailScreen)
- Nombre del alimento + macros "P: 18g  C: 30g  G: 12g".
- Fondo `bg-card`, radio 12 px, padding 12 px.
- Botones tipo píldora (radio 20 px): "Editar" con borde `accent-soft` y `−` en
  `danger-soft` con texto `danger`.
- Área táctil mínima de 36 px de alto.
- Botón flotante "+" circular de 56 px en `accent`, abajo a la derecha y con
  safe-area-bottom.

### Resultados de búsqueda (FoodSearchDialog)
- Cada alimento ocupa 56 px fijos; no usa `ListView`.
- La consulta se lanza **180 ms después de la última tecla** (debounce). Así el
  teclado nunca compite con el re-render de la lista.
- El campo lee el **texto efectivo**: `text` (confirmado) **más `preedit-text`**
  (lo que el teclado está componiendo). Muchos teclados de Android no confirman
  la palabra hasta el espacio, así que filtrar solo por `text` dejaría la lista
  sin cambios. Un `focus-guard` de 250 ms consulta si el texto efectivo cambió
  y vuelve a pedir el foco si Android lo soltó; el reintento de foco solo actúa
  con el campo vacío para no cortar la composición.
- La lista se recorta a **60 filas** y el pie indica "Mostrando 60 de N. Escribe
  para afinar." cuando hay más coincidencias. Evita crear cientos de ítems en
  cada consulta.
- Toque corto selecciona; toque largo (600 ms) abre la confirmación de retirada
  del catálogo.
- El ítem pulsado usa `accent-soft`; el seleccionado se marca con borde `accent`.
- Chip "Recientes": aparece solo si hay historial y sale de `meal_entries`, sin
  repetir nombres; se combina con el texto del buscador.
- Cada fila muestra al final de su subtítulo la fuente del dato: "BEDCA", "USDA"
  o "estimación". Refuerza la trazabilidad de la pantalla de fuentes.
- Panel de porción con vista previa en vivo calculada en Rust:
  "15 g → 133 kcal · 0 P · 0 C · 15 G".
- Cantidad vacía o no numérica: "Introduce una cantidad válida" y no se envía.

### Modales (DeleteConfirm, CatalogDeleteConfirm, FoodFormDialog,
FoodSearchDialog)
- Velo `#00000066` para oscurecer la UI sin esconderla.
- Tarjeta con radio 16 px, fondo `bg-app` y padding generoso.
- Filas internas y campos con radio 12 px y borde 1 px `accent-soft`.
- Títulos a 16–18 px / 700; texto de cuerpo 14–16 px.
- Botones de 44–48 px de alto: secundario blanco con borde y primario morado con
  texto blanco; el destructivo usa `danger` sólido.
- El diálogo de porción (`FoodFormDialog`) solo edita los gramos: muestra el
  nombre en texto fijo, enfoca el campo al abrirse y previsualiza los macros ya
  escalados. Nunca expone campos de macros.

### SettingsScreen (Configuración)
- Una tarjeta blanca por sección, con `SectionTitle` (título 16 px / 700 y
  subtítulo 12 px en `text-secondary`):
  1. **Comidas** — chips 1-7 y un campo por nombre, cada uno numerado.
  2. **Tu perfil** — nombre opcional, edad, peso, altura y género.
  3. **Estilo de vida** — nivel de actividad y objetivo.
  4. **Tu meta diaria** — resumen calculado en Rust, con barra de acento a la
     izquierda; sin botones.
  5. **Datos y privacidad** — acceso a Fuentes de datos y recordatorio de que
     todo se queda en el teléfono.
- Los campos usan fondo `bg-app` dentro de la tarjeta blanca y borde
  `accent-soft`; el foco lo pone el propio `TextInput`.
- Las tarjetas comparten la X del botón **Guardar** (16 px desde el borde); el
  gutter de 24 + 8 px queda libre a la derecha para la barra.
- El botón **Guardar** queda fijo abajo, fuera del scroll; el resto se desplaza.
- Guardado automático del perfil con debounce de 300 ms; el botón solo cierra y
  persiste los nombres de las comidas.

### Chips de selección (Settings)
- 34 px de alto, radio 17 px, borde 1 px.
- Activo: fondo `accent`, texto `on-accent`.
- Inactivo: fondo `bg-app`, borde `accent-soft`, texto `text-secondary`.
- Los 7 chips de número de comidas no tienen ancho fijo: usan
  `horizontal-stretch: 1` con el alignment por defecto del `HorizontalLayout`
  para repartirse el ancho y caber en 360 px.
- **Gotcha**: `alignment: start` en el `HorizontalLayout` padre impide que
  `horizontal-stretch: 1` reparta el ancho; para chips que deben llenar, dejar el
  alignment por defecto.

### Botón primario
- 48 px de alto, radio 12 px, fondo `accent` y texto blanco 16 px / 600.
- Deshabilitado: fondo `accent-disabled`, mismo texto blanco.

### Títulos de pantalla
- Texto normal 20 px / 700 `text-primary`.
- Si el texto puede ser largo, una sola línea con `overflow: elide`.

### Scrollbar
- Ancho: 6 px; radio 3 px.
- Color `#7c5cbf` con opacidad 0.4 en reposo y 0.7 al scrollear; fade de 300 ms.
- Track transparente, 2 px de margen respecto al borde.
- Componente único `StyledScrollView` (`ui/components/styled_scrollbar.slint`)
  usado en TODOS los scrolls del proyecto.
- Gutter configurable con la propiedad `gutter` (16 px por defecto; 24 px en
  MainScreen, Settings, food_search_dialog y CalendarScreen) + 8 px de
  `padding-right` del contenido = 32 px totales en esas pantallas.
- No usar `ScrollView` con scrollbar nativa.

## Layout y gotchas de Slint (CRÍTICO)

### Regla 1 — `alignment: start` obligatorio en HorizontalLayouts con spacing
`HorizontalLayout` por defecto tiene `alignment: stretch`, que reparte el espacio
sobrante entre ítems con stretch 0. Si se quiere spacing fijo entre ítems, se DEBE
poner `alignment: start` y `spacing` explícito. Sin esto, el spacing declarado se
ignora y los ítems se separan.

### Regla 2 — `if` en lugar de `visible: false` dentro de `for`
`visible: false` oculta el elemento pero deja su celda en el layout, ocupando
altura y spacing. Para filtrar ítems, iterar solo los visibles
(`for i in root.visibles : Element { ... modelo[i] ... }`) o pre-filtrar el modelo
en Rust. El `if` a nivel de elemento elimina la celda, pero en Slint 1.18.1 NO se
puede anidar `for … : if … : Element`. Esta regla es MANDATORIA.

### Regla 3 — Pre-filtrar en Rust cuando el layout es complejo
Si un `for` necesita filtrar por índice y el layout padre tiene múltiples celdas,
pre-filtrar el modelo en Rust. Es más robusto que filtrar en Slint.

### Regla 4 — Dos tamaños de card, no más
Las cards de comida solo tienen dos tamaños (vacía / con alimentos). Si hay más
alimentos de los que caben, truncar con "+N más".

### Regla 5 — Safe area
Toda pantalla con header debe respetar `safe-area-insets.top` y
`safe-area-insets.bottom`. Padding: `max(16px, safe-area-inset-X)`.

### Regla 6 — La fuente pixel no envuelve
Press Start 2P dibuja caja completa por glifo y, al envolver, la altura de línea
no alcanza: las líneas se pisan. Solo se usa en el splash; cualquier título
variable va en texto normal.

### Regla 7 — No hay `%` en Slint
El operador módulo no existe: usar `Math.mod(x, y)`.

### Regla 8 — No hay funciones cruzadas entre componentes
Un padre no puede llamar a una función de un hijo. Para inicializar algo del
hijo, exponer una propiedad (`in property <bool> autofocus`) y actuar en el
`init` del hijo.

### Regla 9 — Propiedades controladas desde Rust
Si un `example` o el bridge necesita cambiar la visibilidad de una capa, la
propiedad debe ser `in-out` (p. ej. `splash-visible`, `meal-open`,
`settings-open`, `search-open`).

### Regla 10 — `x: 0` en el ScrollView de `StyledScrollView`
Si el `ScrollView` interno es más angosto que su contenedor (por el gutter), se
centra solo y desplaza el contenido a la derecha (12 px con un gutter de 24). El
componente fija `x: 0` para que el gutter sea margen derecho puro. Sin eso, las
tarjetas no coinciden con el botón Guardar en Configuración.

## Perfil y metas
- Sección "Perfil y metas" separada de "Número de comidas" por un divisor.
- Campos numéricos con teclado decimal, chips de género/actividad/objetivo y
  resumen "kcal · P · C · G" en una card.
- Guardado automático con debounce de 300 ms; resumen y barras se recalculan en
  vivo.

## Render de revisión sin emulador
- `examples/preview.rs` dibuja la UI real con el renderer software de Slint.
- Pantallas: `main`, `splash`, `meal`, `summary`, `calendar`, `settings`,
  `search`, `form`, `delete`, `catalog-delete`.
- Uso: `cargo run --example preview -- main 412 892 salida.ppm --demo`.
  `--demo` recrea la BD y siembra hoy, ayer y hace tres días, con `install_date`
  retrasada seis días para que el calendario tenga contenido.
- Requiere `PKG_CONFIG_PATH` apuntando a `target/fontconfig/lib/pkgconfig` en
  este equipo; la BD vive en `/tmp/fragolina-preview.db` y `--demo` la recrea.

## Lo que ha funcionado bien (retroalimentación)
- Separación de capas Rust (domain/data/ui): 0 problemas al añadir feedback o
  catálogo sin tocar UI.
- Componente único `feedback_list`: estilo consistente entre pantallas.
- Pre-filtrado en Rust + `if` en Slint: eliminó el bug de huecos invisibles.
- `fill_ratio(value, target)` con clamp 0..1: barras correctas, sin desbordar.
- Metas calculadas desde el perfil (Mifflin-St Jeor) como única fuente de verdad.
- Splash con timer de 3 s, glitch RGB y scanlines: única pieza retro de la app.
- Logo SVG vectorizado: identidad propia sin sumar dependencias.
- Safe area top/bottom compensado en todas las pantallas.
- `StyledScrollView`: wrapper sobre `ScrollView` nativo con barra custom; conserva
  panning, inercia y clipping.
- Chip "Recientes" alimentado por `meal_entries`: reduce toques en el uso diario.
- Render headless: detecta solapes y desbordes sin emulador.

## Lo que evitar
- `visible: false` dentro de `for` (ver Regla 2).
- `alignment: stretch` implícito en HorizontalLayouts con spacing (ver Regla 1).
- Envolver texto en Press Start 2P (ver Regla 6).
- Cards de tamaños variables: rompe la percepción de orden.
- Múltiples componentes de feedback: usar siempre `feedback_list.slint`.
- Colores fuera de `theme.slint`.
- Sombras fuertes y bordes gruesos: la estética es suave y elegante.
- Tamaños de texto inconsistentes entre pantallas.
