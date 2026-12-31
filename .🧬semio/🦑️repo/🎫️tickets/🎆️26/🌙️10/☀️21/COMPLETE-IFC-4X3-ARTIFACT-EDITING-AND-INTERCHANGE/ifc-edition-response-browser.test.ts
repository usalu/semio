/** 🛟 Checks recovery after a real edition worker emits an unusable reply. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import contract from "./ifc-edition-response-cases.json";

const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");

test("damaged worker replies discard only unacknowledged edits and allow retry",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const {server,origin}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(6000);
    const errors:string[]=[];
    page.on("pageerror",error=>errors.push(error.message));
    await page.addInitScript(columns=>{
      const state=window as unknown as {replacement?:{kind:string,data:unknown};opened:number};
      state.opened=0;
      const Native=window.Worker;
      window.Worker=class extends Native{
        set onmessage(handler){
          super.onmessage=handler?((event:MessageEvent)=>{
            const data=event.data;
            if(data?.kind==="opened"){
              state.opened++;
              if(data.preview){
                data.preview.meshes=data.preview.meshes.filter((mesh:{productId:bigint})=>String(mesh.productId)!==columns.companion);
                data.preview.limited=true;
              }
            }
            const replacement=state.replacement;
            if(replacement&&data?.kind===replacement.kind){
              delete state.replacement;
              handler.call(this,new MessageEvent("message",{data:replacement.data}));
              return;
            }
            handler.call(this,event);
          }):null;
        }
        get onmessage(){return super.onmessage;}
      };
    },contract.columns);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity").selectOption(contract.columns.edited);
    const rename=async(value:string)=>{
      await page.locator("#name").fill(value);
      await page.locator("#apply").click();
      await page.locator("#export:enabled").waitFor();
    };
    const replace=async(kind:string,data:unknown)=>page.evaluate(({kind,data})=>{
      (window as unknown as {replacement:{kind:string,data:unknown}}).replacement={kind,data};
    },{kind,data});
    const original=await Bun.file(fixture).bytes();
    await rename(contract.acknowledged);
    const edited=await exactExport(page);
    expect(edited.toString()).toContain(contract.acknowledged);
    for(const entry of contract.session){
      const german=entry.id==="missing state";
      await page.locator("#language").selectOption(german?"de":"en");
      await replace("edited",entry.response);
      await rename(contract.unacknowledged);
      expect(await page.locator("#status").textContent()).toContain(german?"Bitte erneut versuchen":"Try again");
      expect(await exactExport(page)).toEqual(edited);
    }
    expect(await page.evaluate(()=>(window as unknown as {opened:number}).opened)).toBe(1+contract.session.length);
    await page.locator("#entity").selectOption(contract.columns.companion);
    await page.locator("#diagnostic-navigation-discard").click();
    await page.locator("#language").selectOption("de");
    await replace("selected-source",contract.companion);
    await page.locator("#selected-preview").click();
    await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent?.includes("Ungültige Antwort vom Vorschau-Worker"));
    expect(await page.locator("#focus-selection").isEnabled()).toBe(false);
    expect(await exactExport(page)).toEqual(edited);
    await page.locator("#language").selectOption("en");
    await page.locator("#selected-preview").click();
    await page.waitForFunction(()=>document.querySelector('#selected-preview + [role="status"]')?.textContent==="Body loaded.");
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect(await exactExport(page)).toEqual(Buffer.from(original));
    await page.locator("#redo").click();
    await page.locator("#redo:disabled").waitFor();
    expect(await exactExport(page)).toEqual(edited);
    expect(errors).toEqual([]);
  }finally{await browser.close();await closeStaticSite(server);}
},45000);
