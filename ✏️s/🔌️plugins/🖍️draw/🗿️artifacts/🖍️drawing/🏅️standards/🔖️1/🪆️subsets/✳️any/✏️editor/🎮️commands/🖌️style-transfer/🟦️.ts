/** 🖌️ Style transfer shared by copy style, paste style and the eyedropper, twin of the Rust command module. */
export type StyleLayer={readonly id:string;readonly locked:boolean;readonly opacity:number;readonly blendMode:string;readonly fill?:unknown;readonly stroke?:unknown};
export type DrawingStyle={readonly fill?:unknown;readonly stroke?:unknown;readonly opacity?:number;readonly blendMode?:string};
/** 🎨️ The appearance one layer hands to others. */
export const styleOf=(layer:StyleLayer,parts:"all"|"paint"):DrawingStyle=>parts==="paint"?{fill:layer.fill,stroke:layer.stroke}:{fill:layer.fill,stroke:layer.stroke,opacity:layer.opacity,blendMode:layer.blendMode};
/** 🧾️ The members to change on every unlocked selected layer, as `member:id`; refuses a wholly locked selection. */
export function styleChanges(layers:readonly StyleLayer[],ids:readonly string[],style:DrawingStyle):string[]{
 const selected=layers.filter(layer=>ids.includes(layer.id)),targets=selected.filter(layer=>!layer.locked);
 if(targets.length===0&&selected.length>0)throw new Error("drawing.layer.the-selected-layer-is-locked");
 const same=(a:unknown,b:unknown)=>JSON.stringify(a)===JSON.stringify(b);
 return targets.flatMap(layer=>[...(same(layer.fill,style.fill)?[]:["fill"]),...(same(layer.stroke,style.stroke)?[]:["stroke"]),...(style.opacity===undefined||style.opacity===layer.opacity?[]:["opacity"]),...(style.blendMode===undefined||style.blendMode===layer.blendMode?[]:["blendMode"])].map(member=>`${member}:${layer.id}`));
}
