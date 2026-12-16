import { copyFile } from "node:fs/promises";
import { resolve } from "node:path";
const root=resolve(".");
const dist=resolve("dist");
for(const name of ["start-video-ligero.cmd","server.ps1","LEEME.txt"]) await copyFile(resolve(root,name),resolve(dist,name));
await copyFile(resolve(dist,"index.html"),resolve(dist,"VideoLigero.html"));
console.log("Portable HTML package prepared.");

import {readdir} from "node:fs/promises";
for(const pkg of ["@ffmpeg/core","@ffmpeg/core-mt","@ffmpeg/ffmpeg","mediabunny"]){const dir=resolve("node_modules",pkg);for(const n of await readdir(dir)){if(/^licen[cs]e/i.test(n))await copyFile(resolve(dir,n),resolve(dist,pkg.replaceAll("/","-").replace("@","")+"-"+n));}}
