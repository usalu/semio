/** 🧪 Checks actual Chromium per-face pixels for the source-bound IFC painter. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";
import {chromium} from "playwright";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
const source=await makePositiveSolidFixture(),sha=createHash("sha256").update(source).digest("hex");
const result=await Bun.build({entrypoints:[fileURLToPath(new URL("./ifc-positive-painter-browser-entry.ts",import.meta.url))],target:"browser",format:"esm"});if(!result.success)throw Error(result.logs.join("\n"));
const script=await result.outputs[0]!.text();
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){const path=new URL(request.url).pathname;if(path==="/entry.js")return new Response(script,{headers:{"content-type":"text/javascript"}});if(path==="/fixture.ifc")return new Response(source,{headers:{"content-type":"application/octet-stream"}});return new Response("<!doctype html><meta charset=utf-8><title>Positive texture proof</title>",{headers:{"content-type":"text/html"}})}});
let browser;try{
 browser=await chromium.launch();const page=await browser.newPage();await page.goto(server.url.href);
 for(const clipped of [false,true]){
  const result=await page.evaluate(async(clipped)=>{const bytes=await (await fetch("/fixture.ifc")).arrayBuffer(),digest=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes))).map(v=>v.toString(16).padStart(2,"0")).join(""),module=await import(String("/entry.js"));return {digest,...await module.runPositiveCanvas(new TextDecoder().decode(bytes),clipped)};},clipped);
  assert.equal(result.digest,sha);assert.equal(result.current.length,result.count);assert.equal(result.stale.length,result.count);assert.equal(result.expected.length,result.count);
  let positives=0,negatives=0;
  for(let i=0;i<result.count;i++){const expected=result.expected[i],actual=result.current[i],stale=result.stale[i];assert.deepEqual(actual.points,expected.points.map((p:number[])=>p.slice(0,2)));assert.deepEqual(stale.points,actual.points);assert.equal(actual.kind,expected.positive?"texture":"fill");assert.equal(stale.kind,"fill");assert.deepEqual(actual.pixel,actual.expected);assert.deepEqual(stale.pixel,stale.expected);if(expected.positive){const [a,b,c]=expected.points,[x,y]=actual.sample.map((v:number)=>v+.5),det=(b[1]-c[1])*(a[0]-c[0])+(c[0]-b[0])*(a[1]-c[1]),wa=((b[1]-c[1])*(x-c[0])+(c[0]-b[0])*(y-c[1]))/det,wb=((c[1]-a[1])*(x-c[0])+(a[0]-c[0])*(y-c[1]))/det,wc=1-wa-wb,u=wa*expected.uv[0][0]+wb*expected.uv[1][0]+wc*expected.uv[2][0],v=wa*expected.uv[0][1]+wb*expected.uv[1][1]+wc*expected.uv[2][1],colors=[[255,0,0,255],[0,255,0,255],[0,0,255,255],[255,255,0,255]];assert.deepEqual(actual.pixel,colors[Math.floor(u)+2*Math.floor(v)]);}expected.positive?positives++:negatives++;}
  assert.ok(positives>0&&negatives>0);console.log(JSON.stringify({clipped,sha,count:result.count,positives,negatives}));
 }
}finally{await browser?.close();await server.stop(true);}
