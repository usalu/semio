import { createContext } from "../../⚛️react-port/🟦️.ts";
import { canvasOriginalImageInfo as staticImageInfo } from "../../../🎯️targets/🧊️wgpu/🖼️reference-image-decode/🖼️static-original.ts";

/** 📏️ Largest stored original a canvas reads. */
export const CANVAS_ORIGINAL_MAXIMUM_BYTES = 64 * 1024 * 1024;
/** 🔲️ Most decoded pixels of the originals a canvas holds at once. */
export const CANVAS_ORIGINAL_MAXIMUM_PIXELS = 67_108_864;
/** 📐️ Longest side of a stored original a canvas decodes. */
export const CANVAS_ORIGINAL_MAXIMUM_SIDE = 16_384;

/** 🔎️ The type and size of a still picture a canvas may decode. */
export function canvasOriginalImageInfo(bytes:Uint8Array):{readonly width:number;readonly height:number;readonly mediaType:string} {
  const info=staticImageInfo(bytes,CANVAS_ORIGINAL_MAXIMUM_SIDE);
  if(info.width<1||info.height<1||info.width*info.height>CANVAS_ORIGINAL_MAXIMUM_PIXELS)throw Error("canvas-original.extent");
  return info;
}

/** 🖼️ A selector is interpreted only by the mounted document owner. */
export interface CanvasOriginalSelector { readonly linkId:string; readonly hash:string; readonly side?:number }
/** 📄️ A single authenticated immutable original request. */
export interface CanvasOriginalRequest {
  readonly hash:string;
  readonly length:number;
  read(offset:number,length:number,signal:AbortSignal):Promise<Uint8Array>;
  cancel():void;
}
/** 🛂️ An instance-scoped port supplied by the document host; once revoked it never becomes current again. */
export interface CanvasOriginalPort {
  isCurrent():boolean;
  open(selector:CanvasOriginalSelector,signal:AbortSignal):Promise<CanvasOriginalRequest>;
}
export const CanvasOriginalPortContext=createContext<CanvasOriginalPort|null>(null);

/** 📥️ Reads one bounded still picture through the authenticated owner and checks every receipt. */
export async function readCanvasOriginal(port:CanvasOriginalPort,selector:CanvasOriginalSelector,signal:AbortSignal):Promise<Uint8Array> {
  if(!port.isCurrent() || signal.aborted || new TextEncoder().encode(selector.linkId).length<1 || new TextEncoder().encode(selector.linkId).length>256 || !/^blake3:[0-9a-f]{64}$/.test(selector.hash)) throw Error("canvas-original.invalid-owner-or-selector");
  const request=await port.open(selector,signal);
  try {
    if(!port.isCurrent() || signal.aborted || request.hash!==selector.hash || !Number.isSafeInteger(request.length) || request.length<13 || request.length>CANVAS_ORIGINAL_MAXIMUM_BYTES)throw Error("canvas-original.invalid-receipt");
    const bytes=new Uint8Array(request.length);
    for(let offset=0;offset<bytes.length;){
      const length=Math.min(16384,bytes.length-offset);const page=await request.read(offset,length,signal);
      if(!port.isCurrent() || signal.aborted || page.length!==length)throw Error("canvas-original.invalid-page");
      bytes.set(page,offset);offset+=length;
    }
    canvasOriginalImageInfo(bytes);
    return bytes;
  } finally {request.cancel();}
}
