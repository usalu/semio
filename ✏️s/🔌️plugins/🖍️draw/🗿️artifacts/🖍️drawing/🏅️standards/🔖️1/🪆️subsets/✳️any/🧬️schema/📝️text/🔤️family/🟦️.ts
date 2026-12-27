/** 🔤️ Authored text selects one exact shipped family without inferred substitution. */
export const DRAWING_FONT_FAMILIES=["anta","kellySlab","shareTechMono","notoEmoji","libertinusSerif"] as const;
export type DrawingFontFamily=typeof DRAWING_FONT_FAMILIES[number];
export function parseDrawingFontFamily(value:unknown):DrawingFontFamily{if(typeof value!=="string"||!DRAWING_FONT_FAMILIES.includes(value as DrawingFontFamily))throw Error("drawing.text.font");return value as DrawingFontFamily;}
export function drawingFontCatalogFamily(family:DrawingFontFamily):string{switch(family){case "anta":return "Anta";case "kellySlab":return "Kelly Slab";case "shareTechMono":return "Share Tech Mono";case "notoEmoji":return "Noto Emoji";case "libertinusSerif":return "Libertinus Serif";}}
/** 𝑰 Whether the family ships an italic face. */
export function drawingFontHasItalic(family:DrawingFontFamily):boolean{return family==="libertinusSerif";}
/** ⚖️ Whether the family ships a face of this weight and slant; no other face is ever derived from one. */
export function drawingFontHasFace(family:DrawingFontFamily,weight:number,italic:boolean):boolean{return weight===400&&(!italic||drawingFontHasItalic(family));}
/** 🔤️ Catalogue name of the face that sets the family upright or italic. */
export function drawingFontFace(family:DrawingFontFamily,italic:boolean):string{return italic&&drawingFontHasItalic(family)?"Libertinus Serif Italic":drawingFontCatalogFamily(family);}

export function drawingFontFamilyFromCatalog(value:string):DrawingFontFamily{for(const family of DRAWING_FONT_FAMILIES)if(drawingFontFace(family,false)===value||drawingFontFace(family,true)===value)return family;throw Error("drawing.text.font");}
