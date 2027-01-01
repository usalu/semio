/** 🖼️ Bounds clamped texture bands for one repeating texture axis. */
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
