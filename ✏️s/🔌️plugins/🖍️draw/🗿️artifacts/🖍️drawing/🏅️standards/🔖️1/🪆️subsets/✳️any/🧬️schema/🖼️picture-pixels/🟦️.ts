/** 🖼️ A stored picture is its original file: header facts, admission, content keys, data URIs and one granted decode to upright pixels, cached per process; twin of `🦀️.rs`. */
import {sha256Hex,Sha256Stream,hexLower} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔏️hash/🟦️.ts";
import {base64StandardDecode,base64StandardEncode} from "@semio-tech/framework/io/base64";
import type {PixelImage} from "@semio-tech/framework/pixels/editing";
import type {RetainedCloneGrant,RetainedCloneProgress} from "@semio-tech/value-ts/retained-clone/contract";
import {encodedOrientation,orientedSize,orientedSource,type Orientation} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts";
import {MetadataRemovalJob,type CleanImage} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🟦️.ts";
import {PngDecodeJob} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🟦️.ts";
import {JpegDecodeJob} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🟦️.ts";
import type {DrawingImageAsset} from "../🟦️.ts";
import {stillWebpHeader} from "../🖼️picture-original/🟦️.ts";

/** 📏️ Most pixels one stored picture may have. */
export const PICTURE_PIXEL_LIMIT=50_331_648;
/** ⚖️ Most bytes one stored picture file may have; its base64 stays inside the 64 MiB of one edit. */
export const PICTURE_FILE_LIMIT=26_214_400;
/** 👣️ Source bytes one admission turn cleans or copies; a multiple of three, so every run encodes to base64 on its own. */
export const ADMISSION_STEP_BYTES=65_535;
/** 🧠️ Decoded pixels the process keeps before the least recently used ones go. */
const CACHE_BYTES=100_663_296;

/** 🚫️ The fault codes a notice table translates: why a picture is not admitted or cannot be shown. */
export const PICTURE_FAULTS={unreadable:"drawing.import.image-unreadable",variant:"drawing.import.image-variant",tooManyPixels:"drawing.import.image-pixel-limit",fileTooLarge:"drawing.import.image-file-limit"} as const;
const fail=(fault:keyof typeof PICTURE_FAULTS):never=>{throw new RangeError(PICTURE_FAULTS[fault]);};

/** 🔎️ What the header of a picture file states; `width` and `height` are upright. */
export interface PictureInfo {mediaType:DrawingImageAsset["mediaType"];width:number;height:number;orientation:Orientation}

const starts=(bytes:Uint8Array,signature:readonly number[],at=0)=>signature.every((byte,index)=>bytes[at+index]===byte);

function pngExtent(bytes:Uint8Array):[number,number]{
 if(bytes.length<24||!starts(bytes,[0x49,0x48,0x44,0x52],12))fail("unreadable");
 const view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 return [view.getUint32(16),view.getUint32(20)];
}

function jpegFrame(bytes:Uint8Array):[number,number]{
 const pair=(from:number)=>from+2<=bytes.length?bytes[from]!*256+bytes[from+1]!:fail("unreadable");
 let at=2;
 for(;;){
  while(bytes[at]===0xff&&bytes[at+1]===0xff)at++;
  const marker=bytes[at+1];
  if(bytes[at]!==0xff||marker===undefined)return fail("unreadable");
  if(marker===0x01||(marker>=0xd0&&marker<=0xd8)){at+=2;continue;}
  if(marker>=0xc0&&marker<=0xcf&&marker!==0xc4&&marker!==0xc8&&marker!==0xcc){
   if(marker>0xc2||bytes[at+4]!==8||(bytes[at+9]!==1&&bytes[at+9]!==3))fail("variant");
   return [pair(at+7),pair(at+5)];
  }
  if(marker===0xd9||marker===0xda)fail("unreadable");
  at+=2+pair(at+2);
 }
}

