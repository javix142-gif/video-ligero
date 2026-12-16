import {Input,Output,Conversion,BlobSource,ALL_FORMATS,Mp4OutputFormat,StreamTarget} from "mediabunny";
export function startTurbo(file,info,plan,opts,onProgress){
 let conversion=null,stopped=false,input=null,dir=null,name=null,writable=null,encodingStarted=false;
 const remove=async()=>{if(dir&&name){try{await dir.removeEntry(name)}catch{}}};
 const check=()=>{if(stopped)throw Error("Cancelado")};
 const cleanup=async()=>{try{await conversion?.cancel()}catch{}try{await writable?.abort()}catch{}await remove();conversion=null;writable=null;name=null};
 const promise=(async()=>{
  try{
   if(!navigator.storage?.getDirectory)throw Error("Almacenamiento temporal no disponible");
   input=new Input({source:new BlobSource(file),formats:ALL_FORMATS});
   const v=await input.getPrimaryVideoTrack(),a=await input.getPrimaryAudioTrack();
   if(!v||info.audio&&!a)throw Error("Pistas no compatibles");
   check();
   // Keep the already-compatible AAC packets when they fit the budget; no audio re-encoding or quality loss.
   let copyAudio=false,audioBitrate=plan.audioBitrate;
   if(a&&await a.getCodec()==="aac"){
     let rate=await a.getAverageBitrate();
     if(!rate){try{rate=(await a.computePacketStats(100)).averageBitrate}catch{}}
     if(Number.isFinite(rate)&&rate>0&&rate<=Math.min(plan.audioBitrate*1.5,plan.totalBitrate-50000)){
       copyAudio=true;audioBitrate=Math.ceil(rate);
     }
   }
   const videoBitrate=plan.totalBitrate-audioBitrate;
   const root=await navigator.storage.getDirectory();
   dir=await root.getDirectoryHandle("video-ligero-temp",{create:true});
   let lastError;
   for(const preference of ["prefer-hardware","no-preference"]){
     check();
     try{
       name=crypto.randomUUID()+".mp4";
       const handle=await dir.getFileHandle(name,{create:true});
       writable=await handle.createWritable();
       const output=new Output({format:new Mp4OutputFormat({fastStart:false}),target:new StreamTarget(writable,{chunked:true,chunkSize:2**20})});
       const video={codec:"avc",bitrate:videoBitrate,forceTranscode:true,hardwareAcceleration:preference};
       if(opts.maxHeight&&info.height>opts.maxHeight)video.height=opts.maxHeight;
       if(opts.fps)video.frameRate=opts.fps;
       conversion=await Conversion.init({input,output,tracks:"primary",video,audio:copyAudio?{codec:"aac"}:{codec:"aac",bitrate:audioBitrate||64000}});
       check();
       if(!conversion.isValid||!conversion.utilizedTracks.includes(v)||(a&&!conversion.utilizedTracks.includes(a))){
         const reasons=conversion.discardedTracks.map(x=>x.reason).filter(Boolean).join(", ");
         throw Error("Codificadores incompatibles"+(reasons?": "+reasons:""));
       }
       conversion.onProgress=p=>{if(!stopped)onProgress(Math.max(0,Math.min(.995,p)))};
       encodingStarted=true;
       await conversion.execute();check();
       const result=await handle.getFile();
       if(!result.size)throw Error("Salida vacía");
       const verify=new Input({source:new BlobSource(result),formats:ALL_FORMATS});
       try{
         const duration=await verify.getDurationFromMetadata()??await verify.computeDuration();
         if(!await verify.getPrimaryVideoTrack()||info.audio&&!await verify.getPrimaryAudioTrack()||!Number.isFinite(duration)||Math.abs(duration-info.duration)>Math.max(1,info.duration*.02))throw Error("La salida no conserva duración o pistas principales");
       }finally{verify.dispose()}
       return {file:result,remove,copyAudio};
     }catch(error){
       lastError=error;await cleanup();
       if(stopped||encodingStarted)throw error;
     }
   }
   throw lastError||Error("WebCodecs no disponible");
  }catch(error){await cleanup();throw error}
  finally{input?.dispose()}
 })();
 return {promise,cancel:()=>{stopped=true;conversion?.cancel().catch(()=>{})}};
}
