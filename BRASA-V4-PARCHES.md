# brasa-base-v4 — los parches de Brasa sobre `upstream/main`

> Rama `brasa-base-v4` del fork `Antonio-Macia/makepad`, nacida de `upstream/main`
> `15cf31c3a`. Origen de cada parche: `brasa-base-v3` (numeración del estudio
> `Brasa/docs/ESTUDIO-ABSORBER-MAKEPAD-WORK-20261209.md` §2.2; el 50 es el puente JS,
> `bd981bc2f`). Tarea T10.3 de `Brasa/docs/PLAN.md`, parte NÚCLEO + WINDOWS + RTL + web.
> Android y C119 (20, 21, 22, 23, 33, 40-42, 48, 49) los porta otro agente en las ramas
> `v4/android` y `v4/c119` de este clon: aquí no están todavía.
>
> El pin de Brasa NO se ha movido (T10.9, decide Antonio). Nada se ha mandado a
> `makepad/makepad` (parada vigente).
>
> Escrito el 18-12-2026. Los hashes son los de `brasa-base-v4` en esa fecha.

## Puertas (medidas sobre la punta de la rama)

`cargo check -p makepad-widgets` en `x86_64-pc-windows-msvc`, `wasm32-unknown-unknown` y
`aarch64-linux-android`; `cargo test -p makepad-draw --lib`, `-p makepad-platform --lib`,
`-p makepad-hal --lib windows` y `-p makepad-script --test script_error_count`. Resultado
real en el informe de T10.3 y en la sección final de este fichero.

## Tabla

Veredicto: **portado** (aplicó tal cual) · **reescrito** (otra vez sobre el código de main) ·
**borrado** (main lo cubre; evidencia) · **pendiente** (no hecho; motivo) · **otra rama**.

