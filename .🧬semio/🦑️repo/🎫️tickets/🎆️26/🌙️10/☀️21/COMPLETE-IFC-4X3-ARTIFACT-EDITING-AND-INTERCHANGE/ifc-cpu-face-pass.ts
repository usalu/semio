/** 🖥️ Resolves native preview faces in bounded software tiles with exact sample ownership. */
import type {GpuFacePass,ScreenTriangle} from "./ifc-mixed-gpu-face-plan.ts";

import {texelFloor} from "./ifc-cpu-texel-floor.ts";

type ImageSize=Readonly<{width:number;height:number}>;
type Pixels=Uint8Array|Uint8ClampedArray;
type Controls=Readonly<{signal?:AbortSignal;maxSamples?:number;maxTextureBytes?:number}>;
type Progress=Readonly<{phase:"bin"|"raster";completed:number;total:number}>;
type Point=ScreenTriangle[number];
type Ink<I extends ImageSize>=GpuFacePass<I>["commands"][number];
type Shape<I extends ImageSize>=Readonly<{ink:Ink<I>;points:ScreenTriangle;texels?:readonly [ReturnType<typeof texelFloor>,ReturnType<typeof texelFloor>];
 minX:number;maxX:number;minY:number;maxY:number;owns:readonly [boolean,boolean,boolean]}>;
const fixed=256,tileSize=32,maxPixels=2_097_152,maxReferences=131_072,sampleCap=33_554_432,textureCap=16_777_216;
const phases=[fixed/4,3*fixed/4],maxScreen=16_384;
const edge=(a:Point,b:Point,x:number,y:number)=>(b[0]-a[0])*(y-a[1])-(b[1]-a[1])*(x-a[0]);
const inclusive=(a:Point,b:Point)=>b[1]<a[1]||b[1]===a[1]&&b[0]>a[0];
const hit=(area:number,owns:boolean)=>area>0||area===0&&owns;
const repeat=(n:number,limit:number)=>((n%limit)+limit)%limit;
const clamp=(n:number,limit:number)=>Math.max(0,Math.min(limit-1,n));
const snap=([x,y]:Point):Point=>[Math.round(x*fixed),Math.round(y*fixed)];

function bounds(points:ScreenTriangle,width:number,height:number){
 const [a,b,c]=points;
 return {minX:Math.max(0,Math.floor(Math.min(a[0],b[0],c[0])/fixed)),maxX:Math.min(width,Math.ceil(Math.max(a[0],b[0],c[0])/fixed)),
  minY:Math.max(0,Math.floor(Math.min(a[1],b[1],c[1])/fixed)),maxY:Math.min(height,Math.ceil(Math.max(a[1],b[1],c[1])/fixed))};
}

