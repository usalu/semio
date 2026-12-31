/** 🛟 Exercises a stalled origin and an evicted offline entry with actual navigation. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import cases from "./ifc-offline-shell-retained-cases.json";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";

const directory=process.env.IFC_POC_TEST_DIR!;

test("stalled navigation uses the verified shell and a cache miss awaits the origin",async()=>{
  const roster=await readShellTestAssets(directory);
  let mode:"healthy"|"stalled"|"slow"|"missing"="healthy";
  let stalled=0;
  let aborted=0;
  const host=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
    const path=new URL(request.url).pathname.slice(1)||cases.assets.entry;
    const original=roster.get(path);
    if(!original)return new Response(null,{status:404});
    const originNavigation=path===cases.assets.entry&&new URL(request.url).pathname==="/";
    if(originNavigation&&mode==="stalled"){
      stalled++;
      await new Promise<void>(resolve=>request.signal.addEventListener("abort",()=>{aborted++;resolve();},{once:true}));
      return new Response(null,{status:503});
    }
    if(originNavigation&&mode==="slow")await Bun.sleep(cases.navigation.slowOriginMs);
    if(originNavigation&&mode==="missing")return new Response(null,{status:404});
    return new Response(original,{headers:{"cache-control":"no-store","content-type":path.endsWith(".js")?"text/javascript":path.endsWith(".html")?"text/html":"application/octet-stream"}});
  }});
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    await page.goto(host.url.href);
    await page.locator("#language").selectOption("en");
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    mode="stalled";
    expect((await page.reload({timeout:5500,waitUntil:"commit"}))?.status()).toBe(cases.navigation.statusWithVerifiedCache);
    await page.locator("#editor").waitFor({state:"visible"});
    for(let n=0;n<80&&aborted===0;n++)await Bun.sleep(25);
    expect(stalled).toBe(1);
    expect(aborted).toBe(1);
    mode="missing";
    expect((await page.reload())?.status()).toBe(cases.navigation.statusForMissingOriginEntry);
    await page.evaluate(async entry=>{
      const keys=await caches.keys();
      if(keys.length!==1)throw Error("expected one installed release cache");
      const cache=await caches.open(keys[0]);
      if(!await cache.delete(new URL(entry,location.href)))throw Error("expected one installed index");
    },cases.assets.entry);
    mode="slow";
    expect((await page.reload({timeout:15000,waitUntil:"commit"}))?.status()).toBe(cases.navigation.statusWithoutCache);
    await page.locator("#editor").waitFor({state:"visible"});
  }finally{await browser.close();host.stop(true);}
},30000);
