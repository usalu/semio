import type {RetainedCloneGrant} from "@semio-tech/framework/value/retained-clone/contract";
/** 📥️ Private encoded PNG and JPEG admission completes before a semantic image import can publish. */
import {DrawingImageAdmissionJob} from "../../../🚪️io/🖼️image/🟦️.ts";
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
export class DrawingImageImportJob {
 private job:DrawingImageAdmissionJob;private complete=false;private cancelled=false;
 private readonly source:string;
 constructor(input:ImportImage) {validateImageImport(input);const source=imageImportSource(input);this.source=source.data;this.job=new DrawingImageAdmissionJob({mime:source.mime,data:source.data,maxSourceBytes:IMAGE_IMPORT_SOURCE_BYTES,maxBytes:67108864,maxPixels:16777216,maxChunks:65536});}
 advance(grant:RetainedCloneGrant):ReturnType<DrawingImageAdmissionJob["advance"]> {if(this.cancelled)throw new DOMException("drawing.import.cancelled","AbortError");const state=this.job.advance(this.source,grant);this.complete=state.progress.done;return state;}
 result():DrawingImageAsset {if(this.cancelled||!this.complete)throw Error("Image import is incomplete");return this.job.result();}
 cancel():void {this.cancelled=true;this.job.cancel();}
}