| # | Qué | Veredicto | Commit | Cómo se verificó | Sin verificar |
|---|---|---|---|---|---|
| 1 | `TextInput::set_text_color` | portado | `eb8950392` | compila en los 3 objetivos | sin test propio; lo ejercita Brasa (T10.5) |
| 2 | `PortalListRef::first_scroll` | reescrito: delega en `PortalList::first_scroll` de main | `9346133f6` | compila | sin test propio |
| 3 | título X11 con acentos | borrado | — | main pone `_NET_WM_NAME` UTF8 (`platform/hal/src/backend/linux/x11.rs:1483`) | — |
| 4 | dirección de párrafo por el texto (`BaseDirection::Auto`) | portado | `724609ed5` | 6 tests `bidi_tests`; mutación `Auto => Some(ltr)`: 3 de 6 rojos. La decisión se extrajo a `BaseDirection::default_level()` para que el test pruebe la real | con fuente árabe real en pantalla |
| 5 | espejo del layout RTL (`Cx::reading_direction`, `Layout::mirror`) | portado (sólo chocó un `use`) | `1d6ed039f` | 8 tests `rtl_tests` con el layout LTR de main como oráculo; 4 mutaciones rojas (sin reflejo en wrap:false, wrap:true, Flow::Down; `origin_x = 0`) | en pantalla |
| 6+8 | recursos junto al ejecutable | reescrito, un commit | `ba5e0d355` | test con directorio temporal; mutación (quitar `makepad/`): rojo | un binario real movido de sitio |
| 7 | alineación propia del texto en RTL | reescrito sobre `draw_walk_inner` | `b27805c5f` | test nuevo; mutación (sin volteo): rojo | en pantalla; `text_flow.rs:3501` (rich_text) lee `layout_align` aparte y no se miró |
| 9 | `Button` `width: Fill` sin rótulo en RTL | reescrito (sin `examples/rtl`, que se queda en Brasa) | `4e2be6437` | test `a_fit_walk_is_never_flipped_but_a_fill_walk_is`; mutación (sin `is_fit`): rojo | el píxel del rótulo |
| 10+11+12 | contador de errores del DSL | reescrito: `script_error_count()` / `reset_script_error_count()` en `ScriptVmBase`, cuenta antes del dedup | `64521a000` | `platform/script/tests/script_error_count.rs`; mutaciones (ruta de log, ruta capturada): rojas | — |
| 13 | el cursor se quedaba en mano | reescrito como arreglo de CLASE: `Cx::reset_cursor_if_nothing_hovered()` tras cada `cycle_hover_area` del ratón (hal_intake, cx_shared, web). Main ya repone el cursor en cada HoverIn (`finger.rs:2526`), pero de un widget a fondo vacío no hay HoverIn; el arreglo por widget en HoverOut de v3 depende del orden del árbol | `5d0cac26f` | 3 tests `cursor_reset_tests`; mutaciones (sin condición de captura; sin `set_cursor`): rojas | con ratón real; los puntos de llamada no tienen test (piden HAL) |
| 14 | refresco alto en Android | otra rama (Android) | — | estudio: main trae `setFrameRateBoost` | — |
| 15 | watchdog de app empotrada | **pendiente** | — | los `*_stdin.rs` ya no existen en main; no se buscó el sucesor | todo |
| 16+17 | teclado del móvil en el navegador | **pendiente de decisión** | — | medido: en móvil main no crea textarea (`web.js:4316`); el espejo accesible (`a11y.js:307-325`) hace de campo IME y levanta el teclado; faltan `inputmode`/`enterkeyhint`/`autocapitalize` (`web.rs:1273` descarta la config). `vkbd` no existe en este árbol | todo en móvil |
| 18 | docs de la sonda del teclado | no se lleva (la sonda no está en main) | — | — | — |
| 19 | swapchain sin estrenar (empotrado) | **pendiente** | — | `*_stdin.rs` desaparecidos | todo |
| 20-23 | Android (`ActivityResult`, `.java/.js` de la app, escala de letra, `[patch]` de cargo-makepad) | otra rama (`v4/android`) | — | — | — |
| 24 | `layout_align` desde el DSL | portado | `050f7c26b` | compila | sin test de DSL |
| 25 | `Label` sin wrap en Android 15+ | portado (main sólo tiene el default `#[live]`, `label.rs:319`) | `b11d08d06` | compila | Android 15+ (F7) |
| 26 | pánico del caret con árabe/hebreo | borrado; queda el test como regresión | `666403ec3` | el test pasa contra main SIN arreglo: recorre el layouter real con árabe, hebreo y mixto en cada frontera | la fuente del test no trae árabe (glifos `.notdef`; el orden lo decide el bidi): no es un oráculo con árabe pintado |
| 27 | sin Direct3D 11 la app moría muda | reescrito en `hal/.../d3d11/device.rs`: hardware-video → hardware → WARP, `MessageBox` si todo falla, sin WARP al recuperar con GPU | `a51ab70e0` | test con `D3D11CreateDevice` real y `MAKEPAD_D3D11_FORCE_FAIL`; 2 mutaciones rojas | el diálogo en pantalla |
| 28+29 | modificadores sintéticos para tests, sin quedarse pegados | reescrito en `win32/synthetic_modifiers.rs` | `7d2957ee8` | 5 tests del módulo + 1 de `window`; 2 mutaciones rojas | cableado de la WndProc de extremo a extremo |
| 30 | avisar si un backend tira la a11y | borrado | — | todos los backends de main tienen adaptador (`hal/backend/*/a11y`, `atspi`, `os/web/a11y.js`) | — |
| 31 | getters de `Slider` | reescrito (sin duplicar el `max()` de main) | `da460bedf` | compila | sin test propio |
| 32 | `show_value: false` | no se porta (Antonio 09-12: `BrasaSlider` propio en Brasa) | — | — | — |
| 33 | código 77 de `ActivityResult` | otra rama (Android) | — | — | — |
| 34+35 | ocultadores de puntero | reescrito sobre el `finger.rs` de main (clave de pintado con tier, la de `Overlay::end`) | `272068175` | 11 tests `occluder`; 3 mutaciones rojas | ratón y táctil reales (popover sobre lista) |
| 36 | `AdaptiveView` dice qué falta | reescrito | `3efd621db` | compila | sin test; avisos sin ejercitar con una app |
| 37, 38, 39, 43, 44 | accesibilidad (`native_window_handle`, `activate`, `press_key`) | no se portan (Antonio 09-12, T10.6: árbol nativo de main; `native_window_handle` tampoco: Brasa no lo usará, serían dos proveedores UIA) | — | — | — |
| 40-42 | C119 (`VecRGBAf16`, 10 bits) | otra rama (`v4/c119`) | — | — | — |
| 45 | arrastre táctil que empieza en un control | borrado | — | `finger.rs:1084` `is_drag_claimed` (PR #1362) | confirmar en el S9+ |
| 46 | wasm hecho en Windows mapea recursos | borrado | — | `platform/src/script/res.rs:834` `normalize_path` | — |
| 47 | una sola llamada a `alpha_at` (ANGLE) | borrado | — | `git grep -c 'alpha_at('`: 1 en `draw_text.rs` y 1 en `draw_glyph.rs` | medir el tiempo de compilación del shader en ANGLE (ola 3) |
| 48, 49 | Android (`Destroy`, API 34) | otra rama (Android) | — | — | — |
| P1 | botones de la barra de título con nombre (`DesktopButton`, por `button_type`, en inglés; gana `a11y: {label}` del DSL) | petición de T10.6 | `9e924a2c8` | test de la tabla de nombres; mutación Restore→Maximize: rojo | que UIA los lea con nombre (puerta de Brasa); el idioma lo decide Antonio |
| P2 | `set_a11y_name` público en `Button`, `TextInput` y sus `Ref` | petición de T10.6 | `1fa205959` | test `set_a11y_name_names_the_published_node`; mutación (sin `set`): rojo | en UIA |
| P3 | el foco de un nodo podado por `HIDDEN` se anuncia en el antepasado emitido (`hidden_focus_anchor`, `platform/src/a11y.rs`) | petición de T10.6 | `f14483889` | test sobre el constructor del árbol; mutación (sin el `or_else`): rojo, `NodeId(0)` en vez de `NodeId(2)` | con teclado real |
| P4 | las partes siguen al área del dueño aunque no tenga texto; `a11y::drawing_rect` da la caja sin recortar a medio dibujar (Brasa lo llama en vez de `clipped_rect`; las partes que salen fuera del dueño, p. ej. un popup, no se recortan) | petición de T10.6 | `1863dd93f` | test en `button_group.rs` (desplaza el área y el segmento la sigue); mutación: rojo | `drawing_rect` 0×0 sin test de unidad; caja dentro de un scroll; un padre real que alinee |
| 50 | puente genérico a módulos JS de la app | reescrito; id de `Event::AppJsResult` 78 → **103** (en main el 78 es `GpuReset`) | `eda8359c2` | `node --check`; `web_app_js.test.mjs` (6) y `fnv1a64.test.mjs` (vectores FNV-1a publicados) en node con un shim; 4 mutaciones rojas | nada en un navegador real; la rama F1 de fábrica; el CSS bajo CSP real. El CSS pasó tal cual con `font-size: 6;` sin unidad (el navegador lo ignora; el `16px` era del parche 16) |

## Avisos medidos al portar

- El test `every_event_id_is_unique_and_named_after_its_variant` de main falla con un
  checkout CRLF (parte por `"\n    }\n"`); `event.rs` queda en LF en git.
- `remote::bridge::tests::real_parked_ui_thread_fails_fast_with_blocked_reason` falló una
  vez de 681 y pasó al repetir: temporización del puente remoto de main, no de un parche.
- `cargo test -p makepad-widgets --lib` corre 0 tests: no demuestra nada.

## Puertas, resultado final

Medido el 18-12-2026 sobre `666403ec3` (los 18 commits de arriba), todo con `slot.sh`:

| Puerta | rc | Resultado |
|---|---|---|
| `cargo check -p makepad-widgets --target x86_64-pc-windows-msvc` | 0 | Finished |
| `cargo check -p makepad-widgets --target wasm32-unknown-unknown` | 0 | Finished |
| `cargo check -p makepad-widgets --target aarch64-linux-android` | 0 | Finished |
| `cargo test -p makepad-draw --lib` | 0 | 250 passed, 0 failed |
| `cargo test -p makepad-platform --lib` | 0 | 682 passed, 0 failed |
| `cargo test -p makepad-hal --lib windows` | 0 | 18 passed |
| `cargo test -p makepad-script --test script_error_count` | 0 | 1 passed |

Base sin parches (`15cf31c3a`), para comparar: los tres `check` en 0 (1m01s, 1m18s, 2m04s en frío).
Los tests de JS del parche 50 (`web_app_js.test.mjs`, `fnv1a64.test.mjs`) se corrieron en
node con un shim al portarlos; el arnés oficial (Chromium con CEF) sólo corre en Linux y aquí
no se ha corrido.

**Lo que ninguna de estas puertas demuestra**: nada se ha visto en pantalla ni en un móvil.
El espejo RTL, el cursor, los ocultadores y el puente JS sólo están probados en unidad; la
prueba de verdad es Brasa compilando y pintando sobre esta rama (T10.5, ola 3).

Después, con P1-P4 encima (`1fa205959`): los tres `check` en 0; `cargo test -p makepad-platform
--lib` 683 passed; `cargo test -p makepad-widgets-core --lib` 842 passed y **1 failed**:
`widget::tests::a_tree_nested_past_the_stack_is_refused` (pánico en `widget.rs:2645`). **Falla
igual en `upstream/main` puro (`15cf31c3a`)**, medido en un worktree aparte: no es de un parche.
