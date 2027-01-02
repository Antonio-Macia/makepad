# brasa-base-v4 — los parches de Brasa sobre `upstream/main`

> Rama `brasa-base-v4` del fork `Antonio-Macia/makepad`, nacida de `upstream/main`
> `15cf31c3a`. Origen de cada parche: `brasa-base-v3` (numeración del estudio
> `Brasa/docs/ESTUDIO-ABSORBER-MAKEPAD-WORK-20261209.md` §2.2; el 50 es el puente JS,
> `bd981bc2f`). Tarea T10.3 de `Brasa/docs/PLAN.md`, parte NÚCLEO + WINDOWS + RTL + web.
> Android y C119 (20, 21, 22, 23, 33, 40-42, 48, 49) se portaron en la rama `v4/android`
> (informe `BRASA-V4-ANDROID.md`) y **se juntaron aquí el 18-12-2026** por rebase limpio y
> fast-forward (ver «Juntar Android y C119» al final). Las ramas y worktrees `v4/android` y
> `v4/c119` se retiraron; `origin/v4/android` queda con los hashes de antes del rebase.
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
| 15 | watchdog de app empotrada | reescrito en `platform/src/os/hal/hosted_watch.rs`; el sucesor de los `*_stdin.rs` es `os/hal/hosted.rs`. Causa nueva, `ImagesRefused`: en Windows la textura compartida va por nombre NT. `tools/studio_embed_host` no se porta (el anfitrión real es `anfitrion_prueba`, de pulso) | rama `feat/v4-empotrado` | **NO COMPILADO** (23-12). 8 tests escritos sobre la decisión pura | todo: compilar, tests, mutaciones y verlo hablar con `PULSO_UI_SIN_TICKS` |
| 16+17 | teclado del móvil en el navegador (opción B de Antonio, 19-12: sólo `inputmode`, `enterkeyhint`, `autocapitalize`) | portado, reducido | `0c4122b35` | 3 tests `ime::web_keyboard_tests` sobre `TextInputConfig::web_keyboard_attrs` (`match` exhaustivos); mutación `Search => "send"`: `a_search_field_asks_for_the_search_keyboard` rojo. `node --check` de `web.js`/`a11y.js` | **nada visto en un móvil**: que Chrome/Safari móvil levanten el teclado con la tecla y el modo pedidos (el atributo se pone en el `textarea` oculto o, con el espejo accesible, en el input espejo al enfocarse: `a11y.js` `focus`/`syncFocus`). NO se porta lo de v3: pedir el foco dentro del gesto, `ToWasmTextIMEWasDismissed`, `autocorrect`/`autocomplete`, `es_movil` |
| 18 | docs de la sonda del teclado | no se lleva (la sonda no está en main) | — | — | — |
| 19 | swapchain sin estrenar (empotrado) | el parche de v3 no hace falta: main sólo anuncia la imagen que pintó y las hospedadas se repintan enteras (`frame_build.rs:2168`). Queda un caso de la misma familia, sólo en Windows, y ése se arregla: si el anfitrión tenía tomada la imagen, el pase se saltaba y se anunciaba igual; ahora se repinta (`left_out`) | rama `feat/v4-empotrado` | **NO COMPILADO** (23-12). 1 test del lado cliente | todo; el lado D3D11 (`shared_busy`) no tiene test |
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
| P5 | un `Label` sin texto (o sólo espacios) se publica como `Generic` y no como `StaticText` sin nombre (`label.rs`, `Label::semantics`); en Windows `Generic` no es elemento de control y Narrador lo salta | petición de T10.6b (D54, Antonio 20-12) | `5b2672139` | test `semantics_empty_label_is_not_published_as_text`; mutación `if false && …` en el retorno temprano: rojo (`left: StaticText, right: Generic`) | el árbol de UI Automation sobre `data_grid_demo` (28 `Label` vacíos medidos el 20-12): se mide desde Brasa con `uia-nativo.ps1`; Narrador no escuchado |
| P6 | `WidgetRef::a11y_hidden(cx)`: si el nodo del widget sale `HIDDEN` (su `semantics`, luego `a11y: {hidden}` del DSL, luego `visible()`, en el orden de `semantic_draw`) | petición de T10.6b (D54): el recorrido propio de Brasa (`lector::foto`) contaba como mudos widgets que la plantilla tapa y UI Automation no ve (34 en `data_grid_demo`) | `04c0b17ed` | test `a11y_hidden_reports_the_dsl_override`; mutación `… && false`: rojo | no ve lo que makepad no dibuja (un panel cerrado): eso no es `HIDDEN`, es ausencia |
| 50 | puente genérico a módulos JS de la app | reescrito; id de `Event::AppJsResult` 78 → **103** (en main el 78 es `GpuReset`) | `eda8359c2` | `node --check`; `web_app_js.test.mjs` (6) y `fnv1a64.test.mjs` (vectores FNV-1a publicados) en node con un shim; 4 mutaciones rojas | 18-12: **en Chrome real**, vara 3 de Brasa (`oraculo-puente-js-web.cjs`) en 0 (40 ok) y vara 2 (`puente-js-en-el-pin.sh --rev`) en 0. Sin verificar: la rama F1 de fábrica; el CSS bajo CSP real (modo producción) |
| W1 | **la web moría al arrancar**: `std::env::temp_dir()` en wasm32 (`live_annotate::live_edits_dir` → `screen_cap::repo_screencap_dir`; traza de Chrome) | nuevo: `home::temp_dir()`, que en la web da sólo un nombre; lo usan `makepad_home`, `trace_log_dir` y `repo_screencap_dir` | `f5f2a438c` | gate `platform/tests/no_temp_dir_on_web.rs` (escanea el código de producción que enlaza la web); mutaciones en `screen_cap.rs` y `log.rs`: rojas; el escáner se prueba con un caso plantado | código de producción escrito debajo de un `#[cfg(test)]` escapa al escáner |
| W2 | **la web moría un paso después**: `SystemTime::now()` en `LiveAnnotate::has_active_ai` | `unix_now_ms` lee `Cx::time_now()` en wasm; nativo igual | `2f0af82f6` | Chrome headless con `brasa-web-spike`: el build con sólo W1 entra en pánico con esa traza (es la mutación); con W2 arranca sin pánico ni informe de caída, lienzo 1264×705 | sin test en host (el pánico sólo existe en wasm32). Hay **154** `SystemTime::now`/`Instant::now` en `platform`/`draw`/`widgets`: la regla de `clippy.toml` existe pero no la corre nadie; otro camino puede caer igual |
| W3 | letra del textarea de teclado `font-size: 6;` (sin unidad) → `16px` (iOS no amplía al enfocar) | corregido | `d0a1d31a4` | oráculo de Chrome lee 16px (0); mutación `6;`: rojo, visto 13.3333px | sólo rige con el espejo accesible APAGADO (`?a11y=0`): en v4, encendido por defecto, no hay textarea y el campo que se enfoca es el del espejo (`a11y.js`), **sin letra fijada** → iOS ampliará igual. Pendiente |
| W4 | choque de ids de evento al juntar: `ActivityResult` y `AppJsResult` en 103 | `ActivityResult` → **104** | `7dd984bb4` | el test de main `every_event_id_is_unique…` salió rojo al juntar (mutación natural) y verde tras el cambio | — |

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

