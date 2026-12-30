/** 🚫 Keeps a missing representation from replacing the retained scene or changing native bytes. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,openFixture,rows,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

test("a missing authored representation preserves the current preview and native source",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const witness=rows[0],{server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
    const bytes=await openFixture(page,origin,witness.file);
    await selectProduct(page,witness.id);
    await page.locator("#selected-preview").click();
    await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent==="Body loaded.",null,{timeout:60000});
    await selectProduct(page,466);
    await page.locator("#selected-preview").click();
    await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent?.includes("selected-product-has-no-representation"),null,{timeout:60000});
    await selectProduct(page,witness.id);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    expect(await exactExport(page)).toEqual(bytes);
    if(pin)expect((await inventory()).sha256).toBe(pin);
  }finally{await browser.close();await closeStaticSite(server)}
},120000);
