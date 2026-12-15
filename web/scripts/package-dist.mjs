import { copyFile } from "node:fs/promises";
import { resolve } from "node:path";
const root=resolve(".");
const dist=resolve("dist");
for(const name of ["start-video-ligero.cmd","server.ps1","LEEME.txt"]) await copyFile(resolve(root,name),resolve(dist,name));
await copyFile(resolve(dist,"index.html"),resolve(dist,"VideoLigero.html"));
console.log("Portable HTML package prepared.");
