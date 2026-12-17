/** 🖼️ Exercise the staged frame through the real Canvas session. */
import { JsonLayersCanvasSession, SplitFramePrototype } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { parseCanvas2dGumballMeta } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🧭️gumball/🟦️.tsx";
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
 let localText=JSON.stringify([{id:"circle",kind:"circle",x:2,y:2,width:6,height:6}]);
 const preview=new Session(()=>localText,{x:20,y:14,zoom:1},()=>{},()=>{});await preview.attachCanvas(canvas,40,28,1);
 preview.previewPick(5,5);const supported=preview.pending?.shapes.length??0;
 localText=JSON.stringify([{id:"circle",kind:"circle",x:2,y:2,width:6,height:6},{id:"path",segments:[{kind:"move",to:[1,1]}]}]);preview.previewPick(5,5);const mixed=preview.pending===null;
 localText=JSON.stringify([{id:"circle",kind:"circle",x:2,y:2,width:6,height:6,transform:[1,0,0,1,8,0]}]);preview.previewPick(5,5);const transformed=preview.pending===null;
 let paints=0;gesture.renderFrame=()=>{paints++;};gesture.frame.request();gesture.frame.request();gesture.frame.request();await new Promise(resolve=>setTimeout(resolve,60));
 const metaParser=new SplitFramePrototype();const leading=[{id:"meta:utility",role:"meta",utility:"selectDirect"},{id:"meta:gumball",role:"meta",gumball:{active:true}}];
 const metaFrame={kind:"canvas-frame-v1",baseHash:hash,leading,patches:[],trailing:[]};
 const ready=metaParser.prepare(text,hash,JSON.stringify(metaFrame));const metaJson=JSON.stringify(ready?.meta);const gumball=!!parseCanvas2dGumballMeta(metaJson);const utility=JSON.parse(metaJson).find((v:any)=>v.role==="meta")?.utility;
 const staleMeta=metaParser.prepare(text,hash,JSON.stringify({...metaFrame,baseHash:"0000000000000000"}))===undefined;
 const noFrame=JSON.stringify([{id:"legacy",role:"meta",utility:"pan"}]);const fallback=JSON.parse(noFrame).find((v:any)=>v.role==="meta")?.utility;
 for(let i=0;i<20;i++)metaParser.prepare(text,hash,JSON.stringify({...metaFrame,trailing:[{id:`overlay:${i}` }]}));
 const baseSegment=JSON.parse(text)[0].segments[1];const edit=(index:number,segment:any)=>({index,segment});
 const sparseFrame={kind:"canvas-frame-v1",baseHash:hash,leading:[],patches:[{id:"red",transform:[1,0,0,1,8,0],segmentEdits:[edit(2,{kind:"line",to:[24,20],extra:"allowed"}),edit(1,{kind:"line",to:[24,4]})]}],trailing:[]};
 frame={baseHash:hash,overlayText:JSON.stringify(sparseFrame)};session.renderFrame();const sparsePixel=Array.from(canvas.getContext("2d")!.getImageData(28,8,1,1).data);const sparseLayers=session.readCurrentLayers();
 const replacements=[[-1,{kind:"line",to:[24,4]}],[1.5,{kind:"line",to:[24,4]}],[999,{kind:"line",to:[24,4]}],[1,{kind:"move",to:[24,4]}],[1,{kind:"line",to:[null,4]}]];
 const bad=replacements.map(([index,segment])=>({...sparseFrame,patches:[{id:"red",segmentEdits:[edit(2,{kind:"line",to:[24,20]}),edit(index as number,segment)]}]}));
 bad.push({...sparseFrame,patches:[{id:"red",segmentEdits:[edit(1,{kind:"line",to:[24,4]}),edit(1,{kind:"line",to:[25,4]})]}]});
 bad.push({...sparseFrame,patches:[{id:"red",segments:[],segmentEdits:[]}]});
 bad.push({...sparseFrame,patches:[{id:"absent",segmentEdits:[]}]});
 const invalid=bad.map(value=>{frame={baseHash:hash,overlayText:JSON.stringify(value)};const l=session.readCurrentLayers();return JSON.stringify(l[0].segments[1])===JSON.stringify(baseSegment);});
 frame={baseHash:hash,overlayText:JSON.stringify({...sparseFrame,baseHash:"0000000000000000"})};const staleSparse=JSON.stringify(session.readCurrentLayers()[0].segments[1])===JSON.stringify(baseSegment);
 const neutralParser=new SplitFramePrototype();
 const neutral=f.sparseCases.cases.map((c:any)=>{
   const base=c.baseChange ? JSON.stringify([...JSON.parse(text),{id:c.baseChange==="duplicate"?"blue":""}]) : text;
   const digest=base===text ? hash : windowResourceTextDigest([base]);
   const accepted=!!neutralParser.prepare(base,digest,JSON.stringify({...sparseFrame,baseHash:digest,patches:[c.patch]}));
   return {name:c.name,accepted};
 });
 let cacheControls=false;
 if (f.sharedParser) {
   const shared=new SplitFramePrototype();
   const wire=JSON.stringify(sparseFrame);
   const one=shared.prepare(text,hash,wire);
   const reused=shared.prepare(text,hash,wire)===one;
   const badWire=JSON.stringify(bad[0]);
   const parse=JSON.parse;
   let invalidParses=0;
   JSON.parse=(value:string,reviver?:Parameters<typeof parse>[1]) => {
     if (value===badWire) invalidParses++;
     return parse(value,reviver);
   };
   let rejected=false;
   try {
     rejected=shared.prepare(text,hash,badWire)===undefined && shared.prepare(text,hash,badWire)===undefined;
   } finally { JSON.parse=parse; }
   const newerText=text+" ";
   const newerHash=windowResourceTextDigest([newerText]);
   const newer=shared.prepare(newerText,newerHash,JSON.stringify({...sparseFrame,baseHash:newerHash}));
   cacheControls=!!one && reused && rejected && invalidParses===1 && !!newer && newer!==one &&
     shared.baseParses===2 && shared.prepare(newerText,newerHash,wire)===undefined;
 }
 return {cacheControls,neutral,sparsePixel,sparseEnd:sparseLayers[0].segments[1].to,sparseTransform:sparseLayers[0].transform,baseUnchanged:JSON.stringify(session.splitFrame.base.layers[0].segments[1])===JSON.stringify(baseSegment),invalid,staleSparse,gumball,utility,staleMeta,fallback,metaParses:metaParser.baseParses,supported,mixed,transformed,complete,cancelled,afterCancel,click,paints,before,moved,ordinary,stale,cancel,ids:movedLayers.map((l:any)=>l.id),transform:movedLayers[0].transform,baseParses:session.splitFrame.baseParses,firstBaseParses};
};
