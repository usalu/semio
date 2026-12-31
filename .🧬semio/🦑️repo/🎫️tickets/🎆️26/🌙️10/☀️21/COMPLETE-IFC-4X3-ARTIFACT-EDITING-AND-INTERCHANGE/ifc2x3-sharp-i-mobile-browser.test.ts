/** ⌨️ Verifies the real IFC2X3 steel beam at a narrow localized keyboard viewport. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy/energy-2x3.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the authentic sharp beam is keyboard-focusable at 320 px with exact IFC download",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:320,height:720},acceptDownloads:true});
    page.setDefaultTimeout(15000);
    await page.goto(origin);
    await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
    await page.locator("#language").selectOption("de");
    await page.locator("#file:visible").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").fill("1916");
    await page.locator('#entity option[value="1916"]').waitFor({state:"attached"});
    await page.locator("#entity").selectOption("1916");
    const focus=page.locator("#focus-selection:enabled");
    await focus.press("Enter");
    await page.locator("#download-preview:enabled").waitFor();
    const layout=await focus.evaluate(button=>{
      const bounds=button.getBoundingClientRect();
      return {
        focused:document.activeElement===button,
        horizontal:document.documentElement.scrollWidth>document.documentElement.clientWidth,
        visible:bounds.left>=0&&bounds.right<=innerWidth&&bounds.top>=0&&bounds.bottom<=innerHeight,
      };
    });
    expect(layout).toEqual({focused:true,horizontal:false,visible:true});
    expect(await page.locator("html").getAttribute("lang")).toBe("de");
    const violations=await page.evaluate(async()=>{
      const tools=globalThis as typeof globalThis&{axe:{run:()=>Promise<{violations:{id:string}[]}>}};
      return (await tools.axe.run()).violations.map(row=>row.id);
    });
    expect(violations).toEqual([]);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
    expect(await readFile(await download.path())).toEqual(await readFile(fixture));
  }finally{
    await browser.close();
    await closeStaticSite(server);
  }
},60000);
