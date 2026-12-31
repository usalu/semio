/** 🧾 Keeps the selected-body preview on the same acknowledged IFC revision as native export. */
import {expect,test} from "bun:test";
import {chromium} from "playwright";
import {join} from "node:path";
import contract from "./ifc-selected-revision-native-cases.json";
import {candidate,closeStaticSite,exactExport,inventory,openFixture,rows,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

for(const [index,row] of rows.entries())test(row.edition+" previews the native draft, undo and redo revisions",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
    const language=index?"de":"en",witness=contract.cases.find(entry=>entry.file===row.file)!;
    const {name}=witness;
    expect(witness.product).toBe(row.id);
    expect(witness.edition).toBe(row.edition);
    await page.addInitScript(()=>{
      const state=window as any;
      state.__selectedResults=[];state.__retainedWorkersClosed=0;
      const Native=window.Worker;
      window.Worker=class extends Native{
        selected=false;
        retained=false;
        postMessage(data:any,transfer?:any){
          if(data?.kind==="selected-source")this.selected=true;
          if(data?.kind==="open")this.retained=true;
          if(transfer===undefined)super.postMessage(data);else super.postMessage(data,transfer);
        }
        terminate(){if(this.retained)state.__retainedWorkersClosed++;super.terminate()}
        set onmessage(handler:any){
          super.onmessage=handler?((event:MessageEvent)=>{
            if(this.selected&&event.data?.kind==="selected-source"){
              state.__selectedResults.push({
                names:event.data.preview.meshes.map((mesh:any)=>mesh.name),
                triangles:event.data.preview.meshes.reduce((sum:number,mesh:any)=>sum+mesh.indices.length/3,0),
                revision:event.data.revision,
              });
            }
            handler(event);
          }):null;
        }
        get onmessage(){return super.onmessage}
      };
    });
    const original=await openFixture(page,origin,row.file,language);
    await selectProduct(page,row.id);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(false);
    const originalName=await page.locator("#name").inputValue();
    expect(originalName).not.toBe(name);
    await page.locator("#name").fill(name);
    await page.locator("#apply").click();
    await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);
    const edited=await exactExport(page);
    expect(edited.equals(original)).toBe(false);
    expect(edited.toString()).toContain(name);
    if(process.env.IFC_CAPTURE_DIR)await Bun.write(join(process.env.IFC_CAPTURE_DIR,row.file),edited);
    const load=async(count:number,expectedName:string)=>{
      expect(await page.locator("#selected-preview").isEnabled()).toBe(true);
      await page.locator("#selected-preview").click();
      await page.waitForFunction(status=>document.querySelector('#selected-preview + [role="status"]')?.textContent===status,language==="de"?"Körper geladen.":"Body loaded.",{timeout:60000});
      expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
      const data=await page.evaluate(()=>(window as any).__selectedResults);
      expect(data).toHaveLength(count);
      expect(data.at(-1).names).toContain(expectedName);
      expect(data.at(-1).triangles).toBe(witness.triangles);
      return data.at(-1).revision;
    };
    const editedRevision=await load(1,name);
    expect(await exactExport(page)).toEqual(edited);
    await page.locator("#undo").click();
    await page.waitForFunction(()=>!(document.querySelector("#redo") as HTMLButtonElement).disabled);
    expect(await page.locator("#name").inputValue()).toBe(originalName);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    expect(await page.locator("#selected-preview").textContent()).toContain(language==="de"?"neu laden":"Reload selected body");
    expect(await load(2,originalName)).not.toBe(editedRevision);
    expect(await exactExport(page)).toEqual(original);
    await page.locator("#redo").click();
    await page.waitForFunction(()=>!(document.querySelector("#undo") as HTMLButtonElement).disabled);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    expect(await page.locator("#selected-preview").textContent()).toContain(language==="de"?"neu laden":"Reload selected body");
    expect(await load(3,name)).not.toBe(editedRevision);
    expect(await exactExport(page)).toEqual(edited);
    expect(await page.evaluate(()=>(window as any).__retainedWorkersClosed)).toBe(0);
    if(pin)expect((await inventory()).sha256).toBe(pin);
  }finally{await browser.close();await closeStaticSite(server)}
},120000);
