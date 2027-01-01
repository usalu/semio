/** 🌐 Prepared bounded browser acceptance for the virtual authored-box panel. */
import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
import {chromium} from "playwright";
import {makeMappedAuthoredBox} from "./ifc-authored-box-mapped.ts";
import {makeAuthoredBox} from "./ifc-authored-box.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {serveStaticSite,closeStaticSite,exactExport} from "./ifc-selected-body-browser-helpers.ts";
const candidate=resolve(process.env.IFC_POC_TEST_DIR??""),pin=process.env.IFC_POC_TEST_MANIFEST??"";
test("owned box face and original cube fallback remain localized and preserve source",async()=>{
 await readPinnedStandaloneIfcSite(candidate,pin);
 const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official"),box=await makeMappedAuthoredBox(),cube=await Bun.file(resolve(root,"cube-advanced-brep.ifc")).text();expect(createHash("sha256").update(box).digest("hex")).toBe("ccc5b7ecb8c8a5327604b3ccb2bbd93afb3a5c6e91fb0baf6bfa075ef4bde9c1");const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{const page=await browser.newPage({viewport:{width:320,height:900},acceptDownloads:true});page.setDefaultTimeout(20000);const errors:string[]=[];page.on("pageerror",error=>errors.push(String(error)));await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
  const show=page.locator("#advanced-cap-show"),panel=page.locator("#advanced-cap-canvas"),status=page.locator("#advanced-cap-status");
  const open=async(source:string,id:string)=>{await page.locator("#file").setInputFiles({name:"case.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});await page.locator("#entity-search:enabled").fill(id);await page.locator('#entity option[value="'+id+'"]').waitFor({state:"attached"});await page.locator("#entity").selectOption(id);await show.waitFor({state:"visible"})};
  await open(box,"1001");await show.focus();await page.keyboard.press("Enter");await panel.waitFor({state:"visible"});expect(await status.textContent()).toContain("face #172 in world coordinates");expect(await status.textContent()).toContain("Solid and remaining trims unvalidated");expect((await panel.evaluate((node:HTMLCanvasElement)=>node.getContext("2d")!.getImageData(120,120,1,1).data[3]))).toBe(255);expect(await exactExport(page)).toEqual(Buffer.from(box));
  await page.locator("#language").selectOption("de");expect(await status.textContent()).toContain("Originalfläche #172");expect(await page.locator("#advanced-cap-panel").getAttribute("lang")).toBe("de");
  await open(cube,"181");await show.click();await panel.waitFor({state:"visible"});expect(await status.textContent()).toContain("Originalfläche #115");expect(await exactExport(page)).toEqual(Buffer.from(cube));await page.locator("#language").selectOption("en");const invalid=await makeAuthoredBox();await open(invalid,"1001");await show.click();await page.waitForFunction(()=>document.querySelector("#advanced-cap-status")?.textContent?.includes("No verified authored face"));expect(await panel.isHidden()).toBe(true);expect(await exactExport(page)).toEqual(Buffer.from(invalid));expect(errors).toEqual([]);
 }finally{await browser.close();await closeStaticSite(server)}
 await readPinnedStandaloneIfcSite(candidate,pin);
},60000);
