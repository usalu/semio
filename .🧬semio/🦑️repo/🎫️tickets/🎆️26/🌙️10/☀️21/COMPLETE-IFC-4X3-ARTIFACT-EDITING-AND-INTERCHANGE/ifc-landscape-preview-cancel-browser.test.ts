/** ⏹️ Verifies cooperative cancellation during real IFC4.3 geometry preparation. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import source from "./ifc-landscape-preview-cancel-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("cancel during official IFC geometry extraction preserves the visible and exported model",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(source.previous.product);
    const modelName=await page.locator("#name").inputValue(), frame=page.locator("#view"), status=page.locator("#status");
    const exportIfc=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await download.path());
    };
    const pixels=()=>frame.evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
    const original=await exportIfc(), raster=await pixels(), large=await readFile(source.file);
    expect(createHash("sha256").update(large).digest("hex")).toBe(source.sha256);
    async function openLarge(){
      const preparing=status.getByText(source.phase,{exact:false}).waitFor({timeout:4000});
      await page.locator("#file").setInputFiles({name:"Infra-Landscaping.ifc",mimeType:"application/x-ifc",buffer:large});
      await preparing;
    }
    await openLarge();
    expect(await page.locator("#export").isDisabled()).toBe(true);
    await page.locator("#cancel").click();
    await status.getByText(source.cancelled,{exact:true}).waitFor();
    expect(await page.locator("#entity").inputValue()).toBe(source.previous.product);
    expect(await page.locator("#name").inputValue()).toBe(modelName);
    expect(await pixels()).toBe(raster);
    expect(await exportIfc()).toEqual(original);
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    await openLarge();
    await page.waitForFunction(()=>!document.querySelector<HTMLSelectElement>("#entity")?.disabled);
    await page.locator("#entity-search").fill("#"+source.next.product);
    await page.locator("#entity").selectOption(source.next.product);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    expect(await exportIfc()).toEqual(large);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
