/** 🔤️ Bold and italic of the selected texts, only with faces their fonts ship: nothing is ever emboldened or slanted by the program. */
export const BOLD_WEIGHT=700,REGULAR_WEIGHT=400;
export const TEXT_STYLE_OPERATIONS=["toggleBold","toggleItalic"] as const;
export type TextStyleOperation=typeof TEXT_STYLE_OPERATIONS[number];
export interface TextStyleFace{weight:number;italic:boolean}
export interface TextStyleRow{id:string;weight:number;italic:boolean;faces:readonly TextStyleFace[]}
export interface TextStyleChange{id:string;weight:number;italic:boolean}
export type TextStyleRefusal="drawing.text.style-needs-text"|"drawing.text.no-bold-face"|"drawing.text.no-italic-face";
export type TextStylePlan={refusal:TextStyleRefusal}|{changes:TextStyleChange[]};
/** 🔎️ Whether a font ships the face of this weight and slant. */
export function hasTextFace(faces:readonly TextStyleFace[],weight:number,italic:boolean):boolean{return faces.some(face=>face.weight===weight&&face.italic===italic);}
/** 🎚️ Switches the style on for every selected text, or off when all already have it; one text without the face refuses all. */
export function planTextStyle(rows:readonly TextStyleRow[],operation:TextStyleOperation):TextStylePlan{
  if(rows.length===0)return{refusal:"drawing.text.style-needs-text"};
  const bold=operation==="toggleBold",on=!rows.every(row=>bold?row.weight===BOLD_WEIGHT:row.italic);
  const targets=rows.map(row=>({row,id:row.id,weight:bold?(on?BOLD_WEIGHT:REGULAR_WEIGHT):row.weight,italic:bold?row.italic:on}));
  if(targets.some(target=>!hasTextFace(target.row.faces,target.weight,target.italic)))return{refusal:bold?"drawing.text.no-bold-face":"drawing.text.no-italic-face"};
  return{changes:targets.filter(({row,weight,italic})=>row.weight!==weight||row.italic!==italic).map(({id,weight,italic})=>({id,weight,italic}))};
}
