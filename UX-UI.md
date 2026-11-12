# UX-UI.md — Convenciones visuales y de interacción de Fragolina

## Filosofía
- Moderna, limpia, intuitiva.
- Paleta cálida (crema + rosa fresa).
- Tipografía clara, jerarquía visible.
- Espaciado generoso pero no excesivo.

## Paleta
| Rol | Color | Uso |
|---|---|---|
| Fondo app | #fdf6f0 | Fondo general |
| Card | #ffffff | Cards de comida, resumen, feedback |
| Texto primario | #2d2d2d | Títulos, valores |
| Texto secundario | #6b6b6b | Labels, detalles |
| Acento | #e85a71 | Botones primarios, bordes activos |
| Acento suave | #f5c4c8 | Fondos de barras inactivas |
| Éxito | #7cc576 | Feedback Good |
| Warning | #e85a71 | Feedback Warning |
| Neutral | #6b6b6b | Feedback Neutral |

## Tipografía
- Títulos de pantalla: 20px, font-weight 700
- Título de card: 16px, font-weight 600
- Valores numéricos grandes: 28px, font-weight 700
- Cuerpo: 14px, regular
- Detalles: 12px, color secundario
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
- MainScreen: compact (máx 2 mensajes + "+N más").
- MealDetailScreen: completo.
- Si no hay mensajes: no se renderiza.
- En MainScreen vive en su propia card, separada del resumen del día.

### Box de cada alimento (MealDetailScreen)
- Nombre del alimento.
- Línea de macros: "P: 18g  C: 30g  G: 12g" (2 espacios entre pares, valores en normal).
- Botón Editar (texto, no ícono) + botón − (eliminar).
- Radius 12px, padding 12px.

### Chips de selección (Settings)
- 44x44px, radius 22px.
- Activo: fondo #e85a71, texto blanco.
- Inactivo: fondo blanco, borde 1px #f5c4c8.

### Botón primario
- Height 48px, radius 12px, fondo #e85a71, texto blanco.

### Botón flotante "+" (MealDetailScreen)
- 56x56px, radius 28px, fondo #e85a71, texto blanco, bottom-right.
- Respeta safe-area-bottom.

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

## Lo que ha funcionado bien (retroalimentación)
- Separación de capas Rust (domain/data/ui): 0 problemas al añadir feedback sin tocar UI.
- Componente único `feedback_list`: estilo consistente entre pantallas.
- Pre-filtrado en Rust + `if` en Slint: eliminó el bug de huecos invisibles.
- `fill_ratio(value, target)` con clamp 0..1: barras correctas, sin desbordamiento.
- Objetivos hardcodeados (2000 kcal, 120 P, 250 C, 70 G) como defaults sensatos.
- Chips de 44x44px en Settings: tacto cómodo, claro cuál está activo.
- Splash con timer de 3s: no bloquea, transición limpia.
- Safe area top/bottom compensado en todas las pantallas.

## Lo que evitar
- `visible: false` dentro de `for` (ver Regla 2).
- `alignment: stretch` implícito en HorizontalLayouts (ver Regla 1).
- Cards de tamaños variables: rompe la percepción de orden.
- Múltiples componentes de feedback: usar siempre `feedback_list.slint`.
- Colores fuera de la paleta.
- Tamaños de texto inconsistentes entre pantallas.
