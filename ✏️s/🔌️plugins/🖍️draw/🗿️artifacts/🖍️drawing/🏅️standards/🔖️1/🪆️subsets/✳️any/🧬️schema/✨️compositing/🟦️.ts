/** ✨️ Authored compositing facet of a layer: group mask, Gaussian blur and drop shadow. */
export const MAX_EFFECT_BLUR=500,MAX_SHADOW_OFFSET=1e6;
export const DRAWING_MASK_MODES=["clip","alpha","luminance"] as const;
export type DrawingMaskMode=typeof DRAWING_MASK_MODES[number];
export interface DrawingMask{mode:DrawingMaskMode;source?:string}
/** 🌑️ `blur` is the Gaussian standard deviation (as SVG feGaussianBlur); `blur`, `dx` and `dy` are in the layer's local units. */
export interface DrawingDropShadow{dx:number;dy:number;blur:number;color:[number,number,number,number]}
/** ✨️ `blur` is the Gaussian standard deviation (as SVG feGaussianBlur) in the layer's local units. */
export interface DrawingCompositing{mask?:DrawingMask;blur?:number;shadow?:DrawingDropShadow}
function record(value:unknown,members:readonly string[],what:string):Record<string,unknown>{
  if(value===null||typeof value!=="object"||Array.isArray(value))throw new Error(`Invalid ${what}`);
  const row=value as Record<string,unknown>;
  for(const key of Object.keys(row))if(!members.includes(key))throw new Error(`Unknown ${what} member`);
  return row;
}
function ranged(value:unknown,minimum:number,maximum:number,what:string):number{
  if(typeof value!=="number"||!Number.isFinite(value)||value<minimum||value>maximum)throw new Error(`Invalid ${what}`);
  return value;
}
export function parseDrawingMaskMode(value:unknown):DrawingMaskMode{if(value!=="clip"&&value!=="alpha"&&value!=="luminance")throw new Error("drawing.mask.mode");return value;}
export function parseDrawingMask(value:unknown):DrawingMask{
  const row=record(value,["mode","source"],"mask"),out:DrawingMask={mode:parseDrawingMaskMode(row.mode)};
  if(row.source!==undefined){if(typeof row.source!=="string"||row.source.length===0)throw new Error("Invalid mask source");out.source=row.source;}
  return out;
}
export function parseDrawingDropShadow(value:unknown):DrawingDropShadow{
  const row=record(value,["dx","dy","blur","color"],"shadow");
  if(!Array.isArray(row.color)||row.color.length!==4)throw new Error("Invalid shadow color");
  return{dx:ranged(row.dx,-MAX_SHADOW_OFFSET,MAX_SHADOW_OFFSET,"shadow offset"),dy:ranged(row.dy,-MAX_SHADOW_OFFSET,MAX_SHADOW_OFFSET,"shadow offset"),blur:ranged(row.blur,0,MAX_EFFECT_BLUR,"shadow blur"),color:row.color.map(channel=>ranged(channel,0,1,"shadow color")) as DrawingDropShadow["color"]};
}
export function parseDrawingCompositing(value:unknown):DrawingCompositing{
  const row=record(value,["mask","blur","shadow"],"compositing"),out:DrawingCompositing={};
  if(row.mask!==undefined)out.mask=parseDrawingMask(row.mask);
  if(row.blur!==undefined)out.blur=ranged(row.blur,0,MAX_EFFECT_BLUR,"blur");
  if(row.shadow!==undefined)out.shadow=parseDrawingDropShadow(row.shadow);
  return out;
}
/** 🧽️ The stored form: a zero blur is absent and an empty facet is no facet. */
export function canonicalCompositing(value:DrawingCompositing):DrawingCompositing|undefined{
  const out:DrawingCompositing={};
  if(value.mask!==undefined)out.mask=value.mask;
  if(value.blur!==undefined&&value.blur!==0)out.blur=value.blur;
  if(value.shadow!==undefined)out.shadow=value.shadow;
  return Object.keys(out).length===0?undefined:out;
}
