/** 🖼️ One PDF image as straight RGBA, converted a bounded number of pixels at a time; twin of `🦀️.rs`. */
import {JpegDecodeJob} from "../../../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🟦️.ts";
import {components,rgbWithin} from "../🎨️paint/🟦️.ts";
import type {PdfRaster,PdfResources,PdfSpace} from "../📜️program/🟦️.ts";
import type {PdfDroppedKind} from "../📢️report/🟦️.ts";

/** ⛽️ Function nodes one image may evaluate over all its distinct colours. */
const IMAGE_COLOUR_WORK=1<<24;
const JPEG_ITEMS=4096,JPEG_ENCODED_BYTES=67_108_864,GRAY:PdfSpace={family:"gray"};
const depthOf=(raster:PdfRaster):number=>raster.imageMask?1:raster.bits??0;
const spaceOf=(raster:PdfRaster):PdfSpace=>raster.imageMask?GRAY:raster.colorSpace??GRAY;
const samplesFit=(raster:PdfRaster,channels:number,bits:number):boolean=>[1,2,4,8,16].includes(bits)&&(raster.data?.length??0)>=Math.ceil(raster.width*channels*bits/8)*raster.height;
function sample(raster:PdfRaster,channels:number,x:number,y:number,channel:number):number {
  const bits=depthOf(raster),row=Math.ceil(raster.width*channels*bits/8),bit=(x*channels+channel)*bits,at=y*row+Math.floor(bit/8),data=raster.data!;
  if(bits===16)return data[at]!<<8|data[at+1]!;
  if(bits===8)return data[at]!;
  return data[at]!>>(8-bit%8-bits)&(1<<bits)-1;
}
function decodeRange(raster:PdfRaster,space:PdfSpace,channel:number):[number,number] {
  if((raster.decode?.length??0)>=2*(channel+1))return [raster.decode![2*channel]!,raster.decode![2*channel+1]!];
  if(space.family==="indexed")return [0,(1<<Math.min(16,depthOf(raster)))-1];
  if(space.family==="lab")return channel===0?[0,100]:[space.range?.[2*channel-2]??-100,space.range?.[2*channel-1]??100];
  return [0,1];
}
function value(raster:PdfRaster,space:PdfSpace,raw:number,channel:number):number {
  const [low,high]=decodeRange(raster,space,channel);
  return low+raw*(high-low)/((1<<Math.min(16,depthOf(raster)))-1);
}
const byte=(level:number):number=>Math.round(Math.min(1,Math.max(0,level))*255);

