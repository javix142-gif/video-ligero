# Video Ligero — estado del proyecto

Versión 0.1.0. Motor Rust sin crates externos; interfaz Win32 nativa para Windows y GTK3 para Linux.

## Estado comprobado
- Linux x86_64: compilación Release, pruebas automatizadas y pruebas funcionales de interfaz completadas.
- Windows x64 MSVC: compilación Release completada en GitHub Actions con Rust 1.100.1.
- Windows: 8 pruebas automatizadas aprobadas; 1 prueba de archivo lógico de 10 GB omitida por espacio de disco.
- Windows: prueba automatizada de arranque de la interfaz aprobada.
- ZIP portable Windows generado y verificado; SHA-256: `9363d5f1e49978dea66171cc4519ddc20e8c5f871454ffe1074a39b75a597250`.
- Instalador MSI per-user construido y probado en GitHub Actions (run 49635097253): instalación silenciosa, verificación de archivos/FFmpeg, arranque `--smoke-test` y desinstalación, todo PASS. MSI SHA-256: `34b97bf5c6edb900e80aa5f598c54825289b1438648689407641e605c8001f1e`.

## Distribución
- ZIP portable: `Video_Ligero_0.1.0_Windows_x64.zip`.
- MSI per-user: `VideoLigero_0.1.0_x64.msi`; destino `%LOCALAPPDATA%\Programs\Video Ligero`. No requiere elevación por diseño.
- Ambos contienen el mismo ejecutable y los mismos binarios FFmpeg/FFprobe. El MSI no evita detecciones antivirus ni sustituye una firma de confianza.

## Pendiente
- Resultado del build y prueba de instalación MSI.
- Prueba manual completa en un equipo Windows físico.
- Medición de rendimiento con archivos reales grandes.
- Pruebas adicionales de HDR, múltiples pistas, subtítulos y códecs no cubiertos.

Ver `README.md` y `VALIDACION.md` para uso, evidencia y limitaciones.


## Versión HTML / WebAssembly en desarrollo

- Aplicación web local en `web/`: interfaz en español, FFmpeg WebAssembly 0.12.10, motor incluido en el ZIP y servidor HTTP loopback.
- Funciones previstas: compresión H.264/AAC con objetivos 30%, 52%, 75%; división en 2–5 partes; MP4/MOV/MKV/AVI; descarga local de resultados.
- Límite de producto HTML: 1 GB por archivo, recomendado hasta 500 MB. No admite videos de 10 GB; ffmpeg.wasm tiene límite documentado de 2 GB y restricciones de memoria del navegador.
- Pendiente: build CI, pruebas unitarias, empaquetado ZIP y validación del servidor local. No declarar funcionamiento integral hasta completar Actions.