## Juntar Android y C119 (18-12-2026)

`v4/android` (12 commits: Android 20+33, 48, 21, 22, 49, el `[patch]` de cargo-makepad, el
`onAppOpen` de T10.4, y C119 40-42) se rebasó sin conflictos sobre `d0a1d31a4` y
`brasa-base-v4` avanzó por fast-forward. `v4/c119` no aportaba nada: sus tres commits son
equivalentes por `git cherry` a los de `v4/android`. El único choque fue semántico y lo cazó un
test de main (W4).

| Puerta (con `slot.sh`) | rc | Resultado |
|---|---|---|
| `cargo check -p makepad-widgets --target x86_64-pc-windows-msvc` | 0 | Finished (sobre `aeb6cd02e`; W4 sólo cambia dos números) |
| `cargo check -p makepad-widgets --target wasm32-unknown-unknown` | 0 | Finished (ídem) |
| `cargo check -p makepad-widgets --target aarch64-linux-android` | 0 | Finished (ídem) |
| `cargo test -p makepad-platform --lib` | 0 | 683 passed sobre `7dd984bb4` (1 failed antes de W4: el choque de ids) |
| `cargo test -p makepad-platform --test no_temp_dir_on_web` | 0 | 2 passed |
| `cargo test -p makepad-hal --test hal` | 0 | 31 passed |
| `cargo test -p cargo-makepad` | 101 | 81 passed, **1 failed**: `desktop_bundle::tests::a_folder_install_gets_a_launcher_entry` compara una ruta Linux con `/` y en Windows sale `\`. Fichero intacto desde `15cf31c3a` (main) y ya fallaba en `v4/android`: no es nuestro |
| `brasa-web-spike --features puente-js` construido con el `cargo-makepad` reinstalado, en Chrome 158 headless | 0 | vara 3 (`oraculo-puente-js-web.cjs --fork ../makepad-v4`) 40 ok, sin excepciones; vara 2 (`MAKEPAD_FORK=… puente-js-en-el-pin.sh --rev 7dd984bb4`) 0 |

**`cargo-makepad` de v4**: reinstalado desde la base fusionada,
`cargo install --locked --path W:/proyectos/makepad-v4/tools/cargo_makepad --root W:/herramientas/cargo-makepad-v4 --force`.
El binario queda en `W:\herramientas\cargo-makepad-v4\bin\cargo-makepad.exe` y lleva grabado
`W:\proyectos\makepad-v4` (de ahí lee el Java en cada build de APK): está atado a ESTE clon y a
la rama que tenga sacada.

⚠ `Brasa-t10-android` y `Brasa-t10-c119` (ramas empujadas y limpias) parchean makepad por ruta
a `../makepad-v4-android` y `../makepad-v4-c119`, que ya no existen: no compilan hasta
reapuntarlos a `../makepad-v4` o retirarlos.

## Gate de wasm: relojes y `temp_dir` (19-12-2026)

`tools/clippy-wasm.sh` (con `clippy.toml`, que ya prohibía `Instant`/`SystemTime`/`sleep`/`*_timeout` y ahora
también `std::env::temp_dir`) lint a `wasm32-unknown-unknown` todos los crates del workspace que entran en
el grafo de `makepad-widgets` **con las features resueltas de ese grafo** (con las de cada crate sale ruido
de código nativo: XR, vídeo). Salida 0 verde · 1 llamada prohibida · 75 no se pudo (`ESTADO:
no-verificado motivos=…`). Tarda unos 3 min en frío. Aparte, `tools/check_vj_wasm_time.sh` (de main) cubre
las apps web de demostración.

Medido el 19-12 sobre `0c4122b35`, en 9 vueltas (cargo no lintea los dependientes de un crate que
falla): **71 avisos en 10 crates** (cada reloj da dos, método y tipo: unos 45 sitios; 26 avisos en
`makepad-platform`, 22 en `widgets-core`). Antonio hablaba de ~154 llamadas: esa cifra cuenta todo
el workspace, no el grafo de `makepad-widgets`. Resultado en `7d05d4877`: verde.

- **Arreglados (se ejecutaban en web)**: `spinner.rs` `clock_hhmm` (el «Guardado a las HH:MM» del
  `Spinner` leía `SystemTime::now`: pánico al guardar) → `Cx::time_now()`; `inspect_registry::now_ms`
  → reloj del script en wasm.
- **`#[allow]` con motivo, protegido por un `cfg!`/una puerta**: `splash.rs` (`wasm32` ya devuelve antes),
  `draw_list.rs` (sólo con `MAKEPAD_TRACE`), `frame_sources.rs`/`present_trace.rs`/`draw_times.rs`
  (diagnósticos que sólo arrancan por entorno o por el socket nativo de `makepad inspect`),
  `restart.rs` (sólo `cfg(relax)`), `audio_deadline.rs` (el hilo no arranca en web), `civil_time::now_secs`
  (sólo lo llaman apps de escritorio), `shader_ir_spirv::spirv_val` (apoyo de tests).
