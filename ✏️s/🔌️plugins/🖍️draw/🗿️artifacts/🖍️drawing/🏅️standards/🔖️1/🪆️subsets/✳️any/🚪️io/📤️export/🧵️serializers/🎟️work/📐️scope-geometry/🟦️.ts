import {includeArcExtremaV1} from "../../../../../../../../../../../../../../🧰️framework/🔨️modules/◻️2d/🛤️path/🟠️arc/🟦️.ts";
/** 📐️ Scope geometry the vector writers share: painted extents, hard mask outlines, effect reach and the flat wedges of a conic gradient, without any output format. */
import type {ScenePlanNode} from "../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import {arcGeometry} from "../../../../../🧬️schema/🧮️geometry/🟦️.ts";
import {MAX_IMAGE_PIXELS,MAX_IMAGE_SIDE} from "@semio-tech/framework/pixels/editing";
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
/** ↕️ World units to the left, above, to the right and below a painted extent. */
export type EffectInsets = [number, number, number, number];

/** 🌗️ Adds blur and the directional reach of its translated shadow. */
export function addEffectInsets(insets: EffectInsets, effect: CompositeEffect): void {
 const blur = Math.ceil(3 * effect.blur), shadow = effect.shadow;
 if (!shadow) {
  for (let side = 0; side < 4; side++) insets[side] = insets[side]! + blur;
  return;
 }
 const halo = 3 * shadow.blur, {dx, dy} = shadow;
 const offset = [-dx, -dy, dx, dy];
 for (let side = 0; side < 4; side++) insets[side] = insets[side]! + blur + Math.max(0, Math.ceil(offset[side]! + halo) + 1);
}

/** 🖼️ Unions world bounds after expanding one member by its directional reach. */
export function unionExpanded(bounds: EffectInsets, member: EffectInsets, reach: EffectInsets): void {
 bounds[0] = Math.min(bounds[0], member[0] - reach[0]);
 bounds[1] = Math.min(bounds[1], member[1] - reach[1]);
 bounds[2] = Math.max(bounds[2], member[2] + reach[2]);
 bounds[3] = Math.max(bounds[3], member[3] + reach[3]);
}
/** 📐️ Highest scale permitted by an area limit after reserving pixel-space padding. */
function fitRasterScale(width: number, height: number, pad: number, limit: number): number {
 const cross = pad * (width + height), room = limit - pad * pad;
 return room > 0 ? 2 * room / (Math.sqrt(cross * cross + 4 * width * height * room) + cross) : 0;
}

/** 🖨️ Clips the output and fits both it and its effect input halo inside the raster contract. */
export function effectRasterExtent(bounds: readonly number[], page: readonly [number, number, number, number], full: number, limit: number, effects: number, sampleHalo = 0) {
 const [x,y,width,height]=page;
 const left=Math.max(x,bounds[0]!),top=Math.max(y,bounds[1]!),right=Math.min(x+width,bounds[2]!),bottom=Math.min(y+height,bounds[3]!);
 if(!(right>left&&bottom>top))return null;
 const fullWidth=Math.ceil(right*full)-Math.floor(left*full),fullHeight=Math.ceil(bottom*full)-Math.floor(top*full);
 const fullHalo=2*Math.ceil(sampleHalo*full);
 const sourceWidth=fullWidth+fullHalo,sourceHeight=fullHeight+fullHalo;
 let scale=full,guard=0;
 if(fullWidth*fullHeight>limit||sourceWidth>MAX_IMAGE_SIDE||sourceHeight>MAX_IMAGE_SIDE||sourceWidth*sourceHeight>MAX_IMAGE_PIXELS){
  guard=2*effects;
  const w=right-left,h=bottom-top,pad=2*(guard+1);
  const inputW=w+2*sampleHalo,inputH=h+2*sampleHalo,inputPad=pad+(sampleHalo>0?6*effects:0);
  scale=Math.min(full,fitRasterScale(w,h,pad,limit),
   (MAX_IMAGE_SIDE-inputPad)/Math.max(inputW,inputH),
   fitRasterScale(inputW,inputH,inputPad,MAX_IMAGE_PIXELS));
  if(!(scale>0))return null;
 }
 const origin:[number,number]=[
  Math.max(Math.floor(x*scale),Math.floor(left*scale)-guard),
  Math.max(Math.floor(y*scale),Math.floor(top*scale)-guard),
 ];
 return {origin,scale,
  width:Math.max(1,Math.min(Math.ceil((x+width)*scale),Math.ceil(right*scale)+guard)-origin[0]),
  height:Math.max(1,Math.min(Math.ceil((y+height)*scale),Math.ceil(bottom*scale)+guard)-origin[1]),
 };
}
/** 📍️ One point under an affine matrix. */
export const place=(m:Matrix,p:readonly[number,number]):[number,number]=>[m[0]*p[0]+m[2]*p[1]+m[4],m[1]*p[0]+m[3]*p[1]+m[5]];
/** 📐️ Grows an extent by one point under a matrix. */
export function extendPoint(bounds:number[],m:Matrix,point:readonly[number,number],pad:number):void{const[x,y]=place(m,point);bounds[0]=Math.min(bounds[0]!,x-pad);bounds[1]=Math.min(bounds[1]!,y-pad);bounds[2]=Math.max(bounds[2]!,x+pad);bounds[3]=Math.max(bounds[3]!,y+pad);}
/** 🖼️ Accumulates transformed path bounds from one segment per turn. */
export class PaintPathCursor {
 #from: readonly [number, number] | undefined;
 #start: readonly [number, number] | undefined;

