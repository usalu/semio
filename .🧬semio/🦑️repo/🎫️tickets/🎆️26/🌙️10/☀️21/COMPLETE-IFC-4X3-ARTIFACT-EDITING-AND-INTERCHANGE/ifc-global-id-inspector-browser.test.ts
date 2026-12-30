import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { globalIdFixture } from "./ifc-global-id-search-fixture.ts";
import vector from "./ifc-global-id-search.json";
import cases from "./ifc-global-id-inspector.json";
const directory=resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname,"🗑️generated/ifc-prototype"));
const {closeStaticSite,serveStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("inspector copies exact GlobalId and selects it when clipboard fails",async()=>{
 const {server,origin}=await serveStaticSite(directory), browser=await chromium.launch();
 try {const page=await browser.newPage({acceptDownloads:true});
 await page.addInitScript(()=>{Object.defineProperty(navigator,"clipboard",{value:{writeText:async(value:string)=>{(window as any).copied=value;if((window as any).rejectCopy)throw Error("denied");}}});});
 await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
 for(const edition of vector.editions){
  const source=globalIdFixture(edition).toString().replace("#2000=", cases.map(row=>"#"+row.id+"=IFCGROUP("+row.stepValue+",$,'Invalid',$,$);\n").join("")+"#2000=");
  await page.locator("#file").setInputFiles({name:edition+".ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
  await page.waitForFunction(title=>document.querySelector("#edition-title")?.textContent===title,edition==="IFC4X3_ADD2"?"IFC 4.3":edition);
  const entity=page.locator("#entity"), value=page.locator("#global-id-value"), copy=page.locator("#global-id-copy");
  await entity.selectOption("1002");expect(await value.inputValue()).toBe(vector.rows[1]!.guid);await copy.focus();await page.keyboard.press("Enter");expect(await page.evaluate(()=>(window as any).copied)).toBe(vector.rows[1]!.guid);expect(await page.locator("#global-id-status").textContent()).toBe("GlobalId copied");
  await page.evaluate(()=>{(window as any).rejectCopy=true;});await copy.click();expect(await page.locator("#global-id-status").textContent()).toContain("manual copying");expect(await page.evaluate(()=>{const e=document.querySelector<HTMLInputElement>("#global-id-value")!;return [e.selectionStart,e.selectionEnd,document.activeElement===e]})).toEqual([0,22,true]);
  await page.evaluate(()=>{(window as any).rejectCopy=false;});
  for(const row of cases){await entity.selectOption(String(row.id));expect(await value.inputValue()).toBe(row.display);expect(await copy.isDisabled()).toBe(true);}
  const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);expect((await readFile((await download.path())!)).toString()).toBe(source);
 }
 await page.locator("#entity").selectOption("1001");await page.evaluate(()=>{(navigator.clipboard as any).writeText=()=>new Promise(resolve=>{(window as any).finishCopy=resolve;});});await page.locator("#global-id-copy").click();await page.locator("#entity").selectOption("1002");await page.locator("#entity").selectOption("1001");await page.evaluate(()=>{(window as any).finishCopy();});expect(await page.locator("#global-id-status").textContent()).toBe("");await page.evaluate(()=>{(window as any).pending=[];(navigator.clipboard as any).writeText=()=>new Promise(resolve=>(window as any).pending.push(resolve));});await page.locator("#global-id-copy").click();await page.locator("#global-id-copy").click();await page.evaluate(()=>{(window as any).pending[0]();});expect(await page.locator("#global-id-status").textContent()).toBe("");await page.evaluate(()=>{(window as any).pending[1]();});await page.waitForFunction(()=>document.querySelector("#global-id-status")?.textContent==="GlobalId copied");await page.evaluate(()=>{(navigator.clipboard as any).writeText=()=>new Promise(resolve=>{(window as any).finishReplacementCopy=resolve;});});await page.locator("#global-id-copy").click();await page.locator("#file").setInputFiles({name:"replacement.ifc",mimeType:"application/x-ifc",buffer:globalIdFixture("IFC4X3_ADD2")});await page.waitForFunction(()=>document.querySelector("#document-filename")?.textContent==="replacement.ifc");await page.locator("#entity").selectOption("1001");await page.evaluate(()=>{(window as any).finishReplacementCopy();});expect(await page.locator("#global-id-status").textContent()).toBe("");await page.evaluate(()=>{(navigator.clipboard as any).writeText=async()=>{throw Error("denied");};});
 await page.locator("#language").selectOption("de");expect(await page.locator("#global-id-copy").textContent()).toBe("GlobalId kopieren");await page.locator("#entity").selectOption("1001");await page.evaluate(()=>{(window as any).rejectCopy=true;});await page.locator("#global-id-copy").click();expect(await page.locator("#global-id-status").textContent()).toContain("manuellen Kopieren");
 await page.setViewportSize({width:390,height:844});
 const compactValue=page.getByRole("textbox",{name:"GlobalId",exact:true});
 const compactCopy=page.getByRole("button",{name:"GlobalId kopieren",exact:true});
 await compactValue.scrollIntoViewIfNeeded();
 const field=await compactValue.boundingBox();
 const button=await compactCopy.boundingBox();
 expect(await compactValue.inputValue()).toBe(vector.rows[0]!.guid);
 expect(Boolean(field&&field.x>=0&&field.x+field.width<=390)).toBe(true);
 expect(Boolean(button&&button.x>=0&&button.x+button.width<=390)).toBe(true);
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(390);
 }finally{await browser.close();await closeStaticSite(server);}
},60000);
