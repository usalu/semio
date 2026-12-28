import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import {packStaticSite} from "../🟦️.ts";
import fixture from "../../../../../🔌️plugin/📇️registry/🌎️hub-source/🧪️tests/🧫️fixtures/🗄️store/🔣️.json";

test("packed site holds an update until all open tabs leave",async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts||!isAbsolute(artifacts))throw Error("Issued test artifacts required");
 const root=mkdtempSync(join(artifacts,"site-browser-")),source=join(root,"source"),first=join(root,"first"),second=join(root,"second");
 mkdirSync(join(source,"assets"),{recursive:true});writeFileSync(join(source,"index.html"),'<html><body><script type="module" src="/assets/app.js"></script></body></html>');
 writeFileSync(join(source,"assets","app.js"),"globalThis.release=1;");await packStaticSite({source,out:first,versioned:{stableRoots:[]}});
 writeFileSync(join(source,"assets","app.js"),"globalThis.release=2;");await packStaticSite({source,out:second,versioned:{stableRoots:[]}});
 let version=1;const server=Bun.serve({port:0,hostname:"127.0.0.1",async fetch(request){const path=decodeURIComponent(new URL(request.url).pathname),file=Bun.file(join(version===1?first:second,path==="/"?"index.html":path));if(!await file.exists())return new Response("missing",{status:404});if(path==="/semio-update-worker.js")return new Response(`${await file.text()}\nself.addEventListener('message',e=>{if(e.data==='test.version')e.ports[0].postMessage(${version})})`,{headers:{"content-type":"application/javascript","cache-control":"no-store"}});return new Response(file,{headers:{"cache-control":"no-store"}});}});
 const browser=await chromium.launch({channel:"chrome",headless:true});
 try{
  const context=await browser.newContext(),a=await context.newPage();await a.goto(server.url.href);await a.waitForFunction(()=>!!navigator.serviceWorker.controller);
  const served=await a.evaluate(async({generation,bundle})=>{const cache=await caches.open("semio-plugin-module-store-v1"),root=`${location.origin}/_semio/plugin-module-store/v1`,manifest=JSON.parse(bundle.manifestUtf8);for(const file of manifest.files){const hex=(bundle.contents as Record<string,string>)[file.path]!,bytes=new Uint8Array(hex.match(/../g)!.map(part=>parseInt(part,16)));await cache.put(`${root}/blob/${file.sha256}`,new Response(bytes));}await cache.put(`${root}/manifest/${bundle.entry.bundleSha256}`,new Response(bundle.manifestUtf8));await cache.put(`${root}/record/${generation}/${bundle.entry.bundleSha256}`,new Response(JSON.stringify({schema:"semio.os.plugin-module-store-record/v1",generationId:generation,entry:bundle.entry,installedAtMs:0})));const path=`/_semio/plugin-modules/${generation}/${bundle.entry.bundleSha256}/${bundle.entry.entry.split("/").map(encodeURIComponent).join("/")}`,good=await fetch(path),body=await good.text(),entry=manifest.files.find((file:any)=>file.path===bundle.entry.entry);await cache.put(`${root}/blob/${entry.sha256}`,new Response("tampered"));const bad=await fetch(path);return {good:good.status,body,bad:bad.status};},{generation:fixture.generations.a,bundle:fixture.bundles.noteA});
  expect(served.good).toBe(200);expect(served.body).toContain("createActorApi");expect(served.bad).toBe(404);
  const b=await context.newPage();await b.goto(server.url.href);expect(await b.evaluate(()=>!!navigator.serviceWorker.controller)).toBe(true);
  version=2;await a.evaluate(async()=>{await (await navigator.serviceWorker.getRegistration())!.update();});
  await a.waitForFunction(async()=>!!(await navigator.serviceWorker.getRegistration())?.waiting);
  await a.waitForFunction(()=>[...document.querySelectorAll('[role="status"]')].some(element=>element.textContent?.includes("Save your work")));
  await a.evaluate(()=>window.dispatchEvent(new CustomEvent("semio:update-protection",{detail:{blocked:false,failed:false}})));
  await a.waitForFunction(()=>[...document.querySelectorAll('[role="status"]')].some(element=>element.textContent?.includes("Close all tabs")));
  await a.evaluate(()=>window.dispatchEvent(new CustomEvent("semio:update-protection",{detail:{blocked:true,failed:true}})));
  await a.waitForFunction(()=>[...document.querySelectorAll('[role="status"]')].some(element=>element.textContent?.includes("saving failed")));
  await a.close();expect(await b.evaluate(async()=>!!(await navigator.serviceWorker.getRegistration())?.waiting)).toBe(true);await b.close();
  const c=await context.newPage();await c.goto(server.url.href);await c.waitForFunction(async()=>{const worker=(await navigator.serviceWorker.getRegistration())?.active;if(!worker)return false;return await new Promise(resolve=>{const channel=new MessageChannel();channel.port1.onmessage=event=>resolve(event.data===2);worker.postMessage("test.version",[channel.port2]);});});await context.close();
 }finally{await browser.close();server.stop(true);rmSync(root,{recursive:true,force:true});}
},30000);
