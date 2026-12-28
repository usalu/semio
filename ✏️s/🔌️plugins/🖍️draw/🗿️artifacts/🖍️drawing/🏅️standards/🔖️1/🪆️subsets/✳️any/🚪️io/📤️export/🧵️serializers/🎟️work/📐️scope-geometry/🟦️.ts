/** 📐️ Scope geometry the vector writers share: painted extents, hard mask outlines, effect reach and the flat wedges of a conic gradient, without any output format. */
import type {ScenePlanNode} from "../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import {effectSpread,type CompositeEffect} from "@semio-tech/framework/pixels/compositing";

type Color=readonly[number,number,number,number];
type Matrix=readonly[number,number,number,number,number,number];
type Sequence<T>={readonly length:number;at(index:number):T|undefined};
type Stop={readonly offset:number;readonly color:Color};

/** 🥧️ Flat wedges of one conic gradient: one degree each. */
export const CONIC_WEDGES=360;
/** 🫙️ The extent of nothing. */
export const unpainted=():number[]=>[Infinity,Infinity,-Infinity,-Infinity];
/** ✂️ Whether one mask member is a hard outline: an opaque unstroked shape that nothing fades, filters or blends. */
export function hardOutline(node:ScenePlanNode,depth:number):boolean{
 const content=node.content;if((content.kind!=="path"&&content.kind!=="glyphs")||node.opacity!==1||node.blendMode!=="normal")return false;
 const own=node.groups.at(depth+1)!;if(own.blendMode!=="maskAlpha"||own.opacity!==1||own.effect)return false;
 for(let at=depth+2;at<node.groups.length;at++){const group=node.groups.at(at)!;if(group.opacity!==1||group.blendMode!=="normal"||group.effect)return false;}
 return content.fill?.kind==="solid"&&content.fill.color[3]===1&&(!content.stroke||content.stroke.width<=0);
}
/** 🔍️ One effect in pixels at `k` pixels per unit. */
export const scaled=(effect:CompositeEffect,k:number):CompositeEffect=>({blur:effect.blur*k,...(effect.shadow?{shadow:{dx:effect.shadow.dx*k,dy:effect.shadow.dy*k,blur:effect.shadow.blur*k,color:effect.shadow.color}}:{})});
/** ✨️ How far one effect paints beyond its content. */
export const spread=(effect:CompositeEffect):number=>effectSpread(effect);
/** 📍️ One point under an affine matrix. */
export const place=(m:Matrix,p:readonly[number,number]):[number,number]=>[m[0]*p[0]+m[2]*p[1]+m[4],m[1]*p[0]+m[3]*p[1]+m[5]];
/** 📐️ Grows an extent by one point under a matrix. */
export function extendPoint(bounds:number[],m:Matrix,point:readonly[number,number],pad:number):void{const[x,y]=place(m,point);bounds[0]=Math.min(bounds[0]!,x-pad);bounds[1]=Math.min(bounds[1]!,y-pad);bounds[2]=Math.max(bounds[2]!,x+pad);bounds[3]=Math.max(bounds[3]!,y+pad);}
/** 📐️ Grows an extent by one segment's control points; arcs by their largest diameter. */
export function extend(bounds:number[],m:Matrix,segment:PathSegment,pad:number):void{
 if(segment.kind==="close")return;
 if(segment.kind==="quad")extendPoint(bounds,m,segment.ctrl,pad);
 if(segment.kind==="cubic"){extendPoint(bounds,m,segment.ctrl1,pad);extendPoint(bounds,m,segment.ctrl2,pad);}
 extendPoint(bounds,m,segment.to,segment.kind==="arc"?pad+2*Math.max(Math.abs(segment.rx),Math.abs(segment.ry))*Math.hypot(m[0],m[1],m[2],m[3]):pad);
}
/** ↔️ Whether two extents share no area. */
export const apart=(a:readonly number[],b:readonly number[])=>a[2]!<=b[0]!||b[2]!<=a[0]!||a[3]!<=b[1]!||b[3]!<=a[1]!;
/** 📏️ The farthest one segment can lie from a centre. */
export function reach(segment:PathSegment,cx:number,cy:number):number{const far=(point:readonly[number,number])=>Math.hypot(point[0]-cx,point[1]-cy);switch(segment.kind){case"move":case"line":return far(segment.to);case"quad":return Math.max(far(segment.ctrl),far(segment.to));case"cubic":return Math.max(far(segment.ctrl1),far(segment.ctrl2),far(segment.to));case"arc":return far(segment.to)+2*Math.max(Math.abs(segment.rx),Math.abs(segment.ry));default:return 0;}}
/** 🥧️ Corners and flat colour of wedge `part`: the centre and two points at radius `2 * reach`, coloured at the middle angle. `order` lists the stops by offset. */
export function conicWedge(center:readonly[number,number],angle:number,reach:number,part:number,stops:Sequence<Stop>,order:Sequence<number>):{corners:[number,number][];color:Color}{
 const[cx,cy]=center,turn=(step:number)=>angle+step/CONIC_WEDGES*(Math.PI*2),from=turn(part),to=turn(part+1),k=2*reach,at=(part+.5)/CONIC_WEDGES,stop=(index:number)=>stops.at(order.at(index)!)!;
 let right=0;while(right<order.length&&stop(right).offset<=at)right++;
 let color:Color;
 if(right===0)color=stop(0).color;else if(right===order.length)color=stop(right-1).color;else{const a=stop(right-1),b=stop(right),t=(at-a.offset)/(b.offset-a.offset);color=[0,1,2,3].map(channel=>a.color[channel]!+(b.color[channel]!-a.color[channel]!)*t)as unknown as Color;}
 return{corners:[[cx,cy],[cx+k*Math.cos(from),cy+k*Math.sin(from)],[cx+k*Math.cos(to),cy+k*Math.sin(to)]],color};
}