/** 🔬️ Reads type, extent and orientation from the header alone, and refuses what the pixel job could not decode. */
export function probePicture(bytes:Uint8Array):PictureInfo{
 if(bytes.length>PICTURE_FILE_LIMIT)fail("fileTooLarge");
 const webp=stillWebpHeader(bytes);
 if(webp){
  if(webp.width*webp.height>PICTURE_PIXEL_LIMIT||Math.max(webp.width,webp.height)>16_384)fail("tooManyPixels");
  const [width,height]=orientedSize(webp.width,webp.height,webp.orientation);
  return {mediaType:"image/webp",width,height,orientation:webp.orientation};
 }
 const png=starts(bytes,[0x89,0x50,0x4e,0x47,13,10,26,10]);
 if(!png&&!starts(bytes,[0xff,0xd8]))fail("unreadable");
 const [stored,rows]=png?pngExtent(bytes):jpegFrame(bytes);
 if(stored*rows===0)fail("unreadable");
 if(stored*rows>PICTURE_PIXEL_LIMIT||Math.max(stored,rows)>16_384)fail("tooManyPixels");
 const orientation=encodedOrientation(bytes),[width,height]=orientedSize(stored,rows,orientation);
 return {mediaType:png?"image/png":"image/jpeg",width,height,orientation};
}

class ExifOrientationJob{
 private readonly view:DataView;private little=false;private directory=0;private count=0;private at=0;private invalid=false;
 constructor(private readonly bytes:Uint8Array,private readonly start:number,private readonly end:number){
  this.view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);if(end>bytes.length||end-start<8){this.invalid=true;return;}const little=bytes[start]===0x49&&bytes[start+1]===0x49&&bytes[start+2]===42&&bytes[start+3]===0,big=bytes[start]===0x4d&&bytes[start+1]===0x4d&&bytes[start+2]===0&&bytes[start+3]===42;if(!little&&!big){this.invalid=true;return;}this.little=little;this.directory=this.view.getUint32(start+4,little);if(this.directory+2>end-start){this.invalid=true;return;}this.count=this.view.getUint16(start+this.directory,little);
 }
 advance():Orientation|undefined{if(this.invalid||this.at>=this.count)return 1;const at=this.start+this.directory+2+this.at++*12;if(at+2>this.end)return 1;const tag=this.view.getUint16(at,this.little);if(tag===0x0112&&at+10<=this.end&&this.view.getUint16(at+2,this.little)===3&&this.view.getUint32(at+4,this.little)===1){const value=this.view.getUint16(at+8,this.little);if(value>=1&&value<=8)return value as Orientation;}return undefined;}
}

/** 🖼️ Probes PNG dimensions and EXIF orientation one chunk or TIFF entry per turn. */
export class PngInfoJob{
 private readonly width:number;private readonly height:number;private readonly view:DataView;private at=8;private tiff:ExifOrientationJob|undefined;private info:PictureInfo|undefined;
 constructor(private readonly bytes:Uint8Array){
  if(bytes.length>PICTURE_FILE_LIMIT)fail("fileTooLarge");if(!starts(bytes,[0x89,0x50,0x4e,0x47,13,10,26,10]))fail("unreadable");
  const [width,height]=pngExtent(bytes);if(width*height===0)fail("unreadable");if(width*height>PICTURE_PIXEL_LIMIT||Math.max(width,height)>16384)fail("tooManyPixels");this.width=width;this.height=height;this.view=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 }
 private finish(orientation:Orientation):boolean{const [width,height]=orientedSize(this.width,this.height,orientation);this.info={mediaType:"image/png",width,height,orientation};return true;}
 advance():boolean{
  if(this.info)return true;if(this.tiff){const orientation=this.tiff.advance();return orientation===undefined?false:this.finish(orientation);}
  if(this.at+8>this.bytes.length)return this.finish(1);const end=this.at+8+this.view.getUint32(this.at);if(starts(this.bytes,[0x65,0x58,0x49,0x66],this.at+4)){this.tiff=new ExifOrientationJob(this.bytes,this.at+8,end);return false;}if(starts(this.bytes,[0x49,0x45,0x4e,0x44],this.at+4))return this.finish(1);this.at=end+4;return false;
 }
 result():PictureInfo{if(!this.info)throw Error("PNG metadata incomplete");return this.info;}
}

