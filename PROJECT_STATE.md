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
- Build HTML completado en GitHub Actions run 49645817493: PASS.
- Pruebas unitarias Node: 8/8 PASS.
- Verificación del paquete: HTML, JS, worker y core WASM presentes; WASM 32,232,419 bytes; SHA-256 9f57947a5bd530d8f00c5b3f2cb2a3492faa7e5d823315342d6a8656d0a6b7b7.
- Servidor local PowerShell/TCP probado en Windows: entrega index.html y ffmpeg-core.wasm con MIME application/wasm.
- ZIP portable HTML generado y descargado: Video_Ligero_HTML_0.1.0.zip; 10,421,044 bytes; SHA-256 e0e331f111c4794dc55ca626208c864f62664fc0e988a61ca426328b6dfba9c9.
- Artefacto Actions ID 16931030713, disponible hasta 2026-12-22.
- El ZIP contiene 11 archivos y no incluye EXE ni MSI.

## Límites y pendientes
- HTML limita la entrada a 1 GB y recomienda hasta 500 MB. ffmpeg.wasm documenta un máximo técnico de 2 GB; la memoria del navegador puede limitar antes. No procesa videos de 10 GB.
- El build y el servidor local están validados, pero no se ha realizado una prueba integral de compresión/división de un video real en Edge/Chrome. La primera prueba de procesamiento debe hacerse con un video pequeño.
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
- Límite de entrada de la app HTML: 1 GB; recomendado hasta 500 MB. No admite el objetivo original de 10 GB.
