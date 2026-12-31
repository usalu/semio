/** 🖱️ Pointer selection borrows one complete cache and retains only bounded query metadata. */
import {PreparedRegionQueryJob,type PreparedRegionStamp} from "../../🟦️.ts";
import {growMask,matteScope,matteScopeDepth,maskedExtent,mattePaintCanContribute} from "../../../👁️view/🟦️.ts";
import {sceneIdentityMatches,type SceneIdentity} from "../../../🪪️identity/🟦️.ts";
import {sceneSelectionRelation, selectedPrefixes} from "../../../📋️prepare/🧭️selection/🟦️.ts";
import {SegmentEnclosureCursor,LassoInteriorCursor} from "./🪢️lasso/🟦️.ts";
import type {PreparedScene,PreparedGeometry} from "../🟦️.ts";
import {maskedRectangle,type MaskedCrossingPaint} from "./🎚️masked-crossing/🟦️.ts";
import {maskedLasso} from "./🎚️masked-lasso/🟦️.ts";
import type {ScenePlanNode} from "../../../🗺️plan-model/🎟️owned/🟦️.ts";
type Point=readonly[number,number];
export type PreparedSceneIdentity={readonly source:SceneIdentity;readonly build:string;readonly flatness:number};
export type PreparedScenePick={kind:"point";point:Point;tolerance:number;requiredFlatness:number}|{kind:"rectangle";start:Point;end:Point;crossing:boolean}|{kind:"lasso";points:readonly Point[]};
export type PreparedScenePickProgress={phase:"nodes"|"paint"|"complete";work:number;done:boolean};
const valid=(v:number)=>Number.isFinite(v)&&Math.abs(v)<=1e9;
const point=(p:Point)=>p.length===2&&p.every(valid);
const visible=(n:ScenePlanNode):boolean=>{if(!n.visible||!(n.opacity>0))return false;for(let at=0;at<n.groups.length;at++)if(!(n.groups.at(at)!.opacity>0))return false;return true;};
const pathOf=(n:ScenePlanNode):number[]=>Array.from({length:n.sourcePath.length},(_,at)=>n.sourcePath.at(at)!);
const stamp=(identity:PreparedSceneIdentity,entry:number):PreparedRegionStamp=>({...identity,entry});
const matches=(a:PreparedSceneIdentity,b:PreparedSceneIdentity)=>sceneIdentityMatches(a.source,b.source)&&a.build===b.build&&a.flatness===b.flatness;
function segmentCrossesRectangle(a:Point,b:Point,min:Point,max:Point):boolean{let lo=0,hi=1;for(const axis of [0,1]as const){const d=b[axis]-a[axis];if(d===0){if(a[axis]<min[axis]||a[axis]>max[axis])return false;}else{const t0=(min[axis]-a[axis])/d,t1=(max[axis]-a[axis])/d;lo=Math.max(lo,Math.min(t0,t1));hi=Math.min(hi,Math.max(t0,t1));if(lo>hi)return false;}}return true;}
function quadCrossesRectangle(quad:readonly Point[],min:Point,max:Point):boolean{return quadContains(quad,min,0)||quad.some((a,i)=>segmentCrossesRectangle(a,quad[(i+1)%4]!,min,max));}
function quadContains(quad:readonly Point[],p:Point,tolerance:number):boolean{let winding=0;for(let i=0;i<4;i++){const a=quad[i]!,b=quad[(i+1)%4]!,dx=b[0]-a[0],dy=b[1]-a[1],length=Math.hypot(dx,dy),t=length?Math.max(0,Math.min(length,((p[0]-a[0])*dx+(p[1]-a[1])*dy)/length)):0,distance=Math.hypot(p[0]-a[0]-(length?dx*t/length:0),p[1]-a[1]-(length?dy*t/length:0)),rounding=Math.max(1,...a.map(Math.abs),...b.map(Math.abs),...p.map(Math.abs))*Number.EPSILON*8;if(distance<=tolerance+rounding)return true;if((a[1]<=p[1]&&b[1]>p[1])||(b[1]<=p[1]&&a[1]>p[1])){const t=(p[1]-a[1])/(b[1]-a[1]);if(a[0]*(1-t)+b[0]*t>p[0])winding++;}}return winding%2!==0;}
/** 📦️ Whether contours inside `bounds` can contain `p` or pass within `tolerance` of it, with the edge test's own rounding allowance. */
function reaches(bounds:readonly number[]|null,p:Point,tolerance:number):boolean{if(!bounds)return false;const reach=tolerance+Math.max(1,...bounds.map(Math.abs),...p.map(Math.abs))*Number.EPSILON*8;return p[0]>=bounds[0]!-reach&&p[0]<=bounds[2]!+reach&&p[1]>=bounds[1]!-reach&&p[1]<=bounds[3]!+reach;}
/** 🎯️ Partial candidate indices stay private until the exact cache query is complete. */
export class PreparedScenePickJob{
 private identity:PreparedSceneIdentity;private query:PreparedScenePick;private next:number|null=null;private active=0;private path:PreparedRegionQueryJob|null=null;private rectangle:{min:Point;max:Point;slot:number;contour:number;edge:number}|null=null;private lassoBounds:[number,number,number,number]|null=null;private lasso:{slot:number;contour:number;edge:number;seen:boolean;segment:SegmentEnclosureCursor|null;interior:LassoInteriorCursor|null}|null=null;private hits:number[]=[];private readonly masks=new Map<string,[number,number,number,number]>();private readonly inside=new Set<string>();private readonly matteMembers=new Map<string,MaskedCrossingPaint[]>();private maskedDrag:{scene:PreparedScene;query:Generator<void,boolean,void>}|null=null;private phase:PreparedScenePickProgress["phase"]="nodes";private work=0;private cancelled=false;private failure:unknown=null;
 private maxHits:number;
 constructor(identity:PreparedSceneIdentity,query:PreparedScenePick,maxHits:number){
  this.maxHits=maxHits;
  new PreparedRegionQueryJob(stamp(identity,0),[0,0],0,16);if(!Number.isSafeInteger(maxHits)||maxHits<1||maxHits>256)throw new RangeError("Invalid prepared scene query contract");
  switch(query.kind){case"point":new PreparedRegionQueryJob(stamp(identity,0),query.point,query.tolerance,query.requiredFlatness);this.query={...query,point:[...query.point]};break;case"rectangle":if(!point(query.start)||!point(query.end)||typeof query.crossing!=="boolean")throw new RangeError("Invalid prepared scene rectangle");this.query={...query,start:[...query.start],end:[...query.end]};break;case"lasso":if(query.points.length<3||query.points.length>256||!query.points.every(point))throw new RangeError("Invalid prepared scene lasso");this.query={...query,points:query.points.map(p=>[...p]as[number,number])};break;default:throw new RangeError("Invalid prepared scene query");}
  this.identity={...identity,source:{...identity.source,revision:[...identity.source.revision]}};if(this.query.kind==="lasso"){this.lassoBounds=[Infinity,Infinity,-Infinity,-Infinity];for(const p of this.query.points){this.lassoBounds[0]=Math.min(this.lassoBounds[0],p[0]);this.lassoBounds[1]=Math.min(this.lassoBounds[1],p[1]);this.lassoBounds[2]=Math.max(this.lassoBounds[2],p[0]);this.lassoBounds[3]=Math.max(this.lassoBounds[3],p[1]);}}
 }
 private authority(live:PreparedSceneIdentity):void{if(this.cancelled)throw new DOMException("Prepared scene query cancelled","AbortError");if(this.failure)throw this.failure;if(!matches(this.identity,live))throw new RangeError("Prepared scene query authority changed");}
 private admit(index:number):void{if(this.hits.length>=this.maxHits)throw new RangeError("drawing.operation.prepared-scene-query-exceeds-result-capacity");this.hits.push(index);}
 private mattePaint(index:number,node:ScenePlanNode,geometry:PreparedGeometry,depth:number):MaskedCrossingPaint{
  const masks:MaskedCrossingPaint[][]=[];
  for(let at=depth;at<node.groups.length;at++){
   const scope=node.groups.at(at)!.id+"#mask";
   if(this.masks.has(scope))masks.push(this.matteMembers.get(scope)??[]);
  }
  return {entry:index,geometry,masks};
 }
 private step(scene:PreparedScene,live:PreparedSceneIdentity):void{
  if(this.phase==="paint"){
   if(this.maskedDrag){
    if(this.maskedDrag.scene!==scene)throw new RangeError("Prepared scene cache entry changed");
    const paint=scene.geometry[this.active]!.paint;if(paint.kind==="path"&&paint.regions.flatness!==live.flatness)throw new RangeError("Prepared scene cache precision changed");
    const result=this.maskedDrag.query.next();
    if(result.done){if(result.value)this.admit(this.active);this.maskedDrag=null;this.phase="nodes";}
    return;
   }
   if(this.lasso){const cursor=this.lasso,query=this.query;if(query.kind!=="lasso")throw new RangeError("Prepared scene lasso owner changed");const paint=scene.geometry[this.active]!.paint;
    if(paint.kind==="path"&&paint.regions.flatness!==live.flatness)throw new RangeError("Prepared scene cache precision changed");
    if(cursor.interior){const enclosed=cursor.interior.advance(query.points,paint);if(enclosed!==null){if(enclosed)this.admit(this.active);this.lasso=null;this.phase="nodes";}return;}
    if(cursor.segment){const enclosed=cursor.segment.advance(query.points);if(enclosed===false){this.lasso=null;this.phase="nodes";}else if(enclosed===true){cursor.segment=null;cursor.edge++;}return;}
    const contours=paint.kind==="path"?(cursor.slot===0?paint.regions.fill:paint.regions.stroke):paint.kind==="empty"?[]:[paint.corners];
    if(cursor.slot===(paint.kind==="path"?2:1)){if(cursor.seen)cursor.interior=new LassoInteriorCursor(scene.geometry[this.active]!.bounds!);else{this.lasso=null;this.phase="nodes";}return;}
    const contour=contours[cursor.contour];if(!contour){cursor.slot++;cursor.contour=0;cursor.edge=0;return;}if(cursor.edge===contour.length){cursor.contour++;cursor.edge=0;return;}cursor.segment=new SegmentEnclosureCursor(contour[cursor.edge]!,contour[(cursor.edge+1)%contour.length]!);cursor.seen=true;return;
   }
   const s=stamp(live,this.active),paint=scene.geometry[this.active]!.paint;if(paint.kind!=="path")throw new RangeError("Prepared scene cache entry changed");if(paint.regions.flatness!==live.flatness)throw new RangeError("Prepared scene cache precision changed");
   if(this.path){if(this.path.advance(paint.regions,s,1).done){const hit=this.path.result(s);this.path=null;if(hit){const scope=matteScope(scene.plan.nodes.at(this.active)!.groups);if(scope===null){this.admit(this.active);this.phase=this.rectangle?"nodes":"complete";}else{this.inside.add(scope);this.phase="nodes";}this.rectangle=null;}else if(!this.rectangle)this.phase="nodes";}return;}
   const q=this.rectangle!;if(q.slot===2){this.rectangle=null;this.phase="nodes";return;}const contours=q.slot===0?paint.regions.fill:paint.regions.stroke,c=contours[q.contour];if(!c){q.slot++;q.contour=0;q.edge=0;return;}if(q.edge>=c.length){q.contour++;q.edge=0;return;}const a=c[q.edge]!,b=c[(q.edge+1)%c.length]!;q.edge++;if(segmentCrossesRectangle(a,b,q.min,q.max)){this.admit(this.active);this.rectangle=null;this.phase="nodes";}return;
  }
  if(this.next===null){this.next=scene.plan.nodes.length;return;}if(this.next===0){this.phase="complete";return;}const index=--this.next,node=scene.plan.nodes.at(index)!,g=scene.geometry[index]!,q=this.query,scope=matteScope(node.groups),shown=visible(node);
  if(scope!==null){
   const depth=matteScopeDepth(node.groups),own=g.bounds;
   const bounds=shown&&own&&matteNodePaint(node,depth)?maskedExtent([...own],node.groups,this.masks,false,depth):null;
   growMask(this.masks,scope,bounds);
   if(bounds&&(q.kind==="rectangle"||q.kind==="lasso")){
    const members=this.matteMembers.get(scope)??[];
    members.push(this.mattePaint(index,node,g,depth));
    this.matteMembers.set(scope,members);
   }
   if(!bounds||q.kind!=="point")return;
   for(let at=depth;at<node.groups.length;at++){
    const nested=node.groups.at(at)!.id+"#mask";
    if(this.masks.has(nested)&&!this.inside.has(nested))return;
   }
   if(g.paint.kind==="path"&&reaches(g.paint.regions.bounds,q.point,0)){this.path=new PreparedRegionQueryJob(stamp(live,index),q.point,0,q.requiredFlatness);this.active=index;this.phase="paint";}
   else if(g.paint.kind==="image"&&quadContains(g.paint.corners,q.point,0))this.inside.add(scope);
   return;
  }
  if(!shown||node.lockedAncestors!==0)return;
  for(let at=0;at<node.groups.length;at++){const mask=node.groups.at(at)!.id+"#mask";if(q.kind==="point"&&this.masks.has(mask)&&!this.inside.has(mask))return;}
  const clipped=g.bounds?maskedExtent([g.bounds[0],g.bounds[1],g.bounds[2],g.bounds[3]],node.groups,this.masks,false):null;
  switch(q.kind){case"point":switch(g.paint.kind){case"empty":break;case"path":if(reaches(g.paint.regions.bounds,q.point,q.tolerance)){this.path=new PreparedRegionQueryJob(stamp(live,index),q.point,q.tolerance,q.requiredFlatness);this.active=index;this.phase="paint";}break;case"image":if(quadContains(g.paint.corners,q.point,q.tolerance)){this.admit(index);this.phase="complete";}break;}break;
   case"rectangle":if(clipped){
    const[x,y,r,b]=clipped,min:Point=[Math.min(q.start[0],q.end[0]),Math.min(q.start[1],q.end[1])],max:Point=[Math.max(q.start[0],q.end[0]),Math.max(q.start[1],q.end[1])];
    if(min[0]>r||max[0]<x||min[1]>b||max[1]<y)break;
    const candidate=this.masks.size?this.mattePaint(index,node,g,0):null;
    if(candidate?.masks.length){
     this.maskedDrag={scene,query:maskedRectangle(candidate,min,max,clipped,q.crossing,live,quadContains)};
     this.active=index;this.phase="paint";break;
    }
    if(!q.crossing){if(x>=min[0]&&y>=min[1]&&r<=max[0]&&b<=max[1])this.admit(index);break;}
    switch(g.paint.kind){
     case"empty":break;
     case"path":this.rectangle={min,max,slot:0,contour:0,edge:0};this.path=new PreparedRegionQueryJob(stamp(live,index),min,0,live.flatness);this.active=index;this.phase="paint";break;
     case"image":if(quadCrossesRectangle(g.paint.corners,min,max))this.admit(index);break;
    }
   }break;
   case"lasso":if(clipped){const[x,y,r,b]=clipped,[left,top,right,bottom]=this.lassoBounds!;if(x>right||r<left||y>bottom||b<top)break;const candidate=this.masks.size?this.mattePaint(index,node,g,0):null;if(candidate?.masks.length){this.maskedDrag={scene,query:maskedLasso(candidate,q.points,live.flatness)};this.active=index;this.phase="paint";break;}if(x>=left&&y>=top&&r<=right&&b<=bottom){this.lasso={slot:0,contour:0,edge:0,seen:false,segment:null,interior:null};this.active=index;this.phase="paint";}}break;
  }
 }
 advance(scene:PreparedScene,live:PreparedSceneIdentity,grant:number):PreparedScenePickProgress{if(!Number.isSafeInteger(grant)||grant<1)throw new RangeError("Invalid prepared scene query work grant");try{this.authority(live);if(scene.flatness!==this.identity.flatness||scene.geometry.length!==scene.plan.nodes.length||scene.geometry.length>1024)throw new RangeError("Prepared scene cache precision or structure changed");for(let at=0;at<grant&&this.phase!=="complete";at++){this.step(scene,live);this.work++;}}catch(error){if(!this.cancelled&&!this.failure)this.failure=error;throw error;}return{phase:this.phase,work:this.work,done:this.phase==="complete"};}
 result(live:PreparedSceneIdentity):readonly number[]{this.authority(live);if(this.phase!=="complete")throw new Error("Prepared scene query incomplete");return this.hits;}
 cancel():void{this.cancelled=true;this.maskedDrag=null;this.matteMembers.clear();}
}
/** 📐️ Selection presentation and pointer handles share cached bounds and unlocked ancestry. */
export function preparedSelectionBounds(scene:PreparedScene,ids:readonly string[]):[number,number,number,number]|null{
 const wanted=new Set(ids),selected=new Set<string>();for(let at=0;at<scene.plan.nodes.length;at++){const node=scene.plan.nodes.at(at)!;if(wanted.has(node.id))selected.add(pathOf(node).join());}let bounds:[number,number,number,number]|null=null;const masks=new Map<string,[number,number,number,number]>();
 for(let index=scene.plan.nodes.length-1;index>=0;index--){const node=scene.plan.nodes.at(index)!,scope=matteScope(node.groups),own=scene.geometry[index]!.bounds;if(scope!==null)growMask(masks,scope,visible(node)&&own&&matteNodePaint(node,matteScopeDepth(node.groups))?maskedExtent([...own],node.groups,masks,true,matteScopeDepth(node.groups)):null);if(!visible(node)||sceneSelectionRelation(pathOf(node),node.lockedAncestors,selectedPrefixes(selected,pathOf(node))).boundsSelection===null)continue;const raw=own??scene.geometry[index]!.geometryBounds,next=raw&&maskedExtent([raw[0],raw[1],raw[2],raw[3]],node.groups,masks);if(next)bounds=bounds?[Math.min(bounds[0],next[0]),Math.min(bounds[1],next[1]),Math.max(bounds[2],next[2]),Math.max(bounds[3],next[3])]:[...next];}return bounds;
}

function matteNodePaint(node:ScenePlanNode,depth:number):boolean{
 const content=node.content;
 return mattePaintCanContribute(node.groups,depth,content.kind==="image","fill" in content?content.fill:null,"stroke" in content?content.stroke:null);
}
