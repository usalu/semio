import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,readdir} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
const root=resolve(import.meta.dirname,"🗑️generated"),candidate=resolve(root,"step-worker-split-b"),baseline=resolve(root,"r283-a");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/grid-placement.ifc");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

test("authenticated split assets retain actual IFC4.3 open, render, versioned workers and native bytes",async()=>{
 const manifestBytes=await readFile(candidate+".manifest.json");
 expect(hash(manifestBytes)).toBe("7dd3a7cd0889c8460d012f934d4c93e29c02e0316e7a33ad7546fb532ffc705c");
 const manifest=JSON.parse(manifestBytes.toString()),names=manifest.files.map((row:any)=>row.path);
 expect((await readdir(candidate)).sort()).toEqual([...names].sort());expect(names).toHaveLength(9);
 for(const row of manifest.files){const bytes=await readFile(resolve(candidate,row.path));expect(bytes.length).toBe(row.bytes);expect(hash(bytes)).toBe(row.sha256)}
 const source=await readFile(fixture),browser=await chromium.launch();
 try{
  let originalImage:string|undefined;
  for(const [directory,split] of [[baseline,false],[candidate,true]] as const){
   const {origin,server}=await serveStaticSite(directory),page=await browser.newPage({viewport:{width:1250,height:950},acceptDownloads:true});
   page.setDefaultTimeout(15000);
   try{
    await page.addInitScript(()=>{const Native=window.Worker;const urls:string[]=[];(window as any).workerUrls=urls;window.Worker=class extends Native{constructor(url:string|URL,options?:WorkerOptions){urls.push(String(url));super(url,options)}}});
    await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});
    await page.locator("#file").setInputFiles(fixture);await page.locator("#entity").selectOption("293");
    await page.locator("#view-direction").selectOption("top");await page.locator("#focus-selection").click();
    await page.waitForFunction(()=>document.querySelector("#download-preview:not(:disabled)"));
    const image=await page.locator("#view").evaluate((canvas:HTMLCanvasElement)=>canvas.toDataURL());
    if(split){expect(image).toBe(originalImage);const urls=await page.evaluate(()=>(window as any).workerUrls as string[]);expect(urls.length).toBeGreaterThanOrEqual(2);for(const url of urls)expect(new URL(url).searchParams.get("v")).toBe("c666d426fab1d42a");}
    else originalImage=image;
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await download.path())).toEqual(source);
   }finally{await page.close();await closeStaticSite(server)}
  }
 }finally{await browser.close()}
},60000);
