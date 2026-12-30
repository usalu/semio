/** 🌉 Paints the original buildingSMART gradient section in model view and a derivative Type map. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const native=await readFile(resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc"));

async function expectGeometry(page:Page){
  const {visible,total}=await pixels(page);
  expect(visible).toBeGreaterThan(1000);
  expect(visible).toBeLessThan(total*0.75);
}

async function exactExport(page:Page,source:Buffer){
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile((await file.path())!)).toEqual(source);
}

const pixels=(page:Page)=>page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>{
  const data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
  let visible=0;
  for(let i=3;i<data.length;i+=4)if(data[i])visible++;
  return {visible,total:canvas.width*canvas.height};
});

test("original IFC compound section renders and remains byte-exact in model and derivative type view",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1280,height:900},acceptDownloads:true});
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles({name:"official-section.ifc",mimeType:"application/x-ifc",buffer:native});
    await page.locator("#entity").selectOption("107");
    await page.locator("#focus-selection:enabled").click();
    await page.locator("#download-preview:enabled").waitFor();
    await expectGeometry(page);
    await exactExport(page,native);
    const derivative=Buffer.from(native.toString().replace("ENDSEC;\nEND-ISO-10303-21;",
      "#50000=IFCREPRESENTATIONMAP(#114,#127);\n#50001=IFCWALLTYPE('0333333333333333333333',$,'Gradient test type',$,$,$,(#50000),$,$,.NOTDEFINED.);\nENDSEC;\nEND-ISO-10303-21;"));
    expect(derivative).not.toEqual(native);
    await page.locator("#file").setInputFiles({name:"official-section-with-type.ifc",mimeType:"application/x-ifc",buffer:derivative});
    await page.locator("#entity").selectOption("50001");
    await page.locator("#type-preview").click();
    await page.getByRole("button",{name:"Return to model"}).waitFor();
    await page.locator("#download-preview:enabled").waitFor();
    await expectGeometry(page);
    expect(await page.locator("#status").textContent()).toContain("1 diagnostics");
    await exactExport(page,derivative);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
