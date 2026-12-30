/** 📶 Verifies already-saved IFC history after a page reload during a network interruption. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("warm editor reopens a saved native draft during a verified network interruption",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  let listening=true;
  try{
    const context=await browser.newContext({acceptDownloads:true});
    const page=await context.newPage();
    page.setDefaultTimeout(7500);
    const cdp=await context.newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.setCacheDisabled",{cacheDisabled:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    const download=async()=>{
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").press("Enter")]);
      return readFile(await asset.path());
    };
    const original=await download();
    await page.locator("#name").fill("Offline draft");
    await page.locator("#apply").click();
    await page.locator("#undo:enabled").waitFor();
    const changed=await download();
    expect(changed).not.toEqual(original);
    await page.locator("#draft-save:enabled").press("Enter");
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    if(await Bun.file(resolve(directory,"offline.js")).exists()){
      await page.waitForFunction(()=>!!navigator.serviceWorker?.controller,undefined,{timeout:15000});
    }
    await context.setOffline(true);
    await page.waitForFunction(()=>!navigator.onLine);
    await closeStaticSite(server);
    listening=false;
    const navigation=await page.reload({waitUntil:"domcontentloaded"});
    expect(navigation?.fromServiceWorker()).toBe(true);
    await page.locator("#editor").waitFor({state:"visible"});
    await restoreProbeDraft(page);
    expect(await download()).toEqual(changed);
    await page.locator("#undo:enabled").press("Enter");
    await page.locator("#redo:enabled").waitFor();
    expect(await download()).toEqual(original);
    expect(await page.evaluate(()=>fetch("/uncached-root",{cache:"no-store"}).then(()=>false,()=>true))).toBe(true);
  }finally{
    await browser.close();
    if(listening)await closeStaticSite(server);
  }
},60000);
