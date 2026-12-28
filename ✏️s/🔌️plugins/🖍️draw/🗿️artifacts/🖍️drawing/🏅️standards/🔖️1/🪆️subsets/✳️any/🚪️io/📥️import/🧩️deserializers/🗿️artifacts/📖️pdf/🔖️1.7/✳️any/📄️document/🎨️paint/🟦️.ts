/** 🎨️ PDF colour spaces, functions and shading stops (ISO 32000-1 §7.10, §8.6, §8.7) as device RGB; twin of `🦀️.rs`. */
import {FUNCTION_ARRAY,type PdfFunction,type PdfShade,type PdfSpace} from "../📜️program/🟦️.ts";

export type PdfRgb=[number,number,number];
const DEPTH=8,SAMPLES=17,MAXIMUM_COMPONENTS=32,MAXIMUM_INPUTS=4;
/** ⛽️ Function nodes one colour may evaluate, and one shading for all its stops. */
export const COLOUR_WORK=4_096;
const SHADING_WORK=65_536;
export interface PdfWork {left:number}
const unit=(value:number):number=>Number.isNaN(value)?0:Math.min(1,Math.max(0,value));
const interpolate=(x:number,from:readonly number[],to:readonly number[]):number=>from[1]===from[0]?to[0]!:to[0]!+(x-from[0]!)*(to[1]!-to[0]!)/(from[1]!-from[0]!);
const pair=(values:readonly number[]|undefined,at:number,fallback:[number,number]):[number,number]=>values!==undefined&&values.length>=2*at+2?[values[2*at]!,values[2*at+1]!]:fallback;
const clip=(value:number,limits:readonly number[]):number=>Math.min(Math.max(value,limits[0]!),limits[1]!);

/** 🔢️ The number of colour operands a space takes. */
export function components(space:PdfSpace):number {
  switch(space.family){
    case "rgb":case "calrgb":case "lab":return 3;
    case "cmyk":return 4;
    case "icc":case "devicen":return Math.min(MAXIMUM_COMPONENTS,Math.max(1,space.components??0));
    case "pattern":return space.base&&space.base.family!=="pattern"?components(space.base):0;
    default:return 1;
  }
}
/** 🌱️ The colour a space starts with after `cs`/`CS`. */
export function initial(space:PdfSpace):number[] {
  const count=components(space);
  if(space.family==="cmyk"||space.family==="icc"&&count===4)return [0,0,0,1];
  return Array<number>(count).fill(space.family==="separation"||space.family==="devicen"?1:0);
}
const cmyk=(c:number,m:number,y:number,k:number):PdfRgb=>[1-unit(c+k),1-unit(m+k),1-unit(y+k)];
const gamma=(linear:number):number=>unit(linear<=0.0031308?12.92*linear:1.055*Math.max(0,linear)**(1/2.4)-0.055);
function lab(space:PdfSpace,values:readonly number[]):PdfRgb {
  const l=clip(values[0]!,[0,100]),a=clip(values[1]!,pair(space.range,0,[-100,100])),b=clip(values[2]!,pair(space.range,1,[-100,100]));
  const m=(l+16)/116,g=(x:number)=>x>=6/29?x*x*x:108/841*(x-4/29);
  const x=0.95047*g(m+a/500),y=g(m),z=1.08883*g(m-b/200);
  return [gamma(3.2404542*x-1.5371385*y-0.4985314*z),gamma(-0.969266*x+1.8760108*y+0.041556*z),gamma(0.0556434*x-0.2040259*y+1.0572252*z)];
}
function resolve(space:PdfSpace,values:readonly number[],depth:number,work:PdfWork):PdfRgb|undefined {
  const count=components(space);
  if(depth>DEPTH||values.length<count||!values.length)return;
  const family=space.family;
  if(family==="gray"||family==="calgray"||family==="icc"&&count===1){const g=unit(values[0]!);return [g,g,g];}
  if(family==="rgb"||family==="calrgb"||family==="icc"&&count===3)return [unit(values[0]!),unit(values[1]!),unit(values[2]!)];
  if(family==="cmyk"||family==="icc"&&count===4)return cmyk(values[0]!,values[1]!,values[2]!,values[3]!);
  if(family==="lab")return lab(space,values);
  if(family==="indexed"){
    const base=space.base;if(!base)return;
    const size=components(base);if(!size||base.family==="indexed"||base.family==="pattern")return;
    const index=Math.min(space.hival??0,Math.max(0,Math.round(values[0]!)));
    const bytes=space.lookup?.slice(index*size,(index+1)*size);if(bytes?.length!==size)return;
    return resolve(base,bytes.map((byte,channel)=>interpolate(byte,[0,255],base.family!=="lab"?[0,1]:channel===0?[0,100]:pair(base.range,channel-1,[-100,100]))),depth+1,work);
  }
  if(family==="separation"||family==="devicen"){
    const tint=space.tint&&run(space.tint,values.slice(0,count),0,work);
    return tint&&space.alternate?resolve(space.alternate,tint,depth+1,work):undefined;
  }
}
/** 🌈️ One colour as device RGB; `undefined` when the space or its tint function cannot be evaluated. */
export function rgb(space:PdfSpace,values:readonly number[]):PdfRgb|undefined {return resolve(space,values,0,{left:COLOUR_WORK});}
/** ⛽️ As `rgb`, charging the function nodes it evaluates to `work`. */
export function rgbWithin(space:PdfSpace,values:readonly number[],work:PdfWork):PdfRgb|undefined {
  const granted=Math.min(work.left,COLOUR_WORK),part={left:granted},found=resolve(space,values,0,part);
  work.left-=granted-part.left;
  return found;
}

