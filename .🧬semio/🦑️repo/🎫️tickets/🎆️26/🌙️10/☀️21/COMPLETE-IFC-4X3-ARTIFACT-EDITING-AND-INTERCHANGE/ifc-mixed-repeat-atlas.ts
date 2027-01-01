/** 🖼️ Builds a single seamless Canvas pattern from mixed repeat and clamp coordinates. */
import {mixedRepeatBands,type MixedRepeatAxis,type TextureBox} from "./ifc-texture-mixed-repeat-proof.ts";

export type MixedRepeatAtlas=Readonly<{axis:MixedRepeatAxis;width:number;height:number;offsetU:number;offsetV:number;rgba:Uint8Array}>;
type Control=Readonly<{signal?:AbortSignal;maxTexels?:number;rows?:number}>;
type Progress=Readonly<{completed:number;total:number}>;
const maxDimension=4096,cap=1_048_576;
const edge=(value:number,size:number)=>Math.max(0,Math.min(size-1,value));

/** 📐 Fills the clamped axis as real edge pixels and leaves the repeating period unchanged. */
export function* buildMixedRepeatAtlas(axis:MixedRepeatAxis,box:TextureBox,sourceWidth:number,sourceHeight:number,source:Uint8Array,
 {signal,maxTexels=cap,rows=16}:Control={}):Generator<Progress,MixedRepeatAtlas|undefined>{
 signal?.throwIfAborted();
 if(axis!=="s"&&axis!=="t")throw new RangeError("Mixed texture repeat axis");
 mixedRepeatBands(axis,box,sourceWidth,sourceHeight);
 if(source.length!==sourceWidth*sourceHeight*4||!Number.isSafeInteger(maxTexels)||maxTexels<0||maxTexels>cap||
    !Number.isSafeInteger(rows)||rows<1||rows>128)throw new RangeError("Mixed texture atlas grant");
 const pad=(min:number,max:number,size:number):[number,number]=>{
  const offset=Math.min(0,Math.floor(min)-1),end=Math.max(size,Math.ceil(max)+1);
  return [offset,end-offset];
 };
 const [offsetU,width]=axis==="t"?pad(box.minU,box.maxU,sourceWidth):[0,sourceWidth];
 const [offsetV,height]=axis==="s"?pad(box.minV,box.maxV,sourceHeight):[0,sourceHeight];
 if(width>maxDimension||height>maxDimension||width*height>maxTexels)return;
 const input=source.slice(),rgba=new Uint8Array(width*height*4),stride=sourceWidth*4;
 for(let y=0;y<height;y++){
  signal?.throwIfAborted();
  const from=edge(y+offsetV,sourceHeight)*stride,start=y*width*4;
  if(axis==="s")rgba.set(input.subarray(from,from+stride),start);
  else{
   const first=-offsetU,tail=first+sourceWidth;
   rgba.set(input.subarray(from,from+stride),start+first*4);
   const low=input.subarray(from,from+4),high=input.subarray(from+stride-4,from+stride);
   for(let x=0;x<first;x++)rgba.set(low,start+x*4);
   for(let x=tail;x<width;x++)rgba.set(high,start+x*4);
  }
  if((y+1)%rows===0||y+1===height)yield {completed:y+1,total:height};
 }
 signal?.throwIfAborted();
 return {axis,width,height,offsetU,offsetV,rgba};
}

export type MixedAtlasPattern=Readonly<{axis:MixedRepeatAxis;offsetU:number;offsetV:number;image:HTMLCanvasElement}>;
const repeats=new WeakMap<MixedAtlasPattern,WeakMap<CanvasRenderingContext2D,CanvasPattern>>();

/** 🧱 Paints one exact padded tile inside the caller’s existing clip and affine transform. */
export function paintMixedRepeatAtlas(context:CanvasRenderingContext2D,atlas:MixedAtlasPattern,box:TextureBox):boolean{
 let cache=repeats.get(atlas);
 if(!cache){cache=new WeakMap();repeats.set(atlas,cache);}
 let pattern=cache.get(context);
 if(!pattern){
  const created=context.createPattern(atlas.image,atlas.axis==="s"?"repeat-x":"repeat-y");
  if(!created)return false;
  cache.set(context,created);
  pattern=created;
 }
 context.save();
 try{
  context.translate(atlas.offsetU,atlas.offsetV);
  context.imageSmoothingEnabled=false;
  context.fillStyle=pattern;
  context.fillRect(box.minU-atlas.offsetU,box.minV-atlas.offsetV,box.maxU-box.minU,box.maxV-box.minV);
 }finally{context.restore();}
 return true;
}
