import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-focus-selection.json";
import contract from "./ifc-r130-touch-recovery-cases.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("cancelled pinch permits an intentional wall tap and a subsequent pinch",async()=>{
 const {server,origin}=await serveStaticSite(directory); const browser=await chromium.launch();
 try {
  const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true});
  const source=Buffer.from((await readFile(join(directory,"wall.ifc"),"utf8")).replace("ENDSEC;\nEND-ISO",scenario.sceneAdd.join("\n")+"\nENDSEC;\nEND-ISO"));
  await page.addInitScript(()=>{ const evidence={cancel:0}; Object.assign(window,{touchEvidence:evidence}); document.addEventListener("pointercancel",()=>evidence.cancel++,true); });
  await page.goto(origin); await page.locator("#language").selectOption("en");
  await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function", undefined, {timeout: 10000});
  await page.locator("#file").setInputFiles({name:"adjacent-walls.ifc",mimeType:"application/x-ifc",buffer:source});
  const view=page.locator("#view"), entity=page.locator("#entity");
  await entity.selectOption(contract.initialSelection); await page.locator("#view-direction").selectOption(contract.view);
  await view.scrollIntoViewIfNeeded();
  const snapshot=()=>view.evaluate((c:HTMLCanvasElement)=>c.toDataURL());
  async function changed(before:string){ await page.waitForFunction(({before})=>{const c=document.querySelector<HTMLCanvasElement>("#view");return !!c && c.toDataURL()!==before}, {before},{timeout:10000}); }
  await page.waitForFunction(()=>{const c=document.querySelector<HTMLCanvasElement>("#view");return !!c && c.getContext("2d")!.getImageData(0,0,c.width,c.height).data.some((v,i)=>i%4===3 && v>0)},undefined,{timeout:10000});
  const session=await page.context().newCDPSession(page);
  async function pinch(cancel:boolean){
   const box=(await view.boundingBox())!, x=box.x+box.width/2, y=box.y+box.height/2, g=contract.gesture;
   const points=(span:number)=>[{x:x-span,y,id:1},{x:x+span,y,id:2}];
   const before=await snapshot();
   await session.send("Input.dispatchTouchEvent",{type:"touchStart",touchPoints:points(g.startHalfSpan)});
   await session.send("Input.dispatchTouchEvent",{type:"touchMove",touchPoints:points(g.endHalfSpan)});
   await changed(before); expect(await entity.inputValue()).toBe(cancel?contract.expected.selectionDuringGesture:contract.expected.selectionAfterNextGesture);
   await session.send("Input.dispatchTouchEvent",{type:cancel?"touchCancel":"touchEnd",touchPoints:[]});
  }
  await pinch(true); expect(await entity.inputValue()).toBe(contract.expected.selectionDuringGesture);
  expect(await page.evaluate(()=>(window as any).touchEvidence.cancel)).toBeGreaterThan(0);
  const pinched=await snapshot(); await page.locator("#fit").click(); await changed(pinched);
  const point=await view.evaluate((c:HTMLCanvasElement)=>{
   const {width,height}=c, data=c.getContext("2d")!.getImageData(0,0,width,height).data;
   const candidates:{x:number,y:number}[]=[];
   for(let y=2;y<height-2;y++) for(let x=2;x<width/2-2;x++) {
    let opaque=true; for(let dy=-2;dy<=2;dy++) for(let dx=-2;dx<=2;dx++) if(data[((y+dy)*width+x+dx)*4+3]!<250) opaque=false;
    if(opaque)candidates.push({x,y});
   }
   if(!candidates.length) return null;
   const q=candidates[Math.floor(candidates.length/2)]!, b=c.getBoundingClientRect();
   return {x:b.left+q.x*b.width/width,y:b.top+q.y*b.height/height};
  });
  expect(point).not.toBeNull();
  await session.send("Input.dispatchTouchEvent",{type:"touchStart",touchPoints:[{...point!,id:3}]});
  await session.send("Input.dispatchTouchEvent",{type:"touchEnd",touchPoints:[]});
  await page.waitForFunction(id=>document.querySelector<HTMLSelectElement>("#entity")?.value===id,contract.targetWall,{timeout:10000});
  expect(await entity.inputValue()).toBe(contract.expected.selectionAfterTap);
  await pinch(false); expect(await entity.inputValue()).toBe(contract.expected.selectionAfterNextGesture);
 } finally {await browser.close(); await closeStaticSite(server);}
},120000);