/** 📸️ Probes JPEG frame and EXIF orientation one marker or TIFF entry per turn. */
export class JpegInfoJob{
 private at=2;private frame=true;private width=0;private height=0;private colors:1|3=1;private tiff:ExifOrientationJob|undefined;private info:PictureInfo|undefined;
 constructor(private readonly bytes:Uint8Array){if(bytes.length>PICTURE_FILE_LIMIT)fail("fileTooLarge");if(!starts(bytes,[255,216]))fail("unreadable");}
 private finish(orientation:Orientation):boolean{const [width,height]=orientedSize(this.width,this.height,orientation);this.info={mediaType:"image/jpeg",width,height,orientation};return true;}
 advance():boolean{
  if(this.info)return true;if(this.tiff){const orientation=this.tiff.advance();return orientation===undefined?false:this.finish(orientation);}
  const b=this.bytes,at=this.at;if(b[at]===255&&b[at+1]===255){this.at++;return false;}const marker=b[at+1];if(b[at]!==255||marker===undefined){if(this.frame)fail("unreadable");return this.finish(1);}if(marker===1||marker>=208&&marker<=216){this.at+=2;return false;}
  if(this.frame&&marker>=192&&marker<=207&&marker!==196&&marker!==200&&marker!==204){if(marker>194||b[at+4]!==8||(b[at+9]!==1&&b[at+9]!==3))fail("variant");if(at+9>b.length)fail("unreadable");this.width=b[at+7]!*256+b[at+8]!;this.height=b[at+5]!*256+b[at+6]!;this.colors=b[at+9] as 1|3;if(this.width*this.height===0)fail("unreadable");if(this.width*this.height>PICTURE_PIXEL_LIMIT||Math.max(this.width,this.height)>16384)fail("tooManyPixels");this.frame=false;this.at=2;return false;}
  if(marker===217||marker===218){if(this.frame)fail("unreadable");return this.finish(1);}if(at+4>b.length){if(this.frame)fail("unreadable");return this.finish(1);}const length=b[at+2]!*256+b[at+3]!;if(!this.frame){if(length<2||at+2+length>b.length)return this.finish(1);if(marker===225&&length>=8&&starts(b,[69,120,105,102,0,0],at+4)){this.tiff=new ExifOrientationJob(b,at+10,at+2+length);return false;}}this.at+=2+length;return false;
 }
 result():PictureInfo{if(!this.info)throw Error("JPEG metadata incomplete");return this.info;}
 frameInfo():{width:number;height:number;colors:1|3}{if(!this.info)throw Error("JPEG metadata incomplete");return {width:this.width,height:this.height,colors:this.colors};}
}

/** 🌐️ The original file as a data URI, without re-encoding. */
export function pictureDataUri(asset:DrawingImageAsset):string{return `data:${asset.mediaType};base64,${asset.source.data}`;}

/** 🧾️ The stored hash of a picture file, computed once when it is admitted. */
export function pictureContentHash(bytes:Uint8Array):string{return sha256Hex(bytes);}

/** 🧾️ Verifies the actual encoded source in bounded chunks before content-key sharing. */
export class PictureIdentityJob {
 private readonly hash=new Sha256Stream();private at=0;private done=false;
 constructor(private readonly data:string,private readonly expected:string){
  if(!/^[0-9a-f]{64}$/.test(expected)||!data.length||data.length%4!==0||data.length>Math.ceil(PICTURE_FILE_LIMIT/3)*4)fail("unreadable");
 }
 nextCopyBytes():number{return this.at<this.data.length?Math.min(256,this.data.length-this.at):32;}
 advance():boolean{
  if(this.done)return true;
  if(this.at<this.data.length){const end=Math.min(this.at+256,this.data.length),part=this.data.slice(this.at,end);if(end<this.data.length&&part.includes("="))fail("unreadable");let bytes:Uint8Array;try{bytes=base64StandardDecode(part)}catch{return fail("unreadable")}this.hash.update(bytes);this.at=end;return false;}
  if(hexLower(this.hash.digest())!==this.expected)fail("unreadable");this.done=true;return true;
 }
}

/** 🔑️ The content key of one stored picture, parsed from the stored hash; nothing is hashed. */
export function pictureKey(asset:DrawingImageAsset):Uint8Array{
 return Uint8Array.from({length:32},(_,at)=>{const pair=asset.source.hash.slice(at*2,at*2+2);return /^[0-9a-fA-F]{2}$/.test(pair)?Number.parseInt(pair,16):0;});
}

