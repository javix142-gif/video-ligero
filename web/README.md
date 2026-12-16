# Video Ligero HTML 0.2.0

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

El paquete admite archivos de hasta 3 GiB (3.221.225.472 bytes; 3,22 GB decimales), suficiente para un archivo que Windows muestre como 3,00 GB. Recomienda no superar 1 GB. La entrada se monta con WORKERFS para leer el archivo original por rangos, sin copiarlo entero a la memoria del motor. La prueba automatizada de Chromium valida selección, análisis, división y compresión de un MP4 disperso con tamaño lógico de 3 GiB. No representa 3 GiB de datos de video codificados reales ni mide rendimiento sostenido. La memoria del navegador, el códec y el espacio temporal pueden imponer límites inferiores. La división genera y descarga una parte a la vez. La compresión puede producir una salida grande y requerir memoria adicional, especialmente en el nivel suave (30%).

El motor es de un solo hilo para evitar requisitos de aislamiento de origen cruzado y reducir complejidad de ejecución local. Su velocidad será inferior a FFmpeg nativo.

## Desarrollo

Instala las dependencias con npm install, ejecuta npm test y luego npm run build. El proceso copia @ffmpeg/core al paquete y crea dist/ con HTML, JavaScript, WebAssembly y lanzador local.
