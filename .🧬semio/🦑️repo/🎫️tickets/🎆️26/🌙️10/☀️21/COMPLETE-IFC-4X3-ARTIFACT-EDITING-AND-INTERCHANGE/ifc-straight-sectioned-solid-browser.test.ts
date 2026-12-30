/** 🎞️ Exercises native horizontal section preview and validates unchanged IFC export. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {makeStraightSectionedSolid,root} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

async function exportNative(page:Page){
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  return readFile((await file.path())!);
}

test("native straight sectional body paints, highlights and exports exactly",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=await makeStraightSectionedSolid();
    await page.locator("#file").setInputFiles({name:"straight-sectioned-solid.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption("16");
    await page.locator("#download-preview:enabled").waitFor();
    await page.locator("#focus-selection").click();
    await page.locator("#download-preview:enabled").waitFor();
    const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
      const rgba=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
      return rgba.reduce((sum,value,index)=>sum+(index%4===3&&value!==0?1:0),0);
    });
    expect(pixels).toBeGreaterThan(1000);
    expect(await page.locator("#status").textContent()).toContain("0 diagnostics");
    expect(await exportNative(page)).toEqual(Buffer.from(source));
  }finally{await browser.close();await closeStaticSite(server)}
},45000);

test("out-of-range gradient station displays a scoped diagnostic and exports the uploaded IFC",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const original=resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc");
    const base=await readFile(original,"utf8");
    const source=base.replace("IFCLENGTHMEASURE(600.), $, $, $, #79","IFCLENGTHMEASURE(1600.), $, $, $, #79");
    expect(source).not.toBe(base);
    await page.locator("#file").setInputFiles({name:"out-of-range-gradient.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#export:enabled").waitFor();
    await page.locator("#diagnostics").evaluate((detail:HTMLDetailsElement)=>{detail.open=true;detail.dispatchEvent(new Event("toggle"));});
    const rows=page.locator("#diagnostic-rows");
    await rows.filter({hasText:"geometry.sectioned-solid"}).waitFor();
    expect(await rows.textContent()).toMatch(/#107.*#116/);
    expect(await exportNative(page)).toEqual(Buffer.from(source));
  }finally{await browser.close();await closeStaticSite(server)}
},45000);
