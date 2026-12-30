/** 🎞️ Checks the mapped straight-section type through the normal editor preview control. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {makeStraightSectionedType} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("mapped straight section paints through Type preview and preserves the native file",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=await makeStraightSectionedType();
    await page.locator("#file").setInputFiles({name:"straight-section-type.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption("51");
    await page.locator("#type-preview").click();
    await page.getByRole("button",{name:"Return to model",exact:true}).waitFor();
    await page.locator("#download-preview:enabled").waitFor();
    const pixels=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
      const rgba=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
      return rgba.reduce((sum,value,index)=>sum+(index%4===3&&value!==0?1:0),0);
    });
    expect(pixels).toBeGreaterThan(1000);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(Buffer.from(source));
  }finally{await browser.close();await closeStaticSite(server)}
},45000);
