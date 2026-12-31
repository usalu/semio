/** 🖼️ Checks the source-owned diagnostic panel without granting body authority. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {chromium} from "playwright";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
const candidate=resolve(import.meta.dirname,"🗑️generated/cap-world-r364-c");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/cube-advanced-brep.ifc");
test("authentic certified face is a separately disclosed raster and export remains exact",async()=>{
 const source=await readFile(fixture),{server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});page.setDefaultTimeout(15000);const errors:string[]=[];page.on("pageerror",e=>errors.push(String(e)));
 await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles(fixture);await page.locator("#entity").selectOption("181");
 const show=page.locator("#advanced-cap-show"),panel=page.locator("#advanced-cap-canvas"),status=page.locator("#advanced-cap-status");await show.waitFor({state:"visible"});expect(await panel.isHidden()).toBe(true);
 await page.evaluate(()=>{(document.querySelector("#advanced-cap-show") as HTMLButtonElement).click();(document.querySelector("#advanced-cap-stop") as HTMLButtonElement).click()});expect(await status.textContent()).toContain("cancelled");expect(await panel.isHidden()).toBe(true);await show.click();await panel.waitFor({state:"visible"});expect(await status.textContent()).toContain("Solid and remaining trims unvalidated");expect(await panel.getAttribute("aria-label")).toContain("not for measurement");
 const pixel=await panel.evaluate((element:HTMLCanvasElement)=>Array.from(element.getContext("2d")!.getImageData(120,120,1,1).data));expect(pixel).toEqual([120,179,201,255]);expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
 await page.locator("#diagnostic-title").click();await page.waitForFunction(()=>!!document.querySelector("#diagnostic-rows")?.textContent?.trim());expect(await page.locator("#diagnostics").textContent()).toContain("IFCADVANCEDBREP");await page.locator("#language").selectOption("de");expect(await status.textContent()).toContain("Körper und übrige Begrenzungen ungeprüft");expect(await exactExport(page)).toEqual(source);
 await page.locator("#entity-search").fill("21");await page.locator("#entity option[value=\"21\"]").waitFor({state:"attached"});await page.locator("#entity").selectOption("21");expect(await panel.isHidden()).toBe(true);expect(errors).toEqual([]);
 }finally{await browser.close();await closeStaticSite(server)}
},60000);
