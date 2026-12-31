import { closed,closing,failed } from "../🧵️state/🟦️.ts";
import { macrotask,monitoredSuspension } from "../⏱️steps-and-reporting/🟦️.ts";
import { requestPageCanvasOriginalDecode } from "../🖼️page-image-decode/🟦️.ts";
import { canvasOriginalImageInfo } from "../../🖼️reference-image-decode/🖼️static-original.ts";
import { decodeReferenceImage,referenceImageBitmapForStage } from "../../🖼️reference-image-decode/🟦️.ts";

const PAGE_BYTES=16*1024,MAXIMUM_BYTES=1024*1024,MAXIMUM_PIXELS=MAXIMUM_BYTES/4;
/** 🖼️ Transcodes one already-authorized static canvas original using the bounded browser decoder. */
export async function rasterizeCanvasOriginal(bytes:number,read:(offset:number)=>Uint8Array<ArrayBuffer>,cancelled:Promise<void>):Promise<Uint8Array<ArrayBuffer>> {
 if(!Number.isSafeInteger(bytes)||bytes<1||bytes>MAXIMUM_BYTES)throw Error("canvas-original.source-credits");
 const controller=new AbortController(),signal=controller.signal;void cancelled.then(()=>controller.abort());
 const current=()=>!signal.aborted&&!closed&&!closing&&!failed;
 const source=new Uint8Array(bytes);
 for(let offset=0;offset<bytes;){if(!current())throw new DOMException("canvas original retired","AbortError");const page=read(offset);if(page.byteLength!==Math.min(PAGE_BYTES,bytes-offset))throw Error("canvas-original.source-page");source.set(page,offset);offset+=page.byteLength;await macrotask();}
 if(!current())throw new DOMException("canvas original retired","AbortError");
 const info=canvasOriginalImageInfo(source);if(info.width*info.height>MAXIMUM_PIXELS)throw Error("canvas-original.pixel-credits");
 if(info.mediaType!=="image/png"&&info.mediaType!=="image/jpeg"&&info.mediaType!=="image/gif"&&info.mediaType!=="image/webp")throw Error("canvas-original.unsupported-image");
 const dimensions={...info,mediaType:info.mediaType,orientation:1} as const;const blob=new Blob([source],{type:info.mediaType});
 const bitmap=await referenceImageBitmapForStage(1,()=>monitoredSuspension("canvas-original-decode",()=>decodeReferenceImage(blob,dimensions,current)),()=>requestPageCanvasOriginalDecode(async()=>source,dimensions,signal));
 if(!bitmap)throw Error("canvas-original.decode");
 try {if(!current())throw new DOMException("canvas original retired","AbortError");const canvas=new OffscreenCanvas(info.width,info.height),ctx=canvas.getContext("2d");if(!ctx)throw Error("canvas-original.context");ctx.drawImage(bitmap,0,0);const png=await canvas.convertToBlob({type:"image/png"});if(!current())throw new DOMException("canvas original retired","AbortError");if(png.size<1||png.size>MAXIMUM_BYTES)throw Error("canvas-original.result-credits");return new Uint8Array(await png.arrayBuffer());}finally{bitmap.close();}
}
