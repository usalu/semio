/** ✨️ Gaussian blur and drop shadow of one scope buffer, in pixel units, on premultiplied sRGB samples; deviations of two
 * pixels and more use the three box passes of https://www.w3.org/TR/filter-effects-1/#feGaussianBlurElement. */
import type {PixelImage} from "../../✍️editing/🟦️.ts";

export type CompositeShadow={readonly dx:number;readonly dy:number;readonly blur:number;readonly color:readonly[number,number,number,number]};
export type CompositeEffect={readonly blur:number;readonly shadow?:CompositeShadow};
export const MAX_EFFECT_DEVIATION=4096;
const shadowReach = (offset: number, blur: number): number => Math.max(0, Math.ceil(offset + 3 * blur) + 1);

/** 🧭️ Measures the extra pixels on the left, top, right and bottom of the original content. */
export function effectOutsets(effect: CompositeEffect): readonly [number, number, number, number] {
 const own = Math.ceil(3 * effect.blur), shadow = effect.shadow;
 if (!shadow) return [own, own, own, own];
 const { dx, dy, blur } = shadow;
 return [own + shadowReach(-dx, blur), own + shadowReach(-dy, blur), own + shadowReach(dx, blur), own + shadowReach(dy, blur)];
}

/** 📏️ Pixels an effect paints beyond its content: three deviations of the blur plus, for a shadow, its offset and three of its own. */
export function effectSpread(effect:CompositeEffect):number{
 const own=Math.ceil(3*effect.blur),shadow=effect.shadow;
 return shadow?own+shadowReach(Math.max(Math.abs(shadow.dx),Math.abs(shadow.dy)),shadow.blur):own;
}
type Pass={readonly kernel:readonly number[];readonly left:number};
const box=(size:number,left:number):Pass=>({kernel:new Array<number>(size).fill(1/size),left});
const passCount=(deviation:number):number=>deviation<=0?0:deviation<2?1:3;
function passes(deviation:number):Pass[]{
 const count=passCount(deviation);
 if(count===0)return[];
 if(count===1){const radius=Math.ceil(3*deviation),kernel=Array.from({length:radius*2+1},(_,at)=>Math.exp(-((at-radius)**2)/(2*deviation*deviation))),sum=kernel.reduce((total,value)=>total+value,0);return[{kernel:kernel.map(value=>value/sum),left:radius}];}
 const size=Math.floor(deviation*3*Math.sqrt(2*Math.PI)/4+0.5),half=size>>1;
 return size%2?[box(size,half),box(size,half),box(size,half)]:[box(size,half),box(size,half-1),box(size+1,half)];
}
type Step={readonly pass:Pass;readonly vertical:boolean;readonly shadow:boolean};
const stepsOf=(deviation:number,shadow:boolean):Step[]=>[false,true].flatMap(vertical=>passes(deviation).map(pass=>({pass,vertical,shadow})));

/** 🧮️ Quotes the filter work without constructing its pixel buffers. */
export function effectFilterWork(width:number,height:number,effect:CompositeEffect):number{
 if(![effect.blur,effect.shadow?.blur??0].every(value=>value>=0&&value<=MAX_EFFECT_DEVIATION))throw new RangeError("Effect deviation exceeds limit");
 return width*height*(2+2*passCount(effect.blur)+(effect.shadow?1+2*passCount(effect.shadow.blur):0));
}

