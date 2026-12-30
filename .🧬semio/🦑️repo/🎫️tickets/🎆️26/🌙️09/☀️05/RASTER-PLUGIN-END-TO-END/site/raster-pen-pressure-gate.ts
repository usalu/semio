import assert from "node:assert/strict";
import {setTimeout as delay} from "node:timers/promises";
import type {Page} from "playwright";
import sharp from "sharp";
import {artifactLayer} from "../🔬️raster-check-driver.ts";
import fixture from "../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖊️pressure/🧪️tests/🧫️fixtures/🔣️.json";
import {pressureSamplesV1} from "./raster-pen-pressure-oracle.ts";

type Pixels={data:Buffer;info:{width:number;height:number;channels:number}};
type Gate={emptyExample(page:Page):Promise<void>;exportPixels(page:Page):Promise<Pixels>;menu(page:Page,group:string,label:string):Promise<void>;waitForImport(page:Page,existing:string[]):Promise<void>};
type Layer={id:string;name:string;imageKey?:string};
const composite='[data-surface-id$=":raster-composite"]',timeout=180_000;

/** 🖊️ Exercises trusted emulated pen pressure through the mounted packed editor. */
export async function verifyRasterPenPressureV1(page:Page,gate:Gate):Promise<void>{
 const half=fixture.cases.find(row=>row.name==="uniform half size")!,full=fixture.cases.find(row=>row.name==="full pressure")!;
 const expectations=[await pressureSamplesV1(half.name),await pressureSamplesV1(full.name)];
 await gate.emptyExample(page);const surface=page.locator(composite).first();
 const layers=async():Promise<Layer[]>=>JSON.parse(await surface.getAttribute("data-layers-json")??"[]");
 const keys=async()=>(await layers()).flatMap(layer=>layer.imageKey?[layer.imageKey]:[]);
 const previous=await keys();const png=await sharp({create:{width:32,height:18,channels:4,background:{r:0,g:0,b:0,alpha:0}}}).png().toBuffer();
 const fed=await page.evaluate(async({data})=>{const h=(window as any).__h,selected=await h.pick("Import Image"),bytes=Uint8Array.from(atob(data),c=>c.charCodeAt(0));return selected==="ok"?h.give(new Blob([bytes],{type:"image/png"}),"pressure-source.png"):selected;},{data:png.toString("base64")});
 assert.match(String(fed),/^fed pressure-source\.png /);await gate.waitForImport(page,previous);
 const {row,panel}=await artifactLayer(page,"Imported Image");await row.press("Enter");await row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout});await panel.press("Enter");
 const initial=await gate.exportPixels(page);assert.deepEqual([initial.info.width,initial.info.height,initial.info.channels],[512,512,4]);
 const editor=surface.getByRole("application",{name:"Image editor",exact:true});await editor.focus();
 if(await surface.getAttribute("data-scene-utility")!=="paintBrush")await page.keyboard.press("b");
 await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({timeout});
 const slider=(name:string)=>page.getByRole("slider",{name,exact:true}).filter({visible:true}).first();
 const size=slider("Size");await size.waitFor({timeout});await size.press("Home");await size.and(page.locator('[aria-valuenow="1"]')).waitFor({timeout});
 for(let n=2;n<=12;n++){await size.press("ArrowRight");await size.and(page.locator('[aria-valuenow="'+n+'"]')).waitFor({timeout});}
 for(const name of ["Opacity","Hardness"]){const control=slider(name);await control.waitFor({timeout});await control.press("End");await control.and(page.locator('[aria-valuenow="1"]')).waitFor({timeout});}
 for(const [name,on] of [["Pressure sets size",true],["Pressure sets opacity",false]] as const){const toggle=page.getByRole("button",{name,exact:true}).filter({visible:true}).first();await toggle.waitFor({timeout});if((await toggle.getAttribute("aria-pressed")==="true")!==on)await toggle.click();await toggle.and(page.locator('[aria-pressed="'+on+'"]')).waitFor({timeout});}
 await editor.focus();const box=await editor.boundingBox();assert.ok(box);await page.mouse.move(box.x+box.width/2,box.y+box.height/2);
 const group=surface.locator('[data-brush-cursor]').locator("..");
 await page.waitForFunction(()=>{const g=document.querySelector('[data-surface-id$=":raster-composite"] [data-brush-cursor]')?.parentElement as unknown as SVGGraphicsElement|null;return !!g?.getAttribute("transform")&&!!g.getScreenCTM();},undefined,{timeout});
 const position=async(x:number,y:number)=>group.evaluate((node,p)=>{const matrix=(node as unknown as SVGGraphicsElement).getScreenCTM();if(!matrix)throw Error("No active layer transform");const at=new DOMPoint(p.x,p.y).matrixTransform(matrix);return{x:at.x,y:at.y};},{x,y});
 const samples=page.context().newCDPSession(page);const cdp=await samples;
 try{
  const histories:Buffer[]=[];
  for(const [index,pressure] of [0.5,1].entries()){
   const first=await position(4.5,8.5),last=await position(24.5,8.5);
   for(const at of [first,last])assert.ok(await editor.evaluate((node,p)=>node===document.elementFromPoint(p.x,p.y),at),"Pen point must reach the editor");
   const observed=await page.evaluateHandle(()=>{const hits:{type:string;pressure:number;kind:string;trusted:boolean;x:number;y:number}[]=[];const listener=(e:PointerEvent)=>{if(!["pointerdown","pointermove"].includes(e.type))return;const g=document.querySelector('[data-surface-id$=":raster-composite"] [data-brush-cursor]')?.parentElement as unknown as SVGGraphicsElement|null;const inverse=g?.getScreenCTM()?.inverse();if(!inverse)return;const p=new DOMPoint(e.clientX,e.clientY).matrixTransform(inverse);hits.push({type:e.type,pressure:e.pressure,kind:e.pointerType,trusted:e.isTrusted,x:p.x,y:p.y});};document.addEventListener("pointerdown",listener,true);document.addEventListener("pointermove",listener,true);return{hits,stop:()=>{document.removeEventListener("pointerdown",listener,true);document.removeEventListener("pointermove",listener,true);}};});
   const before=await keys();
   try{await cdp.send("Input.dispatchMouseEvent",{type:"mouseMoved",...first,pointerType:"pen",force:0});await cdp.send("Input.dispatchMouseEvent",{type:"mousePressed",...first,button:"left",buttons:1,clickCount:1,pointerType:"pen",force:pressure});await cdp.send("Input.dispatchMouseEvent",{type:"mouseMoved",...last,button:"left",buttons:1,pointerType:"pen",force:pressure});await cdp.send("Input.dispatchMouseEvent",{type:"mouseReleased",...last,button:"left",buttons:0,clickCount:1,pointerType:"pen",force:0});
    const hits=await observed.evaluate(value=>value.hits);for(const [kind,point] of [["pointerdown",[4.5,8.5]],["pointermove",[24.5,8.5]]] as const){const hit=hits.find(item=>item.type===kind&&item.kind==="pen"&&item.trusted&&Math.abs(item.pressure-pressure)<0.02&&Math.abs(item.x-point[0])<0.15&&Math.abs(item.y-point[1])<0.15);assert.ok(hit,"Expected trusted pen "+kind+" at exact pressure and image coordinate: "+JSON.stringify(hits));}}
   finally{await observed.evaluate(value=>value.stop());await observed.dispose();}
   await gate.waitForImport(page,before);
   const expected=expectations[index]!,deadline=Date.now()+timeout;let image:Pixels;
   for(;;){image=await gate.exportPixels(page);const left=(512-32)/2,top=(512-18)/2;const sample=(x:number,y:number)=>image.data[((Math.floor(top)+y)*512+left+x)*4+3]!;if([...expected].every(([key,alpha])=>{const [x,y]=key.split(",").map(Number);return sample(x!,y!)===alpha;}))break;assert.ok(Date.now()<deadline,"Pen pressure probes did not settle to independent expected alpha");await delay(250);}
   histories.push(image.data);
   await gate.menu(page,"Edit","Undo");let undo=await gate.exportPixels(page);while(!undo.data.equals(initial.data)&&Date.now()<deadline){await delay(250);undo=await gate.exportPixels(page)}assert.ok(undo.data.equals(initial.data),"Undo restores the initial canvas");
  }
  assert.notDeepEqual(histories[0],histories[1],"Half and full pressure must produce different strokes");
 }finally{await cdp.detach();}
}
