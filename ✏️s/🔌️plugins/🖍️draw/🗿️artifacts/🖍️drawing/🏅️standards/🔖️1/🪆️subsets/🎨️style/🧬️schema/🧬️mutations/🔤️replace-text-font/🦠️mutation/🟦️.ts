/** 🔤️ Whole-value swap of the carried font one text asks for. */
import {parseDrawingTextFont,type DrawingTextFont} from "../../../../../✳️any/🧬️schema/📝️text/🗂️fonts/🟦️.ts";
export interface ReplaceTextFont {readonly layerId:string;readonly font?:DrawingTextFont}
interface Layer {readonly id:string;readonly kind:string;readonly children?:readonly Layer[]}
export function applyTextFontEdit<T extends {readonly layers:readonly Layer[]}>(snapshot:T,mutation:ReplaceTextFont):T {
  const value=mutation.font===undefined?undefined:parseDrawingTextFont(mutation.font);
  let found=false;
  const visit=(layer:Layer):Layer=>{
    if(layer.id===mutation.layerId){
      if(layer.kind!=="text")throw new Error("Text font target must be a text layer");
      found=true;const {font:_,...rest}=layer as Layer&{font?:DrawingTextFont};return value===undefined?rest:{...rest,font:value} as Layer;
    }
    return layer.kind==="group"&&layer.children?{...layer,children:layer.children.map(visit)}:layer;
  };
  const layers=snapshot.layers.map(visit);
  if(!found)throw new Error("Text font target does not exist");
  return {...snapshot,layers};
}
