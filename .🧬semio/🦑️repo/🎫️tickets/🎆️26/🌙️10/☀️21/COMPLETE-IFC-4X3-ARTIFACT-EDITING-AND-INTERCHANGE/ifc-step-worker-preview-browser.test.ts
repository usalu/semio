/** 🛡️ Keeps page instrumentation outside the real IFC STEP worker's owned parse. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium,type Page} from "playwright";

const directory=resolve(process.env.IFC_POC_TEST_DIR!);
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const hash=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");

async function open(page:Page,origin:string){
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
}
async function download(page:Page){
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  return readFile((await file.path())!);
}

test("fresh IFC4.3 opens keep parser ownership in an isolated worker",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await open(page,origin);
    await page.evaluate(()=>{
      const previousPush=Array.prototype.push,previousPost=Worker.prototype.postMessage;
      const evidence={requests:0,leaked:0,batches:0,terminal:0,phases:new Set<string>()};
      Object.assign(window,{__stepWorkerWitness:evidence});
      Array.prototype.push=function(...items:unknown[]){
        for(const item of items)if(item&&typeof item==="object"&&Object.hasOwn(item,"name")&&Object.hasOwn(item,"args")
          &&(item as {name:string}).name==="IFCEXTRUDEDAREASOLID")evidence.leaked++;
        return Reflect.apply(previousPush,this,items);
      };
      Worker.prototype.postMessage=function(data:unknown,...rest:unknown[]){
        if(data&&typeof data==="object"&&(data as {kind?:string}).kind==="ifc4x3-preview"){
          evidence.requests++;
          this.addEventListener("message",({data}:MessageEvent)=>{
            if(data?.kind==="progress")evidence.phases.add(data.phase);
            if(data?.kind==="ifc4x3-batch")evidence.batches++;
            if(data?.kind==="ifc4x3-complete")evidence.terminal++;
          });
        }
        return Reflect.apply(previousPost,this,[data,...rest]);
      };
    });
    const load=()=>page.locator("#file").setInputFiles(fixture);
    await load();
    await page.locator("#entity").selectOption("293");
    await page.locator("#download-preview:enabled").waitFor();
    const evidence=await page.evaluate(()=>{
      const value=(window as any).__stepWorkerWitness;
      return {...value,phases:[...value.phases]};
    });
    expect(evidence.requests).toBe(1);
    expect(evidence.terminal).toBe(1);
    expect(evidence.batches).toBeGreaterThan(0);
    expect(evidence.leaked).toBe(0);
    expect(evidence.phases).toEqual(expect.arrayContaining(["parse","native-shape"]));
    expect(hash(await download(page))).toBe(hash(await readFile(fixture)));
  }finally{await browser.close();await closeStaticSite(server)}
},60000);

test("worker startup failure retains the established IFC4.3 main-thread import",async()=>{
  const {origin,server}=await serveStaticSite(directory);
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({acceptDownloads:true});
    await page.addInitScript(()=>{
      window.Worker=class UnavailableWorker {constructor(){throw Error("Browser worker startup blocked");}} as typeof Worker;
    });
    await open(page,origin);
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity").selectOption("293");
    await page.locator("#download-preview:enabled").waitFor();
    expect(await download(page)).toEqual(await readFile(fixture));
  }finally{await browser.close();await closeStaticSite(server)}
},60000);
