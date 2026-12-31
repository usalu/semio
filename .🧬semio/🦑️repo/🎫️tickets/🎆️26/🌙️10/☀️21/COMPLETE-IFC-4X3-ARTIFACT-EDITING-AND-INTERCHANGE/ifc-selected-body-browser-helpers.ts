/** 🧰 Shares the authenticated earlier-edition browser fixture setup. */
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import type {Page} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

export const candidate=resolve(process.env.IFC_POC_TEST_DIR??(()=>{throw Error("Set IFC_POC_TEST_DIR")})());
export const fixtures=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏗️ifc/🔥️energy");
export const rows=[{file:"energy-4.ifc",id:3289,next:3302,prior:3243,edition:"IFC4"},{file:"energy-2x3.ifc",id:16515,next:16528,prior:16469,edition:"IFC2X3"}] as const;
export const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
export async function inventory(){
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin&&await Bun.file(resolve(candidate,".ifc-poc.json")).exists()){
    await readPinnedStandaloneIfcSite(candidate,pin);
    return {sha256:pin};
  }
  return inspectStandaloneIfcPages(candidate);
}
export const source=(file:string)=>readFile(resolve(fixtures,file));
export async function openFixture(page:Page,origin:string,file:string,language:"en"|"de"="en"){
 const bytes=await source(file);await page.goto(origin);await page.locator("#language").selectOption(language);await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:file,mimeType:"application/octet-stream",buffer:bytes});await page.waitForFunction(()=>!(document.querySelector("#entity-search") as HTMLInputElement).disabled);return bytes;
}
export async function selectProduct(page:Page,id:number){await page.locator("#entity-search").fill("#"+id);await page.locator("#entity").selectOption(String(id));}
export async function exactExport(page:Page){const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);return readFile((await download.path())!);}
