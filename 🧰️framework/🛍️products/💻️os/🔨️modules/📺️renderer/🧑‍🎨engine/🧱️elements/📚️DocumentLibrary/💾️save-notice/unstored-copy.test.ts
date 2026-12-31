import { expect, test } from "bun:test";
import fixture from "./unstored-copy.json" with { type: "json" };
import { blake3Hex } from "../../../../../../../../🔨️modules/🔏️hash/🟦️.ts";
import { visitUnstoredCopyFilesV1 } from "./unstored-copy.ts";

for (const encoding of ["raw", "deflate"] as const) test(`unstored copy verifies and holds ${encoding} byte file`, async () => {
  const bytes = new TextEncoder().encode(fixture.text.repeat(fixture.repeats)), hash = blake3Hex(bytes), held: string[] = [];
  const encoded = encoding === "raw" ? bytes : Uint8Array.from(atob(fixture.deflate), c => c.charCodeAt(0));
  const blob = { hash, bytes: encoded, encoding, mediaType: "application/octet-stream" };
  await visitUnstoredCopyFilesV1([{ root: hash, byteSize: bytes.length }], { get: async () => blob }, async value => { held.push(value); }, new AbortController().signal, () => {});
  expect(held).toEqual([hash]);
  await expect(visitUnstoredCopyFilesV1([{ root: hash, byteSize: bytes.length }], { get: async () => undefined }, async () => {}, new AbortController().signal, () => {})).rejects.toThrow();
  await expect(visitUnstoredCopyFilesV1([{ root: hash, byteSize: bytes.length + 1 }], { get: async () => blob }, async () => {}, new AbortController().signal, () => {})).rejects.toThrow();
});


test("a multi-page closure verifies every held node and stops on a missing page",async()=>{
 const {writeByteFile}=await import("../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts");
 const bytes=Uint8Array.from({length:131100},(_,at)=>at%251), records=new Map<string,Uint8Array>();
 const reference=await writeByteFile(bytes.length,async(from,to)=>bytes.slice(from,to),async parts=>{for(const part of parts)records.set(part.hash,part.bytes);});
 const held=new Set<string>(),progress:number[]=[];
 const blobs={get:async(hash:string)=>{const data=records.get(hash);return data&&{hash,bytes:data,encoding:"raw",mediaType:"application/octet-stream"};}};
 await visitUnstoredCopyFilesV1([reference,reference],blobs,async hash=>{held.add(hash);},new AbortController().signal,()=>{},(done)=>progress.push(done));
 expect(held.size).toBe(records.size);expect(progress.at(-1)).toBe(bytes.length);expect(progress.length).toBe(3);
 const missing=[...records.keys()].find(hash=>hash!==reference.root)!;records.delete(missing);
 await expect(visitUnstoredCopyFilesV1([reference],blobs,async()=>{},new AbortController().signal,()=>{})).rejects.toThrow();
});