 reset(): void {
  this.#from = undefined;
  this.#start = undefined;
 }

 extend(bounds: number[], m: Matrix, segment: PathSegment, pad: number): void {
  if (segment.kind === "close") {
   this.#from = this.#start;
   return;
  }
  const include = (x: number, y: number) => extendPoint(bounds, m, [x, y], pad);
  if (segment.kind === "arc" && this.#from) includeArcExtremaV1(this.#from, segment, m, include);
  if (segment.kind === "quad") extendPoint(bounds, m, segment.ctrl, pad);
  if (segment.kind === "cubic") {
   extendPoint(bounds, m, segment.ctrl1, pad);
   extendPoint(bounds, m, segment.ctrl2, pad);
  }
  extendPoint(bounds, m, segment.to, pad);
  this.#from = segment.to;
  if (segment.kind === "move") this.#start = segment.to;
 }
}
/** ↔️ Whether two extents share no area. */
export const apart=(a:readonly number[],b:readonly number[])=>a[2]!<=b[0]!||b[2]!<=a[0]!||a[3]!<=b[1]!||b[3]!<=a[1]!;
/** 📏️ Incremental radius of a path from the conic centre, in local space. */
export class ConicPathReach {
 #from: readonly [number, number] | undefined;
 #start: readonly [number, number] | undefined;

 reset(): void {
  this.#from = undefined;
  this.#start = undefined;
 }

 include(segment: PathSegment, cx: number, cy: number): number {
  const from = this.#from;
  if (segment.kind === "close") {
   this.#from = this.#start;
   return 0;
  }
  this.#from = segment.to;
  const far = (point: readonly [number, number]) => Math.hypot(point[0] - cx, point[1] - cy);
  switch (segment.kind) {
   case "move": this.#start = segment.to; return far(segment.to);
   case "line": return far(segment.to);
   case "quad": return Math.max(far(segment.ctrl), far(segment.to));
   case "cubic": return Math.max(far(segment.ctrl1), far(segment.ctrl2), far(segment.to));
   case "arc": {
    const arc = from && arcGeometry(from, [segment.rx, segment.ry], segment.rotation, segment.largeArc, segment.sweep, segment.to);
    return arc ? far(arc.center) + Math.max(...arc.radii) : far(segment.to);
   }
  }
 }
}
/** 🥧️ Corners and flat colour of wedge `part`: the centre and two points at radius `2 * reach`, coloured at the middle angle. `order` lists the stops by offset. */
export function conicWedge(center:readonly[number,number],angle:number,reach:number,part:number,stops:Sequence<Stop>,order:Sequence<number>):{corners:[number,number][];color:Color}{
 const[cx,cy]=center,turn=(step:number)=>angle+step/CONIC_WEDGES*(Math.PI*2),from=turn(part),to=turn(part+1),k=2*reach,at=(part+.5)/CONIC_WEDGES,stop=(index:number)=>stops.at(order.at(index)!)!;
 let right=0;while(right<order.length&&stop(right).offset<=at)right++;
 let color:Color;
 if(right===0)color=stop(0).color;else if(right===order.length)color=stop(right-1).color;else{const a=stop(right-1),b=stop(right),t=(at-a.offset)/(b.offset-a.offset);color=[0,1,2,3].map(channel=>a.color[channel]!+(b.color[channel]!-a.color[channel]!)*t)as unknown as Color;}
 return{corners:[[cx,cy],[cx+k*Math.cos(from),cy+k*Math.sin(from)],[cx+k*Math.cos(to),cy+k*Math.sin(to)]],color};
}
