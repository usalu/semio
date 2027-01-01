/** 🖥️ Publishes large repeating IFC previews through bounded device-pixel tile surfaces. */
import {prepareGpuFacePass,type GpuFace,type GpuFacePass} from "./viewport-face-plan.ts";
import {createGpuFaceRenderer} from "./viewport-webgl-raster.ts";
import {rasterizeCpuFacePass} from "./viewport-software-raster.ts";
import {paintRepeatPreview} from "./viewport-repeat-preview.ts";
import {makeViewportTiles,prepareViewportTilePlans,type ViewportTile} from "./viewport-tiles.ts";

type Frame=Readonly<{pixelRatio:number;selected:string;wireframe?:boolean;surfaceEdges?:boolean}>;
type PickIndex={add:(index:number,triangle:[[number,number,number],[number,number,number],[number,number,number]])=>void};
type Device=NonNullable<ReturnType<typeof createGpuFaceRenderer>>;
type Tile={tile:ViewportTile;pass:GpuFacePass<HTMLCanvasElement>};
const working=new WeakMap<Document,HTMLCanvasElement>();
const devices=new WeakMap<Document,{canvas:HTMLCanvasElement;device:Device}|null>();
const rgbaCap=16_777_216;

function deviceFor(document:Document){
 let target=devices.get(document);
 if(target!==undefined)return target;
 const canvas=document.createElement("canvas"),device=createGpuFaceRenderer(canvas);
 target=device?{canvas,device}:null;
 devices.set(document,target);
 if(target){
  const entry=target;
  canvas.addEventListener("webglcontextlost",event=>{
   event.preventDefault();entry.device.dispose();
   if(devices.get(document)===entry)devices.set(document,null);
  },{once:true});
  canvas.addEventListener("webglcontextrestored",()=>{if(devices.get(document)===null)devices.delete(document);},{once:true});
 }
 return target;
}

function* paintGpu(context:CanvasRenderingContext2D,tiles:readonly Tile[],target:{canvas:HTMLCanvasElement;device:Device}):Generator<number,boolean>{
 for(const [index,{tile,pass}] of tiles.entries()){
  if(!pass.commands.length)continue;
  const job=target.device.paint(pass,tile.width,tile.height);
  let progress=job.next();
  try{
   while(!progress.done){yield (index+progress.value)/tiles.length;progress=job.next();}
   if(!progress.value)return false;
  }finally{if(!progress.done)job.return(false);}
  try{context.drawImage(target.canvas,tile.left,tile.top);}
  catch{return false;}
  yield (index+1)/tiles.length;
 }
 return true;
}

function* paintCpu(context:CanvasRenderingContext2D,tiles:readonly Tile[]):Generator<number,boolean>{
 const cached=new Map<HTMLCanvasElement,Uint8ClampedArray>();
 let held=0;
 const read=(image:HTMLCanvasElement)=>{
  const prior=cached.get(image);
  if(prior)return prior;
  const bytes=4*image.width*image.height;
  if(bytes+held>rgbaCap)return;
  try{
   const pixels=image.getContext("2d")?.getImageData(0,0,image.width,image.height).data;
   if(pixels){cached.set(image,pixels);held+=pixels.length;}
   return pixels;
  }catch{return;}
 };
 for(const [index,{tile,pass}] of tiles.entries()){
  if(!pass.commands.length)continue;
  const job=rasterizeCpuFacePass(pass,tile.width,tile.height,read);
  let progress=job.next();
  try{
   while(!progress.done){
    const value=progress.value,amount=value.total?value.completed/value.total:1;
    yield (index+(value.phase==="bin"?.1*amount:.1+.9*amount))/tiles.length;
    progress=job.next();
   }
   if(!progress.value)return false;
   const pixels=context.createImageData(tile.width,tile.height);
   pixels.data.set(progress.value);
   context.putImageData(pixels,tile.left,tile.top);
  }catch{return false;}
  finally{if(!progress.done)job.return(undefined);}
  yield (index+1)/tiles.length;
 }
 return true;
}

/** 🎨 Composes every tile before publishing a single completed preview and its pick targets. */
export function* paintTiledRepeatPreview(context:CanvasRenderingContext2D,faces:readonly GpuFace<HTMLCanvasElement>[],frame:Frame,pick?:PickIndex):Generator<number,boolean>{
 const destination=context.canvas,{width,height,ownerDocument:document}=destination;
 if(width*height<=2_097_152)return yield* paintRepeatPreview(context,faces,frame,pick);
 if(frame.wireframe||faces.length>65_536||!faces.some(face=>face.texture?.mixed||face.texture?.repeatBoth)||
    context.globalCompositeOperation!=="source-over"||!context.getTransform().isIdentity)return false;
 const tiles=makeViewportTiles(width,height);
 if(!document||!tiles)return false;
 const prepare=prepareGpuFacePass(faces,{...frame,miterLimit:context.miterLimit});
 let plan=prepare.next();
 try{
  while(!plan.done){yield (2+.12*plan.value.completed/plan.value.total)/3;plan=prepare.next();}
 }finally{if(!plan.done)prepare.return(undefined);}
 if(!plan.value)return false;
 const partition=prepareViewportTilePlans(plan.value,tiles);
 let batches=partition.next();
 try{
  while(!batches.done){yield (2.12+.08*batches.value)/3;batches=partition.next();}
 }finally{if(!batches.done)partition.return(undefined);}
 if(!batches.value||destination.width!==width||destination.height!==height)return false;
 const buffer=working.get(document)??document.createElement("canvas");
 working.set(document,buffer);
 if(buffer.width!==width)buffer.width=width;
 if(buffer.height!==height)buffer.height=height;
 const target=buffer.getContext("2d");
 if(!target)return false;
 target.clearRect(0,0,width,height);
 const gpu=deviceFor(document);
 let finished=false,last=2.2/3;
 for(const method of gpu?["gpu","cpu"] as const:["cpu"] as const){
  const job=method==="gpu"?paintGpu(target,batches.value,gpu!):paintCpu(target,batches.value);
  let step=job.next();
  try{
   while(!step.done){last=Math.max(last,(2.2+.8*step.value)/3);yield last;step=job.next();}
   finished=step.value;
  }finally{if(!step.done)job.return(false);}
  if(finished)break;
  target.clearRect(0,0,width,height);
 }
 if(!finished||destination.width!==width||destination.height!==height)return false;
 context.save();
 try{context.globalAlpha=1;context.drawImage(buffer,0,0);}
 catch{return false;}
 finally{context.restore();}
 if(pick)for(const {faceIndex,points:[a,b,c]} of plan.value.picks)pick.add(faceIndex,[[...a],[...b],[...c]]);
 context.globalAlpha=1;
 return true;
}
