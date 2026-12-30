/** 🆘 Gives the editor recovery guidance when both its cache and origin are unavailable. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";

test("an incomplete offline cache and an unavailable origin give an actionable error",async()=>{
  const roster=await readShellTestAssets(process.env.IFC_POC_TEST_DIR!);
  let mode:"healthy"|"origin-unavailable"|"missing-path"="healthy";
  const host=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
    const path=new URL(request.url).pathname;
    if(path==="/"&&mode!=="healthy")return new Response(null,{status:mode==="origin-unavailable"?503:404});
    const name=path.slice(1)||"index.html",bytes=roster.get(name);
    if(!bytes)return new Response(null,{status:404});
    const type=name.endsWith(".js")?"text/javascript":name.endsWith(".html")?"text/html":"application/octet-stream";
    return new Response(bytes,{headers:{"cache-control":"no-store","content-type":type}});
  }});
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    await page.goto(host.url.href);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    expect(await page.evaluate(async()=>{
      const keys=await caches.keys();
      if(keys.length!==1)throw Error("Expected one shell cache");
      const cache=await caches.open(keys[0]);
      return cache.delete(new URL("index.html",location.href));
    })).toBe(true);
    mode="origin-unavailable";
    const unavailable=await page.reload();
    expect(unavailable?.status()).toBe(503);
    expect(unavailable?.headers()["cache-control"]).toContain("no-store");
    expect(await page.locator("main p[lang=en]").textContent({timeout:3000})).toContain("Reload this page when your connection is available");
    expect(await page.locator("main p[lang=de]").textContent({timeout:3000})).toContain("Laden Sie diese Seite erneut");
    mode="missing-path";
    expect((await page.reload())?.status()).toBe(404);
    mode="healthy";
    expect((await page.reload())?.status()).toBe(200);
    await page.locator("#editor").waitFor({state:"visible"});
  }finally{await browser.close();host.stop(true);}
},30000);