/** 🧵️ Filters one image a line at a time; a line is the smallest resumable unit. */
export class EffectFilterJob{
 private readonly width:number;private readonly height:number;private readonly effect:CompositeEffect;
 private content:Float32Array;private shadow:Float32Array;private scratch:Float32Array;private output:Uint8Array;
 private readonly blurSteps:Step[];private readonly shadowSteps:Step[];
 private stage=0;private step=0;private line=0;private completed=0;private readonly source:Uint8Array;
 readonly total:number;
 constructor(image:PixelImage,effect:CompositeEffect){
  this.total=effectFilterWork(image.width,image.height,effect);
  this.width=image.width;this.height=image.height;this.effect=effect;this.source=image.pixels;
  const length=image.width*image.height*4;
  this.content=new Float32Array(length);this.shadow=new Float32Array(effect.shadow?length:0);this.scratch=new Float32Array(Math.max(image.width,image.height)*4);this.output=new Uint8Array(length);
  this.blurSteps=stepsOf(effect.blur,false);this.shadowSteps=effect.shadow?stepsOf(effect.shadow.blur,true):[];
 }
 done():boolean{return this.stage===5;}
 /** ⏳️ Advances by about `budget` pixels and returns how many it covered. */
 advance(budget:number):number{
  let spent=0;
  while(spent<budget&&this.stage<5){
   const before=this.completed;
   if(this.stage===0)this.load();else if(this.stage===1)this.blur(this.blurSteps,this.content,2);else if(this.stage===2)this.cast();else if(this.stage===3)this.blur(this.shadowSteps,this.shadow,4);else this.compose();
   spent+=this.completed-before;
  }
  return spent;
 }
 result():PixelImage{if(this.stage!==5)throw new Error("Effect is incomplete");return{width:this.width,height:this.height,pixels:this.output};}
 private next(rows:number,stage:number):void{if(++this.line===rows){this.line=0;this.stage=stage;}}
 private load():void{
  for(let x=0;x<this.width;x++){const at=(this.line*this.width+x)*4,alpha=this.source[at+3]!/255;for(let c=0;c<3;c++)this.content[at+c]=this.source[at+c]!/255*alpha;this.content[at+3]=alpha;}
  this.completed+=this.width;this.next(this.height,1);
 }
 private blur(steps:readonly Step[],target:Float32Array,after:number):void{
  const step=steps[this.step];
  if(!step){this.step=0;this.stage=after===2&&!this.effect.shadow?4:after;return;}
  const lines=step.vertical?this.width:this.height,length=step.vertical?this.height:this.width,stride=(step.vertical?this.width:1)*4,start=(step.vertical?this.line:this.line*this.width)*4,{kernel,left}=step.pass,scratch=this.scratch;
  for(let at=0;at<length;at++)for(let c=0;c<4;c++)scratch[at*4+c]=target[start+at*stride+c]!;
  if(kernel.length>1&&kernel[0]===kernel[kernel.length-1]&&kernel.every(value=>value===kernel[0])){
   const size=kernel.length,weight=kernel[0]!;
   for(let c=0;c<4;c++){let sum=0;for(let k=0;k<size-left&&k<length;k++)sum+=scratch[k*4+c]!;for(let at=0;at<length;at++){target[start+at*stride+c]=sum*weight;const enter=at-left+size,leave=at-left;if(enter<length&&enter>=0)sum+=scratch[enter*4+c]!;if(leave>=0)sum-=scratch[leave*4+c]!;}}
  }else for(let at=0;at<length;at++)for(let c=0;c<4;c++){let sum=0;for(let k=0;k<kernel.length;k++){const from=at+k-left;if(from>=0&&from<length)sum+=scratch[from*4+c]!*kernel[k]!;}target[start+at*stride+c]=sum;}
  this.completed+=length;if(++this.line===lines){this.line=0;this.step++;}
 }
 private alphaAt(x:number,y:number):number{return x>=0&&x<this.width&&y>=0&&y<this.height?this.content[(y*this.width+x)*4+3]!:0;}
 private cast():void{
  const{dx,dy,color}=this.effect.shadow!,y=this.line-dy,top=Math.floor(y),fy=y-top;
  for(let x=0;x<this.width;x++){
   const sx=x-dx,left=Math.floor(sx),fx=sx-left;
   const alpha=((this.alphaAt(left,top)*(1-fx)+this.alphaAt(left+1,top)*fx)*(1-fy)+(this.alphaAt(left,top+1)*(1-fx)+this.alphaAt(left+1,top+1)*fx)*fy)*color[3];
   const at=(this.line*this.width+x)*4;for(let c=0;c<3;c++)this.shadow[at+c]=color[c]!*alpha;this.shadow[at+3]=alpha;
  }
  this.completed+=this.width;this.next(this.height,3);
 }
 private compose():void{
  for(let x=0;x<this.width;x++){
   const at=(this.line*this.width+x)*4,under=this.effect.shadow?1-this.content[at+3]!:0;
   const alpha=this.content[at+3]!+(under?this.shadow[at+3]!*under:0);
   if(alpha>0){for(let c=0;c<3;c++)this.output[at+c]=Math.round(Math.min(1,(this.content[at+c]!+(under?this.shadow[at+c]!*under:0))/alpha)*255);this.output[at+3]=Math.round(Math.min(1,alpha)*255);}
  }
  this.completed+=this.width;this.next(this.height,5);
 }
}
