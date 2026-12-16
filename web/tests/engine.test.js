import test from "node:test";
import assert from "node:assert/strict";
import {MAX_INPUT_BYTES,RECOMMENDED_INPUT_BYTES,bitratePlan,buildCompressionArgs,buildSplitArgs,buildSplitPartArgs,extensionOf,formatBytes,formatDuration,isSupportedFile,parseMediaInfo,parseProgressMessage,safeStem,splitRanges,splitTimes,targetBytes} from "../src/engine.js";

test("recognizes the four supported containers",()=>{
  for(const name of ["clip.mp4","clip.MOV","clip.mkv","clip.avi"])assert.equal(isSupportedFile(name),true);
  assert.equal(isSupportedFile("clip.webm"),false);
  assert.equal(extensionOf("clip.MP4"),"mp4");
});
test("applies the three target size reductions",()=>{
  assert.equal(targetBytes(100_000_000,30),70_000_000);
  assert.equal(targetBytes(100_000_000,52),48_000_000);
  assert.equal(targetBytes(100_000_000,75),25_000_000);
  assert.throws(()=>targetBytes(100,40));
});
test("calculates a video and audio bitrate",()=>{
  const plan=bitratePlan(100_000_000,120,52,true);
  assert.ok(plan.videoBitrate>=50_000);
  assert.equal(plan.audioBitrate,128_000);
  assert.throws(()=>bitratePlan(100,1,75,true));
});
test("splits a duration into proportional cut points",()=>{
  assert.equal(splitTimes(100,4),"25.000000,50.000000,75.000000");
  assert.equal(splitTimes(60,2),"30.000000");
  assert.throws(()=>splitTimes(60,6));
});
test("reads duration, dimensions and audio from FFmpeg logs",()=>{
  const log=["Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'input.mp4':","  Duration: 00:02:03.50, start: 0.000000, bitrate: 5000 kb/s","    Stream #0:0(und): Video: h264, yuv420p, 1920x1080, 30 fps","    Stream #0:1(und): Audio: aac, 48000 Hz, stereo"].join("\n");
  assert.deepEqual(parseMediaInfo(log),{duration:123.5,width:1920,height:1080,audio:true});
  assert.equal(parseMediaInfo("No video"),null);
});
test("parses progress output and sanitizes filenames",()=>{
  assert.deepEqual(parseProgressMessage("out_time_us=2500000\ntotal_size=4096"),{seconds:2.5,totalSize:4096});
  assert.equal(safeStem("mi:video?.mp4"),"mi_video_");
  assert.equal(formatBytes(1_000_000),"1.0 MB");
  assert.equal(formatDuration(3661),"01:01:01");
  assert.equal(MAX_INPUT_BYTES,3_000_000_000);
  assert.equal(RECOMMENDED_INPUT_BYTES,1_000_000_000);
});
test("builds safe two-pass H.264 and AAC commands",()=>{
  const plan=bitratePlan(100_000_000,120,30,true);
  const args=buildCompressionArgs("/input/input.mp4","/output/pass","/output/out.mp4",plan,true);
  assert.ok(args.pass1.includes("libx264"));
  assert.ok(args.pass1.includes("/dev/null"));
  assert.ok(args.pass2.includes("aac"));
  assert.ok(args.pass2.includes("/output/out.mp4"));
});
test("creates proportional split ranges and one-at-a-time stream-copy commands",()=>{
  assert.deepEqual(splitRanges(100,4),[
    {start:0,duration:25},{start:25,duration:25},{start:50,duration:25},{start:75,duration:25}
  ]);
  const args=buildSplitPartArgs("/input/input.mp4","/output/part-001.mp4",25,25);
  assert.ok(args.includes("-ss"));
  assert.ok(args.includes("-t"));
  assert.ok(args.includes("copy"));
  assert.ok(args.includes("/output/part-001.mp4"));
  assert.throws(()=>splitRanges(0,2));
  assert.throws(()=>buildSplitPartArgs("/input/a.mp4","/output/a.mp4",-1,2));
});
test("builds proportional split command with stream copy",()=>{
  const args=buildSplitArgs("/input/input.mkv","/output/part-%03d.mkv","20.000000,40.000000");
  assert.ok(args.includes("segment"));
  assert.ok(args.includes("copy"));
  assert.ok(args.includes("/output/part-%03d.mkv"));
});
