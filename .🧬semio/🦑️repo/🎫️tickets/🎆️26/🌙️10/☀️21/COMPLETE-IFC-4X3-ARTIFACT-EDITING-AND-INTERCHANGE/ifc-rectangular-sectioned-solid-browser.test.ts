/** 🖼️ Exercises variable rectangular sections through model and mapped-type views. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {makeRectangularSectionedSolid} from "./ifc-rectangular-sectioned-solid-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

async function expectPaint(page:Page,diagnostics=0){
  await page.locator("#download-preview:enabled").waitFor();
  expect(await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
    const data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
    let visible=0;
    for(let i=3;i<data.length;i+=4)if(data[i])visible++;
    return visible;
  })).toBeGreaterThan(1000);
  expect(await page.locator("#status").textContent()).toContain(diagnostics+" diagnostics");
}

test("variable rectangular section renders in model and type view and preserves native bytes",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=(await makeRectangularSectionedSolid()).replace("ENDSEC;\nEND-ISO-10303-21;",
      "#90=IFCREPRESENTATIONMAP(#4,#14);\n#91=IFCWALLTYPE('0DDDDDDDDDDDDDDDDDDDDD',$,'Tapered type',$,$,$,(#90),$,$,.NOTDEFINED.);\nENDSEC;\nEND-ISO-10303-21;");
    await page.locator("#file").setInputFiles({name:"rectangular-sectioned-solid.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
    await page.locator("#entity").selectOption("16");
    await expectPaint(page);
    await page.locator("#entity").selectOption("91");
    await page.locator("#type-preview").click();
    await page.getByRole("button",{name:"Return to model"}).waitFor();
    await expectPaint(page,1);
    await page.locator("#diagnostics summary").click();
    await page.locator("#diagnostic-rows").filter({hasText:"geometry.type-textures-omitted"}).waitFor();
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(Buffer.from(source));
  }finally{await browser.close();await closeStaticSite(server);}
},45000);
