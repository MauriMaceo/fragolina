# PROMPT.md — Instrucciones para OpenCode

Al iniciar sesión en este repositorio, ejecutar los siguientes pasos en orden antes de cualquier cambio:

## Paso 0 — Carga de contexto (obligatorio)

1. Leer `AGENTS.md` completo. Es la fuente de verdad del proyecto.
2. Leer `SKILLS.md` completo. Son las convenciones de código obligatorias.
3. Ejecutar `git log --oneline -5` y `git status` para conocer el estado real.
4. Si el estado real difiere de la sección 3 de `AGENTS.md`, actualizar `AGENTS.md` antes de continuar.

## Paso 1 — Planificación

Antes de escribir código:
1. Describir en 3–5 líneas el cambio que se va a realizar.
2. Listar los archivos que se van a crear o modificar.
3. Verificar que el cambio no viola ninguna prohibición de `AGENTS.md` (sección 9).
4. Si el cambio es grande, dividirlo en commits atómicos.

## Paso 2 — Implementación

1. Respetar el formato de comentarios `//MAYUSCULAS// DESCRIPCIÓN //` en Rust, Slint, TOML y scripts.
2. Respetar la separación de capas (`domain/`, `data/`, `ui/`).
3. No usar `unwrap()` ni `expect()` en código de producción.
4. Importar explícitamente solo los widgets de Slint que se usen.
5. Para archivos de configuración, sobrescribir con heredoc; no pegar debajo del contenido existente.

## Paso 3 — Verificación (obligatorio antes de commit)

Ejecutar en orden y no commitear si alguno falla:

```bash
cargo fmt
cargo clippy -- -D warnings
cargo test
cargo apk2 build --target aarch64-linux-android --release
$ANDROID_HOME/build-tools/35.0.0/apksigner verify --verbose target/release/apk/fragolina.apk

Paso 4 — Commit

    git add solo los archivos relevantes.

    Mensaje en presente, descriptivo:

        Agrego splash screen con glitch retrofuture

        Implemento selector de 1 a 7 comidas

    Actualizar la sección 3 de AGENTS.md si el avance es significativo.

    No commitear target/, *.apk, *.jks, *.so.

Paso 5 — Reporte

Al finalizar, reportar:

    Archivos modificados.

    Resultado de los 5 comandos de verificación.

    Estado actualizado del roadmap (sección 8 de AGENTS.md).

    Correcciones o verificaciones pendientes, si las hay. No proponer recetas ni funciones nuevas: el alcance está cerrado.

Comandos útiles de OpenCode

    /init — regenerar AGENTS.md si se desea (no sobrescribir el actual sin respaldo).

    @archivo — referenciar un archivo específico en el prompt.

    /plan — diseñar antes de implementar.

    /build — implementar.

    /test — ejecutar verificaciones.

    /undo — revertir el último cambio si algo falla.

Regla de oro

Si hay conflicto entre lo que pide el usuario y lo que dice SKILLS.md o AGENTS.md, preguntar antes de actuar. No asumir.

---

## 6. Checklist de UI (obligatorio antes de commitear cambios visuales)

Antes de commitear cualquier cambio de UI, verificar:

- [ ] ¿Hay `visible: false` dentro de `for`? Si sí, iterar solo los visibles o pre-filtrar en Rust.
- [ ] ¿Hay `HorizontalLayout` con spacing fijo sin `alignment: start`? Si sí, añadirlo.
- [ ] ¿Se está reutilizando `feedback_list.slint` en ambas pantallas? Si no, unificar.
- [ ] ¿Las cards de comida tienen solo dos tamaños (vacía / con alimentos)? Si hay un tercero, eliminar.
- [ ] ¿Se respeta `safe-area-insets.top` y `bottom`? Si no, añadir padding.
- [ ] ¿Los colores están en la paleta de `UX-UI.md`? Si no, corregir.
- [ ] ¿Los tamaños de texto siguen la jerarquía de `UX-UI.md`? Si no, corregir.
- [ ] ¿Se usa `StyledScrollView` en todos los scrolls? Si hay `ScrollView` directo, migrar.
- [ ] ¿Se verificó en el dispositivo con 1 comida Y con 3+ comidas? Si no, verificar.

Si alguna casilla no se cumple, corregir antes de commitear.
