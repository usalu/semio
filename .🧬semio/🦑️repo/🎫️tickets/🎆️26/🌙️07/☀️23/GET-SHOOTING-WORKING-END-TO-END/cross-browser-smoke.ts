import {chromium,firefox,webkit,type Page} from "playwright";
import {strict as assert} from "node:assert";
import {join} from "node:path";
import {mkdir,readFile,stat} from "node:fs/promises";
import {browserLaunchV1,modelStemV1,type BrowserEngineV1} from "./cross-browser-config.ts";
import {observeBrowserImportsV1} from "./import-observer.ts";
import {BOOT_PROGRESS_LANGUAGES} from "../../../../../../../🧰️framework/🔨️modules/🚥️boot-progress/🟦️.ts";

const [url,engine,model,...extra]=process.argv.slice(2);
if(!url||!engine||!model||extra.length)throw Error("Usage: cross-browser-smoke.ts <url> <chromium|firefox|webkit> <model.glb>");
const options=browserLaunchV1(engine);
const origin=new URL(url);
if(!["http:","https:"].includes(origin.protocol))throw Error("HTTP(S) site URL required");
assert.equal((await stat(model)).size,86112,"Expected the checked Forest GLB fixture");
const out=join(import.meta.dir,"🗑️generated","cross-browser",engine);
await mkdir(out,{recursive:true});
const type=({chromium,firefox,webkit} as const)[engine as BrowserEngineV1];
const contextOptions={viewport:{width:1440,height:900},acceptDownloads:true,locale:"en-US"};
const profile=process.env.SEMIO_FIREFOX_PERSISTENT_PROFILE;
const context=engine==="firefox"&&profile
 ?await firefox.launchPersistentContext(profile,{...options,...contextOptions})
 :await (await type.launch(options)).newContext(contextOptions);