function sampled(spec:PdfFunction,inputs:readonly number[]):number[]|undefined {
  const size=spec.size??[],m=size.length,n=Math.floor((spec.range?.length??0)/2),bits=spec.bits??0;
  if(!m||m>MAXIMUM_INPUTS||m>inputs.length||!n||n>MAXIMUM_COMPONENTS||bits<1||bits>32||size.includes(0))return;
  const at=size.map((s,i)=>clip(interpolate(inputs[i]!,pair(spec.domain,i,[0,1]),pair(spec.encode,i,[0,s-1])),[0,s-1]));
  const maximum=2**bits-1,outputs=Array<number>(n).fill(0);
  for(let corner=0;corner<1<<m;corner++){
    let weight=1,offset=0,stride=1;
    at.forEach((position,i)=>{
      const floor=Math.floor(position),upper=(corner>>i&1)===1,part=position-floor;
      weight*=upper?part:1-part;
      offset+=Math.min(floor+(upper?1:0),size[i]!-1)*stride;stride*=size[i]!;
    });
    if(weight===0)continue;
    for(let j=0;j<n;j++){const sample=spec.samples?.[offset*n+j];if(sample===undefined)return;outputs[j]!+=weight*sample;}
  }
  return outputs.map((value,j)=>interpolate(value,[0,maximum],pair(spec.decode,j,pair(spec.range,j,[0,1]))));
}
function run(spec:PdfFunction,inputs:readonly number[],depth:number,work:PdfWork):number[]|undefined {
  if(depth>DEPTH||!inputs.length||work.left<1)return;
  work.left--;
  const clipped=inputs.map((x,at)=>clip(x,pair(spec.domain,at,[0,1])));
  let outputs:number[]|undefined;
  if(spec.kind===0)outputs=sampled(spec,clipped);
  else if(spec.kind===2){
    const low=spec.c0?.length?spec.c0:[0],high=spec.c1?.length?spec.c1:[1];
    if(low.length!==high.length||low.length>MAXIMUM_COMPONENTS)return;
    const power=clipped[0]!**(spec.n??0);
    outputs=low.map((a,i)=>a+power*(high[i]!-a));
  } else if(spec.kind===3){
    const functions=spec.functions??[],bounds=spec.bounds??[];
    if(!functions.length||bounds.length+1!==functions.length)return;
    const x=clipped[0]!,found=bounds.findIndex(bound=>x<bound),at=found<0?bounds.length:found,domain=pair(spec.domain,0,[0,1]);
    const interval=[at===0?domain[0]:bounds[at-1]!,bounds[at]??domain[1]];
    outputs=run(functions[at]!,[interpolate(x,interval,pair(spec.encode,at,[0,1]))],depth+1,work);
  } else if(spec.kind===FUNCTION_ARRAY){
    const functions=spec.functions??[];
    if(functions.length>MAXIMUM_COMPONENTS)return;
    const all=functions.map(child=>run(child,inputs,depth+1,work)?.[0]);
    if(all.some(value=>value===undefined))return;
    outputs=all as number[];
  }
  if(!outputs||outputs.some(value=>!Number.isFinite(value)))return;
  return outputs.map((value,at)=>(spec.range?.length??0)>=2*(at+1)?clip(value,pair(spec.range,at,[0,1])):value);
}
/** 🧮️ Evaluates a type 0, 2, 3 or array function. */
export function evaluate(spec:PdfFunction,inputs:readonly number[]):number[]|undefined {return run(spec,inputs,0,{left:COLOUR_WORK});}