const keyText=(key:Uint8Array)=>Array.from(key,byte=>byte.toString(16).padStart(2,"0")).join("");
/** 📄️ Decodes this asset’s actual source without trusting its claimed content key. */
export function pictureOriginal(asset:DrawingImageAsset):Uint8Array{
 try{return base64StandardDecode(asset.source.data);}catch{return fail("unreadable");}
}

const PNG_END=[0,0,0,0,0x49,0x45,0x4e,0x44,0xae,0x42,0x60,0x82],JPEG_END=[0xff,0xd9];

/** 🚪️ Admits one picture file a bounded run at a time: private metadata is removed, then the file is hashed. */
export class AdmissionJob{
 private readonly info:PictureInfo;private readonly sourceBytes:number;private cleaning:MetadataRemovalJob|undefined;private clean:CleanImage|undefined;private data=new Uint8Array(0);private copied=0;private text="";
 /** 🆕️ Refuses from size and header alone, before anything is copied. */
 constructor(source:Uint8Array){this.info=probePicture(source);this.sourceBytes=source.length;this.cleaning=new MetadataRemovalJob(source);}
 /** 📈️ Bytes of work done, of all. */
 progress():{completed:number;total:number}{return {completed:(this.cleaning?.consumed??this.sourceBytes)+this.copied,total:this.sourceBytes+(this.clean?.byteLength??this.sourceBytes)};}
 /** ⏭️ One turn; the asset once the file is cleaned and hashed. */
 advance():DrawingImageAsset|undefined{
  if(this.cleaning){
   if(this.cleaning.advance(ADMISSION_STEP_BYTES)){this.clean=this.cleaning.result();this.cleaning=undefined;this.data=new Uint8Array(this.clean.byteLength);}
   return undefined;
  }
  const clean=this.clean??fail("unreadable");
  const run=this.data.subarray(this.copied,this.copied+ADMISSION_STEP_BYTES),read=clean.read(this.copied,run);
  this.text+=base64StandardEncode(run);this.copied+=read;
  if(this.copied<clean.byteLength)return read===0?fail("unreadable"):undefined;
  const {width,height,mediaType}=this.info,end=mediaType==="image/png"?PNG_END:JPEG_END;
  if(mediaType==="image/webp"){
   const clean=probePicture(this.data);
   if(clean.mediaType!==mediaType||clean.width!==width||clean.height!==height||clean.orientation!==this.info.orientation)fail("unreadable");
  }else if(!starts(this.data,end,this.data.length-end.length))fail("unreadable");
  return {width,height,mediaType,source:{kind:"inline",hash:pictureContentHash(this.data),data:this.text}};
 }
}

/** 🧱️ Bytes of filtered rows one encoding turn takes. */
export const ENCODE_STEP_BYTES=32_768;
const LENGTHS:ReadonlyArray<readonly [number,number]>=[[3,0],[4,0],[5,0],[6,0],[7,0],[8,0],[9,0],[10,0],[11,1],[13,1],[15,1],[17,1],[19,2],[23,2],[27,2],[31,2],[35,3],[43,3],[51,3],[59,3],[67,4],[83,4],[99,4],[115,4],[131,5],[163,5],[195,5],[227,5],[258,0]];
const CRC=Uint32Array.from({length:256},(_,value)=>{let crc=value;for(let bit=0;bit<8;bit++)crc=(crc>>>1)^((crc&1)?0xedb88320:0);return crc>>>0;});

