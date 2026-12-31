/** 👁️ Complete scene records borrow geometry and preserve semantic text and images. */
import type {CompositeEffect} from "@semio-tech/framework/pixels/compositing";
import type {DocumentSceneNode} from "../🗺️plan-model/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../🗺️plan-model/🎟️owned/🟦️.ts";
import {sceneSelectionRelation, selectedPrefixes,list,plainFill,plainStroke} from "../📋️prepare/🟦️.ts";
import type {RasterSceneGroup} from "../📷️raster/🟦️.ts";
import type {PathSegment} from "@semio-tech/framework/2d";
import type { Fill } from "../../🎨️fill/🖌️paint-model/🟦️.ts";
import type {PathRasterStroke} from "../../🧮️geometry/📷️raster/🟦️.ts";
import {multiply,segmentBounds,type Matrix,type Point} from "../../🧮️geometry/🟦️.ts";
export interface PreparedSceneNode{readonly id:string;readonly groups:readonly RasterSceneGroup[];readonly transform:Matrix;readonly segments:readonly PathSegment[];readonly opacity:number;readonly blendMode:DocumentSceneNode["blendMode"];readonly visible:boolean;readonly fillRule?:"nonzero"|"evenodd";readonly fill?:Fill;readonly stroke?:PathRasterStroke;readonly image?:{readonly assetId:string;readonly width:number;readonly height:number;readonly crop?:readonly[number,number,number,number]};}
const nodeIndex=(plan:ScenePlanRead):Map<string,ScenePlanNode>=>{const index=new Map<string,ScenePlanNode>();for(let at=0;at<plan.nodes.length;at++){const node=plan.nodes.at(at)!;index.set(node.id,node);}return index;};
/** 🎯️ Group selection includes all rendered descendants, with authored identity preserved. */
export function preparedSceneSelection(plan:ScenePlanRead,ids:readonly string[]):ReadonlySet<string>{const index=nodeIndex(plan),selected=new Set<string>(),pending=[...ids];while(pending.length){const id=pending.pop()!;if(selected.has(id))continue;selected.add(id);const node=index.get(id);if(node?.content.kind==="group")pending.push(...list(node.content.children,child=>child));}return selected;}
/** 🎯️ Resolve membership through the actual prepared group graph. */
export function preparedSceneSelected(plan:ScenePlanRead,ids:readonly string[],id:string):boolean{return preparedSceneSelection(plan,ids).has(id);}
/** 🎬️ Borrow paths and paints; complete plans contain no unresolved algorithm nodes. */
export function preparedSceneNodes(plan:ScenePlanRead,transformation?:readonly[readonly string[],Matrix]):PreparedSceneNode[]{const out:PreparedSceneNode[]=[],selected=transformation?preparedSceneSelection(plan,transformation[0]):null;for(let at=0;at<plan.nodes.length;at++){const node=plan.nodes.at(at)!,content=node.content;if(content.kind==="group")continue;if(content.kind==="boolean"||content.kind==="trace"||content.kind==="text")throw Error("Unresolved algorithm in completed canvas plan");let transform:Matrix=[...node.transform] as Matrix;if(transformation&&selected!.has(node.id))transform=multiply(transformation[1],transform);const common={id:node.id,groups:list(node.groups,group=>group),transform,segments:content.kind==="path"||content.kind==="glyphs"?list(content.segments,segment=>segment):[],opacity:node.opacity,blendMode:node.blendMode,visible:node.visible};if(content.kind==="image"){let asset:{id:string;image:{width:number;height:number}}|undefined;for(let index=0;index<plan.assets.length&&!asset;index++){const candidate=plan.assets.at(index)!;if(candidate.id===content.asset)asset=candidate;}if(!asset)throw Error("Missing completed scene image asset");out.push({...common,image:{assetId:asset.id,width:content.width,height:content.height,...(content.crop?{crop:[content.crop[0]/asset.image.width,content.crop[1]/asset.image.height,content.crop[2]/asset.image.width,content.crop[3]/asset.image.height]as const}:{})}});}else out.push({...common,fillRule:content.fillRule,...(content.fill?{fill:plainFill(content.fill)!}:{}),...(content.stroke?{stroke:plainStroke(content.stroke)!}:{})});}return out;}

