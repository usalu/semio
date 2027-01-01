/** 🖼️ Reuses mixed repeat and clamp patterns for an owned texture and canvas context. */
import {mixedRepeatBands,type MixedRepeatAxis,type TextureBand,type TextureBox} from "./ifc-texture-mixed-repeat-proof.ts";

type Edge=TextureBand["edge"];

/** 🧩 Prepares lazy pattern reuse while preserving the original affine UV and triangle clip. */
export function createMixedRepeatPainter(context:CanvasRenderingContext2D,image:HTMLCanvasElement,axis:MixedRepeatAxis){
 const {width,height}=image;
 const patterns=new Map<Edge,CanvasPattern>();
 function patternFor(edge:Edge):CanvasPattern|undefined{
  const cached=patterns.get(edge);
  if(cached)return cached;
  let tile=image;
  if(edge!=="body"){
   tile=context.canvas.ownerDocument.createElement("canvas");
   tile.width=axis==="s"?width:1;
   tile.height=axis==="s"?1:height;
   const source=tile.getContext("2d");
   if(!source)return;
   const x=axis==="t"&&edge==="last"?width-1:0;
   const y=axis==="s"&&edge==="last"?height-1:0;
   source.drawImage(image,x,y,tile.width,tile.height,0,0,tile.width,tile.height);
  }
  const made=context.createPattern(tile,edge==="body"?(axis==="s"?"repeat-x":"repeat-y"):"repeat");
  if(made){patterns.set(edge,made);return made;}
 }
 return (box:TextureBox):boolean=>{
  if(image.width!==width||image.height!==height)return false;
  let bands:TextureBand[];
  try{bands=mixedRepeatBands(axis,box,width,height);}catch{return false;}
  const ready=bands.map(band=>({band,pattern:patternFor(band.edge)}));
  if(ready.some(row=>!row.pattern))return false;
  context.save();
  try{
   context.imageSmoothingEnabled=false;
   for(const {band,pattern} of ready){
    context.fillStyle=pattern!;
    context.fillRect(band.x,band.y,band.width,band.height);
   }
  }finally{context.restore();}
  return true;
 };
}
