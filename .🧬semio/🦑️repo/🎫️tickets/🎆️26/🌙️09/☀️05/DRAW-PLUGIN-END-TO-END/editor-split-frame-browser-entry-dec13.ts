/** 🎯️ Validate staged sparse frames against the real Canvas painter. */
import { SplitFramePrototype } from "./editor-split-frame-prototype-dec13.ts";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { drawSceneNode, paintCompositedLayers } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";
(window as any).splitFrameProbe=(f:any)=>{
 const node=(l:any)=>{const [x,y,w,h]=l.rect;return {id:l.id,groups:l.group.map((id:string)=>({id,opacity:1,blendMode:"normal"})),segments:[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}],fill:{kind:"solid",color:l.rgba.map((n:number)=>n/255)}};};
 const text=JSON.stringify(f.layers.map(node)),hash=windowResourceTextDigest([text]),p=new SplitFramePrototype();
 const frame={kind:"canvas-frame-v1",baseHash:hash,leading:[],patches:[{id:"red",transform:[1,0,0,1,8,0]}],trailing:[node(f.overlay)]};
 const prepared=p.prepare(text,hash,JSON.stringify(frame)); if(!prepared) throw Error("valid frame refused");
 const canvas=document.createElement("canvas");[canvas.width,canvas.height]=f.size;const ctx=canvas.getContext("2d")!;const surfaces:CanvasRenderingContext2D[]=[];
 const layers=Array.from(prepared.layers());
 paintCompositedLayers(ctx,layers,(c,l)=>drawSceneNode(c,l as any,new Map()),(depth,w,h)=>{if(!surfaces[depth]){const e=document.createElement("canvas");e.width=w;e.height=h;surfaces[depth]=e.getContext("2d")!;}return surfaces[depth]!;});
 const pixels=f.checks.transformed.map((c:any)=>Array.from(ctx.getImageData(c.point[0],c.point[1],1,1).data));
 const rejects=[{...frame,baseHash:"0000000000000000"},{...frame,patches:[...frame.patches,...frame.patches]},{...frame,patches:[{id:"absent",transform:[1,0,0,1,0,0]}]},{...frame,patches:[{id:"red",transform:[1,0]}]},{...frame,patches:[{id:"red",segments:[{kind:"bogus"}]}]}].map(x=>p.prepare(text,hash,JSON.stringify(x))===undefined);
 for(let i=0;i<100;i++)if(!p.prepare(text,hash,JSON.stringify({...frame,trailing:[]})))throw Error("repeat failed");
 const append=p.prepare(text,hash,JSON.stringify([node(f.overlay)]));
 const mismatch=p.prepare(text,"0000000000000000",JSON.stringify(frame))===undefined;
 return {pixels,rejects,baseParses:p.baseParses,appendCount:append ? Array.from(append.layers()).length : -1,mismatch,hash,groups:layers.slice(0,2).map((l:any)=>[l.id,l.groups.map((g:any)=>g.id)])};
};
