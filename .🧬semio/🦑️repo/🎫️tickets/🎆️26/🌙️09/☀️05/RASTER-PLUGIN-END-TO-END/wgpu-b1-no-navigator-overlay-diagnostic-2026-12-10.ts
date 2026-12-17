import assert from "node:assert/strict";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {chromium,type Page} from "playwright";
import {PNG} from "pngjs";
import {rasterAxWitness} from "./wgpu-raster-ax-witness-2026-12-09";

const input=process.argv[2];assert(input,"Pass the WGPU Raster URL");
const address=new URL(input);address.searchParams.set("example","demo");
const generated=join(import.meta.dir,"🗑️generated");await mkdir(generated,{recursive:true});
const temp=await mkdtemp(join(generated,"wgpu-editable-"));
const browser=await chromium.launch({headless:false,downloadsPath:temp,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
const faults:string[]=[];const sceneTraces:string[]=[];let activePage:Page|undefined;

async function setup(){
 const page=await(await browser.newContext({viewport:{width:1600,height:1050},deviceScaleFactor:1,locale:"en-US"})).newPage();activePage=page;
 page.on("pageerror",e=>faults.push(e.message));
 page.on("console",m=>{if(m.text().includes("WGPU_TEST_OVERLAY_SUPPRESSED"))console.log(m.text());if(/scene.*(cursor|fault|stall)|ui-doc paint/i.test(m.text())){sceneTraces.push(m.text());if(sceneTraces.length>100)sceneTraces.shift();}if(m.text().includes("WGPU_TEST_FAULT")||m.text().includes("[TRACE] ui-doc paint fault"))faults.push(m.text());else if(["warning","error"].includes(m.type()))console.log("WGPU_TEST_CONSOLE",JSON.stringify({type:m.type(),text:m.text()}));});
 page.on("requestfailed",r=>console.log("WGPU_TEST_REQUEST_FAILED",JSON.stringify({url:r.url(),error:r.failure()?.errorText})));
 page.on("response",r=>{if(r.status()>=400)console.log("WGPU_TEST_RESPONSE",JSON.stringify({url:r.url(),status:r.status()}));});
 await page.context().route(url=>decodeURIComponent(url.pathname).includes("🎞️frame-worker.js/🟨️.js"),async route=>{
  const response=await route.fetch(),body=await response.text();
  const anchor="renderDocument: (instanceId, surfaceId, bodyKey, viewState) => renderSurface(instanceId, surfaceId, bodyKey, viewState).then((result) => JSON.stringify({ document: result.document, effects: jsonEffects(result.effects) })),";
  if(body.split(anchor).length!==2)throw Error("diagnostic render anchor is not unique");
  const replacement=`renderDocument: (instanceId, surfaceId, bodyKey, viewState) => renderSurface(instanceId, surfaceId, bodyKey, viewState).then((result) => { if(surfaceId!=="raster-navigator") return JSON.stringify({document:result.document,effects:jsonEffects(result.effects)}); const nodes=result.document.nodes.map(node=>{if(node.component?.type!=="surface")return node;const value=decodePackValue(Uint8Array.from(node.component.doc.bytes));if(!value||typeof value!=="object"||!("compositeViewportJson" in value))throw Error("diagnostic overlay field absent");console.log("WGPU_TEST_OVERLAY_SUPPRESSED",JSON.stringify({surfaceId,previous:value.compositeViewportJson}));return {...node,component:{...node.component,doc:{bytes:Array.from(encodePackValue({...value,compositeViewportJson:""}))}}};});return JSON.stringify({document:{...result.document,nodes},effects:jsonEffects(result.effects)}); }),`;
  await route.fulfill({response,body:body.replace(anchor,replacement)});
 });
 await page.addInitScript(()=>{localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1");const Native=Worker;(window as any).__wgpuCloseEvents=[];window.Worker=class extends Native{constructor(url:string|URL,options?:WorkerOptions){super(url,options);const frame=decodeURIComponent(String(url)).includes("🎞️frame-worker.js/🟨️.js");this.addEventListener("message",e=>{if(frame&&["closed","fault"].includes(e.data?.kind))(window as any).__wgpuCloseEvents.push({kind:e.data.kind,code:e.data.code,detail:e.data.detail});if(e.data?.kind==="fault"||e.data?.kind==="frame"&&e.data.quarantined)console.error("WGPU_TEST_FAULT",e.data.code??e.data.faultCode,e.data.detail??e.data.faultDetail);});}};});
 const response=await page.goto(address.toString(),{waitUntil:"domcontentloaded",timeout:120000});assert(response?.ok(),"WGPU HTTP failed");
 await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]",{state:"attached",timeout:180000});assert.equal(await page.locator("[data-semio-os-error]").count(),0,"WGPU shell startup failed");
 await page.waitForFunction(()=>typeof(window as any).semioWgpuIntrospection?.dumpAccessibility==="function",null,{timeout:120000});
 await page.locator("canvas[aria-label=\"Semio workspace\"]").first().waitFor({state:"visible",timeout:120000});return page;
}
async function observe(page:Page){const result=await page.evaluate(async()=>{
 const host=(window as any).semioWgpuIntrospection,accessibility=JSON.parse(await host.dumpAccessibility()),chrome=JSON.parse(await host.dumpChrome());
 const documentText=(id:string)=>{const w=accessibility.windows.find((x:any)=>x.windowId===id),n=w?.nodes??[],i=n.findIndex((x:any)=>x.key==="framework.scene.paint2d.documentSync");if(i<0)return null;let t="";for(let j=i+1;j<n.length&&n[j].depth>n[i].depth;j++)if(n[j].role==="paragraph")t+=n[j].label??"";return t};
 return {accessibility,chrome,compositeText:documentText("raster-composite"),navigatorText:documentText("raster-navigator")};
});return {...result,composite:result.compositeText===null?null:rasterAxWitness(result.compositeText),navigator:result.navigatorText===null?null:rasterAxWitness(result.navigatorText)};}

function layer(d:any,id:string):any{for(const x of d?.layers??[]){if(x.id===id)return x;const nested=layer({layers:x.children??[]},id);if(nested)return nested}}
async function until(page:Page,predicate:(s:any)=>boolean,label:string,timeout=120000){const end=Date.now()+timeout;let s:any;while(Date.now()<end){if(faults.length)throw Error(faults.join("\n"));s=await observe(page).catch(()=>null);if(s&&predicate(s))return s;await page.waitForTimeout(500)}throw Error(label+": "+JSON.stringify({composite:s?.composite,navigator:s?.navigator,chrome:s?.chrome,accessibility:s?.accessibility}));}
function nodes(s:any){return s.accessibility.windows.flatMap((w:any)=>w.nodes.map((n:any)=>({...n,windowId:w.windowId})));}
async function physical(page:Page,match:(n:any)=>boolean,label:string){const s=await until(page,x=>nodes(x).some(n=>match(n)&&Array.isArray(n.rect)),"Missing "+label,30000);const n=nodes(s).find((x:any)=>match(x)&&Array.isArray(x.rect));assert.equal(n.windowId,"shell.chrome",label+" requires page-space shell rect");const [x,y,w,h]=n.rect;assert(w>0&&h>0);await page.mouse.click(x+w/2,y+h/2);console.log("WGPU_TEST_POINTER",JSON.stringify({label,key:n.key,rect:n.rect}));}
async function activate(page:Page,role:string,label:string){const loc=page.getByRole(role as any,{name:label,exact:true}).first();await loc.waitFor({state:"attached",timeout:30000});await loc.focus();await page.keyboard.press("Enter");console.log("WGPU_TEST_AX_KEY",JSON.stringify({role,label}));}
async function panel(page:Page,key:string){const s=await observe(page);const n=nodes(s).find((x:any)=>x.key===key);if(!n?.pressed)await physical(page,x=>x.key===key,key);}
async function area(page:Page,id:string){const s=await until(page,x=>x.chrome.armed&&x.chrome.hits.some((h:any)=>h.windowId===id&&h.kind==="ComponentScene"&&h.rect),"Missing scene hit for "+id,30000);const hit=s.chrome.hits.find((h:any)=>h.windowId===id&&h.kind==="ComponentScene"&&h.rect);const [x,y,w,h]=hit.rect;const box={x:Math.ceil(x+16),y:Math.ceil(y+48),width:Math.floor(w-32),height:Math.floor(h-80)};assert(box.width>50&&box.height>50&&box.x>=0&&box.y>=0&&box.x+box.width<=1600&&box.y+box.height<=1050,"Invalid pane crop "+JSON.stringify(box));return box;}
async function pixels(page:Page,box:any){const data=await page.screenshot({clip:box});return {data,png:PNG.sync.read(data)}}
function changed(a:PNG,b:PNG){assert.equal(a.width,b.width);assert.equal(a.height,b.height);let c=0;for(let i=0;i<a.data.length;i+=4)if(!a.data.subarray(i,i+4).equals(b.data.subarray(i,i+4)))c++;return c}
function colors(p:PNG){const a=new Set<string>();for(let i=0;i<p.data.length;i+=52)a.add(p.data.subarray(i,i+3).toString("hex"));return a.size}
try{
 const page=await setup();
 const base=await until(page,s=>s.composite?.id==="semio-demo"&&s.navigator?.id==="semio-demo"&&!!layer(s.composite,"backdrop")?.imageKey&&layer(s.composite,"backdrop")?.imageKey===layer(s.navigator,"backdrop")?.imageKey,"Demo paired image unavailable");
 const beforeId=layer(base.composite,"backdrop").imageKey;await panel(page,"framework.panel.artifact");await activate(page,"treeitem","Backdrop");
 await physical(page,n=>n.key==="framework.window.rasterComposite.utilityBar.unfold","Composite Utilities");
 await until(page,s=>nodes(s).some(n=>n.label==="Brush"&&n.actionable),"Brush control unavailable",30000);
 const b=nodes(await observe(page)).find((n:any)=>n.label==="Brush"&&n.actionable);if(b.windowId==="shell.chrome"&&b.rect)await physical(page,n=>n.key===b.key,"Brush");else await activate(page,b.role,"Brush");
 await panel(page,"framework.panel.history");const composite=await area(page,"raster-composite"),navigator=await area(page,"raster-navigator");await page.mouse.move(1,1);const before=await pixels(page,composite),navBefore=await pixels(page,navigator);assert(colors(before.png)>8&&colors(navBefore.png)>8,"Demo pixels unavailable");
 const x=composite.x+composite.width*0.45,y=composite.y+composite.height*0.5;await page.mouse.move(x,y);await page.mouse.down();await page.mouse.move(x+Math.min(80,composite.width*0.08),y+12,{steps:12});await page.mouse.up();await page.mouse.move(1,1);
 const painted=await until(page,s=>{const a=layer(s.composite,"backdrop")?.imageKey,b=layer(s.navigator,"backdrop")?.imageKey;return !!a&&a===b&&a!==beforeId},"Stroke did not reach both panes");const afterId=layer(painted.composite,"backdrop").imageKey;await page.waitForTimeout(1000);const after=await pixels(page,composite),navAfter=await pixels(page,navigator);assert(changed(before.png,after.png)>8&&changed(navBefore.png,navAfter.png)>8,"Stroke pixels unchanged");
 await activate(page,"button","Undo");await until(page,s=>layer(s.composite,"backdrop")?.imageKey===beforeId&&layer(s.navigator,"backdrop")?.imageKey===beforeId,"Undo IDs not restored");await page.waitForTimeout(1000);await page.mouse.move(1,1);assert.equal(changed(before.png,(await pixels(page,composite)).png),0,"Undo Composite pixels differ");assert.equal(changed(navBefore.png,(await pixels(page,navigator)).png),0,"Undo Navigator pixels differ");
 await activate(page,"button","Redo");await until(page,s=>layer(s.composite,"backdrop")?.imageKey===afterId&&layer(s.navigator,"backdrop")?.imageKey===afterId,"Redo IDs not restored");await page.waitForTimeout(1000);await page.mouse.move(1,1);assert.equal(changed(after.png,(await pixels(page,composite)).png),0,"Redo Composite pixels differ");assert.equal(changed(navAfter.png,(await pixels(page,navigator)).png),0,"Redo Navigator pixels differ");
 console.log("WGPU_TEST_PAINT_HISTORY",JSON.stringify({beforeId,afterId,compositeChanged:changed(before.png,after.png),navigatorChanged:changed(navBefore.png,navAfter.png),composite,navigator,stroke:[x,y]}));
 const fresh=await setup();await until(fresh,s=>s.composite?.id==="semio-demo"&&s.navigator?.id==="semio-demo","Fresh Demo unavailable");await physical(fresh,n=>n.key==="playground.navbar.fixture","Example picker");
 const options=await until(fresh,s=>nodes(s).some(n=>n.label==="Emblem Study"&&n.actionable),"Emblem Study option unavailable",30000);const option=nodes(options).find((n:any)=>n.label==="Emblem Study"&&n.actionable);if(option.windowId==="shell.chrome"&&option.rect)await physical(fresh,n=>n.key===option.key,"Emblem Study");else await activate(fresh,option.role,"Emblem Study");
 const switched=await until(fresh,s=>s.composite?.id==="emblem-study"&&s.navigator?.id==="emblem-study"&&!!layer(s.composite,"emblem")?.imageKey&&layer(s.composite,"emblem")?.imageKey===layer(s.navigator,"emblem")?.imageKey&&nodes(s).some(n=>n.key==="playground.navbar.fixture"&&n.label==="Emblem Study"),"Emblem selection did not reach both panes");const a=await area(fresh,"raster-composite"),b2=await area(fresh,"raster-navigator");assert(colors((await pixels(fresh,a)).png)>8&&colors((await pixels(fresh,b2)).png)>8,"Emblem pixels unavailable");assert.deepEqual(faults,[]);console.log("WGPU_TEST_EXAMPLE",JSON.stringify({composite:switched.composite.id,navigator:switched.navigator.id}));
 try{await fresh.evaluate(()=>window.dispatchEvent(new PageTransitionEvent("pagehide")));await fresh.waitForFunction(()=>(window as any).__wgpuCloseEvents.some((e:any)=>e.kind==="closed"),null,{timeout:60000});const events=await fresh.evaluate(()=>(window as any).__wgpuCloseEvents);console.log("WGPU_TEST_DISPOSAL",JSON.stringify({ok:true,events}));}catch(e){const events=await fresh.evaluate(()=>(window as any).__wgpuCloseEvents).catch(()=>[]);console.error("WGPU_TEST_DISPOSAL",JSON.stringify({ok:false,error:String(e),events}));process.exitCode=1;}

}catch(e){const shot=await activePage?.screenshot().catch(()=>undefined);if(shot)await writeFile(join(generated,"wgpu-editable-failure.png"),shot);await writeFile(join(generated,"wgpu-editable-scene-traces.json"),JSON.stringify(sceneTraces,null,2));console.error("WGPU_TEST_FAILURE",JSON.stringify({error:String(e),faults,sceneTraces}));throw e;}finally{await browser.close();await rm(temp,{recursive:true,force:true});}
