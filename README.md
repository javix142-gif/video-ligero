# Video Ligero 0.1.0

Aplicación de escritorio Rust para reducir el peso de videos o dividirlos por duración. No usa servicios externos ni carga el video completo en memoria.

## Estado de esta entrega

- Linux x86_64: ejecutable compilado y probado con interfaz GTK3 y FFmpeg reales.
- Windows 10/11 x64: código de interfaz Win32 incluido, comprobado por tipos en Linux; compilación y ejecución Windows **pendientes** por ausencia del target/linker Windows y equipo remoto offline. El paquete de fuentes no contiene un EXE Windows.
- Rust sin crates externos; la GUI usa las bibliotecas del sistema (Win32 en Windows, GTK3 en Linux).
- FFmpeg y FFprobe externos, con libx264 y AAC. No se redistribuyen en esta entrega.

## Uso

1. Instala FFmpeg/FFprobe desde una fuente confiable o coloca ambos ejecutables junto a Video Ligero. Descarga oficial: https://ffmpeg.org/download.html
2. Abre Video Ligero, selecciona un MP4, MOV, MKV o AVI.
3. Elige Comprimir (30%, 52% o 75%) o Dividir (2–5 partes).
4. Elige la carpeta de destino y presiona Iniciar. Puedes cancelar durante el procesamiento.
5. Al terminar, usa Abrir resultados. Cada trabajo crea su propia subcarpeta. Los originales no se modifican ni se reemplazan resultados anteriores.

La compresión calcula el bitrate a partir del peso y duración del original; emplea H.264/AAC en dos pasadas. El tamaño y la calidad son aproximados. La división copia los streams principales sin recodificar; si los keyframes no permiten el número solicitado, informa error y no publica partes incompletas. Las duraciones de las partes no son necesariamente iguales al segundo. El audio principal se conserva si existe; no se conservan subtítulos, pistas adicionales ni adjuntos. El color HDR puede cambiar al convertir a yuv420p; no hay conversión HDR dedicada. Para fuentes muy comprimidas o con poco bitrate, un nivel alto puede resultar inviable. Se necesita espacio en disco para la salida y un margen.

## Compilar Windows

Requiere Rust/Cargo Windows x64 y su toolchain (MSVC con Visual Studio Build Tools o GNU con enlazador compatible). https://rustup.rs/ y https://doc.rust-lang.org/rustc/platform-support.html

Extrae el ZIP de fuentes. Ejecuta `COMPILAR_WINDOWS.cmd` desde el directorio extraído. El script compila sin acceder a crates.io y deja `dist\VideoLigero.exe` si la compilación termina correctamente. Requiere un toolchain ya instalado. No instala software ni evade políticas. Como alternativa, en PowerShell o terminal, dentro del proyecto:

```powershell
cargo build --release --locked --offline
```

El binario se genera en `target\release\video-ligero.exe`. Copia FFmpeg y FFprobe al mismo directorio si no están en PATH. La interfaz de Windows es Win32 nativa y visualmente utiliza los controles del sistema, no idéntica a la captura GTK.

## Ejecutar Linux

Extrae el ZIP Linux, abre la carpeta y ejecuta `./video-ligero`. Requiere GTK3, X11 o Wayland y FFmpeg/FFprobe en PATH o junto al ejecutable. El binario está compilado para Linux x86_64 GNU; no funciona en Windows.

```bash
chmod +x video-ligero
./video-ligero
./video-ligero probe archivo.mp4
./video-ligero compress archivo.mp4 /ruta/de/salida 52
./video-ligero split archivo.mp4 /ruta/de/salida 5
```

## Validación

`cargo test --locked --offline -- --nocapture` ejecuta las pruebas (FFmpeg y FFprobe deben estar disponibles). `cargo check --offline --features win-check` solo comprueba tipos del módulo Win32 desde Linux, no equivale a una compilación Windows. Ver `VALIDACION.md` y `evidencias/`.


## Versión HTML local (Windows)

Descarga el paquete desde [GitHub Actions — compilación HTML](https://github.com/javix142-gif/video-ligero/actions/runs/49645817493). Extrae el ZIP interior, extrae todos sus archivos en una carpeta y ejecuta start-video-ligero.cmd. Se abrirá Edge/Chrome con la aplicación local.

Incluye FFmpeg WebAssembly; una vez descargado el paquete, funciona sin Internet. Los videos se procesan en el navegador y no se suben a un servidor. Admite MP4, MOV, MKV y AVI, compresión 30%, 52% y 75%, y división en 2–5 partes.

**Límite HTML:** máximo 1 GB por archivo; recomendado hasta 500 MB. No admite videos de 10 GB. No abras VideoLigero.html directamente mediante file://; utiliza el lanzador incluido. Si las políticas del equipo bloquean PowerShell o servidores locales, solicita autorización a informática.