class Bits{
 readonly out:number[];held:number;count:number;
 constructor(out:number[],held:number,count:number){this.out=out;this.held=held;this.count=count;}
 put(value:number,count:number):void{this.held|=value<<this.count;this.count+=count;while(this.count>=8){this.out.push(this.held&255);this.held>>>=8;this.count-=8;}}
 code(code:number,length:number):void{let reversed=0;for(let bit=0;bit<length;bit++)reversed|=((code>>>bit)&1)<<(length-1-bit);this.put(reversed,length);}
 align():void{if(this.count>0)this.put(0,8-this.count);}
 fixed(block:Uint8Array,distance:number,last:boolean):void{
  this.put((last?1:0)|2,3);
  for(let at=0;at<block.length;){
   let run=0;if(at>=distance)while(run<258&&at+run<block.length&&block[at+run]===block[at+run-distance])run++;
   if(run>=3){
    let index=LENGTHS.length-1;while(LENGTHS[index]![0]>run)index--;
    const symbol=257+index;if(symbol<280)this.code(symbol-256,7);else this.code(0xc0+symbol-280,8);
    this.put(run-LENGTHS[index]![0],LENGTHS[index]![1]);this.code(distance-1,5);at+=run;
   }else{const byte=block[at]!;if(byte<144)this.code(0x30+byte,8);else this.code(0x190+byte-144,9);at++;}
  }
  this.code(0,7);
 }
 stored(block:Uint8Array,last:boolean):void{this.put(last?1:0,3);this.align();const length=block.length;this.out.push(length&255,length>>>8,~length&255,(~length>>>8)&255);for(const byte of block)this.out.push(byte);}
}

function pngChunk(parts:Uint8Array[],kind:string,data:ArrayLike<number>):number{
 const chunk=new Uint8Array(12+data.length),view=new DataView(chunk.buffer);view.setUint32(0,data.length);
 for(let at=0;at<4;at++)chunk[4+at]=kind.charCodeAt(at);chunk.set(data,8);
 let crc=0xffffffff;for(let at=4;at<8+data.length;at++)crc=(crc>>>8)^CRC[(crc^chunk[at]!)&255]!;
 view.setUint32(8+data.length,(crc^0xffffffff)>>>0);parts.push(chunk);return chunk.length;
}

/** 🧵️ Writes converted straight RGBA as one PNG that every platform spells alike: RGB when opaque and RGBA otherwise, every row filtered by its left neighbour, each run as the shorter of a stored block and a fixed-Huffman block that repeats only the pixel before; twin of `🦀️.rs`. */
export class EncodeJob{
 private readonly width:number;private readonly pixels:ArrayLike<number>;private readonly channels:3|4;private readonly total:number;
 private at=0;private held=0;private count=0;private adlerA=1;private adlerB=0;private size:number;private readonly parts:Uint8Array[]=[Uint8Array.of(137,80,78,71,13,10,26,10)];
 constructor(width:number,height:number,pixels:ArrayLike<number>){
  if(!(width>0&&height>0)||pixels.length!==width*height*4)fail("unreadable");
  let opaque=true;for(let at=3;at<pixels.length;at+=4)if(pixels[at]!==255){opaque=false;break;}
  this.width=width;this.pixels=pixels;this.channels=opaque?3:4;this.total=(width*this.channels+1)*height;
  const header=new Uint8Array(13),view=new DataView(header.buffer);view.setUint32(0,width);view.setUint32(4,height);header[8]=8;header[9]=opaque?2:6;
  this.size=8+pngChunk(this.parts,"IHDR",header);
 }
 progress():{completed:number;total:number}{return{completed:this.at,total:this.total};}
 private byte(at:number):number{
  const stride=this.width*this.channels+1,column=at%stride;if(column===0)return 1;
  const pixel=Math.floor(at/stride)*this.width+Math.floor((column-1)/this.channels),channel=(column-1)%this.channels;
  return(this.pixels[pixel*4+channel]!-(column>this.channels?this.pixels[(pixel-1)*4+channel]!:0))&255;
 }
 /** 👣️ One run of rows; the file once the last one is written. */
 advance():Uint8Array|undefined{
  const end=Math.min(this.total,this.at+ENCODE_STEP_BYTES),block=new Uint8Array(end-this.at),last=end===this.total;
  for(let at=this.at;at<end;at++)block[at-this.at]=this.byte(at);
  const head=this.at===0?[0x78,0x01]:[],fixed=new Bits([...head],this.held,this.count),stored=new Bits([...head],this.held,this.count);
  fixed.fixed(block,this.channels,last);stored.stored(block,last);
  const bits=fixed.out.length*8+fixed.count<=stored.out.length*8+stored.count?fixed:stored;
  for(const byte of block){this.adlerA=(this.adlerA+byte)%65521;this.adlerB=(this.adlerB+this.adlerA)%65521;}
  if(last){bits.align();bits.out.push(this.adlerB>>>8,this.adlerB&255,this.adlerA>>>8,this.adlerA&255);}
  this.held=bits.held;this.count=bits.count;this.at=end;
  this.size+=pngChunk(this.parts,"IDAT",bits.out);
  if(this.size+12>PICTURE_FILE_LIMIT)fail("fileTooLarge");
  if(!last)return undefined;
  this.size+=pngChunk(this.parts,"IEND",[]);
  const file=new Uint8Array(this.size);let offset=0;for(const part of this.parts){file.set(part,offset);offset+=part.length;}
  return file;
 }
}
/** 📤️ The finished file of converted pixels, for producers that already run a bounded job around it. */
export function encodePicture(width:number,height:number,pixels:ArrayLike<number>):Uint8Array{const job=new EncodeJob(width,height,pixels);for(;;){const file=job.advance();if(file)return file;}}

