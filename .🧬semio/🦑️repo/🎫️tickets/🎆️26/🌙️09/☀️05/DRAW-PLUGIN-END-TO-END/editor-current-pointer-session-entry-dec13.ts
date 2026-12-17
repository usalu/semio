/** 🖼️ Exercise the staged frame through the real Canvas session. */
import { JsonLayersCanvasSession } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
(window as any).probeFrameSession=async(f:any)=>{
 const node=(l:any)=>{const [x,y,w,h]=l.rect;return {id:l.id,groups:l.group.map((id:string)=>({id,opacity:1,blendMode:"normal"})),segments:[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}],fill:{kind:"solid",color:l.rgba.map((n:number)=>n/255)}};};
 const text=JSON.stringify(f.layers.map(node)),hash=windowResourceTextDigest([text]);let frame:any;
 const canvas=document.createElement("canvas");[canvas.width,canvas.height]=f.size;document.body.appendChild(canvas);
 const Session=JsonLayersCanvasSession as any;const session=new Session(()=>text,{x:20,y:14,zoom:1},()=>{},undefined,undefined,undefined,undefined,()=>"[]",()=>frame);
 await session.attachCanvas(canvas,40,28,1);
 const pixels=()=>[...f.checks.transformed.map((c:any)=>Array.from(canvas.getContext("2d")!.getImageData(c.point[0],c.point[1],1,1).data))];
 const before=pixels();
 frame={baseHash:hash,overlayText:JSON.stringify({kind:"canvas-frame-v1",baseHash:hash,leading:[],patches:[{id:"red",transform:[1,0,0,1,8,0]}],trailing:[node(f.overlay)]})};
 session.renderFrame();const moved=pixels(),movedLayers=session.readCurrentLayers();
 const firstBaseParses=session.splitFrame.baseParses;
 frame={baseHash:hash,overlayText:JSON.stringify([node(f.overlay)])};session.renderFrame();const ordinary=pixels();
 frame={baseHash:hash,overlayText:JSON.stringify({kind:"canvas-frame-v1",baseHash:"0000000000000000",leading:[],patches:[],trailing:[]})};session.renderFrame();const stale=pixels();
 frame=undefined;session.renderFrame();const cancel=pixels();
 const events:any[]=[];const gesture=new Session(()=>text,{x:20,y:14,zoom:1},()=>{},(action:string,args:any)=>{events.push({action,args});});
 await gesture.attachCanvas(canvas,40,28,1);gesture.localDrag="rectangle";gesture.releaseAfterMove=true;
 gesture.pointerDown(5,5,0,false);gesture.pointerMove(10,8);gesture.pointerMove(14,9);gesture.pointerUp(14,9);
 await new Promise(resolve=>setTimeout(resolve,80));const complete=events.splice(0);
 gesture.pointerDown(4,4,0,false);gesture.pointerMove(9,8);gesture.pointerCancel();await new Promise(resolve=>setTimeout(resolve,80));const cancelled=events.splice(0);
 gesture.pointerMove(12,9);gesture.pointerUp(12,9);await new Promise(resolve=>setTimeout(resolve,30));const afterCancel=events.splice(0);
 gesture.pointerDown(6,6,0,false);gesture.pointerUp(6,6);await new Promise(resolve=>setTimeout(resolve,80));const click=events.splice(0);
 let paints=0;gesture.renderFrame=()=>{paints++;};gesture.frame.request();gesture.frame.request();gesture.frame.request();await new Promise(resolve=>setTimeout(resolve,60));
 return {complete,cancelled,afterCancel,click,paints,before,moved,ordinary,stale,cancel,ids:movedLayers.map((l:any)=>l.id),transform:movedLayers[0].transform,baseParses:session.splitFrame.baseParses,firstBaseParses};
};
