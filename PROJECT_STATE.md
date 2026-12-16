# Video Ligero — estado del proyecto

Versión 0.1.0. Repositorio: javix142-gif/video-ligero.

## Distribución nativa Rust
- Linux x86_64: compilación Release, pruebas automatizadas y pruebas funcionales de interfaz completadas.
- Windows x64 MSVC: compilación Release completada en GitHub Actions.
- Windows: 8 pruebas automatizadas aprobadas; 1 prueba de archivo lógico de 10 GB omitida por espacio de disco.
- Windows: prueba automatizada de arranque Win32 aprobada.
- ZIP portable Windows generado y verificado; SHA-256: 9363d5f1e49978dea66171cc4519ddc20e8c5f871454ffe1074a39b75a597250.
- MSI per-user construido y probado en GitHub Actions (run 49635097253): instalación silenciosa, verificación de archivos/FFmpeg, arranque --smoke-test y desinstalación, todo PASS. MSI SHA-256: 34b97bf5c6edb900e80aa5f598c54825289b1438648689407641e605c8001f1e.

## Distribución HTML / WebAssembly
- Código fuente en web/. FFmpeg WebAssembly 0.12.10, Vite 6.1.0, motor y worker empaquetados localmente.
- Versión HTML vigente: 0.2.0; FFmpeg WebAssembly 0.12.10, Vite 6.1.0 y core ESM empaquetado.
- Límite de entrada: 3.221.225.472 bytes (3 GiB; 3.22 GB decimal); recomendado hasta 1 GB.
- Entrada por WORKERFS; no se copia el archivo completo a MEMFS.
- División genera y descarga cada parte de forma secuencial, eliminando el temporal antes de continuar.
- Compresión mantiene un archivo MP4 único; las salidas grandes pueden requerir RAM adicional.
- Build, pruebas unitarias y prueba E2E en Chromium de MP4 lógico de 3 GB: PASS, run 49815465506.
- GitHub Pages publicado y actualizado: https://javix142-gif.github.io/video-ligero/
- ZIP local 0.2.0 también generado por el workflow HTML; no contiene EXE ni MSI.

## Límites y pendientes
- HTML acepta hasta 3.221.225.472 bytes (3 GiB; 3.22 GB decimal) mediante WORKERFS; se recomienda hasta 1 GB. El navegador, RAM, códec y espacio temporal pueden imponer límites inferiores.
- Prueba E2E en Chromium: carga, análisis, división 2 partes, descargas secuenciales y compresión 75% sobre un MP4 disperso de tamaño lógico 3 GiB: PASS. La fixture tiene una pista real y un átomo free disperso; valida tamaño lógico y offsets superiores a 2 GB, no 3 GiB de datos de video codificados ni rendimiento sostenido.
- La compresión suave de un archivo real de 3 GB puede producir salida cercana a 2,1 GB y exigir memoria temporal elevada. Si falla por memoria, probar 52%/75% o dividir.
- No se ha realizado una sesión manual completa de la GUI nativa en un equipo Windows físico.
- La compresión y los tamaños son aproximados; los cortes de división dependen de los fotogramas clave.

Ver README.md y VALIDACION.md para uso, evidencia y limitaciones.


## Publicación web HTTPS
- Se agregó .github/workflows/pages.yml para compilar la aplicación, ejecutar pruebas, preparar el sitio estático y publicarlo mediante GitHub Pages.
- Build y pruebas del primer intento: PASS (8/8); Vite build y preparación de artefacto: PASS.
- Despliegue detenido en actions/configure-pages@v5: el repositorio aún no tiene GitHub Pages habilitado/configurado con fuente GitHub Actions (run 49647421250).
- Acción manual única requerida del propietario: Settings > Pages > Build and deployment > Source: GitHub Actions. Luego ejecutar el workflow "Publish Video Ligero HTML".
- URL prevista: https://javix142-gif.github.io/video-ligero/ . Aún no está publicada ni verificada.
- Una vez desplegada, no requiere PowerShell, CMD, servidor local ni instalación en el computador. El video seleccionado permanece en el navegador; el sitio solo sirve la aplicación y el núcleo WebAssembly.


## Publicación HTTPS — estado vigente (15-12-2026)
- El usuario cambió el repositorio a público y seleccionó GitHub Actions en Settings > Pages.
- Se corrigió el workflow con actions/configure-pages@v5 y enablement: true.
- Ejecución 49649931565 finalizada con conclusión success: https://github.com/javix142-gif/video-ligero/actions/runs/49649931565
- Build, 8/8 pruebas unitarias, configuración de Pages, artefacto y deploy: PASS.
- URL publicada por GitHub Actions: https://javix142-gif.github.io/video-ligero/
- El navegador no sube el video seleccionado; el sitio entrega la app y el motor WebAssembly.
- Límite de entrada de la app HTML: 3 GiB (3.221.225.472 bytes; 3,22 GB decimales); recomendado hasta 1 GB. No admite videos mayores a 3 GiB.


## HTML 0.2.0 — validación de 3 GB y despliegue actualizado
- Workflow: https://github.com/javix142-gif/video-ligero/actions/runs/49815465506
- Build Vite, pruebas unitarias, FFmpeg WebAssembly ESM, Chromium E2E y deploy Pages: PASS.
- E2E comprobó carga del motor, análisis de MP4 de tamaño lógico 3 GB, división en dos archivos descargados secuencialmente y compresión 75% con descarga.
- La prueba usa MP4 disperso (3.221.225.472 bytes) con pista de video pequeña y un átomo free extendido. No representa 3 GB de datos de video codificados ni mide el rendimiento de un archivo real de ese peso.
- URL vigente: https://javix142-gif.github.io/video-ligero/
