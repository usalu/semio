/** 🧱 An unedited IFC4.3 draft retains the authentic source worker preview. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

async function chooseMember(page:Page){
  await page.locator("#entity-search:enabled").fill("69");
  await page.locator('#entity option[value="69"]').waitFor({state:"attached"});
  await page.locator("#entity").selectOption("69");
}

async function raster(page:Page){
  await page.waitForFunction(()=>document.querySelector("#frame-controls")?.hasAttribute("hidden"));
  return page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>new Promise<string>(resolve=>
    requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(canvas.toDataURL())))));
}

for(const variant of ["original","same-rounded-control"] as const){
  test(`unedited ${variant} Structural draft retains the source-proven preview decision`,async()=>{
    const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
    try{
      const fixture=await readFile(resolve(root,"🧪️fixtures/official-cert/Building-Structural.ifc"),"utf8");
      const source=variant==="original"?fixture:fixture.replaceAll("(960.355,0.,4336.091)","(960.35500000000001,0.,4336.091)");
      const eligible=variant==="original";
      if(!eligible)expect(source).not.toBe(fixture);
      const page=await browser.newPage({viewport:{width:980,height:850},acceptDownloads:true});
      page.setDefaultTimeout(7500);
      await page.goto(origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#file:visible").setInputFiles({name:"structural.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(source)});
      await chooseMember(page);
      expect(await page.locator("#focus-selection").isEnabled()).toBe(eligible);
      const before=await raster(page);
      await page.locator("#draft-save:enabled").press("Enter");
      await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
      await page.reload();
      await page.addInitScript(()=>{});
      await page.locator("#language").selectOption("en");
      await page.evaluate(()=>{
        const state=window as typeof window & {previewRequests?:number};
        state.previewRequests=0;
        const original=Worker.prototype.postMessage;
        Worker.prototype.postMessage=function(message:unknown,...args:unknown[]){
          if((message as {kind?:string}|null)?.kind==="ifc4x3-preview")state.previewRequests!++;
          return Reflect.apply(original,this,[message,...args]);
        };
      });
      await restoreProbeDraft(page);
      await chooseMember(page);
      expect(await page.locator("#focus-selection").isEnabled()).toBe(eligible);
      expect(await raster(page)).toBe(before);
      expect(await page.evaluate(()=>(window as typeof window & {previewRequests:number}).previewRequests)).toBe(1);
      expect(await page.locator("#undo").isDisabled()).toBe(true);
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
      expect(await readFile(await asset.path(),"utf8")).toBe(source);
    }finally{await browser.close();await closeStaticSite(server);}
  },60000);
}

test("cancelling clean draft preview leaves the open document and permits a retry",async()=>{
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const fixture=resolve(root,"🧪️fixtures/official-cert/Building-Structural.ifc");
    const page=await browser.newPage({viewport:{width:980,height:850},acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file:visible").setInputFiles(fixture);
    await chooseMember(page);
    await page.locator("#draft-save:enabled").press("Enter");
    await page.waitForFunction(()=>document.querySelector("#draft-status")?.textContent==="Local draft saved");
    await page.locator("#sample").click();
    await page.locator("#download-preview:enabled").waitFor();
    await page.evaluate(()=>{
      const state=window as typeof window & {previewAudit?:{started:number;progress:number;terminated:number;late:number}};
      const audit=state.previewAudit={started:0,progress:0,terminated:0,late:0};
      const targets=new WeakSet<Worker>(),post=Worker.prototype.postMessage,terminate=Worker.prototype.terminate;
      Worker.prototype.postMessage=function(message:unknown,...args:unknown[]){
        const request=message as {kind?:string;sourceIdentity?:true}|null;
        if(audit.started===0&&request?.kind==="ifc4x3-preview"&&!request.sourceIdentity){
          targets.add(this);
          audit.started++;
          this.addEventListener("message",event=>{
            if(event.data?.kind!=="progress")return;
            audit.progress++;
            if(audit.terminated)audit.late++;
            else document.querySelector<HTMLButtonElement>("#cancel")!.click();
          });
        }
        return Reflect.apply(post,this,[message,...args]);
      };
      Worker.prototype.terminate=function(){
        if(targets.has(this))audit.terminated++;
        return Reflect.apply(terminate,this,[]);
      };
    });
    await page.locator("#draft-resume").press("Enter");
    await page.locator("#draft-documents option").first().waitFor({state:"attached"});
    await page.locator("#draft-documents").selectOption({index:0});
    await page.locator("#draft-revisions option").first().waitFor({state:"attached"});
    await page.locator("#draft-revisions").selectOption({index:0});
    await page.locator("#draft-open").press("Enter");
    await page.waitForFunction(()=>(window as any).previewAudit.terminated===1&&!(document.querySelector("#export") as HTMLButtonElement)?.disabled);
    expect(await page.evaluate(()=>(window as any).previewAudit)).toEqual({started:1,progress:1,terminated:1,late:0});
    const download=async()=>{
      const [asset]=await Promise.all([page.waitForEvent("download"),page.locator("#export").press("Enter")]);
      return readFile(await asset.path());
    };
    expect(await download()).toEqual(await readFile(resolve(directory,"wall.ifc")));
    await restoreProbeDraft(page);
    await chooseMember(page);
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    expect(await download()).toEqual(await readFile(fixture));
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
