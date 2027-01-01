/** 🖥️ Publishes one complete GPU face pass through the native viewport canvas. */
import {prepareGpuFacePass,type GpuFace} from "./ifc-mixed-gpu-face-plan.ts";
import {createGpuFaceRenderer} from "./ifc-mixed-gpu-frame.ts";

type Frame=Readonly<{pixelRatio:number;selected:string;wireframe?:boolean;surfaceEdges?:boolean}>;
type PickIndex={add:(index:number,triangle:[[number,number,number],[number,number,number],[number,number,number]])=>void};
type Device=NonNullable<ReturnType<typeof createGpuFaceRenderer>>;
const active=new WeakMap<Document,{canvas:HTMLCanvasElement;device:Device}|null>();

/** 🎨 Uses the accelerated path for frames containing an admitted repeating texture. */
export function* paintMixedGpuPreview(context:CanvasRenderingContext2D,faces:readonly GpuFace<HTMLCanvasElement>[],frame:Frame,pick?:PickIndex):Generator<number,boolean>{
 if(frame.wireframe||faces.length>65_536||!faces.some(face=>face.texture?.mixed||face.texture?.repeatBoth)||
    context.globalCompositeOperation!=="source-over"||!context.getTransform().isIdentity)return false;
 const destination=context.canvas,document=destination.ownerDocument,{width,height}=destination;
 if(!document||4*width*height>8_388_608)return false;
 let target=active.get(document);
 if(target===undefined){
  const canvas=document.createElement("canvas"),device=createGpuFaceRenderer(canvas);
  target=device?{canvas,device}:null;
  active.set(document,target);
  if(target){
   const entry=target;
   canvas.addEventListener("webglcontextlost",event=>{
    event.preventDefault();
    entry.device.dispose();
    if(active.get(document)===entry)active.set(document,null);
   },{once:true});
   canvas.addEventListener("webglcontextrestored",()=>{
    if(active.get(document)===null)active.delete(document);
   },{once:true});
  }
 }
 if(!target)return false;
 const prepared=prepareGpuFacePass(faces,{...frame,miterLimit:context.miterLimit});
 let plan=prepared.next();
 while(!plan.done){
  yield (2+.25*plan.value.completed/plan.value.total)/3;
  plan=prepared.next();
 }
 if(!plan.value||destination.width!==width||destination.height!==height)return false;
 const pass=target.device.paint(plan.value,width,height);
 let finished=false;
 try{
  let step=pass.next();
  while(!step.done){
   yield (2+.25+.75*step.value)/3;
   step=pass.next();
  }
  finished=step.value;
 }finally{if(!finished)pass.return(false);}
 if(!finished||destination.width!==width||destination.height!==height)return false;
 context.save();
 try{
  context.globalAlpha=1;
  context.drawImage(target.canvas,0,0);
 }catch{return false;}finally{context.restore();}
 if(pick)for(const {faceIndex,points:[a,b,c]} of plan.value.picks)pick.add(faceIndex,[[...a],[...b],[...c]]);
 context.globalAlpha=1;
 return true;
}
