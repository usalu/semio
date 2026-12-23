/** 🧵️ Binds a text layer's baseline to the geometry of another layer; a reference to a deleted layer lays the text out straight. */
import {MAX_TEXT_EXTENT} from "../📐️typography/🟦️.ts";
import {arcGeometry} from "../../🧮️geometry/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
export const TEXT_PATH_SIDES=["left","right"] as const;
export type DrawingTextPathSide=typeof TEXT_PATH_SIDES[number];
export interface DrawingTextPath{layerId:string;startOffset:number;side:DrawingTextPathSide}
export function parseDrawingTextPath(value:unknown):DrawingTextPath{
  if(value===null||typeof value!=="object"||Array.isArray(value))throw new Error("Invalid text path");
  const row=value as Record<string,unknown>,{layerId,startOffset,side}=row;
  if(Object.keys(row).length!==3||typeof layerId!=="string"||!layerId||typeof startOffset!=="number"||!(Math.abs(startOffset)<=MAX_TEXT_EXTENT)||(side!=="left"&&side!=="right"))throw new Error("Invalid text path");
  return{layerId,startOffset,side};
}

export type DrawingTextPathVertex=[number,number,number,number,number];
/** 📏️ The vertex `[x, y, length, tx, ty]` that extends a measured polyline to `point`, keeping the curve's unit tangent there (zero when unknown); a jump adds no length. */
export function measureTextPathVertex(line:readonly DrawingTextPathVertex[],[x,y]:readonly[number,number],jump:boolean,[dx,dy]:readonly[number,number]=[0,0]):DrawingTextPathVertex{
  const last=line[line.length-1],size=Math.hypot(dx,dy);
  return[x,y,last===undefined?0:last[2]+(jump?0:Math.hypot(x-last[0],y-last[1])),size>0?dx/size:0,size>0?dy/size:0];
}
/** 🎯️ The point and unit tangent at arc length `at` of a measured polyline, or nothing beyond its ends. */
export function textPathPoint(line:readonly DrawingTextPathVertex[],at:number):{point:[number,number];tangent:[number,number]}|null{
  const end=line[line.length-1];
  if(end===undefined||!(at>=0&&at<=end[2]))return null;
  let low=0,high=line.length;
  while(low<high){const middle=(low+high)>>1;if(line[middle]![2]<at)low=middle+1;else high=middle;}
  let next=Math.max(1,low);
  while(next<line.length&&!(line[next]![2]>line[next-1]![2]))next++;
  const from=line[next-1],to=line[next];
  if(from===undefined||to===undefined)return null;
  const span=Math.hypot(to[0]-from[0],to[1]-from[1]),chord:[number,number]=[(to[0]-from[0])/span,(to[1]-from[1])/span],along=(at-from[2])/(to[2]-from[2]);
  const dx=from[3]+(to[3]-from[3])*along,dy=from[4]+(to[4]-from[4])*along,size=Math.hypot(dx,dy);
  return{point:[from[0]+chord[0]*(at-from[2]),from[1]+chord[1]*(at-from[2])],tangent:size>1e-9?[dx/size,dy/size]:chord};
}
/** 🧭️ The rigid motion that stands one glyph of a straight layout on the path, or nothing when its advance midpoint leaves the path. */
export function placeTextPathGlyph(line:readonly DrawingTextPathVertex[],path:DrawingTextPath,[x,y]:readonly[number,number],glyphX:number,advance:number):((point:readonly[number,number])=>[number,number])|null{
  const middle=glyphX+advance/2,at=path.startOffset+middle-x,end=line[line.length-1];
  if(end===undefined)return null;
  const found=textPathPoint(line,path.side==="left"?at:end[2]-at);
  if(found===null)return null;
  const{point}=found,[tx,ty]=path.side==="left"?found.tangent:[-found.tangent[0],-found.tangent[1]];
  return([px,py])=>{const along=px-middle,below=py-y;return[point[0]+tx!*along-ty!*below,point[1]+ty!*along+tx!*below];};
}

