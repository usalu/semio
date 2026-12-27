/** 📐️ Authored paragraph typography of a text layer; every absent member keeps the plain single-style run. */
export const DEFAULT_TEXT_LINE_HEIGHT=1.2,MAX_TEXT_LINE_HEIGHT=16,MAX_TEXT_EXTENT=1e6;
export const DEFAULT_TEXT_WEIGHT=400,BOLD_TEXT_WEIGHT=700;
export const TEXT_ALIGNMENTS=["start","center","end"] as const;
export type TextAlignment=typeof TEXT_ALIGNMENTS[number];
export interface DrawingTextTypography{align?:TextAlignment;boxWidth?:number;lineHeight?:number;letterSpacing?:number;italic?:boolean;weight?:number}
export function parseTextAlignment(value:unknown):TextAlignment{if(value!=="start"&&value!=="center"&&value!=="end")throw new Error("drawing.text.invalid-text-alignment");return value;}
export function parseDrawingTextTypography(value:unknown):DrawingTextTypography{
  if(value===null||typeof value!=="object"||Array.isArray(value))throw new Error("Invalid text typography");
  const row=value as Record<string,unknown>,out:DrawingTextTypography={};
  for(const key of Object.keys(row))if(!["align","boxWidth","lineHeight","letterSpacing","italic","weight"].includes(key))throw new Error("Unknown text typography member");
  const number=(key:string,admits:(value:number)=>boolean):number=>{const word=row[key];if(typeof word!=="number"||!Number.isFinite(word)||!admits(word))throw new Error(`Invalid text typography ${key}`);return word;};
  if(row.align!==undefined)out.align=parseTextAlignment(row.align);
  if(row.boxWidth!==undefined)out.boxWidth=number("boxWidth",width=>width>0&&width<=MAX_TEXT_EXTENT);
  if(row.lineHeight!==undefined)out.lineHeight=number("lineHeight",height=>height>0&&height<=MAX_TEXT_LINE_HEIGHT);
  if(row.letterSpacing!==undefined)out.letterSpacing=number("letterSpacing",spacing=>Math.abs(spacing)<=MAX_TEXT_EXTENT);
  if(row.italic!==undefined){if(typeof row.italic!=="boolean")throw new Error("Invalid text typography italic");out.italic=row.italic;}
  if(row.weight!==undefined)out.weight=number("weight",weight=>Number.isInteger(weight)&&weight>=1&&weight<=1000);
  return out;
}
/** 🧽️ The stored form: defaults are absent and an all-default facet is no facet. */
export function canonicalTextTypography(value:DrawingTextTypography):DrawingTextTypography|undefined{
  const out:DrawingTextTypography={};
  if(value.align!==undefined&&value.align!=="start")out.align=value.align;
  if(value.boxWidth!==undefined&&value.boxWidth!==0)out.boxWidth=value.boxWidth;
  if(value.lineHeight!==undefined&&value.lineHeight!==DEFAULT_TEXT_LINE_HEIGHT)out.lineHeight=value.lineHeight;
  if(value.letterSpacing!==undefined&&value.letterSpacing!==0)out.letterSpacing=value.letterSpacing;
  if(value.italic)out.italic=true;
  if(value.weight!==undefined&&value.weight!==DEFAULT_TEXT_WEIGHT)out.weight=value.weight;
  return Object.keys(out).length===0?undefined:out;
}
/** 📏️ Font-independent `[x, y, width, height]` of a text block relative to its origin: every scalar advances 0.6 font sizes plus the letter spacing, and a box wraps at whole words. */
export function textFallbackRectangle(content:string,size:number,typography:DrawingTextTypography={}):[number,number,number,number]{
  const advance=size*0.6+(typography.letterSpacing??0),box=typography.boxWidth,limit=box!==undefined&&advance>0?Math.max(1,Math.floor(box/advance)):undefined;
  let lines=1,widest=0,used=0,word=0,spaces=0,carriage=false;
  for(const scalar of content){
    if(scalar==="\n"&&carriage){carriage=false;continue;}
    carriage=scalar==="\r";
    if(scalar==="\n"||scalar==="\r"){widest=Math.max(widest,used);lines++;used=word=spaces=0;continue;}
    if(scalar===" "||scalar==="\t"){spaces++;word=0;continue;}
    word++;used+=spaces+1;spaces=0;
    if(limit!==undefined&&used>limit){const carried=word<used?Math.min(word,limit):1;widest=Math.max(widest,Math.min(used-carried,limit));lines++;used=carried;}
  }
  widest=Math.max(widest,used);
  const width=box??Math.max(0,widest*advance),x=box!==undefined?0:-width*(typography.align==="end"?1:typography.align==="center"?0.5:0);
  return[x===0?0:x,0,width,lines*size*(typography.lineHeight??DEFAULT_TEXT_LINE_HEIGHT)];
}
