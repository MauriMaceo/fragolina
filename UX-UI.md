# UX-UI.md — Convenciones visuales y de interacción de Fragolina

## Filosofía
- Moderna, limpia, intuitiva.
- Paleta lavanda elegante (fondo lila claro + acento morado).
- Tipografía clara, jerarquía visible.
- Espaciado generoso pero no excesivo.

## Paleta
| Rol | Color | Uso |
|---|---|---|
| Fondo app | #ede4f5 | Fondo general |
| Card | #ffffff | Cards de comida, resumen, feedback |
| Texto primario | #2d2d2d | Títulos, valores |
| Texto secundario | #666666 | Labels, detalles |
| Acento | #7c5cbf | Botones primarios, bordes activos |
| Acento suave | #d9cceb | Fondos de barras inactivas |
| Acento deshabilitado | #c9b8e6 | Estados deshabilitados |
| Éxito | #7cc576 | Feedback Good |
| Warning | #7c5cbf | Feedback Warning |
| Peligro | #b23a48 | Borrar y errores |
| Neutral | #6b6b6b | Feedback Neutral |

## Tipografía
- Títulos de pantalla: 20px, font-weight 700
- Título de card: 16px, font-weight 600
- Valores numéricos grandes: 28px, font-weight 700
- Cuerpo: 14px, regular
- Detalles: 12px, color secundario
- Splash: "Fragolina" en Press Start 2P 24px (fuente OFL embebida); subtítulo en monospace 14px
- Monoespaciada solo en splash

## Espaciado
- Padding entre cards: 12px
- Padding interior de cards: 16px
- Padding de pantalla: 16px horizontal
- Safe area top/bottom respetada en todas las pantallas

## Componentes

### Card de comida (MainScreen)
- Dos tamaños SOLO: vacía (72px) y con alimentos (140px).
- Vacía: nombre + "Sin alimentos" en gris italic + botón Editar.
- Con alimentos: nombre + máx 3 alimentos + "+N más" si aplica + botón Editar.
- Radius 16px, fondo blanco, sombra sutil.
- Toda la card es tocable (navega a detalle).

### Box de calorías (MealDetailScreen)
- Número grande de kcal arriba.
- Tres líneas verticales: "Proteínas: 18 g", "Carbohidratos: 30 g", "Grasas: 12 g".
- Etiquetas en negritas, valores en normal, sin espacio extra (valor pegado).
- Radius 16px, padding 12–16px.

### Box de feedback (MainScreen y MealDetailScreen)
- Componente único `feedback_list.slint`.
- Fondo blanco, radius 12px, padding 12px, borde izquierdo 3px de color según nivel.
- Iconos: ✓ (Good), ⚠ (Warning), • (Neutral).
- MainScreen: completo (`compact: false`), adaptativo y sin tope de altura.
- MealDetailScreen: completo (`compact: false`).
- Si no hay mensajes: no se renderiza.
- La altura crece con el contenido (1 mensaje ≈ 56px, 3 ≈ 130px, 5 ≈ 200px); no hay scroll interno ni hueco inferior.
- En MainScreen vive en su propia card, separada del resumen del día.

### SplashScreen
- Fondo negro `#000000` con timer de 3 s y transición limpia.
- Logo SVG estilo sticker a 96x96px (`ui/assets/strawberry.svg`), centrado; el emoji ya no se usa.
- Diseño: cuerpo `#e01b2d` con contorno negro de 4,5ud, borde blanco de sticker de 7ud, 6 hojas verdes aserradas con nervios, tallo negro con rayado gris y 18 semillas dibujadas.
- Título "Fragolina" en Press Start 2P 24px, verde neón `#00ff88`, centrado.
- Glow simulado: `Text` duplicado detrás, mismo color, `opacity: 0.3`, desplazado 2px en X e Y (Slint no tiene drop-shadow en `Text`).
- Subtítulo "Tu diario de macros" en monospace 14px, blanco `#ffffff`.

### Header de MainScreen
- `[spacer 88px] [fecha larga + saludo opcional] [📅] [⚙]`, 56/64px de alto. La fresa ya no aparece en el header.
- El spacer izquierdo mide 88px para igualar el bloque derecho (calendario 40 + 8 + engranaje 40): la fecha queda en el centro real de la pantalla.
- La fecha se muestra completa: "Sábado 14 de noviembre de 2026", centrada de verdad por los dos bloques laterales.
- Fuente de la fecha: 14px, weight 700, `wrap: word-wrap`; si no cabe en 360px ocupa dos líneas.
- El icono de calendario se dibuja con `Rectangle`s (hoja con borde, cabecera rellena y dos argollas), sin emoji.
- No hay flechas prev/next ni tira semanal: la navegación histórica vive en CalendarScreen.
- Las cards de comida van a ancho completo y pegadas a la izquierda; el gutter 24 + 8px de la scrollbar no se toca.

