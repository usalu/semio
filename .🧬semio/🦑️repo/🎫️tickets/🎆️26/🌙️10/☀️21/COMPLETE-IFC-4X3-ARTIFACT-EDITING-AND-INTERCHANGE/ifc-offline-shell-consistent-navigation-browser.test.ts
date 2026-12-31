/** 🔄 Keeps navigation on the active release while an authenticated newer shell waits. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chromium} from "playwright";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";

const directory=process.env.IFC_POC_TEST_DIR!;
const sha256=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");
function previousRelease(current:Map<string,Buffer>){
  const before=new Map(current);
  const template=current.get("index.html")!.toString();
  const loader=current.get("loader.js")!;
  const priorLoader=Buffer.concat([loader,Buffer.from("\n// Previous editor fixture\n")]);
  const priorIndex=Buffer.from(template.replace("<title>IFC</title>","<title>IFC previous</title>")
    .replace("loader.js?v="+sha256(loader).slice(0,16),"loader.js?v="+sha256(priorLoader).slice(0,16)));
  before.set("loader.js",priorLoader);
  expect(priorIndex).not.toEqual(current.get("index.html"));
  before.set("index.html",priorIndex);
  const source=current.get("offline.js")!.toString();
  const first=source.indexOf("\n"),second=source.indexOf("\n",first+1);
  const marker="const IFC_OFFLINE_ASSETS=";
  const assets=JSON.parse(source.slice(marker.length,first-1)) as {path:string;sha256:string;bytes:number;version?:string}[];
  for(const path of ["index.html","loader.js"]){
    const row=assets.find(asset=>asset.path===path)!,data=before.get(path)!;
    row.sha256=sha256(data);
    row.bytes=data.length;
    if(row.version)row.version=sha256(data).slice(0,16);
  }
  const manifest=JSON.stringify(assets);
  before.set("offline.js",Buffer.from(marker+manifest+";\nconst IFC_OFFLINE_VERSION="+JSON.stringify(sha256(manifest))+";"+source.slice(second)));
  return before;
}

test("online and offline reloads agree on the active shell until its editor tabs close",async()=>{
  const next=await readShellTestAssets(directory),old=previousRelease(next);
  let current=old;
  let mode:"healthy"|"offline"|"missing"|"streamed"="healthy";
  let streaming=0;
  const host=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
    const pathname=new URL(request.url).pathname;
    if(pathname==="/"&&(mode==="offline"||mode==="missing"))return new Response(null,{status:mode==="offline"?503:404});
    if(pathname==="/"&&mode==="streamed"){
      streaming++;
      const body=new ReadableStream<Uint8Array>({start(controller){
        controller.enqueue(new TextEncoder().encode("<!doctype html>"));
        request.signal.addEventListener("abort",()=>controller.close(),{once:true});
      }});
      return new Response(body,{headers:{"content-type":"text/html","cache-control":"no-store"}});
    }
    const name=pathname.slice(1)||"index.html",bytes=current.get(name);
    if(!bytes)return new Response(null,{status:404});
    return new Response(bytes,{headers:{"cache-control":"no-store","content-type":name.endsWith(".js")?"text/javascript":name.endsWith(".html")?"text/html":"application/octet-stream"}});
  }});
  const browser=await chromium.launch();
  try{
    const context=await browser.newContext();
    const held=await context.newPage();
    await held.goto(host.url.href);
    await held.locator("#language").selectOption("en");
    await held.locator("#editor").waitFor({state:"visible"});
    await held.waitForFunction(()=>!!navigator.serviceWorker.controller);
    expect(await held.title()).toBe("IFC previous");
    const previousKey=await held.evaluate(async()=>(await caches.keys()).find(name=>name.startsWith("ifc-editor-shell:")));
    expect(previousKey).toBeTruthy();
    current=next;
    await held.evaluate(async()=>await (await navigator.serviceWorker.getRegistration())?.update());
    await held.waitForFunction(async()=>(await navigator.serviceWorker.getRegistration())?.waiting?.state==="installed");
    const opened=await context.newPage();
    await opened.goto(host.url.href);
    expect(await opened.title()).toBe("IFC previous");
    await opened.locator("#editor").waitFor({state:"visible"});
    const update=opened.locator("#offline-update-status");
    await update.waitFor({state:"visible"});
    expect(await update.textContent()).toContain("Update ready");
    await opened.locator("#language").selectOption("de");
    expect(await update.textContent()).toContain("Update bereit");
    mode="offline";
    expect((await opened.reload())?.status()).toBe(200);
    expect(await opened.title()).toBe("IFC previous");
    mode="streamed";
    expect((await opened.reload({waitUntil:"commit",timeout:7500}))?.status()).toBe(200);
    expect(await opened.title()).toBe("IFC previous");
    expect(streaming).toBe(1);
    mode="healthy";
    expect(await held.evaluate(async key=>{
      const cache=await caches.open(key!);
      return cache.delete(new URL("loader.js",location.href));
    },previousKey)).toBe(true);
    expect((await opened.reload())?.status()).toBe(503);
    expect(await opened.locator("main").textContent()).toContain("Close all IFC editor tabs");
    mode="offline";
    expect((await opened.reload())?.status()).toBe(503);
    mode="missing";
    expect((await opened.reload())?.status()).toBe(404);
    await opened.close();
    await held.close();
    mode="healthy";
    const updated=await context.newPage();
    await updated.goto(host.url.href);
    await updated.locator("#editor").waitFor({state:"visible"});
    expect(await updated.title()).toBe("IFC");
    await updated.waitForFunction(async()=>(await caches.keys()).filter(name=>name.startsWith("ifc-editor-shell:")).length===1);
    mode="offline";
    expect((await updated.reload())?.status()).toBe(200);
    expect(await updated.title()).toBe("IFC");
  }finally{await browser.close();host.stop(true);}
},45000);
