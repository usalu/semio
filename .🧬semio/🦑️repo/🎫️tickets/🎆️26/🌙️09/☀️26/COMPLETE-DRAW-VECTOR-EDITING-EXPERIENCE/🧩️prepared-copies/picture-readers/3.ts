/** 🖼️ The pictures of a scene: the original file behind a decoded raster; twin of `🦀️.rs`. */
import type {Orientation} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts";
import {PICTURE_FAULTS,pictureOriginal,probePicture} from "../../🖼️picture-pixels/🟦️.ts";
import type {DrawingImageAsset} from "../../🟦️.ts";

/** 🖥️ The longest side a screen plan decodes. */
export const SCREEN_PICTURE_SIDE=2048;

/** 🗂️ What a writer needs besides the decoded pixels: the upright authored size and the file as imported. */
export type ScenePicture={readonly width:number;readonly height:number;readonly mediaType:"image/png"|"image/jpeg";readonly orientation:Orientation;readonly bytes:Uint8Array};

/** 🔎️ Reads the header of the asset's original, which must state the authored size, and shares its bytes. */
export function scenePicture(asset:DrawingImageAsset):ScenePicture{
 const bytes=pictureOriginal(asset),info=probePicture(bytes);
 if(info.width!==asset.width||info.height!==asset.height)throw new RangeError(PICTURE_FAULTS.unreadable);
 return {width:asset.width,height:asset.height,mediaType:info.mediaType,orientation:info.orientation,bytes};
}

const UPRIGHT={1:null,2:[-1,0,0,1,1,0],3:[-1,0,0,-1,1,1],4:[1,0,0,-1,0,1],5:[0,1,1,0,0,0],6:[0,1,-1,0,1,0],7:[0,-1,-1,0,1,1],8:[0,-1,1,0,0,1]} as const;

/** 📐️ The matrix that shows the stored file upright inside the unit square, y down. */
export function uprightMatrix(orientation:Orientation):readonly[number,number,number,number,number,number]|null{return UPRIGHT[orientation];}

function frameComponents(bytes:Uint8Array):number|undefined{
 for(let at=2;;){
  if(bytes[at]!==0xff)return undefined;
  const marker=bytes[at+1];
  if(marker===undefined)return undefined;
  if(marker===0xff){at++;continue;}
  if(marker===0x01||(marker>=0xd0&&marker<=0xd8)){at+=2;continue;}
  if(marker>=0xc0&&marker<=0xc2)return bytes[at+9];
  if(marker===0xd9||marker===0xda)return undefined;
  at+=2+bytes[at+2]!*256+bytes[at+3]!;
 }
}

/** 🗜️ The colour channels of a JPEG that a page description can take as it is: grey or colour. */
export function dctComponents(picture:ScenePicture):1|3|undefined{
 if(picture.mediaType!=="image/jpeg")return undefined;
 const count=frameComponents(picture.bytes);
 return count===1||count===3?count:undefined;
}