### Icono de launcher
- SVG fuente `ui/assets/strawberry.svg` (el mismo arte del splash).
- Legacy: `res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/ic_launcher.png` a 48/72/96/144/192 px, con fondo redondeado `#ede4f5` (radio 22%) y fresa encima.
- Adaptativo (API 26+): `res/mipmap-anydpi-v26/ic_launcher.xml` con `foreground` = `ic_launcher_foreground.png` (108/162/216/324/432 px, fresa centrada sobre transparencia, escalada para que su punto más lejano quepa en el círculo seguro de 66dp) y `background` = `@color/ic_launcher_background` (`#ede4f5` en `res/values/colors.xml`).
- PNG generados con `LANCZOS` desde un render de 1024 px y guardados en paleta de 64 colores (~100 KB en total).
- Metadatos en `Cargo.toml`: `resources = "res"` en `[package.metadata.android]` e `icon = "@mipmap/ic_launcher"` en `[package.metadata.android.application]`.

### CalendarScreen
- Header `← Calendario` de 56px.
- Lista vertical en `StyledScrollView` (gutter 24 + 8px interno): una card por día, del más reciente (ayer) al más antiguo.
- Rango: desde `install_date` hasta ayer; techo de los últimos 90 días.
- Card: radius 16px, fondo `bg-card`, sombra sutil, padding 16px, 88px sin registros / 96px con registros.
- Línea 1: "Vie 14 nov" (`text-primary`, 16px, 600).
- Línea 2: "1,240 kcal · 75 P · 90 C · 45 G" o "Sin registros" (`text-secondary`, 14px).
- Línea 3, solo con registros: "3 comidas · 8 alimentos" (`text-secondary`, 12px).
- Toda la card es tocable y abre DaySummaryScreen; los días vacíos también.
- Instalación de hoy: estado vacío "Aún no hay días anteriores" en una card blanca.

### DaySummaryScreen
- Header `← Vie 14 nov` de 56px, sin ⚙️.
- Card de totales: kcal grande + Proteínas/Carbohidratos/Grasas en vertical, sin barras de progreso.
- Una card read-only por comida con al menos una entry: nombre, alimentos en líneas "- Nombre" y totales "320 kcal · 18 P · 30 C · 12 G".
- Las comidas vacías se ocultan; las inactivas (recortadas por el usuario) se conservan con su nombre original.
- Sin feedback nutricional y sin botones de editar/añadir/eliminar.
- Día sin entries: "Sin registros para este día" centrado.
- Volver regresa a CalendarScreen, no a MainScreen.

### Box de cada alimento (MealDetailScreen)
- Nombre del alimento.
- Línea de macros: "P: 18g  C: 30g  G: 12g" (2 espacios entre pares, valores en normal).
- Botón Editar (texto, no ícono) + botón − (eliminar).
- Radius 12px, padding 12px.

### Resultados de búsqueda (FoodSearchDialog)
- Cada alimento ocupa una altura fija de 56px; no usa `min-height` ni `ListView`.
- La lista se recorre con un `for` normal dentro de `StyledScrollView`.
- Toque corto selecciona el alimento; toque largo (600ms) abre la confirmación "¿Eliminar 'X' del catálogo?" con botones Cancelar / Eliminar.
- Al mantener pulsado, el ítem cambia a fondo `accent-soft` como indicador visual.
- El panel de porción muestra vista previa en vivo calculada en Rust: "15 g → 133 kcal · 0 P · 0 C · 15 G".
- Si la cantidad está vacía o no es numérica, se muestra "Introduce una cantidad válida" y no se envía el alta.

### Chips de selección (Settings)
- 44x44px, radius 22px.
- Activo: fondo #7c5cbf, texto blanco.
- Inactivo: fondo blanco, borde 1px #d9cceb.

### Botón primario
- Height 48px, radius 12px, fondo #7c5cbf, texto blanco.

### Botón flotante "+" (MealDetailScreen)
- 56x56px, radius 28px, fondo #7c5cbf, texto blanco, bottom-right.
- Respeta safe-area-bottom.

### Scrollbar
- Ancho: 6px.
- Radio: 3px (totalmente redondeada).
- Color: #7c5cbf con opacidad 0.4 en reposo, 0.7 al scrollear.
- Fade: 300ms de transición al scrollear.
- Track (fondo): transparente, no visible.
- Margen respecto al borde: 2px.
- Componente único `StyledScrollView` (`ui/components/styled_scrollbar.slint`) usado en TODOS los scrolls del proyecto (MainScreen, MealDetailScreen, Settings, food_search_dialog, food_form_dialog).
- Gutter configurable con la propiedad `gutter` del componente (16 px por defecto; 24 px en MainScreen, Settings y food_search_dialog) y 8 px de `padding-right` del contenido: 32 px totales de separación en esas tres pantallas.
- La barra vive dentro del gutter y nunca se superpone a las boxes. En los demás usos (MealDetailScreen, food_form_dialog) se mantiene el gutter de 16 px + padding interno.
- Verificado en los 5 usos: MainScreen, MealDetailScreen, Settings, food_search_dialog y food_form_dialog.
- No usar `ScrollView` con scrollbar nativa: siempre `StyledScrollView`.

