/** 📥️ An imported page as an addition to an existing drawing: one group clipped to the page, placed, with its assets; twin of `🦀️.rs`. */
import {binary64,binary64Value} from "@semio-tech/framework/value/ieee754";
import {drawingPathFromGeometry,type DrawingImageAsset,type DrawingLayerNode} from "../../../../../../../../../🧬️schema/🟦️.ts";
import type {DrawingSnapshot} from "../../../../../../../../../🧬️schema/📸️snapshot/🟦️.ts";
import {drawingMatrixToTransform,drawingTransformToWords} from "../../../../../../../../../🧬️schema/🧮️geometry/↗️affine/🟦️.ts";

/** ↘️ How far each further file of one gesture is shifted, so that none covers another exactly. */
export const PDF_CASCADE=24;
/** 📍️ Where an inserted page goes: its group, position among the siblings, centre and number within one gesture. */
export interface PdfPlacement {parent?:string;index?:number;centre?:[number,number];step?:number}
/** 🧱️ One layer to create: its parent, its position and the node. */
export interface PdfInsertLayer {parent?:string;index?:number;layer:DrawingLayerNode}
/** 📦️ The creations of one insert, in order, with the assets they need and the group to select. */
export interface PdfInsert {layers:PdfInsertLayer[];assets:[string,DrawingImageAsset][];selected:string}
type Node=DrawingLayerNode&{id:string;children?:Node[]};

const LAYER_BYTES=1_024,SEGMENT_BYTES=96;
/** ⚖️ About how many bytes a layer takes as an operation: a fixed share, and one per path segment or character. */
function weight(node:Node):number {
  if(node.kind==="group")return LAYER_BYTES+node.children!.reduce((sum,child)=>sum+weight(child),0);
  if(node.kind==="path")return LAYER_BYTES+node.segments.length*SEGMENT_BYTES;
  return LAYER_BYTES+(node.kind==="text"?new TextEncoder().encode(node.content).length:0);
}
const baseOf=(id:string,name:string,x:number,y:number)=>({id,name,visible:true,locked:false,opacity:binary64(1),blendMode:"normal",transform:drawingTransformToWords(drawingMatrixToTransform([1,0,0,1,x,y])),attributes:{fillRule:"nonzero" as const}});
/** ✂️ A group above about `chunk` bytes travels as its shell, with its mask child, and then its other children. */
function split(parent:string|undefined,index:number|undefined,node:Node,chunk:number,out:PdfInsertLayer[]):void {
  const place={...(parent===undefined?{}:{parent}),...(index===undefined?{}:{index})};
  if(node.kind!=="group"||weight(node)<=chunk){out.push({...place,layer:node});return;}
  const kept=node.attributes.compositing?.mask?1:0;
  out.push({...place,layer:{...node,children:node.children!.slice(0,kept)} as Node});
  node.children!.slice(kept).forEach((child,at)=>split(node.id,kept+at,child,chunk,out));
}
/** 📄️ Wraps the imported `page`, whose ids start with `root`, into one group centred on the placement. */
export function planPdfInsert(page:DrawingSnapshot,root:string,placement:PdfPlacement,chunk:number):PdfInsert {
  const width=page.artboard?binary64Value(page.artboard.width):0,height=page.artboard?binary64Value(page.artboard.height):0;
  const shift=(placement.step??0)*PDF_CASCADE,centre=placement.centre;
  const x=centre?centre[0]-width/2+shift:shift,y=centre?centre[1]-height/2+shift:shift;
  const corners:[number,number][]=[[0,0],[width,0],[width,height],[0,height]];
  const clip={...baseOf(`${root}.clip`,"clip",0,0),kind:"path",attributes:{fillRule:"nonzero",fill:{kind:"solid",color:[binary64(0),binary64(0),binary64(0),binary64(1)]}},segments:[...corners.map((to,at)=>drawingPathFromGeometry({kind:at?"line":"move",to})),drawingPathFromGeometry({kind:"close"})]} as Node;
  const group={...baseOf(root,page.title??"PDF",x,y),kind:"group",attributes:{fillRule:"nonzero",compositing:{mask:{mode:"clip"}}},isolation:false,children:[clip,...page.layers as Node[]]} as Node;
  const layers:PdfInsertLayer[]=[];
  split(placement.parent,placement.index,group,Math.max(1,chunk),layers);
  return {layers,assets:Object.entries(page.assets) as [string,DrawingImageAsset][],selected:root};
}
function groupPath(nodes:readonly Node[],id:string,locked:boolean):boolean|undefined {
  for(const node of nodes){
    if(node.kind!=="group")continue;
    const held=locked||node.locked;
    if(node.id===id)return !held&&node.visible&&!node.attributes.compositing?.mask;
    const found=groupPath(node.children!,id,held);
    if(found!==undefined)return found;
  }
}
/** 🎯️ The group an insert goes into: the named one while it is a group, else the root; with none named, the single selected group that is visible, unlocked and unmasked, else the root. */
export function insertionParent(document:DrawingSnapshot,named:string|undefined,selected:readonly string[]):string|undefined {
  if(named!==undefined)return groupPath(document.layers as Node[],named,false)===undefined?undefined:named;
  return selected.length===1&&groupPath(document.layers as Node[],selected[0]!,false)===true?selected[0]:undefined;
}
