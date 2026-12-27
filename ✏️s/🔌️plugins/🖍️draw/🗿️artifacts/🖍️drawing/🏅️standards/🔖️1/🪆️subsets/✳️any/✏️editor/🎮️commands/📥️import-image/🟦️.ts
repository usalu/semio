/** 📥️ A picked, pasted or dropped picture is read from its data URL and admitted a bounded run at a time before it can publish. */
import {base64StandardDecode} from "@semio-tech/framework/io/base64";
import {AdmissionJob,PICTURE_FAULTS} from "../../../🧬️schema/🖼️picture-pixels/🟦️.ts";
import type {DrawingImageAsset} from "../../../🧬️schema/🟦️.ts";
export interface ImportImage {payload:string;name?:string|null;parentId?:string|null;insertIndex?:number|null;/** 📍️ World point the image is centred on. */ x?:number|null;y?:number|null;/** 🔁️ Image layer whose asset the picked file replaces. */ replaceId?:string|null}
export const IMAGE_IMPORT_SOURCE_BYTES=89478512;
/** ❔️ A replacement dispatched without a file asks for one. */
export function asksForImageReplacement(input:{payload?:string;replaceId?:string|null}):boolean {return !input.payload&&!!input.replaceId&&new TextEncoder().encode(input.replaceId).length<=1024;}
const IMAGE_SIGNATURES=[["image/png",[0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a]],["image/jpeg",[0xff,0xd8,0xff]]] as const;
/** 🔎️ The one image detection of both import routes: the first bytes of the file decide, never the type a host declared. */
export function imageContentMime(prefix:Uint8Array):"image/png"|"image/jpeg"|undefined {return IMAGE_SIGNATURES.find(([,signature])=>signature.every((byte,index)=>prefix[index]===byte))?.[0];}
/** 🧾️ A picked, pasted or dropped data URL relabelled with the media type its content has. */
export function imageImportSource(input:ImportImage):{mime:"image/png"|"image/jpeg";data:string} {
 const header=/^data:[^,]{0,512};base64,/.exec(input.payload)?.[0];
 let prefix:Uint8Array|undefined;
 if(header!==undefined)try{prefix=Uint8Array.from(atob(input.payload.slice(header.length,header.length+12)),char=>char.charCodeAt(0));}catch{prefix=undefined;}
 const mime=prefix&&imageContentMime(prefix);
 if(header===undefined||mime===undefined)throw RangeError("drawing.import.image-choose");
 return {mime,data:`data:${mime};base64,${input.payload.slice(header.length)}`};
}
export function imageImportMime(input:ImportImage):"image/png"|"image/jpeg" {return imageImportSource(input).mime;}
export function validateImageImport(input:ImportImage):void {if(input.payload.length<=imageImportMime(input).length+13||input.payload.length>IMAGE_IMPORT_SOURCE_BYTES||input.name!==null&&input.name!==undefined&&new TextEncoder().encode(input.name).length>1024)throw RangeError("drawing.import.image-choose");if(input.parentId!==undefined&&input.parentId!==null&&(input.parentId.length===0||new TextEncoder().encode(input.parentId).length>1024)||input.insertIndex!==undefined&&input.insertIndex!==null&&(!Number.isSafeInteger(input.insertIndex)||input.insertIndex<0))throw RangeError("Invalid image import destination");if((input.x==null)!==(input.y==null)||[input.x,input.y].some(value=>value!=null&&!Number.isFinite(value)))throw RangeError("Invalid image import position");}
/** 🧩️ Base64 characters one turn decodes; a multiple of four. */
export const IMAGE_IMPORT_PAYLOAD_STEP=65_536;
/** 📈️ Work of one import: payload characters read, then file bytes cleaned and copied. */
export interface ImageImportProgress {completed:number;total:number;done:boolean}
export class DrawingImageImportJob {
 private readonly payload:string;private bytes:Uint8Array;private read=0;private written=0;private admission:AdmissionJob|undefined;private asset:DrawingImageAsset|undefined;private cancelled=false;
 constructor(input:ImportImage) {validateImageImport(input);const {data}=imageImportSource(input);this.payload=data.slice(data.indexOf(",")+1);this.bytes=new Uint8Array(Math.ceil(this.payload.length/4)*3);}
 /** ⏭️ Decodes one run of the payload or runs one admission turn. */
 advance():ImageImportProgress {
  if(this.cancelled)throw new DOMException("drawing.import.cancelled","AbortError");
  if(this.admission){this.asset=this.admission.advance();if(this.asset)this.admission=undefined;}
  else if(!this.asset){
   const run=this.payload.slice(this.read,this.read+IMAGE_IMPORT_PAYLOAD_STEP);
   let bytes:Uint8Array;
   try{bytes=base64StandardDecode(run);}catch{throw new RangeError(PICTURE_FAULTS.unreadable);}
   this.bytes.set(bytes,this.written);this.written+=bytes.length;this.read+=run.length;
   if(this.read===this.payload.length){this.admission=new AdmissionJob(this.bytes.subarray(0,this.written));this.bytes=new Uint8Array(0);}
  }
  const total=this.payload.length+2*Math.floor(this.payload.length/4)*3,done=this.asset!==undefined;
  return {completed:done?total:this.read+(this.admission?.progress().completed??0),total,done};
 }
 result():DrawingImageAsset {if(this.cancelled||!this.asset)throw Error("Image import is incomplete");return this.asset;}
 cancel():void {this.cancelled=true;this.admission=undefined;this.bytes=new Uint8Array(0);}
}
