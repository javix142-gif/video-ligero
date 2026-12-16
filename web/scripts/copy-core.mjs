import {mkdir,copyFile} from "node:fs/promises";
import {resolve} from "node:path";
for(const [pkg,dir,names] of [["core","ffmpeg",["ffmpeg-core.js","ffmpeg-core.wasm"]],["core-mt","ffmpeg-mt",["ffmpeg-core.js","ffmpeg-core.wasm","ffmpeg-core.worker.js"]]]){
 const source=resolve("node_modules/@ffmpeg/"+pkg+"/dist/esm"),target=resolve("public/"+dir);
 await mkdir(target,{recursive:true});
 for(const name of names)await copyFile(resolve(source,name),resolve(target,name));
}
