/** 🧵 Exercises delayed real companion-worker responses and scene replacement. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,openFixture,rows,selectProduct,serveStaticSite,source} from "./ifc-selected-body-browser-helpers.ts";

for(const row of rows)test(row.edition+" delayed selected-body cancellation and replacement",async()=>{
 const pin=process.env.IFC_POC_TEST_MANIFEST;if(pin)expect((await inventory()).sha256).toBe(pin);
 const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
 try{
  const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});page.setDefaultTimeout(30000);
  await page.addInitScript(()=>{
   const state=window as any;state.__holdSelected=false;state.__heldSelected=[];state.__openedCount=0;state.__terminatedSelected=0;
   const Native=window.Worker;
   window.Worker=class extends Native{
    selected=false;
    postMessage(data:any,transfer?:any){if(data?.kind==="selected-source")this.selected=true;if(transfer===undefined)super.postMessage(data);else super.postMessage(data,transfer)}
    terminate(){if(this.selected)state.__terminatedSelected++;super.terminate()}
    set onmessage(handler:any){super.onmessage=handler?((event:MessageEvent)=>{if(event.data?.kind==="opened"){state.__openedCount++;if(event.data.preview)state.__priorIds=[...new Set(event.data.preview.meshes.map((mesh:any)=>String(mesh.productId)))];}if(this.selected&&event.data?.kind==="selected-source"&&state.__holdSelected){state.__heldSelected.push(()=>handler(event));return}handler(event)}):null}
    get onmessage(){return super.onmessage}
   };
  });
  const bytes=await openFixture(page,origin,row.file);
  const priorIds:string[]=await page.evaluate(()=>(window as any).__priorIds);expect(priorIds.length).toBeGreaterThan(100);
  const hold=async()=>{await page.evaluate(()=>{(window as any).__holdSelected=true;(window as any).__heldSelected=[]})};
  const held=async()=>page.waitForFunction(()=>(window as any).__heldSelected.length===1,null,{timeout:60000});
  const release=async()=>page.evaluate(()=>{const w=window as any;w.__holdSelected=false;for(const f of w.__heldSelected.splice(0))f()});
  const cancelled=async()=>page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent?.includes("Loading cancelled"));
  const loaded=async()=>page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent?.includes("Body loaded"),null,{timeout:60000});
  await selectProduct(page,row.id);expect(await page.locator("#focus-selection").isEnabled()).toBe(false);
  await hold();await page.locator("#selected-preview").click();await held();await page.locator("#cancel").click();await cancelled();await release();expect(await page.locator("#focus-selection").isEnabled()).toBe(false);
  await page.locator("#selected-preview").click();await loaded();expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
  await selectProduct(page,row.next);await hold();await page.locator("#selected-preview").click();await held();await page.locator("#cancel").click();await cancelled();await release();await selectProduct(page,row.id);expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
  await selectProduct(page,row.next);await page.locator("#selected-preview").click();await loaded();expect(await page.locator("#focus-selection").isEnabled()).toBe(true);await selectProduct(page,row.id);expect(await page.locator("#focus-selection").isEnabled()).toBe(false);
  for(const id of priorIds){await selectProduct(page,Number(id));expect(await page.locator("#focus-selection").isEnabled()).toBe(true)}expect(await exactExport(page)).toEqual(bytes);
  await selectProduct(page,row.id);await hold();await page.locator("#selected-preview").click();await held();await page.locator("#cancel").click();await cancelled();
  const other=rows.find(value=>value.file!==row.file)!,otherBytes=await source(other.file),count=await page.evaluate(()=>(window as any).__openedCount);await page.locator("#file").setInputFiles({name:other.file,mimeType:"application/octet-stream",buffer:otherBytes});await page.waitForFunction(value=>(window as any).__openedCount>value,count,{timeout:60000});await page.waitForFunction(()=>!(document.querySelector("#entity-search") as HTMLInputElement).disabled);await release();await selectProduct(page,other.prior);expect(await page.locator("#focus-selection").isEnabled()).toBe(true);expect(await exactExport(page)).toEqual(otherBytes);expect(await page.evaluate(()=>(window as any).__terminatedSelected)).toBeGreaterThanOrEqual(3);
  if(pin)expect((await inventory()).sha256).toBe(pin);
 }finally{await browser.close();await closeStaticSite(server)}
},180000);
