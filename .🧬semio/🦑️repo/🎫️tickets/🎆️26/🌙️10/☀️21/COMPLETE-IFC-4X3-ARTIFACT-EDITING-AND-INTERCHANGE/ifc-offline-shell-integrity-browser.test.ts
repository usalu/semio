/** 🔒 Exercises failed cache installation and a clean retry at a Pages subpath. */
import {expect,test} from "bun:test";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";
import {resolve} from "node:path";
import {chromium} from "playwright";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);

test("a corrupted shell asset never activates and the same subpath can recover",async()=>{
  const roster=await readShellTestAssets(directory);
  let damaged=true;
  let rejectedAttempts=0;
  const served=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
    const url=new URL(request.url);
    const path=url.pathname==="/ifc/"?"index.html":url.pathname.startsWith("/ifc/")?url.pathname.slice(5):"";
    const file=roster.get(path);
    if(!file)return new Response("Not found",{status:404});
    const headers={"cache-control":"no-store","content-type":path.endsWith(".js")?"text/javascript":path.endsWith(".html")?"text/html":"application/octet-stream"};
    if(damaged&&path==="app.js"&&request.headers.get("sec-fetch-dest")==="empty"){
      rejectedAttempts++;
      const altered=Buffer.from(file);
      altered[0]^=1;
      return new Response(altered,{headers});
    }
    return new Response(file,{headers});
  }});
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    page.setDefaultTimeout(7500);
    const root=new URL("ifc/",served.url).href;
    await page.goto(root);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    for(let n=0;n<150&&rejectedAttempts<2;n++)await Bun.sleep(25);
    expect(rejectedAttempts).toBe(2);
    const noActiveWorker=()=>page.evaluate(async()=>{
      const record=await navigator.serviceWorker.getRegistration();
      return !record||(!record.installing&&!record.active&&!record.waiting);
    });
    for(let n=0;n<150&&!await noActiveWorker();n++)await Bun.sleep(25);
    expect(await noActiveWorker()).toBe(true);
    expect(await page.evaluate(()=>navigator.serviceWorker.controller)).toBeNull();
    expect(await page.evaluate(()=>caches.keys())).toEqual([]);
    damaged=false;
    await page.reload();
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller,undefined,{timeout:15000});
    const keys=await page.evaluate(()=>caches.keys());
    expect(keys).toHaveLength(1);
    expect(keys[0]).toContain("ifc-editor-shell:%2Fifc%2F:");
    await page.locator("#sample").click();
    await page.locator("#export:enabled").waitFor();
    expect((await page.goto(new URL("../outside",root).href))?.status()).toBe(404);
  }finally{
    await browser.close();
    served.stop(true);
  }
},60000);
