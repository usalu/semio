/** 🌐 Reopens both actual sampled ceiling previews from a local draft during origin loss. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import witness from "./ifc-earlier-curved-ceiling-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const base=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

for(const example of witness.cases)test(example.schema+" restores the authored ceiling preview and native label history with the origin unavailable",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  let listening=true;
  try{
    const context=await browser.newContext({viewport:{width:1100,height:875},acceptDownloads:true});
    const page=await context.newPage();
    page.setDefaultTimeout(12000);
    const cdp=await context.newCDPSession(page);
    await cdp.send("Network.enable");
    await cdp.send("Network.setCacheDisabled",{cacheDisabled:true});
    const source=await readFile(resolve(base,example.file));
    const text=source.toString("utf8");
    const line=text.split("\n").find(row=>row.startsWith("#"+example.product+"="));
    expect(line).toContain("'Curved with round hole'");
    expect(text.split(line!)).toHaveLength(2);
    const changed=Buffer.from(text.replace(line!,line!.replace("'Curved with round hole'","'Restored curved ceiling'")));
    const select=async()=>{
      await page.locator("#entity-search:enabled").fill(String(example.product));
      await page.locator('#entity option[value="'+example.product+'"]').waitFor({state:"attached"});
      await page.locator("#entity").selectOption(String(example.product));
      await page.locator("#focus-selection:enabled").click();
      await page.locator("#download-preview:enabled").waitFor();
    };
    const download=async()=>{
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").press("Enter")]);
      return readFile(await asset.path());
    };
    const raster=()=>page.locator("#view").evaluate(async(canvas:HTMLCanvasElement)=>{
      await new Promise<void>(finish=>requestAnimationFrame(()=>requestAnimationFrame(()=>finish())));
      const data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
      let pixels=0;
      for(let i=3;i<data.length;i+=4)if(data[i])pixels++;
      const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",data));
      return {pixels,sha256:[...digest].map(byte=>byte.toString(16).padStart(2,"0")).join("")};
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file:visible").setInputFiles(resolve(base,example.file));
    await select();
    await page.locator("#name").fill("Restored curved ceiling");
    await page.locator("#apply").click();
    await page.locator("#undo:enabled").waitFor();
    expect(await download()).toEqual(changed);
    const initial=await raster();
    expect(initial.pixels).toBeGreaterThan(100);
    await page.locator("#draft-save:enabled").click();
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.waitForFunction(()=>!!navigator.serviceWorker.controller);
    await closeStaticSite(server);
    listening=false;
    const nav=await page.reload();
    expect(nav?.fromServiceWorker()).toBe(true);
    await restoreProbeDraft(page);
    await select();
    expect(await page.locator("#name").inputValue()).toBe("Restored curved ceiling");
    expect(await raster()).toEqual(initial);
    expect(await download()).toEqual(changed);
    await page.locator("#undo:enabled").click();
    await page.locator("#redo:enabled").waitFor();
    expect(await download()).toEqual(source);
  }finally{
    await browser.close();
    if(listening)await closeStaticSite(server);
  }
},60000);
