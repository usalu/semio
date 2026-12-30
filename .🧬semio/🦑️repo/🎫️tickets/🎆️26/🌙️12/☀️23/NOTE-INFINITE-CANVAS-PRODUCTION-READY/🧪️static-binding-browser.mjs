import assert from "node:assert/strict";
import { createServer } from "node:http";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";
import { fixture, revisionA, revisionB } from "./🧪️static-binding-fixture.mjs";
const engineName=process.argv[2]??"chromium", engines={chromium,firefox,webkit};
if (!Object.hasOwn(engines,engineName)) throw Error("unsupported browser");
const releases=fixture();let current="A",offline=false;const requests=[];
const server=createServer((request,response)=>{
 const url=new URL(request.url,"http://127.0.0.1"),path=url.pathname;requests.push({path,search:url.search,current});
 const send=(status,type,body)=>response.writeHead(status,{"content-type":type,"cache-control":"no-store"}).end(body);
 if(path==="/worker.js")return send(200,"text/javascript",releases[current].worker);
 if(offline)return send(503,"text/plain","offline fixture");
 if(path==="/"||path==="/index.html")return send(200,"text/html",releases[current].index);
 if(path==="/bridge.js")return send(200,"text/javascript",releases[current].bridge);
 if(path==="/core.bin")return send(200,"application/octet-stream",releases[current].core);
 return send(404,"text/plain","not found");
});
server.listen(0,"127.0.0.1");await once(server,"listening");const origin="http://127.0.0.1:"+server.address().port;
let browser,profile;
try {
 if(engineName==="firefox"&&process.platform==="darwin")profile=await mkdtemp(join(fileURLToPath(new URL("./🗑️generated/",import.meta.url)),"static-binding-firefox-"));
 browser=await engines[engineName].launch(profile?{env:{...process.env,CFFIXED_USER_HOME:profile}}:{});
 const context=await browser.newContext(), page=await context.newPage();
 await page.goto(origin+"/");await page.evaluate(async()=>{await navigator.serviceWorker.register("/worker.js");});await page.waitForFunction(()=>navigator.serviceWorker.controller!==null);
 const edit=page.getByRole("textbox",{name:"Active edit"});await edit.fill("unsaved A draft");await edit.focus();await page.keyboard.press("End");
 const before=await edit.evaluate(e=>({value:e.value,start:e.selectionStart,end:e.selectionEnd,active:document.activeElement===e}));assert.deepEqual(before,{value:"unsaved A draft",start:15,end:15,active:true});
 current="B";await page.evaluate(async()=>{const registration=await navigator.serviceWorker.ready;await registration.update();});
 await page.waitForFunction(async()=>!!(await navigator.serviceWorker.getRegistration())?.waiting,null,{timeout:15000});
 const afterStage=requests.length;
 const served=await page.evaluate(async ({revisionA,revisionB})=>{
  const text=async url=>{const r=await fetch(url);return {status:r.status,text:await r.text()};};
  const base=await text("/core.bin"),alias=await text("/core.bin?h="+revisionA),bridge=await text("/bridge.js");
  let bad=false,extra=false;try{await fetch("/core.bin?h="+revisionB);}catch{bad=true;}try{await fetch("/core.bin?h="+revisionA+"&x=1");}catch{extra=true;}
  const response=await fetch("/core.bin?h="+revisionA,{headers:{Range:"bytes=3-6"}});
  return {base,alias,bridge,bad,extra,range:{status:response.status,header:response.headers.get("content-range"),length:response.headers.get("content-length"),text:await response.text()}};
 },{revisionA,revisionB});
 assert.deepEqual(served.base,{status:200,text:releases.A.core.toString()});assert.deepEqual(served.alias,served.base);assert.deepEqual(served.bridge,{status:200,text:releases.A.bridge});assert(served.bad&&served.extra);
 assert.deepEqual(served.range,{status:206,header:"bytes 3-6/16",length:"4",text:"3456"});
 assert.equal(requests.slice(afterStage).filter(item=>item.path==="/core.bin"||item.path==="/bridge.js").length,0,"controlled inventory must not contact B server");
 const after=await edit.evaluate(e=>({value:e.value,start:e.selectionStart,end:e.selectionEnd,active:document.activeElement===e}));assert.deepEqual(after,before);
 const nav=await context.newPage();await nav.goto(origin+"/");await nav.waitForFunction(()=>navigator.serviceWorker.controller!==null);
 const online={html:await nav.locator("[data-page]").getAttribute("data-page"),asset:await nav.evaluate(async()=>(await fetch("/bridge.js")).text())};
 assert.deepEqual(online,{html:"B",asset:releases.A.bridge});
 offline=true;await nav.reload();const fallback=await nav.locator("[data-page]").getAttribute("data-page");assert.equal(fallback,"A");
 const final=await edit.evaluate(e=>({value:e.value,start:e.selectionStart,end:e.selectionEnd}));assert.deepEqual(final,{value:before.value,start:before.start,end:before.end});
 console.log(JSON.stringify({engine:engineName,controlled:"A",candidate:"B waiting",assets:served,onlineNavigation:online,fallbackNavigation:fallback,activeEdit:final,navigationAtomicity:"not implemented; B HTML plus A asset observed",requests:requests.length}));
 await context.close();
} finally { await browser?.close();await new Promise(resolve=>server.close(resolve));if(profile)await rm(profile,{recursive:true,force:true}); }
