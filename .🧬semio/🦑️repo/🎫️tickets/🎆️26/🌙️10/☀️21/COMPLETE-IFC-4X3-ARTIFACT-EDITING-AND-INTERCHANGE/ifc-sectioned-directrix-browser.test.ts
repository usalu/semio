/** 🛣️ Opens an indexed straight section directrix and compares its rendered native shape. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {indexed,straightBaseline} from "./ifc-sectioned-directrix-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

async function examine(page:Page,source:string,file:string){
  await page.locator("#file").setInputFiles({name:file,mimeType:"application/x-ifc",buffer:Buffer.from(source)});
  await page.locator("#entity").selectOption("16");
  await page.locator("#focus-selection:enabled").click();
  await page.locator("#download-preview:enabled").waitFor();
  expect(await page.locator("#status").textContent()).toContain("0 diagnostics");
  const [image]=await Promise.all([page.waitForEvent("download"),page.locator("#download-preview").click()]);
  const png=await readFile((await image.path())!);
  expect(png.length).toBeGreaterThan(1000);
  const [save]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile((await save.path())!)).toEqual(Buffer.from(source));
  return createHash("sha256").update(png).digest("hex");
}

test("indexed multi-line directrix displays the same IFC section and returns its exact source",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    const baseline=await straightBaseline();
    const source=indexed(baseline,[2,4,1,3],"(IFCLINEINDEX((3,1)),IFCLINEINDEX((1,4,2)))");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const plain=await examine(page,baseline,"straight.ifc");
    const observed=await examine(page,source,"indexed-line.ifc");
    expect(observed).toBe(plain);
  }finally{await browser.close();await closeStaticSite(server);}
},45000);
