/** 🖱️ Exercise the staged WGPU DOM listener with synthetic PointerEvents. */
import { wireInput } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts";
(window as any).wgpuPointerProbe=()=>{
 const root=document.createElement("div"),canvas=document.createElement("canvas");root.append(canvas);document.body.append(root);
 canvas.setPointerCapture=()=>{};const seen:any[]=[];
 const transport:any={observeUiTurn:()=>{},enqueueReplaceable:(e:any)=>seen.push(e),enqueueLossless:(e:any)=>seen.push(e),setHostPageHidden:()=>{},setHostWindowBlur:()=>{}};
 const cleanup=wireInput(root,canvas,transport);
 const send=(type:string,id:number,buttons=1,pointerType="mouse")=>canvas.dispatchEvent(new PointerEvent(type,{bubbles:true,pointerId:id,pointerType,buttons,clientX:12,clientY:9}));
 const take=()=>seen.splice(0).map(e=>[e.kind,e.pointerId]);
 send("pointerdown",1);send("pointerup",1,0);send("lostpointercapture",1,0);const normal=take();
 send("pointerdown",2);send("lostpointercapture",2,0);send("pointercancel",2,0);send("pointerleave",2,0);const lost=take();
 send("pointerdown",3);send("pointercancel",3,0);send("lostpointercapture",3,0);send("pointerleave",3,0);const cancelled=take();
 send("pointerdown",4);send("pointerleave",4);send("lostpointercapture",4,0);send("pointercancel",4,0);const left=take();
 send("pointerdown",5);send("pointerdown",6);send("lostpointercapture",5,0);send("pointerup",6,0);const concurrent=take();
 send("pointermove",3,0);send("pointerleave",3,0);const hover=take();
 send("pointerdown",8,1,"touch");send("pointermove",8,1,"touch");send("pointercancel",8,0,"touch");send("pointermove",8,1,"touch");send("lostpointercapture",8,0,"touch");send("pointerup",8,0,"touch");const touch=take();
 send("pointerdown",3);send("pointerup",3,0);const reused=take();
 for(let id=100;id<200;id++){send("pointerdown",id,1,"touch");send("pointercancel",id,0,"touch");send("pointermove",id,1,"touch");}const touchBatch=take();
 cleanup();send("pointerdown",7);const after=take();root.remove();
 return {normal,lost,cancelled,left,concurrent,hover,touch,reused,touchBatchCount:touchBatch.length,touchBatchEnds:touchBatch.filter(([kind]:any)=>kind==="pointer-cancel").length,after};
};