- **`#[allow]` NO DEMOSTRADO** (marcados `NOT PROVEN` en el código; revisar): `screen_cap.rs` y
  `live_annotate.rs` (file-level; herramientas de desarrollo tras Ctrl+F10 / Shift+F10, con ramas wasm
  propias pero sin trazar la entrada web), `tsdf::mesh_time_base`, `cpu_budget::park_for`,
  `platform/video` (`surface::wait`, `encode_intra_frame_mp4`), `inspect_query::run_on`.
- Mutación (`SystemTime::now()` sin `allow` en `spinner.rs`): salida 1, `disallowed method` en `spinner.rs:614`;
  revertida.
- Los `#[allow]` a nivel de fichero ocultan una regresión futura en ese fichero; son la deuda a pagar.

## P1-P4: comprobado en la punta (19-12-2026)

`git merge-base --is-ancestor` de `9e924a2c8` (P1), `1fa205959` (P2), `f14483889` (P3) y `1863dd93f` (P4)
contra `HEAD`: los cuatro son ancestros. P1 vive en `widgets/core/src/desktop_button.rs:232`
(`fallback_name`) y se usa en `semantics` (`:257`); el test
`desktop_button::tests::every_caption_button_type_has_a_distinct_name` pasa (1 passed) en la punta.
Sigue en inglés a propósito (Antonio: los botones de ventana por el i18n de Brasa; falta, y
el idioma de la barra lo decide Brasa con `a11y: {label}`, que gana al fallback).

