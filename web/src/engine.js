export const MAX_INPUT_BYTES=3_221_225_472;
export const RECOMMENDED_INPUT_BYTES=1_000_000_000;
export const SUPPORTED_EXTENSIONS=["mp4","mov","mkv","avi"];
export const COMPRESSION_LEVELS=[30,52,75];

export function extensionOf(fileName){const match=String(fileName).toLowerCase().match(/\.([^.]+)$/);return match?match[1]:"";}
export function isSupportedFile(fileName){return SUPPORTED_EXTENSIONS.includes(extensionOf(fileName));}
export function formatBytes(bytes){
  if(!Number.isFinite(bytes)||bytes<0)return "—";
  if(bytes>=1_000_000_000)return (bytes/1_000_000_000).toFixed(2)+" GB";
  if(bytes>=1_000_000)return (bytes/1_000_000).toFixed(1)+" MB";
  if(bytes>=1_000)return (bytes/1_000).toFixed(1)+" KB";
  return Math.round(bytes)+" B";
}
export function formatDuration(seconds){
  if(!Number.isFinite(seconds)||seconds<0)return "—";
  const total=Math.round(seconds),hours=Math.floor(total/3600),minutes=Math.floor((total%3600)/60),secs=total%60;
  return [hours,minutes,secs].map(n=>String(n).padStart(2,"0")).join(":");
}
export function parseMediaInfo(logText){
  const text=String(logText||"");
  const duration=text.match(/Duration:\s*(\d{2}):(\d{2}):(\d{2}(?:\.\d+)?)/i);
  const videoLine=text.split(/\r?\n/).find(line=>/Video:/i.test(line));
  if(!duration||!videoLine)return null;
  const dimensions=videoLine.match(/(\d{2,5})x(\d{2,5})/);
  if(!dimensions)return null;
  const seconds=Number(duration[1])*3600+Number(duration[2])*60+Number(duration[3]);
  if(!Number.isFinite(seconds)||seconds<=0)return null;
  return {duration:seconds,width:Number(dimensions[1]),height:Number(dimensions[2]),audio:text.split(/\r?\n/).some(line=>/Audio:/i.test(line))};
}
export function targetBytes(originalBytes,percent){
  if(!Number.isSafeInteger(originalBytes)||originalBytes<=0||!COMPRESSION_LEVELS.includes(percent))throw new Error("Tamaño o nivel de compresión inválido.");
  return Math.floor(originalBytes*(100-percent)/100);
}
export function bitratePlan(originalBytes,duration,percent,hasAudio){
  if(!Number.isFinite(duration)||duration<=0)throw new Error("No se pudo determinar la duración del video.");
  const target=targetBytes(originalBytes,percent);
  const totalBitrate=Math.floor(target*8/duration*0.97);
  const audioBitrate=!hasAudio?0:(totalBitrate>=228_000?128_000:64_000);
  const videoBitrate=Math.max(0,totalBitrate-audioBitrate);
  if(videoBitrate<50_000)throw new Error("El tamaño objetivo es demasiado pequeño para conservar un video útil. Prueba una reducción menor.");
  return {targetBytes:target,totalBitrate,videoBitrate,audioBitrate};
}
export function splitTimes(duration,parts){
  if(!Number.isFinite(duration)||duration<=0||!Number.isInteger(parts)||parts<2||parts>5)throw new Error("Selecciona entre 2 y 5 partes y un video con duración válida.");
  return Array.from({length:parts-1},(_,index)=>(duration*(index+1)/parts).toFixed(6)).join(",");
}

export function splitRanges(duration,parts){
  if(!Number.isFinite(duration)||duration<=0||!Number.isInteger(parts)||parts<2||parts>5)throw new Error("Selecciona entre 2 y 5 partes y un video con duración válida.");
  return Array.from({length:parts},(_,index)=>{
    const start=duration*index/parts;
    const end=duration*(index+1)/parts;
    return {start,duration:end-start};
  });
}
export function buildSplitPartArgs(inputPath,outputPath,start,duration){
  if(!Number.isFinite(start)||start<0||!Number.isFinite(duration)||duration<=0)throw new Error("Intervalo de división inválido.");
  return ["-hide_banner","-y","-ss",start.toFixed(6),"-i",inputPath,"-t",duration.toFixed(6),"-map","0:v:0","-map","0:a:0?","-c","copy","-avoid_negative_ts","make_zero","-progress","pipe:1","-nostats",outputPath];
}
export function safeStem(fileName){
  const withoutExtension=String(fileName).replace(/\.[^.]*$/,"");
  const safe=withoutExtension.replace(/[<>:"/\\|?*\x00-\x1f]/g,"_").replace(/[. ]+$/g,"").slice(0,90);
  return safe||"video";
}
export function parseProgressMessage(message){
  const text=String(message||""),time=text.match(/out_time_(?:us|ms)=(\d+)/),size=text.match(/total_size=(\d+)/);
  return {seconds:time?Number(time[1])/1_000_000:null,totalSize:size?Number(size[1]):null};
}
export function videoFilters({width=0,height=0,maxHeight=0,fps=0}={}){
 const f=[];if(maxHeight&&height>maxHeight)f.push("scale=-2:"+maxHeight);else if(!width||!height||width%2||height%2)f.push("scale=trunc(iw/2)*2:trunc(ih/2)*2");if(fps)f.push("fps="+fps);return f;
}
export function buildFastArgs(inputPath,outputPath,plan,hasAudio,options={}){
 const f=videoFilters(options),t=String(Math.max(1,Math.min(6,Number(options.threads)||1)));
 return ["-hide_banner","-y","-threads",t,"-i",inputPath,"-map","0:v:0","-c:v","libx264","-preset",options.preset==="ultrafast"?"ultrafast":"veryfast","-threads",t,"-pix_fmt","yuv420p",...(f.length?["-vf",f.join(",")]:[]),"-b:v",String(plan.videoBitrate),...(hasAudio?["-map","0:a:0?","-c:a","aac","-b:a",String(plan.audioBitrate)]:["-an"]),"-progress","pipe:1","-nostats",outputPath];
}
export function buildCompressionArgs(inputPath,passlogPath,outputPath,plan,hasAudio,options={}){
  const f=videoFilters(options),t=String(Math.max(1,Math.min(6,Number(options.threads)||1)));
  const common=["-hide_banner","-y","-threads",t,"-i",inputPath,"-map","0:v:0","-c:v","libx264","-preset","veryfast","-threads",t,"-pix_fmt","yuv420p",...(f.length?["-vf",f.join(",")]:[]),"-b:v",String(plan.videoBitrate),"-passlogfile",passlogPath];
  const progress=["-progress","pipe:1","-nostats"];
  const pass1=[...common,"-pass","1","-an",...progress,"-f","null","/dev/null"];
  const pass2=[...common,"-pass","2",...(hasAudio?["-map","0:a:0?","-c:a","aac","-b:a",String(plan.audioBitrate)]:["-an"]),...progress,outputPath];
  return {pass1,pass2};
}
export function buildSplitArgs(inputPath,outputPattern,times){
  return ["-hide_banner","-y","-i",inputPath,"-map","0:v:0","-map","0:a:0?","-c","copy","-f","segment","-segment_times",times,"-reset_timestamps","1","-segment_start_number","1","-progress","pipe:1","-nostats",outputPattern];
}
