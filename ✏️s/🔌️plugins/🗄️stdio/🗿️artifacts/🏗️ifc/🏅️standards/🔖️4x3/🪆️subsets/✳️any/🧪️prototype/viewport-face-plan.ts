/** 🖥️ Prepares an ordered multisample face pass without mutating native viewport state. */
type ScreenPoint=readonly [number,number];
export type ScreenTriangle=readonly [ScreenPoint,ScreenPoint,ScreenPoint];
type Projected=readonly [number,number,number];
type ProjectedTriangle=readonly [Projected,Projected,Projected];
type RGBA=readonly [number,number,number,number];
type ImageSize=Readonly<{width:number;height:number}>;
type TextureAddress="clamp"|"repeat"|"repeat-s"|"repeat-t";
type ViewTexture<I extends ImageSize>=Readonly<{image:I;corners:readonly ScreenPoint[];repeatBoth?:true;mixed?:{axis:"s"|"t";offsetU:number;offsetV:number}}>;
export type GpuFace<I extends ImageSize=ImageSize>=Readonly<{
 points:ProjectedTriangle;paint:{fill:string;opacity:number};target?:string;
 texture?:ViewTexture<I>;cornerOffset:number;uv?:ScreenTriangle;
}>;
type RenderOptions=Readonly<{selected:string;pixelRatio:number;miterLimit:number;surfaceEdges?:boolean;wireframe?:boolean;maxTextureDimension?:number}>;
type FlatCommand=Readonly<{kind:"fill"|"stroke"|"selection";triangles:readonly ScreenTriangle[];rgba:RGBA}>;
type TextureCommand<I extends ImageSize>=Readonly<{kind:"texture";points:ScreenTriangle;uv:ScreenTriangle;address:TextureAddress;image:I;opacity:number}>;
type Pick=Readonly<{faceIndex:number;points:ProjectedTriangle}>;
export type GpuFacePass<I extends ImageSize=ImageSize>=Readonly<{commands:readonly (FlatCommand|TextureCommand<I>)[];picks:readonly Pick[]}>;
type Progress=Readonly<{completed:number;total:number}>;

