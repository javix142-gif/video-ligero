import {Input,Output,Conversion,BlobSource,ALL_FORMATS,Mp4OutputFormat,StreamTarget} from "mediabunny";
export function startTurbo(file,info,plan,opts,onProgress){
 let conversion=null,stopped=false,input=null,dir=null,name=null,writable=null;
 const remove=async()=>{if(dir&&name){try{await dir.removeEntry(name)}catch{}}};
 const check=()=>{if(stopped)throw Error("Cancelado")};
 const promise=(async()=>{
  try{
   if(!navigator.storage?.getDirectory)throw Error("Almacenamiento temporal no disponible");
   input=new Input({source:new BlobSource(file),formats:ALL_FORMATS});
   const v=await input.getPrimaryVideoTrack(),a=await input.getPrimaryAudioTrack();
   if(!v||info.audio&&!a)throw Error("Pistas no compatibles");
   check();
   const root=await navigator.storage.getDirectory();
   dir=await root.getDirectoryHandle("video-ligero-temp",{create:true});
   name=crypto.randomUUID()+".mp4";
   const handle=await dir.getFileHandle(name,{create:true});
   writable=await handle.createWritable();
   const output=new Output({format:new Mp4OutputFormat({fastStart:false}),target:new StreamTarget(writable,{chunked:true,chunkSize:2**20})});
   const video={codec:"avc",bitrate:plan.videoBitrate,forceTranscode:true,hardwareAcceleration:"prefer-hardware"};
   if(opts.maxHeight&&info.height>opts.maxHeight)video.height=opts.maxHeight;
   if(opts.fps)video.frameRate=opts.fps;
   conversion=await Conversion.init({input,output,tracks:"primary",video,audio:{codec:"aac",bitrate:plan.audioBitrate||64000}});
   check();
   if(!conversion.isValid||!conversion.utilizedTracks.includes(v)||(a&&!conversion.utilizedTracks.includes(a)))throw Error("Codificadores incompatibles");
   conversion.onProgress=p=>{if(!stopped)onProgress(Math.max(0,Math.min(.995,p)))};
   await conversion.execute();check();
   const result=await handle.getFile();
   if(!result.size)throw Error("Salida vacía");
   const verify=new Input({source:new BlobSource(result),formats:ALL_FORMATS});
   try{
    const duration=await verify.getDurationFromMetadata()??await verify.computeDuration();
    if(!await verify.getPrimaryVideoTrack()||info.audio&&!await verify.getPrimaryAudioTrack()||!Number.isFinite(duration)||Math.abs(duration-info.duration)>Math.max(1,info.duration*.02))throw Error("La salida no conserva duración o pistas principales");
   }finally{verify.dispose()}
   return {file:result,remove};
  }catch(error){try{await conversion?.cancel()}catch{}try{await writable?.abort()}catch{}await remove();throw error}
  finally{input?.dispose()}
 })();
 return {promise,cancel:()=>{stopped=true;conversion?.cancel().catch(()=>{})}};
}
