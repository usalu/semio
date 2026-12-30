/** 🌐 Shows the authored cube trim limitation while retaining the original IFC. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve(root,"🧪️fixtures/official/cube-advanced-brep.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("official advanced cube explains its 2D trim boundary in both languages",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:390,height:844},acceptDownloads:true});
    page.setDefaultTimeout(15000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").fill("181");
    await page.locator('#entity option[value="181"]').waitFor({state:"attached"});
    await page.locator("#entity").selectOption("181");
    await page.locator("#diagnostics summary").click();
    const rows=page.locator("#diagnostic-rows li");
    const observed=rows.filter({hasText:"geometry.advanced-2d-polyline-boundary"});
    await page.waitForFunction(()=>!!document.querySelector("#diagnostic-rows")?.textContent?.trim());
    expect(await observed.count()).toBe(1);
    expect(await observed.textContent()).toContain("A boundary polyline uses 2D points with 3D edge vertices.");
    for(const id of [181,180,49,48,53,52,57,56,61,60])expect(await observed.textContent()).toContain("#"+id);
    expect(await rows.filter({hasText:"geometry.unsupported-item"}).filter({hasText:"#181"}).textContent()).toContain("IFCADVANCEDBREP");
    await page.locator("#language").selectOption("de");
    expect(await observed.textContent()).toContain("Eine Begrenzungspolylinie verwendet 2D-Punkte");
    expect(await observed.locator('[lang="de"]').count()).toBe(1);
    expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
    expect(await page.locator("#download-preview").isDisabled()).toBe(true);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await download.path())).toEqual(await readFile(fixture));
  }finally{
    await browser.close();
    await closeStaticSite(server);
  }
},60000);