export type PreparedSceneBounds=[number,number,number,number];
/** 🪢️ Visible descendants contribute handles only through an unlocked selected prefix. */
export function preparedSceneSelectionBounds(plan:ScenePlanRead,ids:readonly string[]):PreparedSceneBounds|null{
 const index=nodeIndex(plan),selected=new Set(ids.flatMap(id=>{const node=index.get(id);return node?[list(node.sourcePath,step=>step).join()]:[];}));
 let bounds:PreparedSceneBounds|null=null;
 const nodes=preparedSceneNodes(plan),masks=maskExtents(nodes);
 for(const node of nodes){
  if(!node.visible||node.opacity<=0||node.groups.some(group=>group.opacity<=0))continue;
  const source=index.get(node.id)!;
  const path=list(source.sourcePath,step=>step);
  if(sceneSelectionRelation(path,source.lockedAncestors,selectedPrefixes(selected,path)).boundsSelection===null)continue;
  const own=preparedSceneNodeBounds(node),next=own&&maskedExtent(own,node.groups,masks);if(next)bounds=preparedSceneUnion(bounds,next);
 }
 return bounds;
}
type MatteGroups={readonly length:number;at(index:number):{readonly id:string;readonly blendMode:string;readonly effect?:CompositeEffect}|undefined};

/** 🎭️ The innermost matte scope, or `-1` for ordinary content. */
export function matteScopeDepth(groups:MatteGroups):number{
 for(let at=groups.length-1;at>=0;at--){
  const mode=groups.at(at)!.blendMode;
  if(mode==="maskAlpha"||mode==="maskLuminance")return at;
 }
 return -1;
}

/** 🎭️ The mask scope a matte node paints into, or `null` for ordinary content. */
export function matteScope(groups:MatteGroups):string|null{
 const depth=matteScopeDepth(groups);
 return depth<0?null:groups.at(depth)!.id;
}
/** 🎭️ Registers a matte and unions its visible extent. */
export function growMask(masks:Map<string,PreparedSceneBounds>,scope:string,next:readonly number[]|null):void{const old=masks.get(scope)??[Infinity,Infinity,-Infinity,-Infinity];masks.set(scope,next?[Math.min(old[0],next[0]!),Math.min(old[1],next[1]!),Math.max(old[2],next[2]!),Math.max(old[3],next[3]!)] : old);}
type MatteColor=readonly[number,number,number,number];
type MatteFill={readonly kind:string;readonly color?:MatteColor};
type MatteStroke={readonly color:MatteColor;readonly paint?:MatteFill|null};
/** 🔦️ A matte can contribute if its paint has a surviving channel or an inner effect can add one. */
export function mattePaintCanContribute(groups:MatteGroups,depth:number,image:boolean,fill?:MatteFill|null,stroke?:MatteStroke|null):boolean{
 if(image)return true;
 const colors=[fill,stroke?.paint??(stroke?{kind:"solid",color:stroke.color}:null)];
 const hasChannel=(color:MatteColor,luminance:boolean)=>color[3]>0&&(!luminance||color[0]>0||color[1]>0||color[2]>0);
 const luminance=groups.at(depth)!.blendMode==="maskLuminance";
 if(colors.some(paint=>paint&&(paint.kind!=="solid"||!paint.color||hasChannel(paint.color,luminance))))return true;
 if(!luminance||!colors.some(paint=>paint?.color&&hasChannel(paint.color,false)))return false;
 for(let at=depth+1;at<groups.length;at++)if(groups.at(at)?.effect?.shadow)return true;
 return false;
}
/** 🎭️ Extent of each mask, keyed by its mask scope. */
export function maskExtents(nodes:readonly PreparedSceneNode[]):ReadonlyMap<string,PreparedSceneBounds>{
 const out=new Map<string,PreparedSceneBounds>();
 for(let at=nodes.length-1;at>=0;at--){
  const node=nodes[at]!,depth=matteScopeDepth(node.groups);
  if(depth<0)continue;
  const own=node.visible&&node.opacity>0&&node.groups.every(group=>group.opacity>0)&&mattePaintCanContribute(node.groups,depth,!!node.image,node.fill,node.stroke)?preparedSceneNodeBounds(node):null;
  growMask(out,node.groups[depth]!.id,own&&maskedExtent(own,node.groups,out,true,depth));
 }
 return out;
}
/** ✨️ An extent enlarged by a scope's effect: three deviations of the blur, then the offset shadow and three of its own. */
export function effectExtent(bounds:PreparedSceneBounds,effect:CompositeEffect):PreparedSceneBounds{
 const own=3*effect.blur,shadow=effect.shadow,out:PreparedSceneBounds=[bounds[0]-own,bounds[1]-own,bounds[2]+own,bounds[3]+own];if(!shadow)return out;
 const reach=3*shadow.blur;return preparedSceneUnion(out,[out[0]+shadow.dx-reach,out[1]+shadow.dy-reach,out[2]+shadow.dx+reach,out[3]+shadow.dy+reach]);
}
/** ✂️ The painted extent inside the scopes around a node, innermost first: effects enlarge it unless `spread` is off, masks
 * restrict it; `null` when the masks leave nothing. */
