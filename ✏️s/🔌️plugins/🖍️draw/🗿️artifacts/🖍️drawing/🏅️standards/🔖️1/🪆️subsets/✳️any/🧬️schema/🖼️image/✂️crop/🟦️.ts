/** ✂️ Authored non-destructive crop of an image layer: the visible part of its asset in asset pixels. */
export const MAX_IMAGE_CROP=1e9;
export interface DrawingImageCrop{x:number;y:number;width:number;height:number}
/** 🔍️ The same relative part of an asset of `to` pixels that the crop shows of one of `from` pixels; `null` when that is the whole asset. */
export function rescaleDrawingImageCrop(crop:DrawingImageCrop,from:readonly [number,number],to:readonly [number,number]):DrawingImageCrop|null{
  const axis=(start:number,length:number,from:number,to:number):[number,number]=>{const at=Math.min(start*to/from,Math.max(to-1,0));return[at,Math.min(Math.max(length*to/from,1),to-at)];};
  const[x,width]=axis(crop.x,crop.width,from[0],to[0]),[y,height]=axis(crop.y,crop.height,from[1],to[1]);
  return x===0&&y===0&&width===to[0]&&height===to[1]?null:{x,y,width,height};
}
/** 🚪️ Admit one exact crop rectangle. */
export function parseDrawingImageCrop(value:unknown):DrawingImageCrop{
  if(value===null||typeof value!=="object"||Array.isArray(value))throw new Error("Invalid image crop");
  const row=value as Record<string,unknown>;
  for(const key of Object.keys(row))if(!["x","y","width","height"].includes(key))throw new Error("Unknown image crop member");
  const number=(key:string,positive:boolean):number=>{const word=row[key];if(typeof word!=="number"||!(word>=0&&word<=MAX_IMAGE_CROP)||(positive&&word===0))throw new Error(`Invalid image crop ${key}`);return word;};
  return{x:number("x",false),y:number("y",false),width:number("width",true),height:number("height",true)};
}
