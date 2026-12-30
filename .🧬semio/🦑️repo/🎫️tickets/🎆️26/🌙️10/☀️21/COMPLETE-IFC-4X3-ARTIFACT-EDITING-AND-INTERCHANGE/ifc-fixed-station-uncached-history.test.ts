/** 🎞️ Verifies fixed-reference preview history after its geometry proof was evicted. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import fixture from "./ifc-fixed-station-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/r304-a"));
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const native=resolve(root,"🧪️fixtures/official",fixture.file);

test("fixed-reference Undo and Redo repaint even after deleting and restoring the owner",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try {
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    page.setDefaultTimeout(7500);
    const original=await readFile(native,"utf8");
    const edited=original.replace("IFCLENGTHMEASURE(300.), IFCLENGTHMEASURE(600.), #121","IFCLENGTHMEASURE(325.), IFCLENGTHMEASURE(575.), #121");
    const select=async()=>{
      await page.locator("#entity-search:enabled").fill(fixture.product);
      await page.locator(`#entity option[value="${fixture.product}"]`).waitFor({state:"attached"});
      await page.locator("#entity").selectOption(fixture.product);
    };
    const exportNative=async()=>{
      const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export:enabled").click()]);
      return readFile(await download.path(),"utf8");
    };
    const fitImage=async()=>{
      await page.locator("#focus-selection:enabled").click();
      await page.locator("#download-preview:enabled").waitFor();
      const png=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
      return createHash("sha256").update(png).digest("hex");
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file:visible").setInputFiles(native);
    await select();
    const before=await fitImage();
    await page.locator("#inspect-geometry:enabled").click();
    await page.locator("#station-form").waitFor();
    await page.locator("#station-start").fill("325");
    await page.locator("#station-end").fill("575");
    await page.locator("#station-apply:enabled").click();
    await page.locator("#undo:enabled").waitFor();
    const after=await fitImage();
    expect(after).not.toBe(before);

    await page.locator("#delete-occurrence summary").click();
    await page.locator("#delete-occurrence-apply:enabled").click();
    await page.waitForFunction(()=>!document.querySelector('#entity option[value="107"]'));
    await page.locator("#undo:enabled").click();
    await page.locator("#redo:enabled").waitFor();
    await select();
    expect(await page.locator("#station-form").isHidden()).toBe(true);
    expect(await fitImage()).toBe(after);

    await page.locator("#undo:enabled").click();
    await page.locator("#undo:disabled").waitFor();
    expect(await exportNative()).toBe(original);
    expect(await fitImage()).toBe(before);
    await page.locator("#redo:enabled").click();
    await page.locator("#undo:enabled").waitFor();
    expect(await exportNative()).toBe(edited);
    expect(await fitImage()).toBe(after);
  } finally {await browser.close();await closeStaticSite(server);}
},60000);
