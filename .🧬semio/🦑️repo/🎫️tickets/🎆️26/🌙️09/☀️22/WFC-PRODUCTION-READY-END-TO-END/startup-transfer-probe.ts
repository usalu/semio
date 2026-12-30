import { strict as assert } from "node:assert";
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { get } from "node:http";
import { connect } from "node:net";
import { join } from "node:path";

import { serveStaticSite, closeStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import fixture from "./startup-transfer-fixture.json" with { type:"json" };
import { measureCompletedResponses } from "./startup-transfer.ts";
process.env.PLAYWRIGHT_BROWSERS_PATH = join(process.cwd(), ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, webkit } = await import("playwright");
const root=join(import.meta.dir,"🗑️generated","startup-transfer-probe"); mkdirSync(root,{recursive:true});
writeFileSync(join(root,"index.html"),`<!doctype html><script>window.complete = Promise.all([fetch('/page.json').then(r=>r.text()), new Promise((resolve,reject)=>{const w=new Worker('/worker.js');w.onmessage=resolve;w.onerror=reject})]);</script>`);
writeFileSync(join(root,"worker.js"),`fetch('/worker.wasm').then(r=>r.arrayBuffer()).then(b=>postMessage(b.byteLength));`);
writeFileSync(join(root,"page.json"),JSON.stringify({value:fixture.pageText.repeat(fixture.repetitions)}));
writeFileSync(join(root,"worker.wasm"),fixture.workerText.repeat(fixture.repetitions));
const {server,origin}=await serveStaticSite(root);
const oracle=(path:string)=>new Promise<number>((resolve,reject)=>{get(origin+path,{headers:{"accept-encoding":"gzip"}},r=>{assert.equal(r.headers["content-encoding"],"gzip");let size=0;r.on("data",b=>size+=b.length);r.on("end",()=>resolve(size));}).on("error",reject)});
const raw=(path:string)=>new Promise<{wire:number;headers:string}>((resolve,reject)=>{const u=new URL(origin), chunks:Buffer[]=[];const socket=connect(Number(u.port),u.hostname,()=>socket.write(`GET ${path} HTTP/1.1\r\nHost: ${u.host}\r\nAccept-Encoding: gzip\r\nConnection: close\r\n\r\n`));socket.on("data",b=>chunks.push(b));socket.on("end",()=>{const bytes=Buffer.concat(chunks),end=bytes.indexOf("\r\n\r\n");assert.ok(end>0);const headers=bytes.subarray(0,end).toString();assert.match(headers,/transfer-encoding: chunked/i);resolve({wire:bytes.length-end-4,headers})});socket.on("error",reject)});
try {const paths=["/page.json","/worker.wasm"], expected=Object.fromEntries(await Promise.all(paths.map(async p=>[p,await oracle(p)])));
 const wire=Object.fromEntries(await Promise.all(paths.map(async p=>[p,(await raw(p)).wire])));
 for(const [name,engine] of [["chromium",chromium],["webkit",webkit]] as const){
  const browser=await engine.launch({headless:true,...(name==="chromium"&&!existsSync(engine.executablePath())?{channel:"chrome"}:{})});
  try {
   const context=await browser.newContext(), seen:{path:string;bytes:number}[]=[], pending:Promise<void>[]=[];
   const finish=measureCompletedResponses(context, request=>paths.includes(new URL(request.url()).pathname));
   context.on("requestfinished",request=>{const p=new URL(request.url()).pathname;if(paths.includes(p))pending.push(request.sizes().then(s=>{seen.push({path:p,bytes:s.responseBodySize})}));});
   const page=await context.newPage();await page.goto(origin+"/");await page.evaluate(()=> (window as any).complete);await Promise.all(pending);const measured=await finish();await context.close();
   assert.deepEqual(measured,{completedResponseBodyTransferBytes:wire[paths[0]]+wire[paths[1]],completedResponses:2,unavailableResponseSizes:0,droppedResponses:0});
   const wireValid = paths.every(path => seen.filter(row => row.path === path && row.bytes === wire[path]).length === 1);
   assert.ok(wireValid, name + " request sizes must match the raw wire body");
   console.log(JSON.stringify({ name, expected, wire, seen, wireValid }));
  } finally { await browser.close(); }
 }
}finally{await closeStaticSite(server)}
