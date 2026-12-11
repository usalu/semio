import {describe,it,expect,vi} from "vitest";
import fixture from "../🔣️.json";
const h=vi.hoisted(()=>({closed:0}));
vi.mock("../../🧵️state/🟦️.ts",()=>({closed:false,closing:false,failed:false}));
vi.mock("../../⏱️steps-and-reporting/🟦️.ts",()=>({macrotask:async()=>{},monitoredSuspension:async(_label:string,run:()=>Promise<unknown>)=>run()}));
vi.mock("../../🖼️page-image-decode/🟦️.ts",()=>({requestPageCanvasOriginalDecode:async()=>{throw Error("unused")}}));
vi.mock("../../../🖼️reference-image-decode/🟦️.ts",()=>({referenceImageSourceDimensions:(source:Uint8Array)=>({width:1,height:1,orientation:1,mediaType:source[0]===71?"image/gif":"image/webp"}),decodeReferenceImage:async()=>({width:1,height:1,close:()=>{h.closed++}}),referenceImageBitmapForStage:async(_mode:number,run:()=>Promise<unknown>)=>run()}));
import {rasterizeCanvasOriginal} from "../🟦️.ts";
describe("scoped browser canvas decoder",()=>{
 it("borrows bounded pages and retires the bitmap",async()=>{const source=Uint8Array.from(fixture.formats[0].hex.match(/../g)!,x=>parseInt(x,16));const original=globalThis.OffscreenCanvas;globalThis.OffscreenCanvas=class {getContext(){return {drawImage(){}}}async convertToBlob(){return new Blob([Uint8Array.of(137,80,78,71)])}} as unknown as typeof OffscreenCanvas;try{const pages:number[]=[];const result=await rasterizeCanvasOriginal(source.length,offset=>{pages.push(offset);return source.slice(offset,offset+fixture.pageBytes)},new Promise(()=>{}));expect([...result]).toEqual([137,80,78,71]);expect(pages).toEqual([0]);expect(h.closed).toBe(1)}finally{globalThis.OffscreenCanvas=original}});
 it("refuses oversized source before reading",async()=>{let calls=0;await expect(rasterizeCanvasOriginal(fixture.sourceBytes+1,()=>{calls++;return new Uint8Array()},new Promise(()=>{}))).rejects.toThrow();expect(calls).toBe(0)});
});