## Pila del hilo principal en wasm, y nivel de título en Windows (27-12-2026)

- `libs/stack_budget`: en `wasm32` no había rama y `os_stack_range` devolvía `(0, 0)`, así que el hilo
  principal (1 MiB) se trataba como un hilo de 64 KiB y el presupuesto para bajar por el árbol se quedaba en
  32. Resultado en el navegador: «widget tree nested too deeply», insignias vacías y filas que no se
  repintaban al cambiar de tema (visto en `comic_demo` de Brasa). Ahora se leen `__stack_low` y
  `__stack_high`, que pone `wasm-ld`. Un worker tiene la pila en otro sitio y sigue con el valor prudente.
- `platform/hal/…/win32/a11y.rs`: se publica `UIA_HeadingLevelPropertyId`. Antes sólo salía `Level`, que el
  Narrador y NVDA no usan para saltar de título en título.

## La espera de 500 ms antes del primer fotograma (01-01-2027)

- `platform/src/os/hal/event_loop.rs`: una petición de fotograma sólo cuenta como hecha si se hizo. Al arrancar hay trabajo
  antes de que el HAL confirme la ventana: no se pedía nada a nadie, se apuntaba como pedido y el primer fotograma esperaba
  `REREQUEST` (500 ms). Es el cambio de `upstream/work` (`fc3825f51`); **se borra cuando la base lo traiga**. Medido en
  Windows con `banco_arranque` de Brasa: 1.149 → 672 ms del proceso al primer fotograma (n=5, dos tandas alternadas).

## La primera apertura: compilar antes lo que se va a ver (01-01-2027)

Medido con `banco_arranque` y `banco_fluidez` de Brasa en el S9+, recién instalada
(`docs/evidencia/2027-01-01-t718-primera-apertura/` en Brasa). Dos cambios; `upstream/work` del 22-12 no trae ninguno:

- **A** · `platform/hal/src/backend/vulkan/mod.rs`, `pipeline_wanted`: Vulkan atiende el aviso de «este sombreador lo espera un
  fotograma», como ya hacía Direct3D 11. Antes caía en el método vacío del trait.
- **B** · `event_loop.rs` (`hal_draw_frame`), `frame_build.rs` (`fb_compile_shaders`) y `draw_shader.rs` (`take_queued`): hasta el
  primer fotograma de la app sólo se encolan los sombreadores que dibuja o por los que alguien ha preguntado
  (`is_draw_shader_window_ready`); el resto, al salir ese fotograma. Vale para todo lo que usa el HAL; la web no pasa por aquí.
- Tests: `a_wanted_pipeline_compiles_before_those_queued_ahead_of_it` (sólo Linux/Android, pide un Vulkan de verdad) y
  `a_launch_queues_only_what_its_first_frame_draws_or_asks_about`.