export function maskedExtent(bounds:PreparedSceneBounds,groups:{readonly length:number;at(index:number):{readonly id:string;readonly effect?:CompositeEffect}|undefined},masks:ReadonlyMap<string,readonly number[]>,spread=true,fromDepth=0):PreparedSceneBounds|null{
 let out:PreparedSceneBounds=[...bounds];
 for(let at=groups.length-1;at>=fromDepth;at--){const group=groups.at(at)!;if(spread&&group.effect)out=effectExtent(out,group.effect);const mask=masks.get(group.id+"#mask");if(!mask)continue;out=[Math.max(out[0],mask[0]!),Math.max(out[1],mask[1]!),Math.min(out[2],mask[2]!),Math.min(out[3],mask[3]!)];if(out[0]>out[2]||out[1]>out[3])return null;}
 return out;
}
/** 📐️ World extrema include affine stroke envelopes and explicit semantic extent fallbacks. */
export function preparedSceneNodeBounds(node:PreparedSceneNode):PreparedSceneBounds|null{
 const extent=node.image?[node.image.width,node.image.height]:null;
 const segments:readonly PathSegment[]=extent?[{kind:"move",to:[0,0]},{kind:"line",to:[extent[0]!,0]},{kind:"line",to:[extent[0]!,extent[1]!]},{kind:"line",to:[0,extent[1]!]},{kind:"close"}]:node.segments;
 let bounds:PreparedSceneBounds|null=null,current:Readonly<Point>=[0,0],start:Readonly<Point>=current;
 for(const segment of segments){if(segment.kind==="close"&&!bounds)continue;const[x,y,w,h]=segmentBounds(segment,current,start,node.transform);bounds=preparedSceneUnion(bounds,[x,y,x+w,y+h]);if(segment.kind==="move"){current=segment.to;start=current;}else if(segment.kind==="close")current=start;else current=segment.to;}
 if(!bounds||!bounds.every(Number.isFinite))return null;
 const radius=(node.stroke?.width??0)*.5,dx=radius*Math.hypot(node.transform[0],node.transform[2]),dy=radius*Math.hypot(node.transform[1],node.transform[3]);return[bounds[0]-dx,bounds[1]-dy,bounds[2]+dx,bounds[3]+dy];
}
/** 📷️ Framing unions actual visible geometry with the authored artboard. */
export function preparedSceneBounds(artboard:{readonly width:number;readonly height:number}|null,nodes:readonly PreparedSceneNode[]):PreparedSceneBounds{
 let bounds:PreparedSceneBounds|null=artboard&&artboard.width>0&&artboard.height>0?[0,0,artboard.width,artboard.height]:null;
 const masks=maskExtents(nodes);
 for(const node of nodes){if(!node.visible||node.opacity<=0||node.groups.some(group=>group.opacity<=0)||matteScope(node.groups)!==null)continue;const own=preparedSceneNodeBounds(node),next=own&&maskedExtent(own,node.groups,masks);if(next)bounds=preparedSceneUnion(bounds,next);}return bounds??[0,0,1024,1024];
}
/** 🧩️ Retain extrema without changing the caller's rectangle. */
export function preparedSceneUnion(old:PreparedSceneBounds|null,next:PreparedSceneBounds):PreparedSceneBounds{return old?[Math.min(old[0],next[0]),Math.min(old[1],next[1]),Math.max(old[2],next[2]),Math.max(old[3],next[3])]:[...next];}
