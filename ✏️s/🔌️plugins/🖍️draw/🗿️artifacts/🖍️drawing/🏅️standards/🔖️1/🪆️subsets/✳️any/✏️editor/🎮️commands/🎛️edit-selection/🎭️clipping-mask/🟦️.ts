/** 🎭️ Making and releasing clipping masks: a group clips its children to the geometry of its lowest child. */
export interface ClipLayer{id:string;kind:string;locked:boolean;attributes:{compositing?:{mask?:{mode:string;source?:string};[key:string]:unknown};[key:string]:unknown};children?:ClipLayer[]}
export type ClipOperation="makeClippingMask"|"releaseClippingMask";

export function clippingMask(source:readonly ClipLayer[],ids:readonly string[],operation:ClipOperation,group:{id:string}):ClipLayer[]{
  const layers=structuredClone(source) as ClipLayer[],wanted=new Set(ids),found:{layer:ClipLayer;siblings:ClipLayer[];locked:boolean}[]=[];
  const visit=(siblings:ClipLayer[],locked:boolean)=>{for(const layer of siblings){if(wanted.has(layer.id))found.push({layer,siblings,locked:locked||layer.locked});if(layer.children)visit(layer.children,locked||layer.locked);}};
  visit(layers,false);
  if(found.length===0||found.length!==wanted.size)throw new Error("drawing.selection.layer-required");
  if(found.some(entry=>entry.locked))throw new Error("drawing.layer.unlock-the-selected-layers-before-editing");
  if(operation==="releaseClippingMask"){
    let released=0;
    for(const{layer}of found){const compositing=layer.attributes.compositing;if(compositing?.mask===undefined)continue;delete compositing.mask;if(Object.keys(compositing).length===0)delete layer.attributes.compositing;released++;}
    if(released===0)throw new Error("drawing.mask.select-a-group-with-a-mask");
    return layers;
  }
  let target=found[0]!.layer;
  if(found.length!==1||target.kind!=="group"){
    if(found.length<2)throw new Error("drawing.group.needs-layers");
    const siblings=found[0]!.siblings;
    if(found.some(entry=>entry.siblings!==siblings))throw new Error("drawing.selection.same-group");
    const at=siblings.indexOf(target);
    target={id:group.id,kind:"group",locked:false,attributes:{},children:found.map(entry=>entry.layer)};
    for(const entry of found)siblings.splice(siblings.indexOf(entry.layer),1);
    siblings.splice(at,0,target);
  }
  const named=target.attributes.compositing?.mask?.source;
  target.attributes.compositing={...target.attributes.compositing,mask:{mode:"clip",...(named===undefined?{}:{source:named})}};
  return layers;
}
