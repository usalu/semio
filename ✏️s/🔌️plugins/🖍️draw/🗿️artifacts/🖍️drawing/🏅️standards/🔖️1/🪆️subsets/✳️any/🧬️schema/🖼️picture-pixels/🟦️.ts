/** 🖼️ A stored picture is its original file: header facts, admission, content keys, data URIs and one granted decode to upright pixels, cached per process; twin of `🦀️.rs`. */
import {sha256Hex} from "@semio-tech/framework-hash";
import {base64StandardDecode,base64StandardEncode} from "@semio-tech/framework/io/base64";
import type {PixelImage} from "@semio-tech/framework/pixels/editing";
import type {RetainedCloneGrant,RetainedCloneProgress} from "@semio-tech/value-ts/retained-clone/contract";
import {encodedOrientation,orientedSize,orientedSource,type Orientation} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🟦️.ts";
import {MetadataRemovalJob,type CleanImage} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🟦️.ts";
import {PngDecodeJob} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🟦️.ts";
import {JpegDecodeJob} from "../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🟦️.ts";
import type {DrawingImageAsset} from "../🟦️.ts";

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
export interface PictureInfo {mediaType:"image/png"|"image/jpeg";width:number;height:number;orientation:Orientation}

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
 const png=starts(bytes,[0x89,0x50,0x4e,0x47,13,10,26,10]);
 if(!png&&!starts(bytes,[0xff,0xd8]))fail("unreadable");
 const [stored,rows]=png?pngExtent(bytes):jpegFrame(bytes);
 if(stored*rows===0)fail("unreadable");
 if(stored*rows>PICTURE_PIXEL_LIMIT||Math.max(stored,rows)>16_384)fail("tooManyPixels");
 const orientation=encodedOrientation(bytes),[width,height]=orientedSize(stored,rows,orientation);
 return {mediaType:png?"image/png":"image/jpeg",width,height,orientation};
}

/** 🌐️ The original file as a data URI, without re-encoding. */
export function pictureDataUri(asset:DrawingImageAsset):string{return `data:${asset.mediaType};base64,${asset.source.data}`;}

/** 🧾️ The stored hash of a picture file, computed once when it is admitted. */
export function pictureContentHash(bytes:Uint8Array):string{return sha256Hex(bytes);}

/** 🔑️ The content key of one stored picture, parsed from the stored hash; nothing is hashed. */
export function pictureKey(asset:DrawingImageAsset):Uint8Array{
 return Uint8Array.from({length:32},(_,at)=>{const pair=asset.source.hash.slice(at*2,at*2+2);return /^[0-9a-fA-F]{2}$/.test(pair)?Number.parseInt(pair,16):0;});
}

const keyText=(key:Uint8Array)=>Array.from(key,byte=>byte.toString(16).padStart(2,"0")).join("");
const originals=new Map<string,WeakRef<Uint8Array>>();

