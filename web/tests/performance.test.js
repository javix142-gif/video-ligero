import test from "node:test";
import assert from "node:assert/strict";
import {buildFastArgs,buildCompressionArgs,videoFilters,bitratePlan} from "../src/engine.js";
const plan=bitratePlan(100000000,120,75,true);
test("one pass and bounded threads",()=>{
 const a=buildFastArgs("in","out",plan,true,{threads:12,width:1920,height:1080});
 assert.ok(!a.includes("-pass"));assert.equal(a[a.indexOf("-threads")+1],"6");assert.ok(!a.includes("-vf"));assert.ok(a.includes("aac"));
});
test("resize, fps and odd dimensions",()=>{
 assert.deepEqual(videoFilters({width:1920,height:1080,maxHeight:720,fps:15}),["scale=-2:720","fps=15"]);
 assert.deepEqual(videoFilters({width:1911,height:1028}),["scale=trunc(iw/2)*2:trunc(ih/2)*2"]);
});
test("precise two passes and maximum speed opt-in",()=>{
 const p=buildCompressionArgs("in","log","out",plan,true,{threads:3});
 assert.ok(p.pass1.includes("-pass")&&p.pass2.includes("-pass"));assert.ok(buildFastArgs("in","out",plan,false,{preset:"ultrafast"}).includes("ultrafast"));
});
