/** 🖼️ The pictures of a scene: the original file behind a decoded raster; twin of `🦀️.rs`. */
import type {Orientation} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts";
import {PICTURE_FAULTS,pictureOriginal,probePicture,type PictureInfo} from "../../🖼️picture-pixels/🟦️.ts";
import type {DrawingImageAsset} from "../../🟦️.ts";

/** 🖥️ The longest side a screen plan decodes. */
export const SCREEN_PICTURE_SIDE=2048;

/** 🗂️ What a writer needs besides the decoded pixels: the upright authored size and the file as imported. */
export type ScenePicture={readonly width:number;readonly height:number;readonly mediaType:"image/png"|"image/jpeg"|"image/webp";readonly orientation:Orientation;readonly bytes:Uint8Array;readonly page?:PageImage};

/** 📄️ A picture a page description reads without decoding: the filter, the stored extent, the colour channels of a row, the palette and the stream itself. */
export type PageImage={readonly filter:"dct"|"pngRows";readonly width:number;readonly height:number;readonly colors:1|3;readonly palette:Uint8Array;readonly length:number;readonly cursor:()=>PageStreamCursor;readonly stream:()=>Uint8Array};

/** 🧭️ What a scene's pictures are needed as: decoded for a screen or whole, or left as their files where a writer passes them on. */
export type PicturePixels="screen"|{readonly screenSide:number}|"whole"|"svgFiles"|"pageFiles";

/** 📨️ Whether a writer takes this picture's file as it is, so that nothing has to be decoded. */
export const passes=(pictures:PicturePixels,picture:ScenePicture):boolean=>pictures==="svgFiles"&&picture.mediaType!=="image/webp"&&picture.orientation===1||pictures==="pageFiles"&&picture.page!==undefined;

/** 🧱️ One picture from its header facts and its file. */
export function newPicture(width:number,height:number,mediaType:ScenePicture["mediaType"],orientation:Orientation,bytes:Uint8Array):ScenePicture{
 const page=pageImage(mediaType,bytes);
 return {width,height,mediaType,orientation,bytes,...(page&&{page})};
}

/** 🔎️ Reads the header of the asset's original, which must state the authored size, and shares its bytes. */
export function scenePicture(asset:DrawingImageAsset,verifiedBytes?:Uint8Array,providedInfo?:PictureInfo,deferPage=false,jpegFrameInfo?:{width:number;height:number;colors:1|3},preparedPage?:PageImage|null):ScenePicture{
 const bytes=verifiedBytes??pictureOriginal(asset),info=providedInfo??probePicture(bytes);
 if(info.width!==asset.width||info.height!==asset.height)throw new RangeError(PICTURE_FAULTS.unreadable);
 if(!deferPage)return newPicture(asset.width,asset.height,info.mediaType,info.orientation,bytes);
 let loaded=preparedPage!==undefined||jpegFrameInfo!==undefined,page:PageImage|undefined=preparedPage??(jpegFrameInfo?pageSource("dct",jpegFrameInfo.width,jpegFrameInfo.height,jpegFrameInfo.colors,new Uint8Array(),bytes,bytes.length):undefined);return {width:asset.width,height:asset.height,mediaType:info.mediaType,orientation:info.orientation,bytes,get page(){if(!loaded){page=pageImage(info.mediaType,bytes);loaded=true;}return page;}};
}

const UPRIGHT={1:null,2:[-1,0,0,1,1,0],3:[-1,0,0,-1,1,1],4:[1,0,0,-1,0,1],5:[0,1,1,0,0,0],6:[0,1,-1,0,1,0],7:[0,-1,-1,0,1,1],8:[0,-1,1,0,0,1]} as const;

/** 📐️ The matrix that shows the stored file upright inside the unit square, y down. */
export function uprightMatrix(orientation:Orientation):readonly[number,number,number,number,number,number]|null{return UPRIGHT[orientation];}

