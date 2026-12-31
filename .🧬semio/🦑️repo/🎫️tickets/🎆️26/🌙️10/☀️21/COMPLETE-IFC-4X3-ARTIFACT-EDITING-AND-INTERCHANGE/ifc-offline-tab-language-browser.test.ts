/** 🌐 Keeps an explicit language choice through loading and offline reload. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";

const directory=process.env.IFC_POC_TEST_DIR!;

async function serveLanguageSite(beforeAsset?:(path:string)=>Promise<void>){
  const roster=await readShellTestAssets(directory);
  let interrupted=false;
  const host=Bun.serve({hostname:"127.0.0.1",port:0,async fetch(request){
    if(interrupted)return new Response(null,{status:503});
    const path=new URL(request.url).pathname.slice(1)||"index.html";
    await beforeAsset?.(path);
    const bytes=roster.get(path);
    if(!bytes)return new Response(null,{status:404});
    return new Response(bytes,{headers:{"cache-control":"no-store","content-type":path.endsWith(".js")?"text/javascript":path.endsWith(".html")?"text/html":"application/octet-stream"}});
  }});
  return {host,interrupt(){interrupted=true;}};
}

test("the selected tab reopens offline with its language when local storage is denied",async()=>{
  const {host,interrupt}=await serveLanguageSite();
  const browser=await chromium.launch();
  try{
    const context=await browser.newContext();
    await context.addInitScript(()=>Object.defineProperty(window,"localStorage",{
      configurable:true,
      get(){throw new DOMException("Test profile denies local storage","SecurityError");}
    }));
    const page=await context.newPage();
    await page.goto(host.url.href);
    expect(await page.locator("#language").inputValue()).toBe("");
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    interrupt();
    expect((await page.reload())?.status()).toBe(200);
    expect(await page.locator("#language").inputValue()).toBe("de");
    await page.locator("#editor").waitFor({state:"visible",timeout:6000});
    expect(await page.locator("html").getAttribute("lang")).toBe("de");
    const freshTab=await context.newPage();
    expect((await freshTab.goto(host.url.href))?.status()).toBe(200);
    expect(await freshTab.locator("#language").inputValue()).toBe("");
    expect(await freshTab.locator("#editor").isHidden()).toBe(true);
  }finally{await browser.close();host.stop(true);}
},30000);

test("a choice made before the loader arrives takes priority over an older preference",async()=>{
  const loader=Promise.withResolvers<void>();
  const {host,interrupt}=await serveLanguageSite(async path=>{if(path==="loader.js")await loader.promise;});
  const browser=await chromium.launch();
  try{
    const context=await browser.newContext();
    const page=await context.newPage();
    await page.addInitScript(()=>{
      if(!sessionStorage.getItem("test-seeded")){
        localStorage.setItem("ifc.editor.language","en");
        sessionStorage.setItem("test-seeded","yes");
      }
    });
    await page.goto(host.url.href,{waitUntil:"commit"});
    await page.locator("#language").selectOption("de");
    expect(await page.evaluate(()=>localStorage.getItem("ifc.editor.language"))).toBe("en");
    loader.resolve();
    await page.locator("#editor").waitFor({state:"visible"});
    expect(await page.locator("#language").inputValue()).toBe("de");
    expect(await page.evaluate(()=>localStorage.getItem("ifc.editor.language"))).toBe("de");
    expect(await page.evaluate(()=>sessionStorage.getItem("ifc.editor.language"))).toBe("de");
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    interrupt();
    expect((await page.reload())?.status()).toBe(200);
    expect(await page.locator("#language").inputValue()).toBe("de");
    await page.locator("#editor").waitFor({state:"visible",timeout:6000});
  }finally{loader.resolve();await browser.close();host.stop(true);}
},30000);
