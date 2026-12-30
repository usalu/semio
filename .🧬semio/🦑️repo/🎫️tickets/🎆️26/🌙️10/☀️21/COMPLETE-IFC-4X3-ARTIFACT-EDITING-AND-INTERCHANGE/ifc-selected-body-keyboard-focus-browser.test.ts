/** ⌨️ Keeps keyboard focus coherent when selected-body previews complete. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {candidate,closeStaticSite,inventory,openFixture,rows,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
for(const [index,row] of rows.entries())test(row.edition+" preserves selected-body keyboard focus",async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inventory()).sha256).toBe(pin);
 const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:320,height:900}}),language=index?"de":"en";
  page.setDefaultTimeout(30000);
  await page.addInitScript(()=>{
   const state=window as any,Native=window.Worker;state.__hold=false;state.__pending=null;
   window.Worker=class extends Native{
    selected=false;
    postMessage(data:any,transfer?:any){if(data?.kind==="selected-source")this.selected=true;if(transfer===undefined)super.postMessage(data);else super.postMessage(data,transfer)}
    set onmessage(handler:any){super.onmessage=handler?((event:MessageEvent)=>{if(this.selected&&event.data?.kind==="selected-source"&&state.__hold){state.__pending=()=>handler(event);return}handler(event)}):null}
    get onmessage(){return super.onmessage}
   };
  });
  await openFixture(page,origin,row.file,language);await selectProduct(page,row.id);
  const button=page.locator("#selected-preview"),status=page.locator('#selected-preview + [role="status"]'),expected=language==="de"?"Körper geladen.":"Body loaded.";
  await button.focus();await page.keyboard.press("Enter");await page.waitForFunction(value=>document.querySelector('#selected-preview + [role="status"]')?.textContent===value,expected,{timeout:60000});
  expect(await page.evaluate(()=>document.activeElement?.id)).toBe("focus-selection");
  await page.locator("#name").fill("Keyboard revision");await page.locator("#apply").click();await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);
  await button.focus();await page.keyboard.press("Enter");await page.waitForFunction(value=>document.querySelector('#selected-preview + [role="status"]')?.textContent===value,expected,{timeout:60000});
  expect(await page.evaluate(()=>document.activeElement?.id)).toBe("focus-selection");
  await page.locator("#name").fill("Keyboard revision two");await page.locator("#apply").click();await page.waitForFunction(()=>{const b=document.querySelector("#selected-preview") as HTMLButtonElement;return !b.hidden&&!b.disabled});
  await page.evaluate(()=>{(window as any).__hold=true;const button=document.createElement("button");button.id="focus-sentinel";button.textContent="Sentinel";document.body.append(button)});
  await button.focus();await page.keyboard.press("Enter");
  await page.waitForFunction(()=>(window as any).__pending!==null,{timeout:60000});
  await page.locator("#focus-sentinel").focus();expect(await page.evaluate(()=>document.activeElement?.id)).toBe("focus-sentinel");
  await page.evaluate(()=>{(window as any).__pending()});await page.waitForFunction(value=>document.querySelector('#selected-preview + [role="status"]')?.textContent===value,expected,{timeout:60000});
  expect(await page.evaluate(()=>document.activeElement?.id)).toBe("focus-sentinel");
  if(pin)expect((await inventory()).sha256).toBe(pin);
 }finally{await browser.close();await closeStaticSite(server)}
},180000);