/** 🎨 Samples and blends the ordered face list before making a single viewport bitmap. */
export function* rasterizeCpuFacePass<I extends ImageSize>(
 pass:GpuFacePass<I>,width:number,height:number,read:(image:I)=>Pixels|undefined,
 {signal,maxSamples=25_165_824,maxTextureBytes=textureCap}:Controls={},
):Generator<Progress,Uint8ClampedArray|undefined>{
 signal?.throwIfAborted();
 if(![width,height].every(n=>Number.isSafeInteger(n)&&n>=1&&n<=4096)||width*height>maxPixels||
    !Number.isSafeInteger(maxSamples)||maxSamples<0||maxSamples>sampleCap||
    !Number.isSafeInteger(maxTextureBytes)||maxTextureBytes<0||maxTextureBytes>textureCap)return;
 const columns=Math.ceil(width/tileSize),rows=Math.ceil(height/tileSize);
 const bins=Array.from({length:columns*rows},()=>[] as Shape<I>[]),images=new Map<I,{rgba:Pixels;width:number;height:number}>(),dimensions=new Map<I,ImageSize>();
 let references=0,sampleGrant=0,textureBytes=0;
 for(const [index,ink] of pass.commands.entries()){
  const input=ink.kind==="texture"?[ink.points]:ink.triangles;
  for(const triangle of input){
   if(!triangle.every(point=>point.every(v=>Number.isFinite(v)&&Math.abs(v)<=maxScreen)))return;
   const [a,b,c]=[snap(triangle[0]),snap(triangle[1]),snap(triangle[2])],area=edge(a,b,c[0],c[1]);
   if(area===0)continue;
   const points:ScreenTriangle=area>0?[a,b,c]:[a,c,b],uv=ink.kind==="texture"?ink.uv:undefined;
   const box=bounds(points,width,height);
   if(box.minX>=box.maxX||box.minY>=box.maxY)continue;
   sampleGrant+=4*(box.maxX-box.minX)*(box.maxY-box.minY);
   if(sampleGrant>maxSamples)return;
   if(ink.kind==="texture"&&!dimensions.has(ink.image)){
    const {width:w,height:h}=ink.image;
    if(!Number.isSafeInteger(w)||!Number.isSafeInteger(h)||w<1||h<1||w*h>maxTextureBytes/4)return;
    textureBytes+=4*w*h;
    if(textureBytes>maxTextureBytes)return;
    dimensions.set(ink.image,{width:w,height:h});
   }
   const ordered=uv&&(area>0?uv:[uv[0],uv[2],uv[1]] as const),amount=Math.abs(area);
   if(ordered&&!ordered.every(row=>row.every(value=>Number.isFinite(value)&&Math.abs(value)<=2**32)))return;
   const texels=ordered&&[texelFloor(ordered[0][0],ordered[1][0],ordered[2][0],amount),
    texelFloor(ordered[0][1],ordered[1][1],ordered[2][1],amount)] as const;
   const shape:Shape<I>={...box,ink,points,texels,
    owns:[inclusive(points[1],points[2]),inclusive(points[2],points[0]),inclusive(points[0],points[1])]};
   for(let ty=Math.floor(box.minY/tileSize);ty<Math.ceil(box.maxY/tileSize);ty++){
    for(let tx=Math.floor(box.minX/tileSize);tx<Math.ceil(box.maxX/tileSize);tx++){
     if(++references>maxReferences)return;
     bins[ty*columns+tx]!.push(shape);
     if(references%512===0){yield {phase:"bin",completed:index,total:pass.commands.length};signal?.throwIfAborted();}
    }
   }
  }
  if((index+1)%256===0){yield {phase:"bin",completed:index+1,total:pass.commands.length};signal?.throwIfAborted();}
 }
 yield {phase:"bin",completed:pass.commands.length,total:pass.commands.length};
 signal?.throwIfAborted();
 for(const [image,{width,height}] of dimensions){
  const rgba=read(image);
  if(!rgba||rgba.length!==width*height*4||image.width!==width||image.height!==height)return;
  images.set(image,{rgba,width,height});
  signal?.throwIfAborted();
 }
 const canvas=new Uint8ClampedArray(4*width*height),samples=new Float64Array(tileSize*tileSize*16);
 let visited=0,lastYield=0;
 for(const [index,bin] of bins.entries()){
  if(!bin.length)continue;
  const left=(index%columns)*tileSize,top=Math.floor(index/columns)*tileSize,right=Math.min(left+tileSize,width),bottom=Math.min(top+tileSize,height);
  samples.fill(0);
  for(const shape of bin){
   const {ink,points:[a,b,c],owns,texels}=shape;
   const fromX=Math.max(left,shape.minX),toX=Math.min(right,shape.maxX),fromY=Math.max(top,shape.minY),toY=Math.min(bottom,shape.maxY);
   const texture=ink.kind==="texture"?images.get(ink.image)!:undefined;
   const flat=ink.kind==="texture"?undefined:ink.rgba;
   for(let y=fromY;y<toY;y++){
    for(let x=fromX;x<toX;x++)for(let sy=0;sy<2;sy++)for(let sx=0;sx<2;sx++){
     const px=x*fixed+phases[sx]!,py=y*fixed+phases[sy]!,wa=edge(b,c,px,py),wb=edge(c,a,px,py),wc=edge(a,b,px,py);
     if(!hit(wa,owns[0])||!hit(wb,owns[1])||!hit(wc,owns[2]))continue;
     let palette:Pixels|readonly number[],texel=0,opacity=1;
     if(ink.kind==="texture"&&texels&&texture){
      const u=texels[0](wa,wb,wc),v=texels[1](wa,wb,wc);
      const {width:w,height:h}=texture,m=ink.address;
      const i=m==="repeat"||m==="repeat-s"?repeat(u,w):clamp(u,w);
      const j=m==="repeat"||m==="repeat-t"?repeat(v,h):clamp(v,h);
      palette=texture.rgba;texel=(j*w+i)*4;opacity=ink.opacity;
     }else palette=flat!;
     const at=((y-top)*tileSize+x-left)*16+(2*sy+sx)*4,alpha=palette[texel+3]!*opacity/255,rest=1-alpha;
     if(alpha===0)continue;
     for(let k=0;k<3;k++)samples[at+k]=alpha===1?palette[texel+k]!:palette[texel+k]!*alpha+samples[at+k]!*rest;
     samples[at+3]=alpha+samples[at+3]!*rest;
    }
    visited+=4*(toX-fromX);
    if(visited-lastYield>=2048){
     yield {phase:"raster",completed:visited,total:sampleGrant};lastYield=visited;signal?.throwIfAborted();
    }
   }
  }
  for(let y=top;y<bottom;y++)for(let x=left;x<right;x++){
   const at=((y-top)*tileSize+x-left)*16,alpha=samples[at+3]!+samples[at+7]!+samples[at+11]!+samples[at+15]!;
   if(alpha>0){
    const to=(y*width+x)*4;
    for(let k=0;k<3;k++)canvas[to+k]=(samples[at+k]!+samples[at+k+4]!+samples[at+k+8]!+samples[at+k+12]!)/alpha;
    canvas[to+3]=255*alpha/4;
   }
  }
 }
 signal?.throwIfAborted();
 return canvas;
}
