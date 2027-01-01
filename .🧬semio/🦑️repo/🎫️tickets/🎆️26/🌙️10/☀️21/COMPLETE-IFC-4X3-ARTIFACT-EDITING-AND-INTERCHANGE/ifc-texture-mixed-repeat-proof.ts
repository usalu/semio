/** 🖼️ Experimental bounded Canvas compositor for one repeating texture axis. */
export type MixedRepeatAxis="s"|"t";
export interface TextureBox { minU:number;maxU:number;minV:number;maxV:number }
export interface TextureBand {x:number;y:number;width:number;height:number;edge:"first"|"body"|"last"}

/** 📐 Splits an unwrapped UV bounding box into clamp edge strips and the image body. */
export function mixedRepeatBands(axis:MixedRepeatAxis,box:TextureBox,width:number,height:number):TextureBand[]{
 const values=[box.minU,box.maxU,box.minV,box.maxV,width,height];
 if(!values.every(Number.isFinite)||!Number.isSafeInteger(width)||!Number.isSafeInteger(height)||width<1||height<1||width>4096||height>4096||width*height>1048576||box.minU>=box.maxU||box.minV>=box.maxV||box.minU< -64*width||box.maxU>64*width||box.minV< -64*height||box.maxV>64*height)throw Error("ifc.texture.mixed-bounds");
 const low=axis==="s"?box.minV:box.minU,high=axis==="s"?box.maxV:box.maxU,limit=axis==="s"?height:width;
 const parts:[number,number,TextureBand["edge"]][]=[[low,Math.min(high,0),"first"],[Math.max(low,0),Math.min(high,limit),"body"],[Math.max(low,limit),high,"last"]];
 return parts.filter(([a,b])=>b>a).map(([a,b,edge])=>axis==="s"?{x:box.minU,y:a,width:box.maxU-box.minU,height:b-a,edge}:{x:a,y:box.minV,width:b-a,height:box.maxV-box.minV,edge});
}

/** 🎨 Paints in already-affine UV pixel coordinates inside the caller-owned triangle clip. */
export function paintMixedRepeat(context:CanvasRenderingContext2D,image:HTMLCanvasElement,axis:MixedRepeatAxis,box:TextureBox):boolean{
 const w=image.width,h=image.height,bands=mixedRepeatBands(axis,box,w,h),doc=context.canvas.ownerDocument;
 const patternFor=(edge:TextureBand["edge"])=>{
  let imagePart=image;
  if(edge!=="body"){
   imagePart=doc.createElement("canvas");imagePart.width=axis==="s"?w:1;imagePart.height=axis==="s"?1:h;
   const c=imagePart.getContext("2d");if(!c)return;
   if(axis==="s")c.drawImage(image,0,edge==="first"?0:h-1,w,1,0,0,w,1);
   else c.drawImage(image,edge==="first"?0:w-1,0,1,h,0,0,1,h);
  }
  return context.createPattern(imagePart,axis==="s"?"repeat-x":"repeat-y")??undefined;
 };
 const prepared=bands.map(band=>({band,pattern:patternFor(band.edge)}));if(prepared.some(row=>!row.pattern))return false;
 context.save();context.imageSmoothingEnabled=false;
 try{
  for(const {band,pattern} of prepared){
   if(band.edge!=="body")pattern!.setTransform(axis==="s"?new DOMMatrix([1,0,0,band.height,0,band.y]):new DOMMatrix([band.width,0,0,1,band.x,0]));
   context.fillStyle=pattern!;context.fillRect(band.x,band.y,band.width,band.height);
  }
 }finally{context.restore()}
 return true;
}