## Los márgenes del sistema sólo repiten `script_mod` si alguien los nombra (02-01-2027)

En Android los márgenes llegan después de `Startup`, y cada cambio repetía todo `script_mod`: 58 ms de cada apertura en el S9+
(646 → 584, 12 de 12 corridas alternadas; `docs/evidencia/2027-01-02-t718-segunda-ronda/` en Brasa).

- `widgets/core/src/window.rs` (`safe_insets_changed`): si ningún texto del DSL cargado contiene `SAFE_INSET_PAD_`, sólo se redibuja.
  `Cx::scripts_name_safe_insets` y `ScriptCode::any_text_contains` son la búsqueda (unos 0,4 ms). Un nombre armado a trozos en
  ejecución no se ve; un comentario que lo nombre cuenta como uso.
- Tests: `safe_inset_tests` (2), con tres mutaciones rojas. En el S9+, `examples/counter`, que sí lo nombra, sigue apartando su botón
  de la barra de estado. Girar el S9+ no cambia los márgenes, así que ahí no ahorra nada; con muesca, sin probar.

## Windows: la gráfica se abre en otro hilo mientras se monta la app (02-01-2027)

Aprobado por Antonio. `banco_arranque` de Brasa, Quadro P2200, 10 parejas alternadas: 492 → 321 ms del proceso al primer fotograma; según
`PrintWindow`, 515 → 325 hasta el contenido definitivo, menos en 10 de 10 y la misma imagen.

- `d3d11/device.rs` (`open_ahead`, `take_or_new`) hace el dispositivo en un hilo; `hal_open` lo recoge. Qué hacer si falla lo sigue
  decidiendo `D3d11::new`: los mismos intentos, el mismo diálogo.
- `event_loop.rs` (`hal_mount_ahead`) monta la app con `Event::AppMount`, interno: sólo lo atiende el cierre de `app_main!`. `Startup` llega
  como siempre y encuentra la app hecha.
- 🔴 **Montar compila los sombreadores**, y para qué lenguaje lo dice `hal.info`. Sin ponerlo antes salen en Metal, fallan todos y la ventana
  se enseña vacía (y antes: parecía una mejora mayor). Lo fijo de D3D11 sale de `info_before_device`, la misma función que usa la sesión.
- No se adelanta: apps hospedadas, `--remote`, guiones, ventanas ocultas, servicios que sobreviven al escritorio, ni otro HAL ya abierto.
- Una app que lea `gpu_info` **dentro de `script_mod`** o al construirse ve los valores por defecto; en `Startup` ya están.
- Tests: `a_session_takes_the_device_made_ahead_once`, `an_app_is_mounted_ahead_for_the_dialect_of_its_session`,
  `an_app_mounted_ahead_is_built_once_and_hears_only_startup`; seis mutaciones, las seis rojas.

## `cargo makepad wasm --pack` con Brasa: el wasm moría al montar (02-01-2027)

Visto con nombres en Chrome de escritorio (`docs/evidencia/2027-01-02-t718-web-pack/` en Brasa). Eran dos fallos, uno tapando al otro:

- **No se recortaba ningún módulo, y no lo decía.** Los módulos se buscan por el nombre de su función y Brasa enlaza con `strip = true`.
  `compile.rs`: con `--pack` o `--keep-names` se enlaza siempre con nombres; `wasm_strip/src/opt/mod.rs`: si no encuentra ninguno, falla y dice
  por qué; `pack.rs`: `--keep-names` ya no los pierde en el recorte. Esto no está en `upstream/work` (02-01-2027).
- **La poda de la tabla de funciones mataba funciones vivas**: de un array en los datos (`makepad_draw::SCRIPT_MOD_STEPS`) sólo miraba los
  primeros 16 bytes, y la app caía en `theme_mod`. `units.rs` (`registration_only`) es el arreglo de `upstream/work`, que llegó a lo mismo
  por su cuenta; **se borra cuando la base lo traiga**. De paso, el recorte baja de más de 6 minutos a 10 segundos.
- Tests: `registered_modules_need_the_names_of_their_functions`, `a_registration_strip_keeps_functions_only_the_data_names`; dos mutaciones rojas.
