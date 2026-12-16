import { FFmpeg } from "@ffmpeg/ffmpeg";
import {
  MAX_INPUT_BYTES, RECOMMENDED_INPUT_BYTES, bitratePlan, buildCompressionArgs, buildFastArgs, buildSplitPartArgs,
  extensionOf, formatBytes, formatDuration, isSupportedFile, parseMediaInfo,
  parseProgressMessage, safeStem, splitRanges, targetBytes
} from "./engine.js";
import "./style.css";

const byId=(id)=>document.getElementById(id);
const ui={
  strategy:byId("strategy"),fps:byId("fps"),resolution:byId("resolution"),engineChoice:byId("engineChoice"),perfStats:byId("perfStats"),
  engineStatus:byId("engineStatus"),loadEngineBtn:byId("loadEngineBtn"),fileInput:byId("fileInput"),
  dropzone:byId("dropzone"),dropTitle:byId("dropTitle"),dropHint:byId("dropHint"),selectFileBtn:byId("selectFileBtn"),
  fileInfo:byId("fileInfo"),fileName:byId("fileName"),fileMeta:byId("fileMeta"),removeFileBtn:byId("removeFileBtn"),
  fileWarning:byId("fileWarning"),modeTabs:[...document.querySelectorAll(".mode-tab")],
  compressPanel:byId("compressPanel"),splitPanel:byId("splitPanel"),
  levelOptions:[...document.querySelectorAll(".level-option")],splitParts:byId("splitParts"),
  estimateLabel:byId("estimateLabel"),estimateValue:byId("estimateValue"),startBtn:byId("startBtn"),
  cancelBtn:byId("cancelBtn"),progressPanel:byId("progressPanel"),progressStatus:byId("progressStatus"),
  progressPercent:byId("progressPercent"),progressBar:byId("progressBar"),progressNote:byId("progressNote"),
  message:byId("message"),resultsPanel:byId("resultsPanel"),resultSummary:byId("resultSummary"),
  resultFiles:byId("resultFiles"),clearResultsBtn:byId("clearResultsBtn")
};

let ffmpeg=null,engineLoaded=false,compressionAvailable=false,splittingAvailable=false;
let selectedFile=null,mediaInfo=null,mode="compress",compressionPercent=52,splitPartCount=2;
let busy=false,cancelled=false,outputs=[],activeLogs=null,activeProgress=null,inputMounted=false;
let motorType="single",threads=1,activeTurbo=null,startedAt=0,lastStats=0;
const speedOptions=()=>({threads,width:mediaInfo?.width,height:mediaInfo?.height,maxHeight:Number(ui.resolution.value),fps:Number(ui.fps.value),preset:ui.strategy.value==="maximum"?"ultrafast":"veryfast"});
function reportPerf(fraction){
 const now=performance.now(),elapsed=(now-startedAt)/1000;
 if(now-lastStats<750||elapsed<2)return;
 lastStats=now;
 const eta=fraction>.02&&fraction<1?elapsed*(1-fraction)/fraction:null;
 const throughput=mode==="compress"&&ui.strategy.value!=="precise"&&mediaInfo&&fraction>.02?fraction*mediaInfo.duration/elapsed:null;
 ui.perfStats.textContent="Transcurrido: "+formatDuration(elapsed)+(eta!==null?" · Restante estimado: "+formatDuration(eta):"")+(throughput!==null?" · "+throughput.toFixed(2)+"× tiempo real":"");
}

