# Video Ligero HTML 0.1.0

Aplicación web local para comprimir o dividir videos mediante FFmpeg WebAssembly. Los archivos se procesan dentro del navegador y no se suben a un servidor.

## Ejecutar

Extrae el paquete completo y ejecuta start-video-ligero.cmd. El script inicia un servidor HTTP en 127.0.0.1 y abre Edge/Chrome. No requiere instalación de dependencias ni permisos de administrador por diseño.

No abras VideoLigero.html directamente con file://: el navegador restringe los Web Workers necesarios. Usa el lanzador incluido.

## Funciones

- Entrada MP4, MOV, MKV y AVI.
- Compresión H.264/AAC a MP4 con objetivos aproximados de reducción del 30%, 52% y 75%.
- División en 2, 3, 4 o 5 partes, sin recodificación y con cortes condicionados por fotogramas clave.
- Descarga individual de resultados.

## Límites técnicos

El paquete limita los archivos a 1 GB y recomienda no superar 500 MB. ffmpeg.wasm tiene un límite de entrada documentado de 2 GB por restricciones de WebAssembly; la memoria disponible del navegador puede imponer un límite inferior. No es una alternativa para videos de 10 GB.

El motor es de un solo hilo para evitar requisitos de aislamiento de origen cruzado y reducir complejidad de ejecución local. Su velocidad será inferior a FFmpeg nativo.

## Desarrollo

Instala las dependencias con npm install, ejecuta npm test y luego npm run build. El proceso copia @ffmpeg/core al paquete y crea dist/ con HTML, JavaScript, WebAssembly y lanzador local.
