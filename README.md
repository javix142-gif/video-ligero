# Video Ligero

Aplicación de escritorio en Rust para comprimir videos o dividirlos en partes, con procesamiento local mediante FFmpeg/FFprobe.

## Estado del proyecto

- Linux x86_64: ejecutable compilado y validado previamente.
- Windows 10/11 x64: compilación y prueba pendientes de completar en GitHub Actions.
- La distribución portable incluye VideoLigero.exe, FFmpeg y FFprobe; no requiere Rust instalado para ejecutarse.

## Compilación Windows

El workflow [Windows x64](.github/workflows/windows.yml) compila el proyecto, ejecuta pruebas automatizadas, verifica el arranque de la interfaz y publica un artefacto ZIP de la aplicación portable.

## Requisitos de ejecución

FFmpeg y FFprobe son necesarios. La distribución Windows incorpora ambos ejecutables y sus avisos/licencias correspondientes.
