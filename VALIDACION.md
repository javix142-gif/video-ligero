# Validación de Video Ligero 0.1.0

Fecha: 15-12-2026. Se distinguen las pruebas realizadas en Linux de las realizadas en Windows.

## Windows x64 — GitHub Actions

**Resultado general: PASS.** Ejecución: [49575629101](https://github.com/javix142-gif/video-ligero/actions/runs/49575629101).

| Criterio | Resultado |
|---|---|
| Entorno | GitHub-hosted `windows-2025`, Rust/Cargo 1.100.1, host `x86_64-pc-windows-msvc` |
| Recuperación del código fuente | PASS; SHA-256 verificado antes de extraer |
| FFmpeg 9.1 Essentials | PASS; SHA-256 del ZIP de distribución comprobado |
| Codificadores libx264 y AAC | PASS |
| Pruebas Rust | PASS: 8 aprobadas; 1 omitida deliberadamente |
| Compresión de video de prueba | PASS: reducción observada 29.44%, 52.49% y 75.38% |
| División de video de prueba | PASS: 2, 3, 4 y 5 partes |
| Compilación Release | PASS |
| Arranque de interfaz Win32 | PASS; prueba automatizada `--smoke-test` |
| Empaquetado portable | PASS; 8 archivos |
| Verificación de archivos del paquete | PASS; todos los SHA-256 internos coinciden |

La prueba omitida fue `sparse_large_file_and_percent_destination`, que crea un archivo lógico disperso de 10 GB; se excluyó del runner Windows por el espacio de disco. La prueba de arranque abre la interfaz y verifica que termina correctamente; no equivale a una sesión manual completa de interacción con todos los controles.

### Distribución Windows

- Artefacto: `Video_Ligero_0.1.0_Windows_x64.zip`
- Tamaño: 82,787,882 bytes (aprox. 79 MiB)
- SHA-256: `9363d5f1e49978dea66171cc4519ddc20e8c5f871454ffe1074a39b75a597250`
- Ejecutable: `VideoLigero.exe`, PE32+ GUI, x86-64, 647,168 bytes
- FFmpeg y FFprobe: 9.1 Essentials, distribución Gyan.dev; ambos incluidos
- Artefacto de Actions: ID `16896404760`; retención hasta el 22-12-2026

## Linux x86_64 — pruebas anteriores

| Criterio | Resultado |
|---|---|
| Compilación Release Linux | PASS, binario ELF x86_64 |
| Pruebas automatizadas | PASS: 9 (3 aritmética, 1 estado de UI, 5 integración multimedia) |
| Compresión real 30%, 52%, 75% | PASS: 29.88%, 53.03%, 75.80% |
| Generación y decodificación MP4 en 2–5 segmentos | PASS |
| Probe y división MOV, MKV, AVI | PASS con fixtures remuxeados |
| Video sin audio | PASS |
| Datos inválidos, cancelación, pocos keyframes, no sobrescritura y limpieza | PASS |
| Archivo lógico 10 GB | PASS en probe y división de un MP4 pequeño con átomo `free`; no representa codificación de 10 GB reales |
| Arranque GUI GTK Linux | PASS con Xvfb |
| Interacción GUI Linux | PASS; se observaron compresión y división |

## Límites y pruebas pendientes

- No se ha probado una sesión manual completa de la GUI Windows en un equipo físico.
- No se ha medido rendimiento en un video real de 10 GB ni se garantiza un tiempo de proceso universal.
- No se ha evaluado HDR, múltiples pistas, subtítulos ni todos los códecs posibles en los cuatro contenedores admitidos.
- La reducción de tamaño y la calidad son aproximadas. Los puntos de división dependen de los keyframes.
- No hubo revisión independiente del código.

## Decisiones de implementación

No fue posible recuperar egui/eframe, rfd, serde_json y tempfile desde crates.io por indisponibilidad DNS en el entorno original. Se usó Rust estándar, Win32 y GTK3 nativos, lectura de campos de FFprobe y temporales RAII propios; el proyecto quedó sin dependencias externas de crates.io.

## Referencias técnicas

- https://ffmpeg.org/ffmpeg.html
- https://ffmpeg.org/ffmpeg-formats.html
- https://doc.rust-lang.org/rustc/platform-support/windows-msvc.html
- https://www.gyan.dev/ffmpeg/builds/


## Instalador MSI por usuario — validación automatizada

**Resultado: PASS.** Ejecución: [49635097253](https://github.com/javix142-gif/video-ligero/actions/runs/49635097253). WiX Toolset 5.0.2 generó el MSI y el runner Windows completó la instalación silenciosa per-user, comprobó los archivos instalados y FFmpeg, ejecutó `VideoLigero.exe --smoke-test` y desinstaló el producto, comprobando que el EXE ya no permanecía en la carpeta. La instalación se dirige a `%LOCALAPPDATA%\\Programs\\Video Ligero` y está diseñada para no requerir elevación.

- MSI: `VideoLigero_0.1.0_x64.msi`, 70,270,976 bytes.
- SHA-256 del MSI: `34b97bf5c6edb900e80aa5f598c54825289b1438648689407641e605c8001f1e`.
- Artefacto de Actions: `16924872345`; SHA-256 del ZIP: `3a3e86e467e5343482c2549ddb88816b4fc608e447b784dc98e260670e4a4ef7`.
- El MSI no está firmado con un certificado de una autoridad de confianza y contiene el mismo EXE que el ZIP portable.

**Limitación de seguridad:** el MSI no está firmado con un certificado de una autoridad de confianza y contiene el mismo ejecutable PE que el ZIP portable. No se garantiza que Defender, SmartScreen ni las políticas corporativas permitan su descarga, instalación o ejecución. El cambio de contenedor no es un mecanismo para evitar detecciones.


## Versión HTML / WebAssembly — validación de build

**Resultado CI: PASS.** Ejecución: [49645817493](https://github.com/javix142-gif/video-ligero/actions/runs/49645084416), commit 9396ddbc8837dbfeb48e537936249c2be0814817.

| Verificación | Resultado |
|---|---|
| Instalación npm en Windows runner, Node 22 | PASS |
| Pruebas unitarias Node | PASS: 8/8 |
| Build Vite 6.1.0 | PASS |
| Worker FFmpeg empaquetado | PASS, 2,374 bytes |
| Núcleo FFmpeg WebAssembly | PASS, 32,232,419 bytes |
| Servidor local PowerShell/TCP | PASS |
| GET de index.html | HTTP 200 |
| HEAD de ffmpeg-core.wasm | HTTP 200, MIME application/wasm |
| ZIP portable | PASS, 10,421,044 bytes |

- Paquete: Video_Ligero_HTML_0.1.0.zip.
- SHA-256 del paquete: e0e331f111c4794dc55ca626208c864f62664fc0e988a61ca426328b6dfba9c9.
- SHA-256 de ffmpeg-core.wasm: 9f57947a5bd530d8f00c5b3f2cb2a3492faa7e5d823315342d6a8656d0a6b7b7.
- Artefacto de Actions ID 16931030713; el ZIP descargado del artefacto se extrajo y su ZIP interior se verificó con unzip -t. No contiene EXE ni MSI.

**Alcance de las pruebas:** se validaron las pruebas unitarias de cálculos y argumentos, el empaquetado, los recursos y el servidor local. No se ha validado todavía una sesión real de Edge/Chrome que cargue el core, procese un video de prueba y descargue la salida. Por ello, el paquete queda disponible para una primera prueba controlada con un video pequeño, no se declara probado integralmente el procesamiento multimedia en navegador.

**Límites:** la aplicación HTML impone un máximo de 1 GB por archivo y recomienda hasta 500 MB. La FAQ oficial de ffmpeg.wasm documenta un máximo de entrada de 2 GB debido a límites de WebAssembly, con posibles restricciones inferiores por RAM. Los videos de 10 GB requieren la versión nativa.


## Publicación HTTPS con GitHub Pages

Workflow: https://github.com/javix142-gif/video-ligero/actions/runs/49647421250

| Paso | Resultado |
|---|---|
| Instalación de dependencias | PASS |
| Pruebas unitarias | PASS: 8/8 |
| Build Vite y FFmpeg WebAssembly | PASS |
| Preparación de sitio estático (index, assets y core WASM) | PASS |
| Configurar GitHub Pages | BLOCKED: Pages no está habilitado en el repositorio |
| Deploy | No ejecutado |

GitHub devolvió "Get Pages site failed ... Not Found" en actions/configure-pages@v5. La documentación oficial indica que la fuente del sitio debe habilitarse en **Settings > Pages > Build and deployment > Source: GitHub Actions**. No se ha publicado ni verificado una URL activa.

Una vez que el propietario guarde esa configuración, debe ejecutarse nuevamente el workflow. URL esperada: https://javix142-gif.github.io/video-ligero/ .


## Revalidación de publicación HTTPS — 15-12-2026

Workflow: https://github.com/javix142-gif/video-ligero/actions/runs/49649931565

| Paso | Resultado |
|---|---|
| Instalación de dependencias | PASS |
| Pruebas unitarias | PASS: 8/8 |
| Build Vite + FFmpeg WebAssembly | PASS |
| Preparación del sitio estático | PASS |
| Configuración de GitHub Pages | PASS |
| Subida de artefacto Pages | PASS |
| Deploy Pages | PASS |

GitHub Actions reportó "Reported success!" y creó el despliegue para el commit 0af5566a8a990b1071537f47513947ee1c3449d8. URL publicada: https://javix142-gif.github.io/video-ligero/

La apertura HTTP directa no pudo comprobarse desde el entorno de esta sesión por una limitación de acceso de red; el estado de despliegue está confirmado por el job deploy de GitHub Actions.


## HTML 0.2.0 — validación de entrada de 3 GB

**Resultado: PASS.** Workflow: https://github.com/javix142-gif/video-ligero/actions/runs/49815465506

| Prueba | Resultado |
|---|---|
| Pruebas unitarias Node | PASS |
| Build Vite + FFmpeg core ESM | PASS |
| Fixture MP4 disperso, tamaño lógico 3.221.225.472 bytes | PASS |
| Carga del motor en Chromium | PASS |
| Selección y análisis del MP4 de 3 GB mediante WORKERFS | PASS |
| División en dos partes | PASS |
| Generación y descarga secuencial de las dos partes | PASS |
| Compresión al 75% y descarga | PASS |
| Publicación GitHub Pages | PASS |

**Alcance y limitaciones de la prueba:** la fixture es un MP4 válido con una pista de video corta y un átomo free extendido que lleva el tamaño lógico del archivo a 3 GiB mediante almacenamiento disperso. La prueba demuestra que Chromium, WORKERFS y el motor FFmpeg pueden abrir, analizar y procesar un archivo cuyo tamaño lógico supera 2 GB. No representa 3 GiB de datos de video codificados, no mide lectura secuencial sostenida de 3 GB y no garantiza idéntico rendimiento en todos los equipos.

La entrada HTML queda limitada a 3.221.225.472 bytes (3 GiB; 3.22 GB decimal); se recomienda hasta 1 GB. La división genera y descarga una parte a la vez para limitar memoria. La compresión mantiene un archivo de salida único: en una entrada real de 3 GB, la reducción suave del 30% puede producir un resultado cercano a 2,1 GB y necesitar memoria adicional al preparar la descarga. Si el navegador no dispone de suficiente RAM, probar 52%/75% o dividir.

**Publicación vigente:** https://javix142-gif.github.io/video-ligero/