/** 📥️ The admitted asset of one picture file, for producers that already run a bounded job around it. */
export function admitPicture(source:Uint8Array):DrawingImageAsset{
 const job=new AdmissionJob(source);
 for(;;){const asset=job.advance();if(asset)return asset;}
}

/** 🏷️ The content name of a stored picture: its stored hash. */
export function assetName(asset:DrawingImageAsset):string{return `image-asset-${asset.source.hash}`;}

const cache=new Map<string,PixelImage>();
const entryKey=(key:Uint8Array,longestSide:number|undefined)=>`${keyText(key)}:${longestSide??""}`;

/** 🗃️ The pixels already decoded for this content and longest side, now the most recently used. */
export function cachedPicture(key:Uint8Array,longestSide?:number):PixelImage|undefined{
 const entry=entryKey(key,longestSide),image=cache.get(entry);
 if(image){cache.delete(entry);cache.set(entry,image);}
 return image;
}

function keep(key:Uint8Array,longestSide:number|undefined,image:PixelImage):void{
 if(image.pixels.length>CACHE_BYTES)return;
 const entry=entryKey(key,longestSide);
 cache.delete(entry);
 cache.set(entry,image);
 let bytes=0;
 for(const held of cache.values())bytes+=held.pixels.length;
 for(const [oldest,held] of cache){
  if(cache.size<=1||bytes<=CACHE_BYTES)break;
  cache.delete(oldest);
  bytes-=held.pixels.length;
 }
}

/** 📊️ Upright pixels produced so far. */
export interface PixelsProgress {completed:number;total:number;done:boolean}

/** 📐️ The upright extent whose longest side is at most `longestSide`; a smaller picture keeps its own. */
function target(width:number,height:number,longestSide:number|undefined):{width:number;height:number}{
 const longest=Math.max(width,height);
 if(longestSide===undefined||longestSide>=longest)return {width,height};
 const side=(length:number)=>Math.max(1,Math.floor(length*longestSide/longest));
 return {width:side(width),height:side(height)};
}

const nothing=():RetainedCloneProgress=>({copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0});

/**
 * 🧵️ Decodes one stored picture to upright straight RGBA, one decoder unit or output pixel at a time, and caches it.
 * A JPEG asked for a smaller side is reduced while it is decoded.
 */
