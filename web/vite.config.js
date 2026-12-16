import { defineConfig } from "vite";
export default defineConfig({base:"./",optimizeDeps:{exclude:["@ffmpeg/ffmpeg"]},build:{target:"es2022",sourcemap:false,emptyOutDir:true}});