/** 🔍️ Why an image cannot be converted, decided before any pixel is read. */
export function admitRaster(raster:PdfRaster,remainingPixels:number):PdfDroppedKind|undefined {
  const pixels=raster.width*raster.height;
  if(!(pixels>0))return "image-invalid";
  if(pixels>remainingPixels)return "image-limit";
  if(!raster.encoding){
    const space=spaceOf(raster),channels=components(space);
    if(!channels||space.family==="pattern")return "colour-space";
    return samplesFit(raster,channels,depthOf(raster))?undefined:"image-invalid";
  }
  return raster.encoding==="jpeg"&&!raster.imageMask&&(raster.data?.length??0)<=JPEG_ENCODED_BYTES?undefined:"image-codec";
}
/** ⏳️ The conversion of one admitted image, resumable between pixels. */
export class RasterConversion {
  private jpeg:JpegDecodeJob|undefined;private decoded:Uint8Array|Uint8ClampedArray|undefined;private memo:{key:string;colour:[number,number,number]}|undefined;
  readonly pixels:[number,number,number,number][]=[];
  private readonly work={left:IMAGE_COLOUR_WORK};
  constructor(readonly name:string,raster:PdfRaster,private readonly stencil:[number,number,number]){
    if(raster.encoding==="jpeg")this.jpeg=new JpegDecodeJob({data:Uint8Array.from(raster.data??[]),maxPixels:raster.width*raster.height,maxBytes:JPEG_ENCODED_BYTES,maxSegments:65_536,maxWorkingBytes:536_870_912});
  }
  private decodeTurn():boolean {
    const job=this.jpeg;if(!job)return true;
    const {progress}=job.advance({maximumItems:JPEG_ITEMS,maximumCopyBytes:Math.max(32,job.nextCopyBytes())*JPEG_ITEMS,maximumCapacityBytes:job.nextCapacityBytes(),maximumReleaseBytes:0,maximumDepth:64});
    if(progress.done){
      const handoff=job.takeResult({maximumItems:1,maximumCopyBytes:24,maximumCapacityBytes:0,maximumReleaseBytes:0,maximumDepth:1});
      if(!handoff)throw new RangeError("image-invalid");
      this.decoded=handoff.image.pixels;this.jpeg=undefined;
    }
    return progress.done;
  }
  private colour(raster:PdfRaster,space:PdfSpace,raw:number[]):[number,number,number] {
    const key=raw.join(" ");
    if(this.memo?.key===key)return this.memo.colour;
    const found=rgbWithin(space,raw.map((entry,channel)=>value(raster,space,entry,channel)),this.work);
    const colour:[number,number,number]=found?[byte(found[0]),byte(found[1]),byte(found[2])]:[0,0,0];
    this.memo={key,colour};
    return colour;
  }
  private alpha(raster:PdfRaster,resources:PdfResources,x:number,y:number):number {
    const name=raster.softMask??raster.mask,mask=name===undefined?undefined:resources.images?.[name];
    if(!mask||mask.encoding||!mask.width||!mask.height||!samplesFit(mask,1,depthOf(mask)))return 255;
    const at=(position:number,from:number,to:number)=>Math.floor(position*to/from);
    const level=value(mask,GRAY,sample(mask,1,at(x,raster.width,mask.width),at(y,raster.height,mask.height),0),0);
    return raster.softMask===undefined?level<0.5?255:0:byte(level);
  }
  /** ⏭️ Converts at most `budget` pixels; `true` once every pixel is there. */
  advance(resources:PdfResources,budget:number):boolean {
    const raster=resources.images![this.name]!;
    if(!this.decodeTurn())return false;
    const width=raster.width,total=width*raster.height,space=spaceOf(raster),channels=components(space);
    if(raster.encoding==="jpeg"&&(this.decoded?.length??0)<total*4)throw new RangeError("image-invalid");
    const inverted=raster.decode?.[0]===1&&raster.decode[1]===0,end=Math.min(total,this.pixels.length+budget);
    for(let index=this.pixels.length;index<end;index++){
      const x=index%width,y=Math.floor(index/width);
      if(raster.encoding==="jpeg"){
        const [r,g,b]=[0,1,2].map(channel=>{const level=this.decoded![4*index+channel]!;return inverted?255-level:level;}) as [number,number,number];
        this.pixels.push([r,g,b,this.alpha(raster,resources,x,y)]);
      } else if(raster.imageMask){
        this.pixels.push(value(raster,space,sample(raster,1,x,y,0),0)<0.5?[this.stencil[0],this.stencil[1],this.stencil[2],255]:[0,0,0,0]);
      } else {
        const raw=Array.from({length:channels},(_,channel)=>sample(raster,channels,x,y,channel));
        const keyed=(raster.colorKey?.length??0)>=2*channels&&raw.every((entry,channel)=>entry>=raster.colorKey![2*channel]!&&entry<=raster.colorKey![2*channel+1]!);
        const colour=this.colour(raster,space,raw);
        if(this.work.left===0)throw new RangeError("colour-function");
        this.pixels.push([colour[0],colour[1],colour[2],keyed?0:this.alpha(raster,resources,x,y)]);
      }
    }
    return this.pixels.length===total;
  }
}