function setMessage(text,type=""){
  ui.message.textContent=text||"";
  ui.message.className="message"+(type?" "+type:"");
}
function setProgress(value,label){
  const bounded=Math.max(0,Math.min(100,value));
  ui.progressBar.value=bounded;
  ui.progressPercent.textContent=Math.round(bounded)+"%";
  if(label)ui.progressStatus.textContent=label;
}
function updateControls(){
  const pending=outputs.length>0;
  ui.loadEngineBtn.disabled=busy||engineLoaded;
  ui.loadEngineBtn.textContent=engineLoaded?"Motor cargado":"Cargar motor";
  ui.engineChoice.disabled=busy||engineLoaded;
  for(const input of [ui.strategy,ui.fps,ui.resolution])input.disabled=busy||pending;
  ui.fileInput.disabled=busy||pending;
  ui.selectFileBtn.disabled=busy||pending;
  ui.removeFileBtn.disabled=busy||pending;
  ui.modeTabs.forEach(button=>{
    button.disabled=busy||pending||(engineLoaded&&button.dataset.mode==="split"&&!splittingAvailable);
  });
  ui.levelOptions.forEach(button=>{
    button.disabled=busy||pending||(engineLoaded&&!compressionAvailable);
  });
  ui.splitParts.disabled=busy||pending;
  ui.startBtn.disabled=!engineLoaded||!selectedFile||busy||pending||
    (mode==="compress"&&!compressionAvailable)||(mode==="split"&&!splittingAvailable);
  ui.cancelBtn.hidden=!busy;
  if(busy)ui.cancelBtn.disabled=false;
  ui.startBtn.hidden=busy;
  ui.clearResultsBtn.disabled=busy;
  ui.resultFiles.querySelectorAll("button").forEach(button=>{button.disabled=busy;});
  ui.resultsPanel.hidden=outputs.length===0;
  updateEstimate();
}
function updateEstimate(){
  if(!selectedFile){
    ui.estimateLabel.textContent="Selecciona un video para ver la estimación.";
    ui.estimateValue.textContent="";
    return;
  }
  if(mode==="compress"){
    if(mediaInfo){
      try{
        ui.estimateLabel.textContent="Tamaño objetivo aproximado";
        ui.estimateValue.textContent=formatBytes(targetBytes(selectedFile.size,compressionPercent));
      }catch{
        ui.estimateLabel.textContent="No se pudo calcular el tamaño objetivo.";
        ui.estimateValue.textContent="";
      }
    }else{
      ui.estimateLabel.textContent="Reducción objetivo";
      ui.estimateValue.textContent=compressionPercent+"%";
    }
  }else if(mediaInfo){
    ui.estimateLabel.textContent="Duración aproximada por parte";
    ui.estimateValue.textContent=formatDuration(mediaInfo.duration/splitPartCount);
  }else{
    ui.estimateLabel.textContent="Cantidad de partes";
    ui.estimateValue.textContent=splitPartCount+" partes proporcionales";
  }
}
function setMode(nextMode){
  if(busy||outputs.length||(nextMode==="split"&&engineLoaded&&!splittingAvailable))return;
  mode=nextMode;
  ui.modeTabs.forEach(button=>{
    const active=button.dataset.mode===mode;
    button.classList.toggle("active",active);
    button.setAttribute("aria-selected",String(active));
  });
  ui.compressPanel.hidden=mode!=="compress";
  ui.splitPanel.hidden=mode!=="split";
  updateControls();
}
function selectFile(file){
  if(!file||busy||outputs.length)return;
  if(!isSupportedFile(file.name)){
    setMessage("Formato no admitido. Selecciona MP4, MOV, MKV o AVI.","error");
    return;
  }
  if(file.size<=0){
    setMessage("El archivo está vacío.","error");
    return;
  }
  if(file.size>MAX_INPUT_BYTES){
    setMessage("Este archivo pesa "+formatBytes(file.size)+". La versión HTML admite hasta 3 GB por archivo.","error");
    return;
  }
  selectedFile=file;
  mediaInfo=null;
  ui.fileInfo.hidden=false;
  ui.dropzone.hidden=true;
  ui.fileName.textContent=file.name;
  ui.fileMeta.textContent=formatBytes(file.size)+" · "+extensionOf(file.name).toUpperCase();
  ui.fileWarning.hidden=file.size<=RECOMMENDED_INPUT_BYTES;
  ui.fileWarning.textContent=file.size>2_000_000_000
    ?"Archivo de gran tamaño. Se leerá directamente desde el archivo original mediante WORKERFS, sin copiarlo completo a la memoria del motor. Cierra otras pestañas y asegúrate de tener espacio y RAM disponibles. La compresión suave puede producir una salida cercana a 2,1 GB; si falla la descarga, prueba una reducción mayor."
    :"Archivo grande para un navegador. Se recomienda trabajar con videos de hasta "+formatBytes(RECOMMENDED_INPUT_BYTES)+" y cerrar otras pestañas para reducir el riesgo de falta de memoria.";
  setMessage("Video seleccionado. Carga el motor y analiza el archivo para continuar.");
  updateControls();
  if(engineLoaded)analyzeSelectedFile();
}
function removeSelectedFile(){
  if(busy||outputs.length)return;
  selectedFile=null;mediaInfo=null;
  ui.fileInfo.hidden=true;ui.dropzone.hidden=false;ui.fileWarning.hidden=true;ui.fileInput.value="";
  setMessage("");updateControls();
}
function attachLogHandlers(instance){
  instance.on("log",({message})=>{
    if(activeLogs){activeLogs.push(message);if(activeLogs.length>6000)activeLogs.splice(150,1000); }
    if(activeProgress){
      const parsed=parseProgressMessage(message);
      if(parsed.seconds!==null&&activeProgress.duration>0){
        const fraction=Math.min(.995,Math.max(0,parsed.seconds/activeProgress.duration));
        const global=activeProgress.base+activeProgress.span*fraction;
        setProgress(global*100,activeProgress.label);reportPerf(global);
      }
    }
  });
}
async function executeCaptured(args,progress=null,allowNonzero=false){
  const logs=[];
  activeLogs=logs;
  activeProgress=progress;
  let code;
  try{code=await ffmpeg.exec(args);}
  finally{activeProgress=null;activeLogs=null;}
  const text=logs.join("\n");
  if(code!==0&&!allowNonzero){
    const lines=text.split(/\r?\n/).filter(line=>line.trim());
    throw new Error(lines.slice(-8).join("\n")||"FFmpeg terminó con código "+code+".");
  }
  return {code,text};
}
async function loadEngine(){
  if(engineLoaded||busy)return;
  if(location.protocol==="file:"){
    setMessage("No abras VideoLigero.html directamente. Ejecuta start-video-ligero.cmd para iniciar el servidor local del paquete.","error");
    return;
  }
  busy=true;
  ui.engineStatus.textContent="Cargando el motor FFmpeg WebAssembly desde los archivos locales…";
  ui.loadEngineBtn.disabled=true;
  setMessage("La primera carga puede tardar unos segundos.");
  let shouldAnalyze=false;
  try{
    const wantMulti=ui.engineChoice.value!=="single"&&crossOriginIsolated&&typeof SharedArrayBuffer!=="undefined"&&(navigator.hardwareConcurrency||1)>=2;
    const init=async multi=>{
      ffmpeg=new FFmpeg();attachLogHandlers(ffmpeg);
      const base=multi?"./ffmpeg-mt/":"./ffmpeg/";
      const config={coreURL:new URL(base+"ffmpeg-core.js",document.baseURI).href,wasmURL:new URL(base+"ffmpeg-core.wasm",document.baseURI).href};
      if(multi)config.workerURL=new URL(base+"ffmpeg-core.worker.js",document.baseURI).href;
      let timer;
      try{await Promise.race([ffmpeg.load(config),new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("Tiempo de carga agotado")),45000)})]);}
      finally{clearTimeout(timer);}
      await ffmpeg.createDir("/check");
      try{
        if(!await ffmpeg.mount("WORKERFS",{blobs:[{name:"test",data:new Blob(["ok"])}]},"/check"))throw Error("WORKERFS no disponible");
        if((await ffmpeg.readFile("/check/test")).length!==2)throw Error("Lectura WORKERFS incompleta");
        await ffmpeg.unmount("/check");
      }finally{try{await ffmpeg.deleteDir("/check")}catch{}}
      motorType=multi?"multi":"single";
      threads=multi?Math.min(6,Math.max(2,(navigator.hardwareConcurrency||2)-1)):1;
    };
    try{await init(wantMulti);}catch(error){
      if(!wantMulti)throw error;
      try{ffmpeg.terminate()}catch{}
      ui.engineStatus.textContent="Motor multihilo no disponible; cargando compatible…";
      await init(false);
    }
    const encoders=await executeCaptured(["-hide_banner","-encoders"]);
    compressionAvailable=/\blibx264\b/.test(encoders.text)&&/\baac\b/.test(encoders.text);
    const muxers=await executeCaptured(["-hide_banner","-muxers"]);
    splittingAvailable=/\bsegment\b/.test(muxers.text);
    engineLoaded=true;
    shouldAnalyze=!!selectedFile;
    ui.engineStatus.textContent="Motor cargado · "+(motorType==="multi"?"multihilo ("+threads+" hilos)":"compatible (1 hilo)")+". Procesamiento local.";
    if(!compressionAvailable)ui.levelOptions.forEach(button=>{button.disabled=true;});
    setMessage(!compressionAvailable
      ?"El motor cargó, pero no informa los codificadores H.264/AAC necesarios. La compresión no estará disponible."
      :(!splittingAvailable?"Motor cargado. El módulo de división no está disponible en esta compilación; puedes utilizar la compresión.":"Motor listo. Selecciona un video y comienza."),
      !compressionAvailable?"error":"");
  }catch(error){
    if(ffmpeg){try{ffmpeg.terminate();}catch{}}
    ffmpeg=null;engineLoaded=false;
    ui.engineStatus.textContent="No se pudo cargar el motor local.";
    setMessage("Error al cargar FFmpeg WebAssembly: "+error.message,"error");
  }finally{
    busy=false;updateControls();
  }
  if(engineLoaded&&shouldAnalyze&&selectedFile&&!mediaInfo)await analyzeSelectedFile();
}
async function mountSelectedFile(){
  try{await ffmpeg.deleteDir("/input");}catch{}
  await ffmpeg.createDir("/input");
  const extension=extensionOf(selectedFile.name);
  const virtualFile=new File([selectedFile],"input."+extension,{
    type:selectedFile.type||"application/octet-stream",lastModified:selectedFile.lastModified
  });
  try{
    const mounted=await ffmpeg.mount("WORKERFS",{files:[virtualFile]},"/input");
    if(!mounted)throw new Error("El motor no pudo montar el archivo de entrada.");
    inputMounted=true;
  }catch(error){
    try{await ffmpeg.deleteDir("/input");}catch{}
    throw new Error("El navegador no pudo abrir el archivo directamente. Comprueba que el archivo esté disponible y que Edge/Chrome permita el almacenamiento local. "+error.message);
  }
  return "/input/input."+extension;
}
async function unmountInput(){
  if(!ffmpeg||!inputMounted)return;
  try{await ffmpeg.unmount("/input");}catch{}
  inputMounted=false;
  try{await ffmpeg.deleteDir("/input");}catch{}
}
async function analyzeSelectedFile(){
  if(!engineLoaded||!selectedFile||busy||mediaInfo)return;
  busy=true;updateControls();
  ui.engineStatus.textContent="Analizando información del video…";
  try{
    const inputPath=await mountSelectedFile();
    const {text}=await executeCaptured(["-hide_banner","-i",inputPath],null,true);
    mediaInfo=parseMediaInfo(text);
    if(!mediaInfo)throw new Error("No se pudo reconocer una pista de video con duración. Comprueba que el archivo no esté dañado y que el contenedor sea compatible.");
    ui.fileMeta.textContent=formatBytes(selectedFile.size)+" · "+mediaInfo.width+"×"+mediaInfo.height+" · "+formatDuration(mediaInfo.duration);
    ui.engineStatus.textContent="Video analizado. Listo para procesar · "+(motorType==="multi"?"multihilo":"compatible")+".";
    setMessage("Video listo. Elige una operación.");
  }catch(error){
    mediaInfo=null;setMessage(error.message,"error");
  }finally{
    await unmountInput();busy=false;updateControls();
  }
}
async function ensureOutputDirectory(){
  try{
    const entries=await ffmpeg.listDir("/output");
    for(const entry of entries)if(!entry.isDir){try{await ffmpeg.deleteFile("/output/"+entry.name);}catch{}}
    try{await ffmpeg.deleteDir("/output");}catch{}
  }catch{}
  await ffmpeg.createDir("/output");
}
async function removeOutputDirectory(){
  if(!ffmpeg)return;
  try{
    const entries=await ffmpeg.listDir("/output");
    for(const entry of entries)if(!entry.isDir){try{await ffmpeg.deleteFile("/output/"+entry.name);}catch{}}
    try{await ffmpeg.deleteDir("/output");}catch{}
  }catch{}
}
async function runCompression(inputPath){
  if(!compressionAvailable)throw new Error("La compresión H.264/AAC no está disponible en el motor cargado.");
  const plan=bitratePlan(selectedFile.size,mediaInfo.duration,compressionPercent,mediaInfo.audio);
  const outputPath="/output/video.mp4";
  const options=speedOptions();
  ui.progressPanel.hidden=false;
  if(ui.strategy.value==="precise"){
    const args=buildCompressionArgs(inputPath,"/output/passlog",outputPath,plan,mediaInfo.audio,options);
    setProgress(0,"Compresión · pasada 1 de 2");
    ui.progressNote.textContent="Primera pasada: análisis del video.";
    await executeCaptured(args.pass1,{duration:mediaInfo.duration,base:0,span:.45,label:"Compresión · pasada 1 de 2"});
    setProgress(45,"Compresión · pasada 2 de 2");
    ui.progressNote.textContent="Segunda pasada: generación del MP4.";
    await executeCaptured(args.pass2,{duration:mediaInfo.duration,base:.45,span:.53,label:"Compresión · pasada 2 de 2"});
  }else{
    const label="Compresión rápida · 1 pasada ("+(motorType==="multi"?"multihilo":"compatible")+")";
    setProgress(0,label);ui.progressNote.textContent="Una pasada: el tamaño puede diferir del objetivo.";
    await executeCaptured(buildFastArgs(inputPath,outputPath,plan,mediaInfo.audio,options),{duration:mediaInfo.duration,base:0,span:.98,label});
  }
  const {text}=await executeCaptured(["-hide_banner","-i",outputPath],null,true);
  const resultInfo=parseMediaInfo(text);
  if(!resultInfo)throw new Error("FFmpeg no generó un MP4 que pueda volver a leer.");
  if(Math.abs(resultInfo.duration-mediaInfo.duration)>Math.max(1,mediaInfo.duration*.02)){
    throw new Error("La duración del resultado difiere demasiado del original. El archivo de salida fue descartado.");
  }
  const entries=await ffmpeg.listDir("/output");
  if(!entries.some(entry=>entry.name==="video.mp4"&&!entry.isDir))throw new Error("No se encontró el archivo MP4 generado.");
  return [{path:outputPath,name:safeStem(selectedFile.name)+"_reducido_"+compressionPercent+".mp4",mime:"video/mp4",label:"Video comprimido"}];
}
async function runSplit(inputPath){
  if(!splittingAvailable)throw new Error("La división no está disponible en el motor cargado.");
  const extension=extensionOf(selectedFile.name);
  const ranges=splitRanges(mediaInfo.duration,splitPartCount);
  const stem=safeStem(selectedFile.name);
  ui.progressPanel.hidden=false;
  setProgress(100,"Partes listas para descargar");
  ui.progressNote.textContent="Cada parte se generará y descargará por separado para mantener bajo el uso de memoria.";
  return ranges.map((range,index)=>({
    path:null,pending:true,inputPath,start:range.start,duration:range.duration,
    partNumber:index+1,partCount:splitPartCount,
    name:stem+"_parte_"+String(index+1).padStart(2,"0")+"_de_"+String(splitPartCount).padStart(2,"0")+"."+extension,
    mime:mimeForExtension(extension),
    label:"Parte "+(index+1)+" de "+splitPartCount
  }));
}
function mimeForExtension(extension){
  return ({mp4:"video/mp4",mov:"video/quicktime",mkv:"video/x-matroska",avi:"video/x-msvideo"})[extension]||"application/octet-stream";
}
async function startProcessing(){
  if(!engineLoaded||!selectedFile||busy||outputs.length)return;
  if(!mediaInfo){await analyzeSelectedFile();if(!mediaInfo)return;}
  busy=true;cancelled=false;
  ui.progressPanel.hidden=false;ui.resultsPanel.hidden=true;
  startedAt=performance.now();lastStats=0;ui.perfStats.textContent="";
  setProgress(0,"Preparando procesamiento");setMessage("");updateControls();
  try{
    if(mode==="compress"&&ui.strategy.value==="auto"&&typeof VideoEncoder!=="undefined"&&typeof VideoDecoder!=="undefined"){
      try{
        const {startTurbo}=await import("./turbo.js");
        if(cancelled)throw Error("Cancelado");
        activeTurbo=startTurbo(selectedFile,mediaInfo,bitratePlan(selectedFile.size,mediaInfo.duration,compressionPercent,mediaInfo.audio),speedOptions(),fraction=>{
          setProgress(fraction*98,"Compresión WebCodecs · 1 pasada");reportPerf(fraction);
        });
        ui.progressNote.textContent="Codificación del navegador con preferencia por hardware. Escritura temporal en disco.";
        const result=await activeTurbo.promise;
        if(cancelled){await result.remove();throw Error("Cancelado");}
        outputs=[{...result,name:safeStem(selectedFile.name)+"_reducido_"+compressionPercent+".mp4",mime:"video/mp4",label:"Video comprimido"}];
        setProgress(100,"Proceso terminado · WebCodecs");ui.progressNote.textContent="Resultado listo para descargar."+(result.copyAudio?" Audio AAC original conservado.":"");
        ui.resultSummary.textContent=reductionSummary(result.file.size);
        renderOutputs();ui.resultsPanel.hidden=false;setMessage("Proceso completado. Descarga el resultado.","success");
        return;
      }catch(error){
        if(cancelled)throw error;
        setMessage("WebCodecs no disponible para este video. Se utilizará FFmpeg rápido.");
        console.info("WebCodecs fallback:",error?.message||String(error));
        setProgress(0,"Cambiando a FFmpeg");startedAt=performance.now();lastStats=0;
      }finally{activeTurbo=null;}
    }
    const inputPath=await mountSelectedFile();
    await ensureOutputDirectory();
    if(mode==="compress"){
      outputs=await runCompression(inputPath);
      await unmountInput();
      setProgress(100,"Proceso terminado");
      ui.progressNote.textContent="El resultado está en la memoria temporal del navegador. Descárgalo antes de cerrar la pestaña.";
      ui.resultSummary.textContent="Compresión terminada. Al descargar se calculará la reducción real del archivo.";
    }else{
      outputs=await runSplit(inputPath);
      ui.resultSummary.textContent=outputs.length+" partes preparadas. Genera y descarga cada una por separado; los cortes dependen de los fotogramas clave.";
    }
    renderOutputs();ui.resultsPanel.hidden=false;
    setMessage("Proceso completado. Descarga los resultados para guardarlos en el computador.","success");
  }catch(error){
    await unmountInput();
    await removeOutputDirectory();
    outputs=[];ui.resultsPanel.hidden=true;
    if(cancelled)setMessage("Proceso cancelado. Se eliminaron los archivos temporales.");
    else setMessage(error.message||String(error),"error");
  }finally{
    busy=false;updateControls();
  }
}
function renderOutputs(){
  ui.resultFiles.replaceChildren();
  outputs.forEach((item,index)=>{
    const row=document.createElement("div");row.className="result-file";
    const name=document.createElement("span");name.className="name";name.textContent=item.name;
    const button=document.createElement("button");button.className="download-button";button.type="button";button.textContent=item.pending?"Generar y descargar":"Descargar";
    button.addEventListener("click",()=>downloadOutput(index,button));
    row.append(name,button);ui.resultFiles.append(row);
  });
}
function reductionSummary(bytes){
  const reduction=(1-bytes/selectedFile.size)*100,range=compressionPercent===30?[25,35]:compressionPercent===52?[50,55]:[70,80];
  return "Original: "+formatBytes(selectedFile.size)+" · Resultado: "+formatBytes(bytes)+" · Reducción real: "+reduction.toFixed(1)+"%."+(reduction<range[0]||reduction>range[1]?" Fuera del rango orientativo solicitado.":"");
}
async function downloadOutput(index,button){
  const item=outputs[index];
  if(!item||!ffmpeg||busy)return;
  busy=true;button.disabled=true;button.textContent=item.pending?"Generando…":"Preparando…";
  updateControls();
  let outputPath=item.path;
  try{
    if(item.pending){
      const extension=extensionOf(selectedFile.name);
      outputPath="/output/part-"+String(item.partNumber).padStart(3,"0")+"."+extension;
      const args=buildSplitPartArgs(item.inputPath,outputPath,item.start,item.duration);
      const label="Generando parte "+item.partNumber+" de "+item.partCount;
      ui.progressPanel.hidden=false;
      setProgress(0,label);
      ui.progressNote.textContent="Se procesa una parte a la vez. No cierres esta pestaña hasta terminar las descargas.";
      await executeCaptured(args,{duration:item.duration,base:0,span:.95,label});
      const entries=await ffmpeg.listDir("/output");
      if(!entries.some(entry=>!entry.isDir&&entry.name===outputPath.split("/").pop())){
        throw new Error("FFmpeg no generó la parte solicitada. Puede que los fotogramas clave no permitan ese corte.");
      }
    }
    let blob;
    if(item.file)blob=item.file;
    else{let data=await ffmpeg.readFile(outputPath);blob=new Blob([data],{type:item.mime});data=null;}
    const downloadedBytes=blob.size;
    const url=URL.createObjectURL(blob);
    const anchor=document.createElement("a");anchor.href=url;anchor.download=item.name;
    document.body.append(anchor);anchor.click();anchor.remove();
    setTimeout(()=>{URL.revokeObjectURL(url);if(item.remove)item.remove().catch(()=>{});},60000);
    if(!item.file)await ffmpeg.deleteFile(outputPath);
    if(mode==="compress"&&selectedFile&&selectedFile.size>0){
      const reduction=(1-downloadedBytes/selectedFile.size)*100;
      ui.resultSummary.textContent="Tamaño original: "+formatBytes(selectedFile.size)+" · Resultado: "+formatBytes(downloadedBytes)+" · Reducción real: "+reduction.toFixed(1)+"%.";
      const range=compressionPercent===30?[25,35]:compressionPercent===52?[50,55]:[70,80];
      if(reduction<range[0]||reduction>range[1])ui.resultSummary.textContent+=" El resultado quedó fuera del rango orientativo de "+range[0]+"–"+range[1]+"%.";
    }
    outputs.splice(index,1);
    if(outputs.length===0){
      if(mode==="split")await unmountInput();
      await removeOutputDirectory();ui.resultFiles.replaceChildren();ui.resultsPanel.hidden=true;ui.progressPanel.hidden=true;
      setMessage(mode==="compress"?reductionSummary(downloadedBytes)+" Descarga iniciada.":"Descarga iniciada.","success");
    }else{
      renderOutputs();
      if(mode==="split"){
        ui.resultSummary.textContent="Parte "+item.partNumber+" descargada. Genera la siguiente parte para continuar.";
        setMessage("Parte descargada. Quedan "+outputs.length+" parte(s) por generar.","success");
      }else{
        setMessage("Archivo descargado. Quedan "+outputs.length+" resultado(s) por descargar.");
      }
    }
  }catch(error){
    if(item.pending&&outputPath){try{await ffmpeg?.deleteFile(outputPath);}catch{}}
    button.disabled=false;button.textContent=item.pending?"Reintentar parte":"Reintentar descarga";
    setMessage("No se pudo preparar la descarga: "+error.message,"error");
  }finally{
    busy=false;updateControls();
  }
}
async function clearResults(){
  if(busy||!outputs.length)return;
  for(const item of outputs)if(item.remove)await item.remove().catch(()=>{});
  await unmountInput();
  await removeOutputDirectory();outputs=[];ui.resultFiles.replaceChildren();
  ui.resultsPanel.hidden=true;ui.progressPanel.hidden=true;
  setMessage("Se eliminaron los resultados temporales no descargados.");
  updateControls();
}
function cancelProcessing(){
  if(!busy||!ffmpeg)return;
  cancelled=true;
  if(activeTurbo){activeTurbo.cancel();ui.cancelBtn.disabled=true;return;}ui.cancelBtn.disabled=true;ui.progressStatus.textContent="Cancelando…";
  try{ffmpeg.terminate();}catch{}
  ffmpeg=null;engineLoaded=false;inputMounted=false;
  compressionAvailable=false;splittingAvailable=false;outputs=[];
  ui.engineStatus.textContent="Motor detenido. Cárgalo nuevamente para continuar.";
}

