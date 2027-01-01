/** 🖥️ Publishes a bounded software texture frame when native WebGL is unavailable. */
import {prepareGpuFacePass,type GpuFace} from "./viewport-face-plan.ts";
import {paintMixedGpuPreview} from "./viewport-webgl-preview.ts";
import {rasterizeCpuFacePass} from "./viewport-software-raster.ts";

type Frame=Readonly<{pixelRatio:number;selected:string;wireframe?:boolean;surfaceEdges?:boolean}>;
type PickIndex={add:(index:number,triangle:[[number,number,number],[number,number,number],[number,number,number]])=>void};
const output=new WeakMap<Document,HTMLCanvasElement>();

function texturePixels(canvas:HTMLCanvasElement):Uint8ClampedArray|undefined{
 try{return canvas.getContext("2d")?.getImageData(0,0,canvas.width,canvas.height).data;}
 catch{return;}
}

/** 🎨 Preserves depth order and picks while replacing Canvas pattern interpolation with nearest texels. */
export function* paintRepeatCpuPreview(context:CanvasRenderingContext2D,faces:readonly GpuFace<HTMLCanvasElement>[],frame:Frame,pick?:PickIndex):Generator<number,boolean>{
 if(frame.wireframe||faces.length>65_536||!faces.some(face=>face.texture?.mixed||face.texture?.repeatBoth)||
    context.globalCompositeOperation!=="source-over"||!context.getTransform().isIdentity)return false;
 const destination=context.canvas,document=destination.ownerDocument,{width,height}=destination;
 if(!document||width*height>2_097_152)return false;
 const preparing=prepareGpuFacePass(faces,{...frame,miterLimit:context.miterLimit,maxTextureDimension:1_048_576});
 let plan=preparing.next();
 try{
  while(!plan.done){
   yield (2+.15*plan.value.completed/plan.value.total)/3;
   plan=preparing.next();
  }
 }finally{if(!plan.done)preparing.return(undefined);}
 if(!plan.value||destination.width!==width||destination.height!==height)return false;
 const frameIterator=rasterizeCpuFacePass(plan.value,width,height,texturePixels);
 let raster=frameIterator.next();
 try{
  while(!raster.done){
   const ratio=raster.value.total>0?raster.value.completed/raster.value.total:1;
   yield (raster.value.phase==="bin"?2.15+.1*ratio:2.25+.75*ratio)/3;
   raster=frameIterator.next();
  }
 }finally{if(!raster.done)frameIterator.return(undefined);}
 if(!raster.value||destination.width!==width||destination.height!==height)return false;
 const canvas=output.get(document)??document.createElement("canvas");
 output.set(document,canvas);
 if(canvas.width!==width)canvas.width=width;
 if(canvas.height!==height)canvas.height=height;
 const target=canvas.getContext("2d");
 if(!target)return false;
 try{
  const image=target.createImageData(width,height);
  image.data.set(raster.value);
  target.putImageData(image,0,0);
 }catch{return false;}
 context.save();
 try{
  context.globalAlpha=1;
  context.drawImage(canvas,0,0);
 }catch{return false;}
 finally{context.restore();}
 if(pick)for(const {faceIndex,points:[a,b,c]} of plan.value.picks)pick.add(faceIndex,[[...a],[...b],[...c]]);
 context.globalAlpha=1;
 return true;
}

/** 🖥️ Retains monotonic frame progress while changing from GPU to bounded software. */
export function* paintRepeatPreview(context:CanvasRenderingContext2D,faces:readonly GpuFace<HTMLCanvasElement>[],frame:Frame,pick?:PickIndex):Generator<number,boolean>{
 let progress=2/3;
 for(const paint of [paintMixedGpuPreview,paintRepeatCpuPreview]){
  const work=paint(context,faces,frame,pick);
  let step=work.next();
  try{
   while(!step.done){
    progress=Math.max(progress,step.value);
    yield progress;
    step=work.next();
   }
   if(step.value)return true;
  }finally{if(!step.done)work.return(false);}
 }
 return false;
}
