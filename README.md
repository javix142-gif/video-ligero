# Video Ligero 0.1.0

Aplicación de escritorio en Rust para comprimir videos o dividirlos en partes, con procesamiento local mediante FFmpeg y FFprobe. No utiliza servicios externos ni carga el video completo en memoria.

## Estado de la versión

- **Linux x86_64:** compilación Release y pruebas funcionales completadas.
- **Windows 10/11 x64:** compilación MSVC completada; pruebas automatizadas y prueba de arranque de la interfaz aprobadas en GitHub Actions.
- **Distribución Windows:** paquete portable con `VideoLigero.exe`, `ffmpeg.exe`, `ffprobe.exe`, licencia e instrucciones. No requiere Rust, Cargo ni Visual Studio para ejecutarse.

## Descargar y ejecutar en Windows

Descarga el artefacto **Video_Ligero_0.1.0_Windows_x64.zip** desde [la ejecución de GitHub Actions](https://github.com/javix142-gif/video-ligero/actions/runs/49575629101). Extrae el ZIP completo y ejecuta `VideoLigero.exe`. Mantén los tres ejecutables en la misma carpeta.

La interfaz permite seleccionar un MP4, MOV, MKV o AVI y elegir entre comprimir (reducciones orientativas de 30%, 52% o 75%) o dividir (2 a 5 partes). Los archivos originales no se modifican. Los resultados se guardan en una carpeta exclusiva por trabajo.

## Notas técnicas

- La compresión usa H.264/AAC en dos pasadas. El tamaño final es aproximado y depende del contenido.
- La división copia los streams principales sin recodificar; la disponibilidad de puntos de corte depende de los keyframes.
- No se conservan subtítulos, pistas adicionales ni adjuntos. No hay conversión HDR dedicada.
- FFmpeg 9.1 Essentials se distribuye junto al programa; se incluye su archivo de licencia. Ver `LEEME.txt` dentro del paquete.
- El detalle de pruebas, límites y SHA-256 está en [VALIDACION.md](VALIDACION.md).

## Desarrollo

El proyecto usa Rust estándar, GUI Win32 nativa en Windows y GTK3 en Linux. Para compilar desde fuentes se requiere un toolchain nativo de la plataforma y FFmpeg/FFprobe para ejecutar las pruebas multimedia.
