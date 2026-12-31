/** 🧱 Retains a real on-demand companion while replaying an absent historic wall. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import fixtureCase from "./ifc2x3-wall-depth-cases.json";

test("history replays an absent wall in a limited preview without losing the companion",async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inventory()).sha256).toBe(pin);
 const original=await Bun.file(resolve(fixtureCase.fixture)).text(),old="#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);",edited=original.replace(old,old.replace("450.","600.5"));expect(edited).not.toBe(original);
 const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});page.setDefaultTimeout(30000);
  await page.addInitScript(()=>{const Native=window.Worker;window.Worker=class extends Native{set onmessage(handler:any){super.onmessage=handler?((event:MessageEvent)=>{if(event.data?.kind==="opened"&&event.data.preview){const before=event.data.preview.meshes.length;event.data.preview.meshes=event.data.preview.meshes.filter((m:any)=>!["270549","523123"].includes(String(m.productId)));(window as any).__withheld=before-event.data.preview.meshes.length;(window as any).__baseProduct=String(event.data.preview.meshes[0].productId);event.data.preview.limited=true;}handler(event)}):null}get onmessage(){return super.onmessage}}});
  await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor();await page.locator("#file").setInputFiles(resolve(fixtureCase.fixture));await page.locator("#entity-search:enabled").waitFor();expect(await page.evaluate(()=>(window as any).__withheld)).toBeGreaterThan(0);
  const load=async(id:number)=>{await selectProduct(page,id);expect(await page.locator("#focus-selection").isEnabled()).toBe(false);await page.locator("#selected-preview").click();await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent==="Body loaded.",null,{timeout:60000});expect(await page.locator("#focus-selection").isEnabled()).toBe(true)};
  await load(270549);await page.getByRole("button",{name:"Read depth"}).click();await page.getByLabel("Extrusion depth (mm)").fill("600.5");await page.locator("#ifc-column-depth-apply").click();await page.locator("#undo:enabled").waitFor();expect((await exactExport(page)).toString()).toBe(edited);
  await load(523123);const companion=await page.locator("#view").screenshot();await page.locator("#undo").click();await page.locator("#redo:enabled").waitFor();expect((await exactExport(page)).toString()).toBe(original);expect(await page.locator("#focus-selection").isEnabled()).toBe(true);expect(await page.locator("#view").screenshot()).toEqual(companion);
  await page.locator("#redo").click();await page.locator("#redo:disabled").waitFor();expect((await exactExport(page)).toString()).toBe(edited);expect(await page.locator("#focus-selection").isEnabled()).toBe(true);expect(await page.locator("#view").screenshot()).toEqual(companion);
  await load(270549);await page.getByRole("button",{name:"Read depth"}).click();await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 600.5 mm");const base=Number(await page.evaluate(()=>(window as any).__baseProduct));await selectProduct(page,base);expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
 }finally{await browser.close();await closeStaticSite(server)}
},180000);