## Layout y gotchas de Slint (CRÍTICO)

### Regla 1 — `alignment: start` obligatorio en HorizontalLayouts con spacing
`HorizontalLayout` por defecto tiene `alignment: stretch`, que reparte el espacio sobrante entre ítems con stretch 0. Si se quiere spacing fijo entre ítems, se DEBE poner `alignment: start` y `spacing` explícito. Sin esto, el spacing declarado se ignora y los ítems se separan.

### Regla 2 — `if` en lugar de `visible: false` dentro de `for`
`visible: false` oculta el elemento pero deja su celda en el layout, ocupando altura y spacing. Para filtrar ítems, iterar solo los visibles (`for i in root.visibles : Element { ... modelo[i] ... }`) o pre-filtrar el modelo en Rust. El `if` a nivel de elemento elimina la celda, pero en Slint 1.18.1 NO se puede anidar `for … : if … : Element` (el parser exige un elemento tras `for … :`). Esta regla es MANDATORIA.

### Regla 3 — Pre-filtrar en Rust cuando el layout es complejo
Si un `for` necesita filtrar por índice y el layout padre tiene múltiples celdas, pre-filtrar el modelo en Rust (como se hizo con `MealRow.entries` y `MealRow.messages`). Es más robusto que filtrar en Slint.

### Regla 4 — Dos tamaños de card, no más
Las cards de comida solo tienen dos tamaños (vacía / con alimentos). No hay tamaños intermedios. Si hay más alimentos de los que caben, truncar con "+N más".

### Regla 5 — Safe area
Toda pantalla con header debe respetar `safe-area-insets.top` y `safe-area-insets.bottom`. Padding: `max(16px, safe-area-inset-X)`.

## Perfil y metas
- Sección "Perfil y metas" separada de "Número de comidas" por un divisor.
- Campos numéricos con teclado decimal, chips de género/actividad/objetivo y resumen "kcal · P · C · G".
- Guardado automático con debounce de 300 ms; el resumen y las barras se recalculan en vivo.

## Lo que ha funcionado bien (retroalimentación)
- Separación de capas Rust (domain/data/ui): 0 problemas al añadir feedback sin tocar UI.
- Componente único `feedback_list`: estilo consistente entre pantallas.
- Pre-filtrado en Rust + `if` en Slint: eliminó el bug de huecos invisibles.
- `fill_ratio(value, target)` con clamp 0..1: barras correctas, sin desbordamiento.
- Metas calculadas desde el perfil (Mifflin-St Jeor, actividad, objetivo y clamps de seguridad) como única fuente de verdad.
- Chips de 44x44px en Settings: tacto cómodo, claro cuál está activo.
- Splash con timer de 3s: no bloquea, transición limpia.
- Logo SVG de fresa + Press Start 2P embebida: identidad retro sin sumar dependencias ni tocar Cargo.toml.
- Safe area top/bottom compensado en todas las pantallas.
- `StyledScrollView`: wrapper sobre `ScrollView` nativo con barra custom. Mantiene panning/inercia/clipping gratis, evita bug #407 de `Flickable` puro.
- Gutter interno: 24 + 8 = 32 px dentro del padding exterior de 16 px en MainScreen, Settings y buscador; 20 px en MealDetail y alta manual. No tocar el margen derecho de las cards.
- Nombre opcional: campo "Nombre (opcional)" en Settings y saludo "Hola, {nombre}" en `text-secondary` bajo la fecha; cabecera de 56 px sin nombre y 64 px con nombre.
- Feedback del día completo (`compact: false`), adaptativo y sin tope: la altura sigue al número de mensajes y 0 mensajes no ocupan espacio.
- Calendario de días pasados con cards de 88/96px y techo de 90 días: historial legible sin virtualización.
- Resumen de un día pasado en solo lectura: totales y comidas sin feedback ni botones de edición.

## Lo que evitar
- `visible: false` dentro de `for` (ver Regla 2).
- `alignment: stretch` implícito en HorizontalLayouts (ver Regla 1).
- Cards de tamaños variables: rompe la percepción de orden.
- Múltiples componentes de feedback: usar siempre `feedback_list.slint`.
- Colores fuera de la paleta.
- Tamaños de texto inconsistentes entre pantallas.
