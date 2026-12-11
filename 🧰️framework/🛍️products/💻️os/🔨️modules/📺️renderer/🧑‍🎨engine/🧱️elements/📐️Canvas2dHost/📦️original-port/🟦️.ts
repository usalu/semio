import { createContext } from "../../⚛️react-port/🟦️.ts";

/** 🖼️ A selector is interpreted only by the mounted document owner. */
export interface CanvasOriginalSelector { readonly linkId:string; readonly hash:string }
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

/** 📥️ Reads one bounded PNG through the authenticated owner and checks every receipt. */
export async function readCanvasOriginal(port:CanvasOriginalPort,selector:CanvasOriginalSelector,signal:AbortSignal):Promise<Uint8Array> {
  if(!port.isCurrent() || signal.aborted || new TextEncoder().encode(selector.linkId).length<1 || new TextEncoder().encode(selector.linkId).length>256 || !/^blake3:[0-9a-f]{64}$/.test(selector.hash)) throw Error("canvas-original.invalid-owner-or-selector");
  const request=await port.open(selector,signal);
  try {
    if(!port.isCurrent() || signal.aborted || request.hash!==selector.hash || !Number.isSafeInteger(request.length) || request.length<24 || request.length>1024*1024)throw Error("canvas-original.invalid-receipt");
    const bytes=new Uint8Array(request.length);
    for(let offset=0;offset<bytes.length;){
      const length=Math.min(16384,bytes.length-offset);const page=await request.read(offset,length,signal);
      if(!port.isCurrent() || signal.aborted || page.length!==length)throw Error("canvas-original.invalid-page");
      bytes.set(page,offset);offset+=length;
    }
    const signature=[137,80,78,71,13,10,26,10];
    if(signature.some((v,i)=>bytes[i]!==v)||bytes[8]!==0||bytes[9]!==0||bytes[10]!==0||bytes[11]!==13||bytes[12]!==73||bytes[13]!==72||bytes[14]!==68||bytes[15]!==82)throw Error("canvas-original.unsupported-image");
    const view=new DataView(bytes.buffer);const width=view.getUint32(16),height=view.getUint32(20);
    if(width<1||height<1||width>2048||height>2048)throw Error("canvas-original.extent");
    return bytes;
  } finally {request.cancel();}
}
