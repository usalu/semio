/** 🛟 Recovers an evicted offline entry from the same authenticated online release. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {chromium} from "playwright";
import cases from "./ifc-offline-online-entry-repair-cases.json";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";

const directory=process.env.IFC_POC_TEST_DIR!;

test("online navigation repairs an evicted entry only when it matches the active release",async()=>{
  const roster=await readShellTestAssets(directory);
  const original=roster.get(cases.entry)!;
  const expected=createHash("sha256").update(original).digest("hex");
  let mode:"healthy"|"offline"|"different"|"slow"="healthy";
  const host=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
    if(mode==="offline")return new Response(null,{status:cases.unavailableOrigin});
    const pathname=new URL(request.url).pathname;
    if(mode==="slow"&&pathname==="/")await Bun.sleep(cases.slowOriginMilliseconds);
    const path=pathname.slice(1)||cases.entry;
    const bytes=roster.get(path);
    if(!bytes)return new Response(null,{status:404});
    const alternate=mode==="different"&&pathname==="/"?bytes.toString().replace("<title>"+cases.currentTitle+"</title>","<title>"+cases.otherVersionTitle+"</title>"):bytes;
    return new Response(alternate,{headers:{"cache-control":"no-store","content-type":path.endsWith(".js")?"text/javascript":path.endsWith(".html")?"text/html":"application/octet-stream"}});
  }});
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    await page.goto(host.url.href);
    await page.locator("#language").selectOption("en");
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    const cachedEntry=async(entry:string)=>{
      const keys=await caches.keys();
      if(keys.length!==1)throw Error("expected one installed release cache");
      const cache=await caches.open(keys[0]);
      const retained=await cache.match(new URL(entry,location.href));
      if(!retained)return null;
      const hash=await crypto.subtle.digest("SHA-256",await retained.arrayBuffer());
      return Array.from(new Uint8Array(hash),byte=>byte.toString(16).padStart(2,"0")).join("");
    };
    expect(await page.evaluate(cachedEntry,cases.entry)).toBe(expected);
    expect(await page.evaluate(async entry=>{
      const cache=await caches.open((await caches.keys())[0]);
      return cache.delete(new URL("index.html",location.href));
    },cases.entry)).toBe(true);
    mode="different";
    expect((await page.reload())?.status()).toBe(cases.unavailableOrigin);
    expect(await page.locator("main").textContent()).toContain("Close all IFC editor tabs");
    expect(await page.evaluate(cachedEntry,cases.entry)).toBeNull();
    mode="slow";
    expect((await page.reload())?.status()).toBe(cases.successfulNavigation);
    await page.locator("#editor").waitFor({state:"visible"});
    for(let n=0;n<80&&await page.evaluate(cachedEntry,cases.entry)===null;n++)await Bun.sleep(25);
    expect(await page.evaluate(cachedEntry,cases.entry)).toBe(expected);
    mode="offline";
    expect((await page.reload())?.status()).toBe(cases.successfulNavigation);
    await page.locator("#editor").waitFor({state:"visible"});
  }finally{await browser.close();host.stop(true);}
},30000);