/** 📄️ The original file as one shared copy per content in this process: whoever holds it shares the handle, never the bytes. */
export function pictureOriginal(asset:DrawingImageAsset):Uint8Array{
 const key=keyText(pictureKey(asset));
 for(const [known,handle] of originals)if(!handle.deref())originals.delete(known);
 const held=originals.get(key)?.deref();
 if(held)return held;
 let bytes:Uint8Array;
 try{bytes=base64StandardDecode(asset.source.data);}catch{return fail("unreadable");}
 originals.set(key,new WeakRef(bytes));
 return bytes;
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
  if(!starts(this.data,end,this.data.length-end.length))fail("unreadable");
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
 private extent={width:0,height:0};private at=0;private phase=0;private cancelled=false;
 constructor(asset:DrawingImageAsset,longestSide?:number){
  const data=pictureOriginal(asset),info=probePicture(data);
  this.key=pictureKey(asset);this.longestSide=longestSide;this.orientation=info.orientation;
  this.decoding(()=>{
   if(info.mediaType==="image/png"){this.png=new PngDecodeJob({data,maxPixels:PICTURE_PIXEL_LIMIT,maxBytes:PICTURE_FILE_LIMIT,maxChunks:65_536});return;}
   this.jpeg=new JpegDecodeJob({data,maxPixels:PICTURE_PIXEL_LIMIT,maxBytes:PICTURE_FILE_LIMIT,maxSegments:65_536,maxWorkingBytes:536_870_912});
   const longest=Math.max(info.width,info.height);
   this.jpeg.reduce(longestSide===undefined?1:[8,4,2].find(denominator=>Math.floor(longest/denominator)>=longestSide)??1);
  });
 }
 private decoding<T>(run:()=>T):T{
  try{return run();}catch(error){return fail(error instanceof Error&&error.message.startsWith("Unsupported JPEG")?"variant":"unreadable");}
 }
 private copyDemand():number{
  switch(this.phase){
   case 0:return this.decoding(()=>this.jpeg?this.jpeg.nextCopyBytes():this.png!.nextCopyByteDemand());
   case 1:return this.jpeg?24:32;
   case 2:return 32;
   case 3:return 20;
   default:return 0;
  }
 }
 private capacityDemand():number{
  if(this.phase===0)return this.decoding(()=>this.jpeg?this.jpeg.nextCapacityBytes():this.png!.nextCapacityByteDemand());
  return this.phase===2?this.extent.width*this.extent.height*4:0;
 }
 private step(grant:RetainedCloneGrant):RetainedCloneProgress{
  const one={...nothing(),copiedItems:1,copiedBytes:20};
  switch(this.phase){
   case 0:{
    const {progress,receipt}=this.decoding(()=>this.jpeg?this.jpeg.advance(grant):this.png!.advance(grant));
    if(progress.done)this.phase=1;
    return receipt;
   }
   case 1:{
    const taken=this.decoding(()=>{
     if(this.jpeg){const handoff=this.jpeg.takeResult(grant);return handoff&&{image:handoff.image,receipt:handoff.receipt};}
     const handoff=this.png!.takeResult(grant);return handoff&&{image:handoff.value,receipt:handoff.receipt};
    });
    if(!taken)return nothing();
    this.image=taken.image;this.jpeg=undefined;this.png=undefined;
    const [width,height]=orientedSize(taken.image.width,taken.image.height,this.orientation);
    this.extent=target(width,height,this.longestSide);this.phase=2;
    return taken.receipt;
   }
   case 2:{
    this.output={...this.extent,pixels:new Uint8Array(this.extent.width*this.extent.height*4)};
    this.phase=3;
    return {...one,copiedBytes:32,retainedCapacityBytes:this.output.pixels.length};
   }
   case 3:{this.pixel();return one;}
   default:return nothing();
  }
 }
 private pixel():void{
  const image=this.image!,output=this.output!;
  const [uprightWidth,uprightHeight]=orientedSize(image.width,image.height,this.orientation);
  const column=this.at%output.width,row=Math.floor(this.at/output.width);
  const left=Math.floor(column*uprightWidth/output.width),right=Math.floor((column+1)*uprightWidth/output.width);
  const top=Math.floor(row*uprightHeight/output.height),bottom=Math.floor((row+1)*uprightHeight/output.height);
  const stored=(x:number,y:number)=>{const [sx,sy]=orientedSource(image.width,image.height,this.orientation,x,y);return (sy*image.width+sx)*4;};
  const count=(right-left)*(bottom-top);
  if(count===1){const from=stored(left,top);output.pixels.set(image.pixels.subarray(from,from+4),this.at*4);}
  else{
   const sum=[0,0,0,0];
   for(let y=top;y<bottom;y++)for(let x=left;x<right;x++){
    const from=stored(x,y),alpha=image.pixels[from+3]!;
    for(let channel=0;channel<3;channel++)sum[channel]!+=image.pixels[from+channel]!*alpha;
    sum[3]!+=alpha;
   }
   const alpha=sum[3]!;
   for(let channel=0;channel<3;channel++)output.pixels[this.at*4+channel]=alpha===0?0:Math.floor((sum[channel]!+Math.floor(alpha/2))/alpha);
   output.pixels[this.at*4+3]=Math.floor((alpha+Math.floor(count/2))/count);
  }
  if(++this.at===output.width*output.height){keep(this.key,this.longestSide,output);this.resultImage=output;this.image=undefined;this.output=undefined;this.phase=4;}
 }
 /** 👣️ Runs as many units as the grant admits. */
 advance(grant:RetainedCloneGrant):{progress:PixelsProgress;receipt:RetainedCloneProgress}{
  if(this.cancelled)fail("unreadable");
  const receipt=nothing();
  for(let unit=0;unit<grant.maximumItems&&this.phase!==4;unit++){
   const copy=this.copyDemand(),capacity=this.capacityDemand();
   if(grant.maximumDepth<1||copy>grant.maximumCopyBytes-receipt.copiedBytes||capacity>grant.maximumCapacityBytes-receipt.retainedCapacityBytes)break;
   const step=this.step({maximumItems:1,maximumCopyBytes:copy,maximumCapacityBytes:grant.maximumCapacityBytes-receipt.retainedCapacityBytes,maximumReleaseBytes:grant.maximumReleaseBytes-receipt.releasedBytes,maximumDepth:grant.maximumDepth});
   if(step.copiedItems===0)break;
   receipt.copiedItems+=step.copiedItems;receipt.copiedBytes+=step.copiedBytes;receipt.retainedCapacityBytes+=step.retainedCapacityBytes;receipt.releasedBytes+=step.releasedBytes;
  }
  return {progress:{completed:this.at,total:this.extent.width*this.extent.height,done:this.phase===4},receipt};
 }
 /** 🏁️ The upright pixels once the job is done. */
 result():PixelImage|undefined{return this.phase===4?this.resultImage:undefined;}
 /** 🛑️ Drops the retained decoder and pixels; a later advance is refused. */
 cancel():void{this.cancelled=true;this.jpeg?.cancel();this.png?.cancel();this.jpeg=undefined;this.png=undefined;this.image=undefined;this.output=undefined;this.resultImage=undefined;}
}
