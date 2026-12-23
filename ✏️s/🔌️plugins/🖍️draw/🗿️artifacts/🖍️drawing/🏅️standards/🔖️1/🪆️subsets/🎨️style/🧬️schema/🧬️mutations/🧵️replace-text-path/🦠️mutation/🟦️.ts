/** 🧵️ Whole-value swap of one text layer's path binding. */
import {parseDrawingTextPath,type DrawingTextPath} from "../../../../../✳️any/🧬️schema/📝️text/🧵️path/🟦️.ts";

export interface ReplaceTextPath {readonly layerId:string;readonly path?:DrawingTextPath}
interface Layer {readonly id:string;readonly kind:string;readonly children?:readonly Layer[]}
interface Document {readonly layers:readonly Layer[]}
const find=(layers:readonly Layer[],id:string):Layer|undefined=>{for(const layer of layers){if(layer.id===id)return layer;const child=layer.kind==="group"&&layer.children?find(layer.children,id):undefined;if(child)return child;}return undefined;};
export function applyTextPathEdit<T extends Document>(snapshot:T,mutation:ReplaceTextPath):T {
  const value=mutation.path===undefined?undefined:parseDrawingTextPath(mutation.path);
  if(find(snapshot.layers,mutation.layerId)?.kind!=="text")throw new Error("Text path target must be a text layer");
  if(value&&!["path","shape"].includes(find(snapshot.layers,value.layerId)?.kind??""))throw new Error("Text can only follow an existing path or shape layer");
  const visit=(layer:Layer):Layer=>{
    if(layer.id===mutation.layerId){const {path:_,...rest}=layer as Layer&{path?:DrawingTextPath};return value===undefined?rest:{...rest,path:value} as Layer;}
    return layer.kind==="group"&&layer.children?{...layer,children:layer.children.map(visit)}:layer;
  };
  return {...snapshot,layers:snapshot.layers.map(visit)};
}