ui.loadEngineBtn.addEventListener("click",loadEngine);
ui.selectFileBtn.addEventListener("click",()=>ui.fileInput.click());
ui.fileInput.addEventListener("change",event=>{
  const file=event.target.files&&event.target.files[0];
  if(file)selectFile(file);
});
ui.removeFileBtn.addEventListener("click",removeSelectedFile);
ui.modeTabs.forEach(button=>button.addEventListener("click",()=>setMode(button.dataset.mode)));
ui.levelOptions.forEach(button=>button.addEventListener("click",()=>{
  if(busy||outputs.length)return;
  compressionPercent=Number(button.dataset.percent);
  ui.levelOptions.forEach(option=>option.classList.toggle("selected",option===button));
  updateEstimate();
}));
ui.splitParts.addEventListener("change",()=>{splitPartCount=Number(ui.splitParts.value);updateEstimate();});
ui.startBtn.addEventListener("click",startProcessing);
ui.cancelBtn.addEventListener("click",cancelProcessing);
ui.clearResultsBtn.addEventListener("click",clearResults);
ui.dropzone.addEventListener("click",event=>{
  if(event.target===ui.dropzone||event.target===ui.dropTitle||event.target===ui.dropHint)ui.fileInput.click();
});
ui.dropzone.addEventListener("dragover",event=>{event.preventDefault();ui.dropzone.classList.add("dragover");});
ui.dropzone.addEventListener("dragleave",()=>ui.dropzone.classList.remove("dragover"));
ui.dropzone.addEventListener("drop",event=>{
  event.preventDefault();ui.dropzone.classList.remove("dragover");
  const file=event.dataTransfer&&event.dataTransfer.files[0];if(file)selectFile(file);
});

if(location.protocol==="file:"){
  ui.engineStatus.textContent="Debes iniciar el servidor local incluido en el paquete.";
  ui.loadEngineBtn.disabled=true;
  setMessage("Ejecuta start-video-ligero.cmd. No abras el HTML directamente, porque el navegador restringe los Web Workers en archivos locales.","error");
}else{
  ui.engineStatus.textContent="Motor incluido. No requiere conexión a Internet después de extraer el paquete.";
}
updateControls();
