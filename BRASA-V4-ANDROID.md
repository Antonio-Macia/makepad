# BRASA-V4-ANDROID — T10.4 (ola 2): Android y C119 sobre makepad `main`

Rama `v4/android` del fork (`Antonio-Macia/makepad`), rebasada sobre `brasa-base-v4` (`be5b15b3d`) el
18-12-2026. Un parche por commit. Lo de Brasa (arnés y manifiesto) vive en la rama LOCAL
`t10/android` de Brasa (commit `e1436086`, worktree `W:\proyectos\Brasa-t10-android`, desde `ensayo/v4-main`),
sin empujar. El pin de Brasa NO se ha movido.

Aparato: Galaxy S9+ (SM-G965F, Android 10, API 29, Mali-G72, pantalla de 60 Hz únicamente),
APK de depuración de `brasa-device-spike` con el demo `app_t104.rs`. Evidencia cruda (logcat y
capturas) en `W:\proyectos\Brasa-t10-android\_tmp\s9\` (sin versionar).

## Parches

Los hashes son los de `v4/android` tras el rebase (`git log brasa-base-v4..v4/android`).

| Parche | Commit | Qué | Puerta | Hierro (S9+) | Sin verificar |
|---|---|---|---|---|---|
| 20+33 `ActivityResult` | `374640c9c` | `onActivityResult` → native `onActivityResult` → evento HAL `ActivityResult = 166` → `Event::ActivityResult` (código **104** desde el 18-12: 103 chocaba con `AppJsResult` al juntar las ramas; en main 71 y 77 están cogidos) | compila android/host/wasm; `makepad-hal --test hal` 31/31 (tabla de eventos 115→116) | **sí**: `startActivityForResult(GET_CONTENT, 4242)`, ATRÁS por adb → `ActivityResult req=4242 res=0 uri=""` en pantalla y logcat (`02-resultado.png`); también llega a la actividad original tras cerrar un duplicado | resultado `RESULT_OK` con URI (hace falta elegir un fichero a mano) `[antonio]` |
| 48 `Destroy` | `6be9c0d3e` | sobre `sCurrent` de main: re-registro en `onStart` + contador de vivas | compila | **sí** (T9.17k): A + `am start -a VIEW` apila B; se cierra B → log `another MakepadActivity is still alive…; native loop kept running`, luego `re-registering with the native side`, y A sigue: `toque 3..6`, `fps=59.6`, mismo pid. **Mutación** (misma APK sin el Java del 48, paquete propio `dev.brasa.t104`, guión `t917k.sh`): 2 actividades apiladas, se cierra B → `Process dev.brasa.t104 has died: fore TOP`, A desaparece (`logcat-t917k-mutante.txt`). El 48 es lo que separa las dos | el control con el 48 en el MISMO guión quedó contaminado: otra sesión abrió su app en el S9+ a mitad (ver «Teléfono compartido»). El verde del 48 es el de la corrida anterior, con otra secuencia |
| 21 `.java`/`.js` de la app | `4a2f0deda` | `java_dirs`/`js_dirs` en `[package.metadata.makepad.*]`; main ya tenía `extra_sources` sin usar | `cargo test -p cargo-makepad` 81/82 (el 1 rojo es de upstream, ver abajo) | **sí**: el build dice `Java de la app: 1 fichero(s)` + `4 fichero(s)` (brasa-android) y la firma de C149 y el GET_CONTENT corren desde esas clases | `js_dirs` en un build wasm real (encaja con el parche 50 de la base, que carga `app_js/`, sin probar juntos) |
| 22 escala de letra (D45) | `3e5362334` | `Configuration.fontScale` → `AndroidParams.font_scale` (HAL y Cx) y `DisplayContext::text_scale`, `Default` a mano (nunca 0) | compila | **sí**: el S9+ tiene `settings get system font_scale` = 0.9 y la app lee `text_scale=0.8999999761581421`; `settings put … 1.3` en caliente → `1.2999999523162842` sin recrear la actividad; restaurado a 0.9 (`03-fontscale-1.3.png`) | aplicarlo a los widgets (decisión D45/T4.13, no de este parche) |
| 49 API 34 | `d3a1abd83` | kit `android-34`/`build-tools 34.0.0`; además el test de main que aún importaba `ANDROID_SDK_URLS_33` y la ayuda de `--sdk-path` | APK con `compileSdkVersion=34` y `foregroundServiceType=0x40000000` (aapt2 dump) | sí (la APK instala y corre) | `specialUse` arrancando el servicio (no se arrancó: lo medido en el F7 el 08-12 sigue siendo la única medida) |
| 23 `[patch]` duplicado | `ac08b32c7` | **fuera de la lista**: cherry-pick limpio, es de cargo-makepad | tests cargo-makepad | n/a (Brasa no es su propio workspace) | si nosvibra/hc2-admin tienen esa forma |
| **nuevo** `onAppOpen` | `a21410e0e` | **hallazgo**: el Java de main llama `MakepadNative.onAppOpen` y ningún módulo del HAL lo registra → `am start -a VIEW -d <uri>` mata la app (`UnsatisfiedLinkError`, medido). Se registra y emite `HalEvent::AppOpen` como Apple | compila | **sí**: tras el arreglo el mismo `am start` ya no mata la app y apila B | que `Event::AppOpen` llegue con la URI a Brasa (`deep_link.rs`); quedan sin dueño `onH264Encoder*`, `onHttp*`, `onWebSocket*` |
| 40 `VecRGBAf16` (C119) | `b5059a6f4` | de `v4/c119` (otro agente): `TexturePixel::RGBAf16` → `format::RGBA16F` del HAL, sin tocar backends | compila Windows/android/wasm | no aplica al S9+ | Vulkan/GL/Metal ejecutados |
| 41 `deep_color` (C119) | `003990005` | `format::RGB10A2` en D3D11: imagen retenida + swapchain R10G10B10A2, vuelta a 8 bits avisando | `cargo test -p makepad-platform --lib window` 60/60; test de la conversión 10→8 con mutación | `superficie_f16_demo` compila y arranca en Windows, HAL recibe `deep_color=true` sin volver a 8 bits | **monitor de 10 bits + contador de bandas de C119**; que la imagen sea de verdad R10G10B10A2 |
| 42 aviso fuera de Windows | `04489ccdf` | main no tiene `os/gpusim`: sólo se porta el aviso | compila | — | — |

`globo_paridad` (lectura GPU) **no necesitaba parche**: `ReadbackChannelOrder`/`ReadbackOrigin`
eran de v3; en main la lectura es fija (filas de arriba abajo, RGBA8). En la rama `t10/c119` de
Brasa sale `ESTADO: verde` en Windows.

## Medidas del S9+ que no son de un parche

- **Biometría**: el S9+ NO tiene bloqueo de pantalla (`locksettings get-disabled` = true), así que
  `createConfirmDeviceCredentialIntent` devuelve nulo y la huella no se puede pedir.
  `[antonio]`: poner un PIN/huella en el S9+ (o usar el F7), arrancar `app_biometria` (está en
  `crates/brasa-device-spike/src`, cambiar el `mod` activo de `lib.rs`) y poner el dedo. El
  camino del resultado ya está medido con GET_CONTENT.
- **Firma de keystore (C149)**: `prueba_de_campo()` en el S9+ y la línea verificada **en el PC por
  `p256`** (`BRASA_C149_LINEA=… cargo test -p brasa-android --lib verifica_la_linea_del_telefono
  -- --ignored`): `VERIFICADO por p256`. Primera medida de C149 en aparato (antes «no medido»).
- **Refresco alto**: el S9+ sólo tiene modos de 60 Hz (`dumpsys display`). Sin verificar: hace
  falta el Poco F7 (`setFrameRateBoost` de main, el parche 14 se borró).
- **Vulkan contra GLES y temperatura**: ver «Medida de backends» al final.

## Receta: compilar una APK de Brasa contra main

1. **`cargo-makepad` de main, sin pisar el de v3** (nosvibra y hc2-admin siguen con el de
   `W:\herramientas\cargo\bin\cargo-makepad.exe`):

   ```
   cargo install --path W:/proyectos/makepad-v4/tools/cargo_makepad \
     --root W:/herramientas/cargo-makepad-v4 --locked --force
   ```

   Se llama con la ruta entera: `W:/herramientas/cargo-makepad-v4/bin/cargo-makepad.exe makepad
   android …`. ⚠ El Java NO va dentro del binario: lo lee en cada build de
   `<antepasado del cwd>/tools/cargo_makepad` y si no, del `CARGO_MANIFEST_DIR` con el que se
   compiló (desde el 18-12, tras juntar `v4/android` en `brasa-base-v4`, `W:\proyectos\makepad-v4`; antes `makepad-v4-android`, retirado). Así que **el binario está atado a su árbol**:
   si ese árbol cambia de rama, la APK cambia de Java sin reinstalar nada. Al fusionar
   `v4/android` en `brasa-base-v4`, reinstalar desde `W:\proyectos\makepad-v4`. Eso es lo que
   mató la app del ensayo con `JNI_ERR` (Java de makepad-v3 con Rust de main).
2. **SDK**: con el parche 49, el kit instalado sirve tal cual:
   `--sdk-path=W:/herramientas/makepad-android/android_34_windows_x64`. Sólo sin el 49 (main a
   pelo, que pide `build-tools 33.0.1` y `android-33-ext4`) hace falta el kit 33 de junctions
   del ensayo: una carpeta con `ndk`, `openjdk`, `platform-tools`, `bundletool` como junctions al
   kit 34 (`mklink /J`), `build-tools\33.0.1` → `build-tools\34.0.0` y
   `platforms\android-33-ext4` → `platforms\android-34`. Compila contra el `android.jar` 34 sin
   decirlo: mejor no usarlo.
3. **`RUSTC_BOOTSTRAP=1`** en el entorno: cargo-makepad de main pasa `-Z allow-features=` y
   Brasa no tiene `.cargo/config.toml` como makepad.
4. En el `Cargo.toml` raíz del consumidor:
   `[patch.crates-io] makepad-android-state = { path = "<makepad>/libs/android_state" }`. Sin
   él el enlace muere con `duplicate symbol: JNI_OnLoad` (Brasa lo pide a crates.io y main por
   ruta). `brasa-android/src/entorno.rs` documenta la regla contraria: hay que reescribirla.
5. `--no-icon` ANTES de `build`:

   ```
   cd W:/proyectos/Brasa-t10-android
   RUSTC_BOOTSTRAP=1 ~/.claude/bin/slot.sh -- W:/herramientas/cargo-makepad-v4/bin/cargo-makepad.exe \
     makepad android --sdk-path=W:/herramientas/makepad-android/android_34_windows_x64 \
     --no-icon build -p brasa-device-spike
   ```

   APK: `target/android/makepad-android-apk/brasa_device_spike/apk/brasa_device_spike.apk`.
6. **Paquete propio para medir**: `--package-name=dev.brasa.t104` (o el que sea) ANTES de `build`.
   Todos los demos del arnés salen como `dev.makepad.brasa_device_spike`, y hoy otra sesión
   instaló el suyo encima del mío a mitad de una medida (el logcat lo delató: fuentes de
   `Brasa-t10-protecciones` y makepad `8801b11`).

### Teléfono compartido: el candado no funciona

`~/.claude/bin/movil.sh s9 session '…'` muere en Git Bash con `flock: command not found`
(línea 147) **y sale 0**, así que nadie tiene el turno del S9+ aunque lo pida. Hoy coincidieron
al menos tres sesiones en el aparato. Es de `~/.claude`, no de este repo: no lo he tocado.

### Lo que cambia para un consumidor con plantilla de manifiesto propia

- main usa `launchMode="singleTask"` y `configChanges` con `fontScale`; la plantilla de
  `brasa-android` (v3) lleva `orientation|screenSize|keyboardHidden`: con ella un cambio de
  letra **recrea** la actividad (el valor llega igual, por `onCreate`).
- El arnés usa `launchMode="standard"` a propósito, para poder apilar dos actividades (T9.17k).

## Tests de cargo-makepad

`cargo test -p cargo-makepad` (tras el rebase, 18-12; binario reinstalado con el 23 en `W:/herramientas/cargo-makepad-v4`): **81 verdes, 1 rojo que ya estaba en `brasa-base-v4` antes de
tocar nada**: `desktop_bundle::tests::a_folder_install_gets_a_launcher_entry` compara una ruta
Linux (`/home/x/apps/De$mo/demo`) y en Windows sale con barras invertidas. Es de upstream y de
escritorio Linux; no se toca aquí.

## Preguntas para Antonio (no las he decidido)

1. ¿`RUSTC_BOOTSTRAP=1` en un `.cargo/config.toml` de Brasa, o se queda en la receta de cada
   consumidor? Es política de toolchain.
2. ¿Plantilla de manifiesto de `brasa-android` al día con main (configChanges con `fontScale`,
   `singleTask`)? Cambia las APK de quien la copie.
3. El arreglo de `onAppOpen` es de upstream; con la parada de `makepad/makepad` se queda en el
   fork. Decide si algún día se cuenta.

## Medida de backends

S9+, misma APK (`dev.brasa.t104`), `setprop debug.makepad.hal_backend <x>`, arnés pidiendo
fotograma continuo, 90 s por backend tras cerrar el selector. Al acabar la propiedad quedó vacía
(`getprop` → nada) y la APK desinstalada.

| Backend | Prueba de que es ése | fps del arnés (cada 5 s) | Batería °C (inicio → 90 s) |
|---|---|---|---|
| Vulkan (por defecto) | `[hal-vulkan] Mali-G72 (INTEGRATED_GPU)…` | 58,7 … 59,9 | 26,4 → 26,6 |
| GL | ninguna línea `[hal-vulkan]`; `libGLES_mali.so` + `mali_winsys new_window_surface` en el pid de la app | 59,5 … 59,9 | 26,7 → 26,6 |

Los dos van al techo de la pantalla (60 Hz) con esta escena: **no discrimina**. Para que la
comparación diga algo hace falta una escena que no quepa en 16 ms (p. ej. `globo_paridad` o el
grid de 10k filas) y más de 90 s para la temperatura. Sin verificar.
