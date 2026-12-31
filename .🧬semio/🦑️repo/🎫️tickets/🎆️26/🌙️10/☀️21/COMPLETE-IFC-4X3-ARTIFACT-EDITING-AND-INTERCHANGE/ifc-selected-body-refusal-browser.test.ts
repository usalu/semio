/** 🚫 Verifies localized refusal while retaining original and edited source state. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,openFixture,rows,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

for(const [index,row] of rows.entries())test(row.edition+" refuses edited-source preview and preserves the edit",async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inventory()).sha256).toBe(pin);
 const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});page.setDefaultTimeout(30000);
  const language=index?"de":"en",bytes=await openFixture(page,origin,row.file,language);
  if(!index){await selectProduct(page,466);await page.locator("#selected-preview").click();await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent?.includes("selected-product-has-no-representation"),null,{timeout:60000});expect(await exactExport(page)).toEqual(bytes)}
  await selectProduct(page,row.prior);expect(await page.locator("#focus-selection").isEnabled()).toBe(true);await page.locator("#name").fill("Retained edit");await page.locator("#apply").click();await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);await selectProduct(page,row.id);
  expect(await page.locator("#selected-preview").isVisible()).toBe(true);expect(await page.locator("#selected-preview").isDisabled()).toBe(true);expect(await page.locator('#selected-preview + [role="status"]').textContent()).toContain(index?"bearbeitete Modelle":"unavailable for edited models");
  await selectProduct(page,row.prior);expect(await page.locator("#name").inputValue()).toBe("Retained edit");expect(await page.locator("#focus-selection").isEnabled()).toBe(true);expect((await exactExport(page)).toString()).toContain("Retained edit");await page.locator("#undo").click();await page.waitForFunction(()=>!(document.querySelector("#redo") as HTMLButtonElement).disabled);expect(await exactExport(page)).toEqual(bytes);
  if(pin)expect((await inventory()).sha256).toBe(pin);
 }finally{await browser.close();await closeStaticSite(server)}
},120000);
