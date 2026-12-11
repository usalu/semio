import { describe,it,expect } from "vitest";
import fixture from "../🔣️.json";
import { readCanvasOriginal, type CanvasOriginalPort } from "../🟦️.ts";
const png=Uint8Array.from(fixture.pngHex.match(/../g)!,x=>parseInt(x,16));
function source(overrides:Partial<{current:boolean;hash:string;length:number;short:boolean}>={}){let cancelled=0;let opened=0;const port:CanvasOriginalPort={isCurrent:()=>overrides.current!==false,open:async()=>{opened++;return {hash:overrides.hash??fixture.hash,length:overrides.length??png.length,read:async(offset,length)=>png.slice(offset,offset+length-(overrides.short?1:0)),cancel:()=>{cancelled++;}}}};return {port,counts:()=>({opened,cancelled})}}
describe("scoped canvas original",()=>{
 it("reads the exact owned bounded PNG and closes",async()=>{const x=source();expect(await readCanvasOriginal(x.port,fixture,new AbortController().signal)).toEqual(png);expect(x.counts()).toEqual({opened:1,cancelled:1})});
 it("refuses stale ownership before opening",async()=>{const x=source({current:false});await expect(readCanvasOriginal(x.port,fixture,new AbortController().signal)).rejects.toThrow();expect(x.counts().opened).toBe(0)});
 it("closes mismatched hashes, oversized originals and short pages",async()=>{for(const options of [{hash:"blake3:"+"00".repeat(32)},{length:fixture.maximumBytes+1},{short:true}]){const x=source(options);await expect(readCanvasOriginal(x.port,fixture,new AbortController().signal)).rejects.toThrow();expect(x.counts().cancelled).toBe(1)}});
});
