/** ✨️ Whole-value swap of one layer's compositing facet; the stored form drops inactive members. */
import {canonicalCompositing,parseDrawingCompositing,type DrawingCompositing} from "../../../../../✳️any/🧬️schema/✨️compositing/🟦️.ts";

export interface ReplaceLayerCompositing {readonly layerId:string;readonly compositing?:DrawingCompositing}
interface Layer {readonly id:string;readonly kind:string;readonly attributes:object;readonly children?:readonly Layer[]}
interface Document {readonly layers:readonly Layer[]}
export function applyCompositingEdit<T extends Document>(snapshot:T,mutation:ReplaceLayerCompositing):T {
  if(!mutation.layerId)throw new Error("Invalid compositing edit");
  const value=mutation.compositing===undefined?undefined:canonicalCompositing(parseDrawingCompositing(mutation.compositing));
  let found=false;
  const visit=(layer:Layer):Layer=>{
    if(layer.id===mutation.layerId){
      if(value?.mask!==undefined&&layer.kind!=="group")throw new Error("A mask needs a group");
      found=true;
      const {compositing:_,...attributes}=layer.attributes as {compositing?:DrawingCompositing};
      return {...layer,attributes:value===undefined?attributes:{...attributes,compositing:value}};
    }
    return layer.kind==="group"&&layer.children?{...layer,children:layer.children.map(visit)}:layer;
  };
  const layers=snapshot.layers.map(visit);
  if(!found)throw new Error("Compositing target is missing");
  return {...snapshot,layers};
}
