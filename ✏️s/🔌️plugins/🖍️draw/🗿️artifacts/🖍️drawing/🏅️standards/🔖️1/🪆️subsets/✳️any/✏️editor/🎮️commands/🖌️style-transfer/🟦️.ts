/** 🖌️ Style transfer shared by copy style, paste style and the eyedropper, twin of the Rust command module. */
export type StyleLayer={readonly id:string;readonly locked:boolean;readonly opacity:number;readonly blendMode:string;readonly fill?:unknown;readonly stroke?:unknown;readonly children?:readonly StyleLayer[]};
export type DrawingStyle={readonly fill?:unknown;readonly stroke?:unknown;readonly opacity?:number;readonly blendMode?:string};
/** 🎨️ The appearance one layer hands to others. */
export const styleOf=(layer:StyleLayer,parts:"all"|"paint"):DrawingStyle=>parts==="paint"?{fill:layer.fill,stroke:layer.stroke}:{fill:layer.fill,stroke:layer.stroke,opacity:layer.opacity,blendMode:layer.blendMode};
/** 📋️ The first still-present selected layer, in selection order. */
export function styleSource(layers:readonly StyleLayer[],ids:readonly string[]):StyleLayer|undefined {
  const rank=new Map<string,number>();ids.forEach((id,index)=>{if(!rank.has(id))rank.set(id,index);});
  let selected:StyleLayer|undefined,best=Infinity;
  const visit=(nodes:readonly StyleLayer[])=>{for(const layer of nodes){const index=rank.get(layer.id);if(index!==undefined&&index<best){best=index;selected=layer;}if(layer.children)visit(layer.children);}};
  visit(layers);return selected;
}
/** 🧾️ The members to change on every unlocked selected layer, as `member:id`; refuses a wholly locked selection. */
export function styleChanges(layers:readonly StyleLayer[],ids:readonly string[],style:DrawingStyle):string[]{
  const selected = new Set(ids);
  if (!selected.size) return [];
  let anySelected = false, anyEditable = false;
  const changes: string[] = [];
  const same = (left: unknown, right: unknown) => JSON.stringify(left) === JSON.stringify(right);

  const visit = (nodes: readonly StyleLayer[], inherited: boolean) => {
    for (const layer of nodes) {
      const locked = inherited || layer.locked;
      if (selected.has(layer.id)) {
        anySelected = true;
        if (!locked) {
          anyEditable = true;
          if (!same(layer.fill, style.fill)) changes.push(`fill:${layer.id}`);
          if (!same(layer.stroke, style.stroke)) changes.push(`stroke:${layer.id}`);
          if (style.opacity !== undefined && style.opacity !== layer.opacity) changes.push(`opacity:${layer.id}`);
          if (style.blendMode !== undefined && style.blendMode !== layer.blendMode) changes.push(`blendMode:${layer.id}`);
        }
      }
      if (layer.children) visit(layer.children, locked);
    }
  };

  visit(layers, false);
  if (anySelected && !anyEditable) throw new Error("drawing.layer.the-selected-layer-is-locked");
  return changes;
}