export type DrawingTextPathMatrix=[number,number,number,number,number,number];
/** ✖️ `inverse(outer) * inner`: the matrix taking `inner` coordinates into `outer` coordinates, or nothing when `outer` is singular. */
export function textPathMatrix([a,b,c,d,x,y]:Readonly<DrawingTextPathMatrix>,[e,f,g,h,i,j]:Readonly<DrawingTextPathMatrix>):DrawingTextPathMatrix|null{
  const determinant=a*d-b*c;
  if(determinant===0||!Number.isFinite(determinant))return null;
  const [p,q,r,s,u,v]=[d/determinant,-b/determinant,-c/determinant,a/determinant,(c*y-d*x)/determinant,(b*x-a*y)/determinant];
  return[p*e+r*f,q*e+s*f,p*g+r*h,q*g+s*h,p*i+r*j+u,q*i+s*j+v];
}
/** 📐️ Vertices one segment of a referenced path is sampled into, and vertex `at`: its point, the curve's direction there and whether it adds no length (every segment opens on its own vertex, so a corner keeps both directions). */
export function textPathPiece(segment:PathSegment,pen:readonly[number,number],start:readonly[number,number],at:number):{pieces:number;point:[number,number];tangent:[number,number];jump:boolean}{
  const steps=32,index=Math.floor(Math.max(0,at-1)/steps),jump=at===0;
  const straight=(to:readonly number[])=>({pieces:2,point:(at===0?[pen[0],pen[1]]:[to[0]!,to[1]!]) as [number,number],tangent:[to[0]!-pen[0],to[1]!-pen[1]] as [number,number],jump});
  const curve=([a,b,c,d]:readonly(readonly number[])[],curves:number,from:number)=>{
    const t=(at-from*steps)/steps,m=1-t,u=Math.min(1-1e-6,Math.max(1e-6,t)),n=1-u;
    const value=(i:number)=>m*m*m*a![i]!+3*m*m*t*b![i]!+3*m*t*t*c![i]!+t*t*t*d![i]!,slope=(i:number)=>3*n*n*(b![i]!-a![i]!)+6*n*u*(c![i]!-b![i]!)+3*u*u*(d![i]!-c![i]!);
    return{pieces:curves*steps+1,point:[value(0),value(1)] as [number,number],tangent:[slope(0),slope(1)] as [number,number],jump};
  };
  switch(segment.kind){
    case"move":return{pieces:1,point:[segment.to[0],segment.to[1]],tangent:[0,0],jump:true};
    case"line":return straight(segment.to);
    case"close":return straight(start);
    case"quad":{const third=(end:readonly number[])=>[end[0]!+(segment.ctrl[0]-end[0]!)*2/3,end[1]!+(segment.ctrl[1]-end[1]!)*2/3];return curve([pen,third(pen),third(segment.to),segment.to],1,0);}
    case"cubic":return curve([pen,segment.ctrl1,segment.ctrl2,segment.to],1,0);
    case"arc":{
      const arc=arcGeometry([pen[0],pen[1]],[Math.abs(segment.rx),Math.abs(segment.ry)],segment.rotation,segment.largeArc,segment.sweep,[segment.to[0],segment.to[1]]);
      if(arc===null)return straight(segment.to);
      const ratio=Math.abs(arc.sweep)/(Math.PI/2),curves=Math.max(1,Math.ceil(Math.abs(1-ratio)<1e-7?1:ratio)),delta=arc.sweep/curves,from=arc.start+delta*index,to=from+delta;
      const k=4/3*Math.tan(delta/4),[sr,cr]=[Math.sin(arc.rotation),Math.cos(arc.rotation)];
      const place=(x:number,y:number)=>[arc.center[0]+arc.radii[0]*x*cr-arc.radii[1]*y*sr,arc.center[1]+arc.radii[0]*x*sr+arc.radii[1]*y*cr];
      return curve([place(Math.cos(from),Math.sin(from)),place(Math.cos(from)-Math.sin(from)*k,Math.sin(from)+Math.cos(from)*k),place(Math.cos(to)+Math.sin(to)*k,Math.sin(to)-Math.cos(to)*k),place(Math.cos(to),Math.sin(to))],curves,index);
    }
  }
}
