# Video Ligero — estado del proyecto

Versión 0.1.0. Motor Rust sin crates externos; interfaz Win32 nativa para Windows y GTK3 para Linux.

## Estado comprobado
- Linux x86_64: compilación Release, pruebas automatizadas y pruebas funcionales de interfaz completadas.
- Windows x64 MSVC: compilación Release completada en GitHub Actions con Rust 1.100.1.
- Windows: 8 pruebas automatizadas aprobadas; 1 prueba de archivo lógico de 10 GB omitida por espacio de disco.
- Windows: prueba automatizada de arranque de la interfaz aprobada.
- Paquete portable Windows generado, descargado y verificado. SHA-256 del ZIP: `9363d5f1e49978dea66171cc4519ddc20e8c5f871454ffe1074a39b75a597250`.

## Distribución
`Video_Ligero_0.1.0_Windows_x64.zip` contiene `VideoLigero.exe`, FFmpeg 9.1 Essentials, FFprobe, licencia, instrucciones y hashes. Extraer completo y mantener los ejecutables en la misma carpeta.

## Pendiente
- Prueba manual completa en un equipo Windows físico.
- Medición de rendimiento con archivos reales grandes.
- Pruebas adicionales de HDR, múltiples pistas, subtítulos y códecs no cubiertos.

Ver `README.md` y `VALIDACION.md` para uso, evidencia y limitaciones.