/** 📎️ Iterates borrowed JPEG bytes or PNG IDAT bytes with one chunk header per turn. */
export class PageStreamCursor{
 private at:number;private end:number;private readonly view:DataView;
 constructor(private readonly file:Uint8Array,private readonly png:boolean){this.at=png?8:0;this.end=png?0:file.length;this.view=new DataView(file.buffer,file.byteOffset,file.byteLength);}
 peek(maximum:number):{bytes:Uint8Array;commit:()=>void}{
  if(this.at<this.end){const end=Math.min(this.end,this.at+maximum),bytes=this.file.subarray(this.at,end);return {bytes,commit:()=>{this.at=end;}};}
  if(!this.png||this.at+8>this.file.length)return {bytes:new Uint8Array(),commit:()=>{}};
  const at=this.at,length=this.view.getUint32(at),end=at+8+length,next=end+4,isData=this.file[at+4]===73&&this.file[at+5]===68&&this.file[at+6]===65&&this.file[at+7]===84;
  return {bytes:new Uint8Array(),commit:()=>{this.at=isData?at+8:next;this.end=isData?end:0;if(isData&&length===0){this.at=next;this.end=0;}}};
 }
 advanceSpan():void{if(this.png&&this.at===this.end){this.at+=4;this.end=0;}}
}

function pageSource(filter:"dct"|"pngRows",width:number,height:number,colors:1|3,palette:Uint8Array,file:Uint8Array,length:number):PageImage{
 const cursor=()=>new PageStreamCursor(file,filter==="pngRows");let joined:Uint8Array|undefined;return {filter,width,height,colors,palette,length,cursor,stream:()=>{if(filter==="dct")return file;if(!joined){joined=new Uint8Array(length);const reader=cursor();let at=0;while(at<length){const step=reader.peek(4096);step.commit();if(step.bytes.length){joined.set(step.bytes,at);at+=step.bytes.length;reader.advanceSpan();}}}return joined;}};
}

/** 🧾️ Discovers page passthrough one PNG chunk or JPEG marker per turn. */
export class PageImageJob{
 private readonly view:DataView;private at:number;private kind=0;private palette=new Uint8Array();private length=0;private spans=0;private page:PageImage|undefined;private done=false;
 constructor(private readonly mediaType:ScenePicture["mediaType"],private readonly file:Uint8Array){this.at=mediaType==="image/png"?8:2;this.view=new DataView(file.buffer,file.byteOffset,file.byteLength);if(mediaType==="image/webp"){this.done=true;return;}if(mediaType==="image/png"){if(file.length<33||file[12]!==73||file[13]!==72||file[14]!==68||file[15]!==82||file[24]!==8||file[28]!==0){this.done=true;return;}this.kind=file[25]!;if(this.kind!==0&&this.kind!==2&&this.kind!==3)this.done=true;}}
 advance():boolean{
  if(this.done)return true;const b=this.file,at=this.at;if(this.mediaType==="image/jpeg"){if(b[at]!==255||b[at+1]===undefined||b[at+1]===217||b[at+1]===218){this.done=true;return true;}const marker=b[at+1]!;if(marker===255){this.at++;return false;}if(marker===1||marker>=208&&marker<=216){this.at+=2;return false;}if(marker>=192&&marker<=194){if(at+9<b.length&&(b[at+9]===1||b[at+9]===3))this.page=pageSource("dct",b[at+7]!*256+b[at+8]!,b[at+5]!*256+b[at+6]!,b[at+9] as 1|3,new Uint8Array(),b,b.length);this.done=true;return true;}this.at+=2+b[at+2]!*256+b[at+3]!;return false;}
  if(at+8>b.length){this.done=true;return true;}const length=this.view.getUint32(at),end=at+8+length;if(end>b.length){this.done=true;return true;}const type=String.fromCharCode(b[at+4]!,b[at+5]!,b[at+6]!,b[at+7]!);if(type==="tRNS"){this.done=true;return true;}if(type==="IDAT"){this.length+=length;this.spans++;}if(type==="PLTE")this.palette=b.subarray(at+8,end);if(type==="IEND"){if(this.spans&&!(this.kind===3&&(this.palette.length===0||this.palette.length%3!==0||this.palette.length>768)))this.page=pageSource("pngRows",this.view.getUint32(16),this.view.getUint32(20),this.kind===2?3:1,this.kind===3?this.palette:new Uint8Array(),b,this.length);this.done=true;return true;}this.at=end+4;return false;
 }
 result():PageImage|undefined{if(!this.done)throw Error("Page metadata incomplete");return this.page;}
}

/** 🔎️ A grey or colour JPEG goes into a page whole; a PNG of 8-bit grey, colour or palette rows without interlace or transparency gives its compressed rows. */
export function pageImage(mediaType:ScenePicture["mediaType"],file:Uint8Array):PageImage|undefined{const job=new PageImageJob(mediaType,file);while(!job.advance()){}return job.result();}
