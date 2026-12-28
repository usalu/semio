import { expect,test } from "bun:test";
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";

test("an update waits for every controlled tab before activation",async()=>{
 const built=await Bun.build({entrypoints:[fileURLToPath(new URL("../storage-worker.ts",import.meta.url))],target:"browser",format:"iife",define:{SEMIO_RELEASE:JSON.stringify({trees:[],large:{}}),SEMIO_RELEASE_PAGE:"undefined"},plugins:[{name:"test-blake",setup(build){build.onResolve({filter:/^semio:blake3$/},()=>({path:"hash",namespace:"test"}));build.onLoad({filter:/.*/,namespace:"test"},()=>({contents:"export function blake3Hex(){return ''}",loader:"js"}));}}]});
 expect(built.success).toBe(true);
 const source=await built.outputs[0]!.text();let version=1;
 const server=Bun.serve({port:0,hostname:"127.0.0.1",fetch(request){return new URL(request.url).pathname==="/storage-worker.js"?new Response(`${source}\nself.addEventListener('message',e=>{if(e.data==='test.version')e.ports[0].postMessage(${version})})`,{headers:{"content-type":"application/javascript","cache-control":"no-store"}}):new Response("<!doctype html><title>update fixture</title>",{headers:{"content-type":"text/html","cache-control":"no-store"}});}});
 const browser=await chromium.launch({channel:"chrome",headless:true});
 try{
  const context=await browser.newContext();context.on("serviceworker",worker=>worker.on("console",message=>console.log("worker:",message.text())));const first=await context.newPage();await first.goto(server.url.href);
  await first.evaluate(async()=>{await navigator.serviceWorker.register("/storage-worker.js",{type:"module"});await navigator.serviceWorker.ready;if(!navigator.serviceWorker.controller)await new Promise<void>(resolve=>navigator.serviceWorker.addEventListener("controllerchange",()=>resolve(),{once:true}));});
  expect(await first.evaluate(async()=>await new Promise(resolve=>{const channel=new MessageChannel();channel.port1.onmessage=event=>resolve(event.data);navigator.serviceWorker.controller!.postMessage("semio.plugin-modules",[channel.port2]);}))).toBe(true);
  expect(await first.evaluate(async()=>(await fetch("/_semio/plugin-modules/not-a-valid-module")).status)).toBe(404);
  const second=await context.newPage();await second.goto(server.url.href);
  expect(await second.evaluate(()=>!!navigator.serviceWorker.controller)).toBe(true);
  version=2;await first.evaluate(async()=>{const registration=await navigator.serviceWorker.getRegistration();await registration!.update();});
  await first.waitForFunction(async()=>!!(await navigator.serviceWorker.getRegistration())?.waiting);
  await first.close();expect(await second.evaluate(async()=>!!(await navigator.serviceWorker.getRegistration())?.waiting)).toBe(true);
  await second.close();const third=await context.newPage();await third.goto(server.url.href);
  await third.waitForFunction(async()=>{const worker=(await navigator.serviceWorker.getRegistration())?.active;if(!worker)return false;return await new Promise(resolve=>{const channel=new MessageChannel();channel.port1.onmessage=event=>resolve(event.data===2);worker.postMessage("test.version",[channel.port2]);});});
  await context.close();
 }finally{await browser.close();server.stop(true);}
},30000);