const browser=context.browser();
const errors:string[]=[],outsideOrigins=new Set<string>();
const events:string[]=[];
const previewSelector=".semio-icon-render-host img";
const page=await context.newPage();
const diagnostics=process.env.SEMIO_BROWSER_DIAGNOSTICS==="1";
if(diagnostics)await page.addInitScript(observeBrowserImportsV1);
let stage="startup";
const record=(event:string)=>events.push(`${new Date().toISOString()} ${stage}: ${event}`);
page.on("crash",()=>record("page crashed"));
page.on("close",()=>record("page closed"));
page.context().on("close",()=>record("context closed"));
browser?.on("disconnected",()=>record("browser disconnected"));
page.on("pageerror",error=>{errors.push(error.message);record(`page error: ${error.message}`)});
page.on("console",message=>{if(message.type()==="error")record(`console error: ${message.text()}`);else if(diagnostics&&message.text().startsWith("[semio-import-diagnostic]"))record(message.text())});
page.on("requestfailed",request=>record(`request failed: ${new URL(request.url()).pathname}: ${request.failure()?.errorText}`));
page.on("request",request=>{const target=new URL(request.url());if((target.protocol==="http:"||target.protocol==="https:")&&target.origin!==origin.origin)outsideOrigins.add(target.origin)});
async function svg(page:Page,name:string){
 await page.getByRole("menuitem",{name:"File",exact:true}).click();
 const waiting=page.waitForEvent("download",{timeout:30000});
 await page.getByText("Export Active Shot",{exact:true}).click();
 const file=join(out,name);await (await waiting).saveAs(file);
 const source=await readFile(file,"utf8");
 return page.evaluate(text=>{
  const doc=new DOMParser().parseFromString(text,"image/svg+xml"),nodes=[...doc.querySelectorAll("path,polygon,polyline,line,circle,ellipse,rect")];
  const attrs=["d","points","x","y","x1","y1","x2","y2","cx","cy","r","rx","ry","width","height","transform"];
  return {root:doc.documentElement.localName,error:!!doc.querySelector("parsererror"),geometry:nodes.map(n=>[n.localName,...attrs.map(a=>n.getAttribute(a))])};
 },source);
}
try{
 const response=await page.goto(url,{waitUntil:"domcontentloaded",timeout:120000});
 assert(response?.ok(),`Page HTTP ${response?.status()}`);
 if(diagnostics)assert(await page.evaluate(()=>Array.isArray((window as any).__semioImportDiagnostics)),"Import diagnostics were not installed before application actions");
 const supportsJspi=await page.evaluate(()=>{
  const wasm=WebAssembly as typeof WebAssembly&{Suspending?:unknown;promising?:unknown};
  return typeof wasm.Suspending==="function"&&typeof wasm.promising==="function";
 });
 if(!supportsJspi){
  const alert=page.locator('#semio-boot[role="alert"]');
  await alert.waitFor({state:"visible",timeout:30000});
  const copy=BOOT_PROGRESS_LANGUAGES.en;
  const expected=copy.unsupported.replace("{title}",await page.title()).replace("{missing}",copy.requirements.jspi);
  assert((await alert.innerText()).includes(expected),`Expected unsupported browser notice: ${expected}`);
  assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"),null);
  await page.screenshot({path:join(out,"unsupported.png")});
  console.log(JSON.stringify({engine,boot:"unsupported-browser-notice",missing:"JSPI"}));
 }else{
  await page.getByRole("menuitem",{name:"File",exact:true}).waitFor({state:"visible",timeout:120000});
  await page.locator("html[data-semio-os-ready]").waitFor({state:"attached",timeout:120000});
  const skip=page.getByRole("button",{name:"Skip",exact:true});
  if(await skip.isVisible())await skip.click();
  const canvas=page.locator("canvas").first();await canvas.waitFor({state:"visible",timeout:120000});
  const preview=page.locator(previewSelector).first();await preview.waitFor({state:"visible",timeout:120000});
  const beforePreview=await preview.evaluate(async e=>{const image=e as HTMLImageElement;await image.decode();if(!image.naturalWidth)throw Error("Empty default preview");return image.src});
  stage="default SVG export";
  const beforeCanvas=await canvas.screenshot(),before=await svg(page,"before.svg");
  assert.equal(before.root,"svg");assert(!before.error&&before.geometry.length>0,"Default SVG has no geometry");
  const importItem=page.getByRole("treeitem",{name:/^Import 3D model…/}).first();
  if(!await importItem.isVisible())await page.locator('[id="framework.panel.catalogue"]').click();
  const chooser=page.waitForEvent("filechooser",{timeout:30000});
  void chooser.catch(()=>{});
  await importItem.click();
  await importItem.click();
  stage="model selection";
  await (await chooser).setFiles(model);
  if(!await page.getByRole("treeitem",{name:/^Duplicate/}).first().isVisible())
   await page.locator('[id="framework.panel.artifact"]').click();
  stage="imported asset registration";
  const stem=modelStemV1(model);
  await page.waitForFunction(value=>document.body.innerText.includes(value),stem,{timeout:30000});
  stage="imported preview decode";
  await page.waitForFunction(({selector,before})=>{const image=document.querySelector<HTMLImageElement>(selector);return !!image&&image.src!==before&&image.complete&&image.naturalWidth>0},{selector:previewSelector,before:beforePreview},{timeout:30000});
  const deadline=Date.now()+30000;let afterCanvas=beforeCanvas;
  while(beforeCanvas.equals(afterCanvas)&&Date.now()<deadline)afterCanvas=await canvas.screenshot();
  assert(!beforeCanvas.equals(afterCanvas),"Imported scene did not visibly change");
  stage="imported SVG export";
  const after=await svg(page,"after.svg");
  assert.equal(after.root,"svg");assert(!after.error&&after.geometry.length>0,"Imported SVG has no geometry");
  assert.notDeepEqual(after.geometry,before.geometry,"Import did not change SVG geometry");
  assert.deepEqual(errors,[],"Page errors occurred");
  assert.deepEqual([...outsideOrigins],[],"Unexpected external requests");
  await page.screenshot({path:join(out,"import.png")});
  console.log(JSON.stringify({engine,boot:"pass",filePicker:"pass",preview:"pass",svg:"pass",geometry:after.geometry.length}));
 }
}catch(error){
 console.error(`${engine} release smoke stopped during ${stage}; browser connected: ${browser?.isConnected()??false}, page closed: ${page.isClosed()}`);
 console.error(JSON.stringify({events,visibleText:await page.locator("body").innerText({timeout:2000}).catch(()=>"unavailable")}));
 throw error;
}finally{
 if(diagnostics&&!page.isClosed())console.error("import diagnostics",JSON.stringify(await page.evaluate(()=>(window as any).__semioImportDiagnostics).catch(()=>"unavailable")));
 if(browser)await browser.close();
 else await context.close();
}