const cross=(a:ScreenPoint,b:ScreenPoint,c:ScreenPoint)=>(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
const dot=(a:ScreenPoint,b:ScreenPoint)=>a[0]*b[0]+a[1]*b[1];
const shift=(p:ScreenPoint,n:ScreenPoint,d:number):ScreenPoint=>[p[0]+n[0]*d,p[1]+n[1]*d];
const rgb=(r:number,g:number,b:number,a:number):RGBA=>[r,g,b,a];
const selected=rgb(255,215,132,255),outline=rgb(33,59,77,255),wire=rgb(142,174,189,255);
const alpha=(rgba:RGBA,opacity:number):RGBA=>rgb(rgba[0],rgba[1],rgba[2],255*opacity);
const point2=([x,y]:Projected):ScreenPoint=>[x,y];
const validScreen=([x,y]:ScreenPoint)=>[x,y].every(n=>Number.isFinite(n)&&Math.abs(n)<=2**20);
const maxFaces=65_536;

function color(fill:string,opacity:number):RGBA|undefined{
 const hex=/^#([0-9a-f]{6})$/iu.exec(fill);
 if(hex){const word=Number.parseInt(hex[1]!,16);return rgb(word>>16,word>>8&255,word&255,255*opacity);}
 const decimal=/^rgb\(([0-9]{1,3}) ([0-9]{1,3}) ([0-9]{1,3})\)$/u.exec(fill);
 if(!decimal)return;
 const [r,g,b]=decimal.slice(1).map(Number);
 if(r!>255||g!>255||b!>255)return;
 return rgb(r!,g!,b!,255*opacity);
}

/** 📐 Tessellates the Canvas triangle stroke as a disjoint miter or bevel ring. */
export function previewStrokeTriangles(input:ScreenTriangle,width:number,miterLimit:number):ScreenTriangle[]|undefined{
 if(!input.every(validScreen)||!Number.isFinite(width)||width<=0||width>256||!Number.isFinite(miterLimit)||miterLimit<1||miterLimit>256)return;
 const signed=cross(...input),half=width/2;
 const corners:ScreenTriangle=signed<0?[input[0],input[2],input[1]]:input;
 const side=corners.map(([x,y],i)=>{
  const next=corners[(i+1)%3]!,dx=next[0]-x,dy=next[1]-y,length=Math.hypot(dx,dy);
  return {length,normal:[-dy/length,dx/length] as ScreenPoint};
 });
 const perimeter=side.reduce((sum,row)=>sum+row.length,0);
 if(!side.every(s=>s.length>0)||Math.abs(signed)<=perimeter*perimeter*Number.EPSILON*16)return;
 const joins=corners.map((point,i)=>{
  const prev=side[(i+2)%3]!.normal,next=side[i]!.normal;
  const denominator=1+dot(prev,next);
  const bisector:[number,number]=[(prev[0]+next[0])/denominator,(prev[1]+next[1])/denominator];
  const miter=Math.hypot(...bisector)<=miterLimit;
  const outer=shift(point,bisector,-half);
  return {inner:shift(point,bisector,half),left:miter?outer:shift(point,prev,-half),right:miter?outer:shift(point,next,-half),miter};
 });
 if(joins.some(j=>![j.inner,j.left,j.right].every(validScreen)))return;
 if(Math.abs(signed)/perimeter<=half){
  const outer=joins.flatMap(j=>j.miter?[j.left]:[j.left,j.right]);
  return outer.slice(1,-1).map((current,i)=>[outer[0]!,current,outer[i+2]!] as ScreenTriangle);
 }
 const out:ScreenTriangle[]=[];
 for(const [i,current] of joins.entries()){
  const next=joins[(i+1)%3]!;
  out.push([current.right,next.left,next.inner],[current.right,next.inner,current.inner]);
  if(!current.miter)out.push([current.left,current.right,current.inner]);
 }
 return out;
}

function textured<I extends ImageSize>(face:GpuFace<I>,points:ScreenTriangle,maxTextureDimension:number):TextureCommand<I>|null|undefined{
 const texture=face.texture;
 if(!texture)return;
 const {image,mixed}=texture,w=image.width,h=image.height;
 const [a,b,c]=face.uv??texture.corners.slice(face.cornerOffset,face.cornerOffset+3);
 if(!a||!b||!c||!Number.isSafeInteger(face.cornerOffset)||face.cornerOffset<0||![a,b,c].every(validScreen))return null;
 if(Math.abs(cross(a,b,c))<1e-10)return;
 if(![w,h].every(n=>Number.isInteger(n)&&n>=1&&n<=maxTextureDimension))return null;
 const u=mixed?.offsetU??0,v=mixed?.offsetV??0;
 if(!Number.isSafeInteger(u)||!Number.isSafeInteger(v)||
    mixed&&(texture.repeatBoth||mixed.axis!=="s"&&mixed.axis!=="t"))return null;
 const map=([x,y]:ScreenPoint):ScreenPoint=>[x-u,y-v];
 const uv:ScreenTriangle=[map(a),map(b),map(c)];
 const address=mixed?(mixed.axis==="s"?"repeat-s":"repeat-t"):texture.repeatBoth?"repeat":"clamp";
 if(uv.some(([x,y])=>(address==="clamp"||address==="repeat-t")&&(x<0||x>w)||
    (address==="clamp"||address==="repeat-s")&&(y<0||y>h)))return null;
 return {kind:"texture",image,address,uv,points,opacity:face.paint.opacity};
}

/** 🎨 Copies the prepared depth order, preserving native fills, outlines and pick indices. */
export function* prepareGpuFacePass<I extends ImageSize>(faces:readonly GpuFace<I>[],options:RenderOptions,signal?:AbortSignal):Generator<Progress,GpuFacePass<I>|undefined>{
 signal?.throwIfAborted();
 const {selected:target,pixelRatio,miterLimit,wireframe,surfaceEdges,maxTextureDimension=4096}=options;
 if(!Number.isInteger(maxTextureDimension)||maxTextureDimension<1||maxTextureDimension>1_048_576||faces.length>maxFaces||typeof target!=="string"||!Number.isFinite(pixelRatio)||pixelRatio<=0||pixelRatio>64)return;
 const commands:(FlatCommand|TextureCommand<I>)[]=[],picks:Pick[]=[];
 for(const [faceIndex,face] of faces.entries()){
  const {paint}=face;
  if(face.points.length!==3||!face.points.every(row=>row.length===3&&row.every(Number.isFinite)&&validScreen(point2(row)))||
     !Number.isFinite(paint.opacity)||paint.opacity<0||paint.opacity>1)return;
  if(paint.opacity>0){
   const [a,b,c]=face.points,points:ScreenTriangle=[point2(a),point2(b),point2(c)],highlighted=face.target===target;
   if(!wireframe){
    const raster=textured(face,points,maxTextureDimension);
    if(raster===null)return;
    if(raster)commands.push(raster);
    else{
     const rgba=color(paint.fill,paint.opacity);
     if(!rgba)return;
     commands.push({kind:"fill",triangles:[points],rgba});
    }
   }
   if(wireframe||surfaceEdges!==false){
    const triangles=previewStrokeTriangles(points,pixelRatio*(highlighted?2:1),miterLimit);
    if(!triangles)return;
    commands.push({kind:"stroke",triangles,rgba:alpha(highlighted?selected:wireframe?wire:outline,paint.opacity)});
   }else if(highlighted)commands.push({kind:"selection",triangles:[points],rgba:alpha(selected,.3*paint.opacity)});
   picks.push({faceIndex,points:[[...a],[...b],[...c]]});
  }
  if((faceIndex+1)%256===0){
   signal?.throwIfAborted();
   yield {completed:faceIndex+1,total:faces.length};
  }
 }
 signal?.throwIfAborted();
 return {commands,picks};
}