const linear=(spec:PdfFunction):boolean=>spec.kind===2?spec.n===1:spec.kind===FUNCTION_ARRAY&&(spec.functions??[]).every(child=>child.kind===2&&child.n===1);
function samplesOf(spec:PdfFunction,from:number,to:number,depth:number,work:PdfWork):[number,number[]][]|undefined {
  if(depth>DEPTH||work.left<1)return;
  work.left--;
  const at=(s:number):[number,number[]]|undefined=>{const value=run(spec,[from+s*(to-from)],0,work);return value&&[s,value];};
  const all=(offsets:number[])=>{const found=offsets.map(at);return found.some(stop=>!stop)?undefined:found as [number,number[]][];};
  if(linear(spec))return all([0,1]);
  const functions=spec.functions??[],bounds=spec.bounds??[];
  if(spec.kind===3&&functions.length&&bounds.length+1===functions.length&&from!==to){
    const domain=pair(spec.domain,0,[0,1]),edges=[domain[0],...bounds,domain[1]],order=functions.map((_,i)=>i);
    if(to<from)order.reverse();
    const stops:[number,number[]][]=[];
    for(const index of order){
      const interval=[edges[index]!,edges[index+1]!],low=Math.max(interval[0]!,Math.min(from,to)),high=Math.min(interval[1]!,Math.max(from,to));
      if(high<=low)continue;
      const [start,end]=to>=from?[low,high]:[high,low],encode=pair(spec.encode,index,[0,1]);
      const child=samplesOf(functions[index]!,interpolate(start,interval,encode),interpolate(end,interval,encode),depth+1,work);
      if(!child)return;
      const first=(start-from)/(to-from),last=(end-from)/(to-from);
      for(const [s,value] of child)stops.push([first+s*(last-first),value]);
      if(stops.length>4*SAMPLES*SAMPLES)return;
    }
    return stops.length?stops:undefined;
  }
  return all(Array.from({length:SAMPLES},(_,index)=>index/(SAMPLES-1)));
}
/** 🚦️ The colour stops of an axial or radial shading over its domain, offsets 0 to 1. */
export function shadingStops(shade:PdfShade):[number,PdfRgb][]|undefined {
  if(!shade.function)return;
  const domain=pair(shade.domain,0,[0,1]),samples=samplesOf(shade.function,domain[0],domain[1],0,{left:SHADING_WORK});
  if(!samples)return;
  const stops=samples.map(([offset,value])=>{const colour=rgb(shade.colorSpace,value);return colour&&[unit(offset),colour] as [number,PdfRgb];});
  return stops.some(stop=>!stop)?undefined:stops as [number,PdfRgb][];
}
