/** 🖼️ The pictures of a scene: the original file behind a decoded raster; twin of `🦀️.rs`. */
import type {Orientation} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts";
import {PICTURE_FAULTS,pictureOriginal,probePicture} from "../../🖼️picture-pixels/🟦️.ts";
import type {DrawingImageAsset} from "../../🟦️.ts";

/** 🖥️ The longest side a screen plan decodes. */
export const SCREEN_PICTURE_SIDE=2048;

/** 🗂️ What a writer needs besides the decoded pixels: the upright authored size and the file as imported. */
export type ScenePicture={readonly width:number;readonly height:number;readonly mediaType:"image/png"|"image/jpeg";readonly orientation:Orientation;readonly bytes:Uint8Array;readonly page?:PageImage};

/** 📄️ A picture a page description reads without decoding: the filter, the stored extent, the colour channels of a row, the palette and the stream itself. */
export type PageImage={readonly filter:"dct"|"pngRows";readonly width:number;readonly height:number;readonly colors:1|3;readonly palette:Uint8Array;readonly stream:()=>Uint8Array};

/** 🧭️ What a scene's pictures are needed as: decoded for a screen or whole, or left as their files where a writer passes them on. */
export type PicturePixels="screen"|{readonly screenSide:number}|"whole"|"svgFiles"|"pageFiles";

/** 📨️ Whether a writer takes this picture's file as it is, so that nothing has to be decoded. */
export const passes=(pictures:PicturePixels,picture:ScenePicture):boolean=>pictures==="svgFiles"||pictures==="pageFiles"&&picture.page!==undefined;

/** 🧱️ One picture from its header facts and its file. */
export function newPicture(width:number,height:number,mediaType:ScenePicture["mediaType"],orientation:Orientation,bytes:Uint8Array):ScenePicture{
 const page=pageImage(mediaType,bytes);
 return {width,height,mediaType,orientation,bytes,...(page&&{page})};
}

/** 🔎️ Reads the header of the asset's original, which must state the authored size, and shares its bytes. */
export function scenePicture(asset:DrawingImageAsset):ScenePicture{
 const bytes=pictureOriginal(asset),info=probePicture(bytes);
 if(info.width!==asset.width||info.height!==asset.height)throw new RangeError(PICTURE_FAULTS.unreadable);
 return newPicture(asset.width,asset.height,info.mediaType,info.orientation,bytes);
}

const UPRIGHT={1:null,2:[-1,0,0,1,1,0],3:[-1,0,0,-1,1,1],4:[1,0,0,-1,0,1],5:[0,1,1,0,0,0],6:[0,1,-1,0,1,0],7:[0,-1,-1,0,1,1],8:[0,-1,1,0,0,1]} as const;

/** 📐️ The matrix that shows the stored file upright inside the unit square, y down. */
export function uprightMatrix(orientation:Orientation):readonly[number,number,number,number,number,number]|null{return UPRIGHT[orientation];}

function jpegFrame(bytes:Uint8Array):[number,number,number]|undefined{
 for(let at=2;;){
  if(bytes[at]!==0xff)return undefined;
  const marker=bytes[at+1];
  if(marker===undefined)return undefined;
  if(marker===0xff){at++;continue;}
  if(marker===0x01||(marker>=0xd0&&marker<=0xd8)){at+=2;continue;}
  if(marker>=0xc0&&marker<=0xc2)return at+9<bytes.length?[bytes[at+7]!*256+bytes[at+8]!,bytes[at+5]!*256+bytes[at+6]!,bytes[at+9]!]:undefined;
  if(marker===0xd9||marker===0xda)return undefined;
  at+=2+bytes[at+2]!*256+bytes[at+3]!;
 }
}

/** 🔎️ A grey or colour JPEG goes into a page whole; a PNG of 8-bit grey, colour or palette rows without interlace or transparency gives its compressed rows. */
export function pageImage(mediaType:ScenePicture["mediaType"],file:Uint8Array):PageImage|undefined{
 if(mediaType==="image/jpeg"){
  const frame=jpegFrame(file);
  if(!frame||(frame[2]!==1&&frame[2]!==3))return undefined;
  return {filter:"dct",width:frame[0],height:frame[1],colors:frame[2],palette:new Uint8Array(),stream:()=>file};
 }
 const view=new DataView(file.buffer,file.byteOffset,file.byteLength),name=(at:number)=>String.fromCharCode(...file.subarray(at,at+4));
 if(file.length<33||name(12)!=="IHDR"||file[24]!==8||file[28]!==0)return undefined;
 const kind=file[25]!;
 if(kind!==0&&kind!==2&&kind!==3)return undefined;
 const spans:Uint8Array[]=[];let palette=new Uint8Array();
 for(let at=8;;){
  if(at+8>file.length)return undefined;
  const length=view.getUint32(at),type=name(at+4);
  if(at+8+length>file.length||type==="tRNS")return undefined;
  if(type==="IDAT")spans.push(file.subarray(at+8,at+8+length));
  if(type==="PLTE")palette=file.slice(at+8,at+8+length);
  if(type==="IEND")break;
  at+=12+length;
 }
 if(spans.length===0||kind===3&&(palette.length===0||palette.length%3!==0||palette.length>768))return undefined;
 let joined:Uint8Array|undefined;
 const stream=()=>{if(!joined){joined=new Uint8Array(spans.reduce((sum,span)=>sum+span.length,0));let to=0;for(const span of spans){joined.set(span,to);to+=span.length;}}return joined;};
 return {filter:"pngRows",width:view.getUint32(16),height:view.getUint32(20),colors:kind===2?3:1,palette:kind===3?palette:new Uint8Array(),stream};
}