export class AssetPixelsJob{
 private readonly key:Uint8Array;private readonly longestSide:number|undefined;private readonly orientation:Orientation;
 private png:PngDecodeJob|undefined;private jpeg:JpegDecodeJob|undefined;private image:PixelImage|undefined;private output:PixelImage|undefined;private resultImage:PixelImage|undefined;
 private extent={width:0,height:0};private at=0;private sampleX=0;private sampleY=0;private sum=[0,0,0,0];private phase=0;private cancelled=false;private readonly shared:boolean;
 constructor(asset:DrawingImageAsset,longestSide?:number,verifiedBytes?:Uint8Array,providedInfo?:PictureInfo){
  const data=verifiedBytes??pictureOriginal(asset),info=providedInfo??probePicture(data);this.shared=verifiedBytes===undefined;
  this.key=pictureKey(asset);this.longestSide=longestSide;this.orientation=info.orientation;
  this.decoding(()=>{
   if(info.mediaType==="image/png"){this.png=new PngDecodeJob({data,maxPixels:PICTURE_PIXEL_LIMIT,maxBytes:PICTURE_FILE_LIMIT,maxChunks:65_536});return;}
   if(info.mediaType!=="image/jpeg")return fail("variant");
   this.jpeg=new JpegDecodeJob({data,maxPixels:PICTURE_PIXEL_LIMIT,maxBytes:PICTURE_FILE_LIMIT,maxSegments:65_536,maxWorkingBytes:536_870_912});
   const longest=Math.max(info.width,info.height);
   this.jpeg.reduce(longestSide===undefined?1:[8,4,2].find(denominator=>Math.floor(longest/denominator)>=longestSide)??1);
  });
 }
 private decoding<T>(run:()=>T):T{
  try{return run();}catch(error){return fail(error instanceof Error&&error.message.startsWith("Unsupported JPEG")?"variant":"unreadable");}
 }
 private copyDemand():number{
  switch(this.phase){case 0:return this.decoding(()=>this.jpeg?this.jpeg.nextCopyBytes():this.png!.nextCopyByteDemand());case 1:return this.jpeg?24:32;case 3:return 32;case 4:return 20;default:return 0;}
 }
 private capacityDemand():number{if(this.phase===0)return this.decoding(()=>this.jpeg?this.jpeg.nextCapacityBytes():this.png!.nextCapacityByteDemand());return this.phase===3?this.extent.width*this.extent.height*4:0;}
 private releaseDemand():number{return this.phase===2?(this.jpeg?.nextRetireBytes()??this.png!.nextRetireBytes()):this.phase===5?this.image!.pixels.byteLength:0;}
 /** 🎟️ The next decoder or resampling transition before it executes. */
 nextDemand():{copyBytes:number;capacityBytes:number;releaseBytes:number;depth:number}{return {copyBytes:this.copyDemand(),capacityBytes:this.capacityDemand(),releaseBytes:this.releaseDemand(),depth:1};}
 private step(grant:RetainedCloneGrant):RetainedCloneProgress{
  const one={...nothing(),copiedItems:1,copiedBytes:20};switch(this.phase){
   case 0:{const {progress,receipt}=this.decoding(()=>this.jpeg?this.jpeg.advance(grant):this.png!.advance(grant));if(progress.done)this.phase=1;return receipt;}
   case 1:{const taken=this.decoding(()=>{if(this.jpeg){const handoff=this.jpeg.takeResult(grant);return handoff&&{image:handoff.image,receipt:handoff.receipt};}const handoff=this.png!.takeResult(grant);return handoff&&{image:handoff.value,receipt:handoff.receipt};});if(!taken)return nothing();this.image=taken.image;const [width,height]=orientedSize(taken.image.width,taken.image.height,this.orientation);this.extent=target(width,height,this.longestSide);this.phase=2;return taken.receipt;}
   case 2:{const retired=this.jpeg?this.jpeg.retire(grant):this.png!.retire(grant);if(retired.done){this.jpeg=undefined;this.png=undefined;this.phase=3;}return retired.receipt;}
   case 3:this.output={...this.extent,pixels:new Uint8Array(this.extent.width*this.extent.height*4)};this.phase=4;return {...one,copiedBytes:32,retainedCapacityBytes:this.output.pixels.length};
   case 4:this.pixel();return one;
   case 5:{const released=this.image!.pixels.byteLength;this.image=undefined;this.resultImage=this.output;this.output=undefined;if(this.shared)keep(this.key,this.longestSide,this.resultImage!);this.phase=6;return {...one,copiedBytes:0,releasedBytes:released};}
   default:return nothing();
  }
 }
 private pixel():void{
  const image=this.image!,output=this.output!,[uprightWidth,uprightHeight]=orientedSize(image.width,image.height,this.orientation),column=this.at%output.width,row=Math.floor(this.at/output.width),left=Math.floor(column*uprightWidth/output.width),right=Math.floor((column+1)*uprightWidth/output.width),top=Math.floor(row*uprightHeight/output.height),bottom=Math.floor((row+1)*uprightHeight/output.height),count=(right-left)*(bottom-top),[sx,sy]=orientedSource(image.width,image.height,this.orientation,left+this.sampleX,top+this.sampleY),from=(sy*image.width+sx)*4,alpha=image.pixels[from+3]!;
  if(count===1)output.pixels.set(image.pixels.subarray(from,from+4),this.at*4);else{for(let channel=0;channel<3;channel++)this.sum[channel]!+=image.pixels[from+channel]!*alpha;this.sum[3]!+=alpha;}
  if(++this.sampleX<right-left)return;this.sampleX=0;if(++this.sampleY<bottom-top)return;this.sampleY=0;if(count!==1){const total=this.sum[3]!;for(let channel=0;channel<3;channel++)output.pixels[this.at*4+channel]=total===0?0:Math.floor((this.sum[channel]!+Math.floor(total/2))/total);output.pixels[this.at*4+3]=Math.floor((total+Math.floor(count/2))/count);this.sum.fill(0);}
  if(++this.at===output.width*output.height)this.phase=5;
 }
 /** 👣️ Runs as many units as the grant admits. */
 advance(grant:RetainedCloneGrant):{progress:PixelsProgress;receipt:RetainedCloneProgress}{
  if(this.cancelled)fail("unreadable");
  const receipt=nothing();
  for(let unit=0;unit<grant.maximumItems&&this.phase!==6;unit++){
   const copy=this.copyDemand(),capacity=this.capacityDemand(),release=this.releaseDemand();
   if(grant.maximumDepth<1||copy>grant.maximumCopyBytes-receipt.copiedBytes||capacity>grant.maximumCapacityBytes-receipt.retainedCapacityBytes||release>grant.maximumReleaseBytes-receipt.releasedBytes)break;
   const step=this.step({maximumItems:1,maximumCopyBytes:copy,maximumCapacityBytes:grant.maximumCapacityBytes-receipt.retainedCapacityBytes,maximumReleaseBytes:grant.maximumReleaseBytes-receipt.releasedBytes,maximumDepth:grant.maximumDepth});
   if(step.copiedItems===0)break;
   receipt.copiedItems+=step.copiedItems;receipt.copiedBytes+=step.copiedBytes;receipt.retainedCapacityBytes+=step.retainedCapacityBytes;receipt.releasedBytes+=step.releasedBytes;
  }
  return {progress:{completed:this.at,total:this.extent.width*this.extent.height,done:this.phase===6},receipt};
 }
 /** 🏁️ The upright pixels once the job is done. */
 result():PixelImage|undefined{return this.phase===6?this.resultImage:undefined;}
 /** 🧹️ The next private allocation to release after cancellation or use. */
 nextRetireBytes():number{return this.jpeg?.nextRetireBytes()??this.png?.nextRetireBytes()??this.image?.pixels.byteLength??this.output?.pixels.byteLength??this.resultImage?.pixels.byteLength??0;}
 /** 🧹️ Retires the decoder and each private pixel buffer under the supplied grant. */
 retire(grant:RetainedCloneGrant):{done:boolean;receipt:RetainedCloneProgress}{
  this.cancelled=true;if(this.jpeg||this.png){const result=this.jpeg?this.jpeg.retire(grant):this.png!.retire(grant);if(result.done){this.jpeg=undefined;this.png=undefined;}return {done:false,receipt:result.receipt};}
  const bytes=this.nextRetireBytes(),receipt=nothing();if(!grant.maximumItems||!grant.maximumDepth||grant.maximumReleaseBytes<bytes)return {done:false,receipt};if(this.image)this.image=undefined;else if(this.output)this.output=undefined;else if(this.resultImage)this.resultImage=undefined;else return {done:true,receipt};receipt.copiedItems=1;receipt.releasedBytes=bytes;return {done:false,receipt};
 }
 /** 🛑️ Drops the retained decoder and pixels; a later advance is refused. */
 cancel():void{this.cancelled=true;this.jpeg?.cancel();this.png?.cancel();this.jpeg=undefined;this.png=undefined;this.image=undefined;this.output=undefined;this.resultImage=undefined;}
}
