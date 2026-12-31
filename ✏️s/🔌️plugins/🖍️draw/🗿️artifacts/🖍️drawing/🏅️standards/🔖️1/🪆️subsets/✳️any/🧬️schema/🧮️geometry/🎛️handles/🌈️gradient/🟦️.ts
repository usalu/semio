/** 🌈️ On-canvas gradient handles: their world-space layout, the press hit test and the fill one drag produces. */
import {editFill, type FillEdit} from "../../../🎨️fill/🟦️.ts";
import type {Fill} from "../../../🎨️fill/🖌️paint-model/🟦️.ts";

export type Point = [number,number];
export type Matrix = [number,number,number,number,number,number];
export type GradientPart = {kind:"start"} | {kind:"end"} | {kind:"stop";index:number} | {kind:"line"};
export type GradientHandles = {start:Point;end:Point;normal:Point;stops:Point[]};
type Gradient = Exclude<Fill,{kind:"solid"|"pattern"}>;

const STOP_GAP=1.75,REMOVE_DISTANCE=4,MINIMUM_RADIUS=1e-6,CONIC_ARM=50;
const apply=([a,b,c,d,e,f]:Matrix,[x,y]:Point):Point=>[a*x+c*y+e,b*x+d*y+f];
const invert=([a,b,c,d,e,f]:Matrix):Matrix|null=>{const det=a*d-b*c;return det===0||!Number.isFinite(det)?null:[d/det,-b/det,-c/det,a/det,(c*f-d*e)/det,(b*e-a*f)/det];};
const axis=(fill:Gradient):[Point,Point]=>fill.kind==="linearGradient"?[[fill.x1,fill.y1],[fill.x2,fill.y2]]:fill.kind==="radialGradient"?[[fill.cx,fill.cy],[fill.cx+fill.r,fill.cy]]:[[fill.cx,fill.cy],[fill.cx+CONIC_ARM*Math.cos(fill.angle),fill.cy+CONIC_ARM*Math.sin(fill.angle)]];
const parameter=(point:Point,start:Point,end:Point):number=>{const x=end[0]-start[0],y=end[1]-start[1],length=x*x+y*y;return length>0?((point[0]-start[0])*x+(point[1]-start[1])*y)/length:0;};
const distance=(a:Point,b:Point):number=>Math.hypot(a[0]-b[0],a[1]-b[1]);
const clamp=(value:number):number=>Math.min(1,Math.max(0,value));
const along=(start:Point,end:Point,t:number):Point=>[start[0]+(end[0]-start[0])*t,start[1]+(end[1]-start[1])*t];

export function gradientHandles(fill:Fill,matrix:Matrix,tolerance:number):GradientHandles|null {
  if(fill.kind==="solid"||fill.kind==="pattern") return null;
  const [from,to]=axis(fill),start=apply(matrix,from),end=apply(matrix,to),length=distance(start,end);
  const normal:Point=length>0?[(start[1]-end[1])/length,(end[0]-start[0])/length]:[0,1];
  const gap=tolerance*STOP_GAP;
  const stops=fill.stops.map(stop=>{const point=along(start,end,stop.offset);return [point[0]+normal[0]*gap,point[1]+normal[1]*gap] as Point;});
  return [...start,...end].every(Number.isFinite)?{start,end,normal,stops}:null;
}

export function gradientHit(handles:GradientHandles,point:Point,tolerance:number):GradientPart|null {
  let nearest=-1,best=tolerance;
  handles.stops.forEach((stop,index)=>{const next=distance(stop,point);if(next<best||(nearest<0&&next<=best)){best=next;nearest=index;}});
  if(nearest>=0) return {kind:"stop",index:nearest};
  if(distance(handles.end,point)<=tolerance) return {kind:"end"};
  if(distance(handles.start,point)<=tolerance) return {kind:"start"};
  const foot=along(handles.start,handles.end,clamp(parameter(point,handles.start,handles.end)));
  return distance(foot,point)<=tolerance*0.5?{kind:"line"}:null;
}

export function gradientDrag(source:Fill,part:GradientPart,matrix:Matrix,start:Point,cursor:Point,tolerance:number):Fill|null {
  const handles=gradientHandles(source,matrix,tolerance),local=invert(matrix);
  if(!handles||!local||source.kind==="solid"||source.kind==="pattern") return null;
  const [from]=axis(source),delta:Point=[cursor[0]-start[0],cursor[1]-start[1]];
  if(!delta.every(Number.isFinite)) return null;
  if(part.kind!=="line"&&delta[0]===0&&delta[1]===0) return null;
  const moved=(handle:Point):Point=>apply(local,[handle[0]+delta[0],handle[1]+delta[1]]);
  const edit=(fill:Fill,change:FillEdit):Fill|null=>{try{return editFill(fill,change);}catch{return null;}};
  const coordinates=(changes:["x1"|"y1"|"x2"|"y2"|"cx"|"cy"|"r"|"angle",number][]):Fill|null=>changes.reduce<Fill|null>((fill,[axis,value])=>fill&&edit(fill,{kind:"coordinate",axis,value}),source);
  const linear=source.kind==="linearGradient";
  let next:Fill|null=null;
  if(part.kind==="start"){const [x,y]=moved(handles.start);next=coordinates([[linear?"x1":"cx",x],[linear?"y1":"cy",y]]);}
  else if(part.kind==="end"){const target=moved(handles.end);next=coordinates(linear?[["x2",target[0]],["y2",target[1]]]:source.kind==="conicGradient"?[["angle",Math.atan2(target[1]-from[1],target[0]-from[0])]]:[["r",Math.max(distance(from,target),MINIMUM_RADIUS)]]);}
  else if(part.kind==="stop"){
    const stop=source.stops[part.index];
    if(!stop) return null;
    const away=Math.abs(delta[0]*handles.normal[0]+delta[1]*handles.normal[1]);
    const axisVector:Point=[handles.end[0]-handles.start[0],handles.end[1]-handles.start[1]];
    const offset=clamp(stop.offset+parameter(delta,[0,0],axisVector));
    next=away>tolerance*REMOVE_DISTANCE&&source.stops.length>2?edit(source,{kind:"removeStop",index:part.index}):edit(source,{kind:"offset",index:part.index,value:offset});
  }
  else next=edit(source,{kind:"addStop",offset:clamp(parameter(cursor,handles.start,handles.end))});
  return next&&JSON.stringify(next)!==JSON.stringify(source)?next:null;
}
