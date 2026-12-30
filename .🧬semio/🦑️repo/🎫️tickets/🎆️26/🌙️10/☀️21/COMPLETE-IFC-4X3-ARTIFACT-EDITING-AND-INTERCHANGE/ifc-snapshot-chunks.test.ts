/** 🧪 Neutral vectors for bounded snapshot transport. */
import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020.js";
import schema from "./ifc-snapshot-chunks.schema.json";
import vectors from "./ifc-snapshot-chunks.json";
import * as generic from "./ifc-snapshot-chunks.ts";
import * as compact from "./ifc-snapshot-chunks-compact.ts";
const {encodeSnapshot,decodeSnapshot}=compact;

test("neutral schema",()=>expect(new Ajv().compile(schema)(vectors)).toBe(true));
test("bounded exact graph preserves aliases, cycles, sparse arrays and scalar values",async()=>{
 const shared={value:1n},a:any=[];a.length=5;a[2]=shared;a[4]=undefined;
 const root:any={shared,again:shared,array:a,text:"A\ud800X"+"ø".repeat(vectors.largeStringUnits),negativeZero:-0,huge:-123456789012345678901234567890n,notANumber:NaN,infinite:Infinity};root.self=root;
 const chunks=[...encodeSnapshot(root,vectors.maxChunkBytes)];expect(chunks.length).toBeGreaterThan(1);expect(chunks.every(c=>c.byteLength<=vectors.maxChunkBytes)).toBe(true);
 const out:any=await decodeSnapshot(chunks);expect(out.self).toBe(out);expect(out.shared).toBe(out.again);expect(out.array[2]).toBe(out.shared);expect(0 in out.array).toBe(false);expect(4 in out.array).toBe(true);expect(out.text).toBe(root.text);expect(Object.is(out.negativeZero,-0)).toBe(true);expect(out.huge).toBe(root.huge);expect(Number.isNaN(out.notANumber)).toBe(true);expect(out.infinite).toBe(Infinity);
});
test("cancellation prevents publishing a partial graph",async()=>{const controller=new AbortController();let progress=0;const chunks=[...encodeSnapshot({text:"x".repeat(vectors.largeStringUnits)},vectors.maxChunkBytes)];await expect(decodeSnapshot(chunks,{signal:controller.signal,progress:()=>{progress++;controller.abort()}})).rejects.toMatchObject({name:"AbortError"});expect(progress).toBe(1)});
test("terrain round-trip preserves the parsed native graph",async()=>{const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");const {parseIfc4x3Step}=await import(resolve(path,"🚪️io/step.ts"));const original=await parseIfc4x3Step(await readFile(resolve(path,"🧪️fixtures/official-cert/Infra-Landscaping.ifc"),"utf8"));const chunks=[...encodeSnapshot(original,vectors.maxChunkBytes)];const copy=await decodeSnapshot(chunks);expect(copy).toEqual(original)},30000);

test("truncation, invalid records, and encode cancellation refuse partial data",async()=>{const chunks=[...encodeSnapshot({a:"x".repeat(50000)})];await expect(decodeSnapshot(chunks.slice(0,-1))).rejects.toThrow("incomplete stream");await expect(decodeSnapshot([new Uint8Array([255])])).rejects.toThrow("record type");const controller=new AbortController();const iterator=encodeSnapshot({a:"x".repeat(50000)},16384,controller.signal);iterator.next();controller.abort();expect(()=>iterator.next()).toThrow();});
