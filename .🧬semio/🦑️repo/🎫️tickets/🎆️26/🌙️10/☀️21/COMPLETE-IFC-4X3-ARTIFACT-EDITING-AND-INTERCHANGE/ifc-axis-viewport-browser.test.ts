import {test,expect} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {pathToFileURL} from "node:url";
import {chromium,type Browser} from "playwright";
const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/axis-preview-f")),fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/beam-parametric-cross-section.ifc");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts"),{serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test("official axes are opt-in and disabled during section view",async()=>{
 const {origin,server}=await serveStaticSite(directory);let browser:Browser|undefined;
 try{browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true}),errors:string[]=[];page.on("pageerror",e=>errors.push(String(e)));page.setDefaultTimeout(15000);
 await page.addInitScript(()=>{const prototype=CanvasRenderingContext2D.prototype,stroke=prototype.stroke,clear=prototype.clearRect;prototype.stroke=function(...args:any[]){if(this.canvas.id==="view"&&this.strokeStyle==="#df2e97")(window as any).__axisStrokes=((window as any).__axisStrokes??0)+1;return stroke.apply(this,args as any)};prototype.clearRect=function(...args:any[]){if(this.canvas.id==="view")(window as any).__axisStrokes=0;return clear.apply(this,args as any)}});await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles(fixture);
 const toggle=page.locator("#reference-axes");await page.waitForFunction(()=>!(document.querySelector("#reference-axes") as HTMLButtonElement).disabled).catch(async e=>{console.log("browser-debug",JSON.stringify({errors,status:await page.locator("#status").textContent()}));throw e});expect(await toggle.getAttribute("aria-pressed")).toBe("false");
 const pixels=async()=>await page.locator("#view").evaluate(async(canvas:HTMLCanvasElement)=>{await new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())));const x=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;let n=0;for(let i=0;i<x.length;i+=4)if(x[i]!>210&&x[i+1]!<80&&x[i+2]!>120&&x[i+3]!>200)n++;return n});
 const before=await pixels();await toggle.click();await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="true");const after=await pixels();expect(after).toBeGreaterThan(before+30);expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(18);
 await page.locator("#entity").selectOption("1000");await page.locator("#hide-selection").click();await page.waitForFunction(()=>!(document.querySelector("#hide-selection") as HTMLButtonElement).disabled);await pixels();expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(17);
 await page.locator("#show-hidden").click();await page.waitForFunction(()=>!(document.querySelector("#hide-selection") as HTMLButtonElement).disabled);await pixels();expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(18);
 await page.locator("#isolate").click();await page.waitForFunction(()=>document.querySelector("#isolate")?.getAttribute("aria-pressed")==="true");await pixels();expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(1);await page.locator("#isolate").click();await page.waitForFunction(()=>document.querySelector("#isolate")?.getAttribute("aria-pressed")==="false");await pixels();expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(18);
 await page.locator("#section-enabled").check();await page.waitForFunction(()=>(document.querySelector("#reference-axes") as HTMLButtonElement).disabled);expect(await pixels()).toBeLessThan(after);await page.locator("#section-enabled").uncheck();await page.waitForFunction(()=>!(document.querySelector("#reference-axes") as HTMLButtonElement).disabled);expect(await pixels()).toBeGreaterThan(before+30);
 await toggle.click();await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false");expect(await pixels()).toBeLessThan(after);
 await toggle.click();await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="true");await pixels();expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(18);
 await page.locator("#language").selectOption("de");expect(await toggle.textContent()).toBe("Referenzachsen anzeigen");await page.locator("#language").selectOption("en");expect(await toggle.textContent()).toBe("Show reference axes");
 const download=page.waitForEvent("download");await page.locator("#export").click();expect((await readFile(await (await download).path())).equals(await readFile(fixture))).toBe(true);
 await page.locator("#name").fill("Axis test edited");await page.locator("#apply").click();await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="false");await pixels();expect(await page.evaluate(()=>(window as any).__axisStrokes)).toBe(0);expect(errors).toEqual([]);
 }finally{await browser?.close();await closeStaticSite(server)}
},60000);

test("axis-only model leaves reference toggle explicitly disabled",async()=>{
 const {origin,server}=await serveStaticSite(directory);let browser:Browser|undefined;
 try{let text=(await readFile(fixture)).toString("utf8");for(const base of [1000,2000])for(let n=0;n<9;n++){const id=base+100*n;const before="(#"+(id+50)+",#"+(id+20)+")",after="(#"+(id+50)+")";expect(text).toContain(before);text=text.replace(before,after)}
 browser=await chromium.launch();const page=await browser.newPage({viewport:{width:1100,height:875}});page.setDefaultTimeout(15000);await page.goto(origin);await page.locator("#language").selectOption("en");await page.locator("#editor").waitFor({state:"visible"});await page.locator("#file").setInputFiles({name:"axis-only.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(text)});await page.waitForFunction(()=>!(document.querySelector("#export") as HTMLButtonElement).disabled);expect(await page.locator("#reference-axes").isDisabled()).toBe(true);
 }finally{await browser?.close();await closeStaticSite(server)}
},60000);
