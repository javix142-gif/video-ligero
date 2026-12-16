import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {chromium} from "playwright";
import {mkdtempSync,statSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {preview} from "vite";
const temp=mkdtempSync(join(tmpdir(),"vl-test-")),fixture=join(temp,"sample.mp4");
let server,browser;
try{
 execFileSync("ffmpeg",["-hide_banner","-loglevel","error","-y","-f","lavfi","-i","testsrc2=size=1280x720:rate=24","-f","lavfi","-i","sine=frequency=440:sample_rate=48000","-t","12","-c:v","libx264","-preset","ultrafast","-crf","12","-g","24","-c:a","aac",fixture],{stdio:"inherit"});
 const original=statSync(fixture).size;
 server=await preview({preview:{host:"127.0.0.1",port:4173,strictPort:true}});
 browser=await chromium.launch({channel:"msedge",headless:true});
 const page=await browser.newPage({acceptDownloads:true});
 page.setDefaultTimeout(90000);
 const errors=[];page.on("pageerror",e=>errors.push(e.message));page.on("console",m=>{if(m.text().includes("WebCodecs fallback:"))console.log(m.text());});
 const external=[];page.on("request",r=>{if(/^https?:/.test(r.url())&&!r.url().startsWith("http://127.0.0.1:4173/"))external.push(r.url())});
 await page.goto("http://127.0.0.1:4173/");
 assert.equal(await page.evaluate(()=>crossOriginIsolated),true);
 await page.locator("#loadEngineBtn").click();
 await page.waitForFunction(()=>document.getElementById("loadEngineBtn").textContent==="Motor cargado");
 console.log("Engine:",await page.locator("#engineStatus").textContent());
 await page.locator("#fileInput").setInputFiles(fixture);
 await page.waitForFunction(()=>document.getElementById("engineStatus").textContent.includes("Video analizado"));
 for(const strategy of ["fast","precise","auto","maximum"]){
   await page.locator("#strategy").selectOption(strategy);await page.locator('.level-option[data-percent="75"]').click();
   const start=performance.now();await page.locator("#startBtn").click();
   await page.waitForFunction(()=>!document.getElementById("resultsPanel").hidden||document.getElementById("message").classList.contains("error"));
   assert.equal(await page.locator("#message").evaluate(e=>e.classList.contains("error")),false,await page.locator("#message").textContent());
   const label=await page.locator("#progressStatus").textContent();
   const [d]=await Promise.all([page.waitForEvent("download"),page.locator("#resultFiles .download-button").first().click()]);
   const out=join(temp,strategy+".mp4");await d.saveAs(out);
   const size=statSync(out).size,info=JSON.parse(execFileSync("ffprobe",["-v","error","-show_format","-show_streams","-of","json",out],{encoding:"utf8"}));
   assert.ok(info.streams.some(s=>s.codec_type==="video"&&s.codec_name==="h264"));assert.ok(info.streams.some(s=>s.codec_type==="audio"));assert.ok(Math.abs(Number(info.format.duration)-12)<1);assert.ok(size<original);
   execFileSync("ffmpeg",["-v","error","-i",out,"-f","null","-"],{stdio:"inherit"});
   console.log(JSON.stringify({strategy,label,seconds:(performance.now()-start)/1000,original,size,reduction:100*(1-size/original)}));
   await page.waitForFunction(()=>document.getElementById("resultsPanel").hidden);
 }
 await page.locator('.mode-tab[data-mode="split"]').click();await page.locator("#splitParts").selectOption("3");await page.locator("#startBtn").click();
 await page.waitForFunction(()=>document.querySelectorAll("#resultFiles button").length===3);
 for(let i=0;i<3;i++){
   const [d]=await Promise.all([page.waitForEvent("download"),page.locator("#resultFiles button").first().click()]);
   const out=join(temp,"part"+i+".mp4");await d.saveAs(out);assert.ok(statSync(out).size>0);
   execFileSync("ffmpeg",["-v","error","-i",out,"-f","null","-"],{stdio:"inherit"});
   await page.waitForFunction(n=>document.querySelectorAll("#resultFiles button").length===n,2-i);
 }
 assert.deepEqual(errors,[]);assert.deepEqual(external,[]);console.log("PASS: multimedia and local-only requests");
}finally{await browser?.close();if(server)await new Promise(resolve=>server.httpServer.close(resolve));rmSync(temp,{recursive:true,force:true});}
