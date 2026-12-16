import { defineConfig } from "vite";
const headers={"Cross-Origin-Opener-Policy":"same-origin","Cross-Origin-Embedder-Policy":"require-corp","Cross-Origin-Resource-Policy":"same-origin"};
export default defineConfig({base:"./",server:{headers},preview:{headers},build:{target:"es2022",sourcemap:false,emptyOutDir:true}});
