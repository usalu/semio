import {safeMetrePsets,safeMillimetrePsets,expectedColumnQto} from "./ifc-column-qto-regression-fixture.ts";
/** 🛟 Exercises cancellation and stale-response fencing in the real IFC4 inspector. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {chromium} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";

const fixture=resolve("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏢️ifc4/🏷️psets/🏷️psets.ifc");

test("cancel discards a late inspector response and Retry authenticates the same input",async()=>{
  const pin=process.env.IFC_POC_TEST_MANIFEST;
  if(pin)expect((await inventory()).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(5000);
    const errors:string[]=[];
    page.on("pageerror",error=>errors.push(error.message));
    await page.addInitScript(()=>{
      const fixture=window as unknown as {holdDepth:boolean;lateDepth:(()=>void)[]};
      fixture.holdDepth=true;
      fixture.lateDepth=[];
      const Native=window.Worker;
      window.Worker=class extends Native{
        set onmessage(handler){
          super.onmessage=handler?((event:MessageEvent)=>{
            if(event.data?.kind==="column-depth-inspection"&&fixture.holdDepth)fixture.lateDepth.push(()=>handler.call(this,event));
            else handler.call(this,event);
          }):null;
        }
        get onmessage(){return super.onmessage;}
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"safe-psets.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(safeMetrePsets())});
    await page.locator("#entity").selectOption("512");
    const inspect=page.locator("#ifc-column-depth-inspect"),output=page.locator("#ifc-column-depth-inspection");
    await inspect.click();
    await page.waitForFunction(()=>((window as unknown as {lateDepth:(()=>void)[]}).lateDepth.length===1));
    expect(await output.textContent()).toBe("Reading depth …");
    await page.locator("#cancel").click();
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#ifc-column-depth-inspect")?.disabled);
    await page.evaluate(()=>{
      const state=window as unknown as {holdDepth:boolean;lateDepth:(()=>void)[]};
      state.holdDepth=false;
      for(const dispatch of state.lateDepth.splice(0))dispatch();
    });
    expect(await output.textContent()).toBe("");
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    await inspect.click();
    await page.waitForFunction(()=>document.querySelector("#ifc-column-depth-inspection")?.textContent==="Extrusion depth: 3. m").catch(async error=>{throw Error("Retry status: "+await output.textContent(),{cause:error})});
    expect(await exactExport(page)).toEqual(Buffer.from(safeMetrePsets()));
    await page.evaluate(()=>{
      (window as unknown as {holdDepth:boolean}).holdDepth=true;
    });
    await inspect.click();
    await page.waitForFunction(()=>((window as unknown as {lateDepth:(()=>void)[]}).lateDepth.length===1));
    await page.locator("#cancel").click();
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#ifc-column-depth-inspect")?.disabled);
    await page.locator("#ifc-column-depth").fill("4.");
    await page.locator("#ifc-column-depth-apply").click();
    await page.locator("#undo:enabled").waitFor();
    const source=safeMetrePsets();
    const expected=expectedColumnQto(source,"4.");
    expect((await exactExport(page)).toString()).toBe(expected);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(source);
    expect(errors).toEqual([]);
  }finally{await browser.close();await closeStaticSite(server);}
},30000);
