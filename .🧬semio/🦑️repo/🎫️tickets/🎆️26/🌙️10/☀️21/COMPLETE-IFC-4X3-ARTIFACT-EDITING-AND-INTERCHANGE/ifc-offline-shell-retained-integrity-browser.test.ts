/** 🛟 Checks retained release integrity when a cache entry is damaged after activation. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chromium} from "playwright";
import cases from "./ifc-offline-shell-retained-cases.json";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";

const directory=process.env.IFC_POC_TEST_DIR!;
const sha256=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");

test("damaged retained shell bytes are refused offline and repaired only from exact origin bytes",async()=>{
  const roster=await readShellTestAssets(directory);
  const asset=cases.assets.worker;
  const expected=sha256(roster.get(asset)!);
  const header=roster.get("offline.js")!.toString().split("\n",1)[0];
  const rows=JSON.parse(header.slice("const IFC_OFFLINE_ASSETS=".length,-1)) as {path:string;version?:string}[];
  const version=rows.find(row=>row.path===asset)!.version;
  const request=asset+"?v="+version;
  let mode:"healthy"|"offline"|"damaged"="healthy";
  let originRequests=0;
  const host=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
    const path=new URL(request.url).pathname.slice(1)||"index.html";
    const original=roster.get(path);
    if(!original)return new Response(null,{status:404});
    if(path===asset)originRequests++;
    if(mode==="healthy"&&path===asset&&request.headers.get("range")==="bytes=0-0")
      return new Response(original.subarray(0,1),{status:206,headers:{"content-range":"bytes 0-0/"+original.length}});
    if(mode==="offline")return new Response(null,{status:503});
    const bytes=Buffer.from(original);
    if(mode==="damaged"&&path===asset)bytes[0]^=1;
    return new Response(bytes,{headers:{"cache-control":"no-store","content-type":path.endsWith(".js")?"text/javascript":path.endsWith(".html")?"text/html":"application/octet-stream"}});
  }});
  const browser=await chromium.launch();
  try{
    const context=await browser.newContext();
    let page=await context.newPage();
    await page.goto(host.url.href);
    await page.locator("#language").selectOption("en");
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    const tamper=(name:string)=>page.evaluate(async name=>{
      const names=await caches.keys();
      if(names.length!==1)throw Error("expected one installed release cache");
      const cache=await caches.open(names[0]);
      const url=new URL(name,location.href);
      const old=await cache.match(url);
      if(!old)throw Error("expected installed asset");
      const bytes=new Uint8Array(await old.arrayBuffer());
      bytes[0]^=1;
      await cache.put(url,new Response(bytes,{headers:old.headers}));
    },name);
    const read=()=>page.evaluate(async name=>{
      try{
        const reply=await fetch(name);
        if(!reply.ok)return {accepted:false};
        const hash=new Uint8Array(await crypto.subtle.digest("SHA-256",await reply.arrayBuffer()));
        return {accepted:true,hash:[...hash].map(byte=>byte.toString(16).padStart(2,"0")).join("")};
      }catch{return {accepted:false};}
    },request);
    expect(await read()).toEqual({accepted:true,hash:expected});
    expect(await page.evaluate(async request=>{
      const response=await fetch(request,{headers:{range:"bytes=0-0"}});
      return {status:response.status,bytes:(await response.arrayBuffer()).byteLength};
    },request)).toEqual({status:cases.outcomes.rangeStatus,bytes:cases.outcomes.rangeBytes});
    await tamper(asset);
    mode="offline";
    expect(await read()).toEqual({accepted:cases.outcomes.corruptWithOriginUnavailable});
    mode="damaged";
    expect(await read()).toEqual({accepted:cases.outcomes.corruptWithBadOriginBytes});
    const beforeRepair=originRequests;
    mode="healthy";
    expect(await read()).toEqual({accepted:cases.outcomes.repairWithExactOriginBytes,hash:expected});
    expect(originRequests).toBe(beforeRepair+1);
    mode="offline";
    expect(await read()).toEqual({accepted:true,hash:expected});
    expect(originRequests).toBe(beforeRepair+1);
    await tamper(cases.assets.entry);
    expect((await page.reload())?.status()).toBe(cases.outcomes.badRetainedIndexStatus);
    expect(await page.locator("#editor").count()).toBe(0);
    await tamper(asset);
    expect(await page.evaluate(async()=>(await navigator.serviceWorker.getRegistration())?.unregister())).toBe(true);
    await page.close();
    mode="damaged";
    page=await context.newPage();
    const beforeRetry=originRequests;
    await page.goto(host.url.href);
    await page.locator("#editor").waitFor({state:"visible"});
    for(let n=0;n<150&&originRequests<beforeRetry+2;n++)await Bun.sleep(25);
    expect(originRequests).toBe(beforeRetry+2);
    const noActiveWorker=()=>page.evaluate(async()=>{
      const registration=await navigator.serviceWorker.getRegistration();
      return !registration||(!registration.active&&!registration.installing&&!registration.waiting);
    });
    for(let n=0;n<150&&!await noActiveWorker();n++)await Bun.sleep(25);
    expect(await noActiveWorker()).toBe(true);
    expect(await page.evaluate(()=>navigator.serviceWorker.controller)).toBeNull();
    mode="healthy";
    await page.reload();
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    mode="offline";
    expect(await read()).toEqual({accepted:true,hash:expected});
    expect((await page.reload())?.status()).toBe(cases.outcomes.cachedIndexStatus);
    await page.locator("#editor").waitFor({state:"visible"});
  }finally{await browser.close();host.stop(true);}
},60000);
