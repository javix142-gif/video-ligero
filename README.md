# Video Ligero 0.1.0

Aplicación para comprimir videos o dividirlos en partes, con procesamiento local mediante FFmpeg. Hay dos distribuciones para Windows.

## Versión HTML local (sin instalador)

La versión HTML funciona en Edge o Chrome y no requiere Rust, Cargo, Visual Studio ni instalar FFmpeg. Descarga el paquete desde [GitHub Actions — compilación HTML](https://github.com/javix142-gif/video-ligero/actions/runs/49645084416).

1. Descarga el artefacto y extrae el ZIP interior.
2. Extrae el contenido completo en una carpeta.
3. Ejecuta start-video-ligero.cmd.
4. Pulsa Cargar motor y selecciona el video.

El motor FFmpeg WebAssembly está incluido. Una vez descargado y extraído el paquete, no necesita Internet. Los videos se procesan dentro del navegador y no se suben a un servidor. El lanzador crea un servidor HTTP limitado a 127.0.0.1 para habilitar los Web Workers del navegador.

Funciones: entrada MP4, MOV, MKV y AVI; compresión H.264/AAC con objetivos de reducción del 30%, 52% y 75%; división en 2, 3, 4 o 5 partes; descarga de los resultados.

**Límite de la versión HTML:** hasta 1 GB por archivo; se recomienda no superar 500 MB. ffmpeg.wasm tiene un límite documentado de 2 GB y el navegador puede quedarse sin memoria antes. No es adecuada para videos de 10 GB. Para archivos grandes se necesita la versión nativa.

No abras VideoLigero.html directamente mediante file://. Utiliza start-video-ligero.cmd. Si una política institucional bloquea PowerShell, servidores locales o WebAssembly, solicita autorización a informática; no intentes eludirla.

## Versión nativa Rust

La aplicación de escritorio usa Rust, con interfaz Win32 nativa en Windows y GTK3 en Linux. Comprime con H.264/AAC en dos pasadas y divide copiando los streams principales. Admite MP4, MOV, MKV y AVI. Los resultados se guardan en carpetas nuevas y el original no se modifica.

- Windows x64: compilación Release y prueba automatizada de arranque completadas en GitHub Actions.
- MSI por usuario: instalación, arranque y desinstalación automatizados completados. No requiere elevación por diseño, pero no está firmado con un certificado de confianza y no evita detecciones antivirus.
- Linux x86_64: compilación Release y pruebas automatizadas completadas.

## Código y validación

- Código fuente: https://github.com/javix142-gif/video-ligero
- Informe de validación: VALIDACION.md
- Estado de continuidad: PROJECT_STATE.md
- Código de la versión HTML: web/

La compresión ofrece tamaños objetivo aproximados; el resultado real depende del video. La división sin recodificación depende de los fotogramas clave y puede no generar el número solicitado de partes.
