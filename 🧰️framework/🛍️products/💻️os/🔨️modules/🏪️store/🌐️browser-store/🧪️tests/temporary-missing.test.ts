import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { blake3 } from "@noble/hashes/blake3.js";
import { withTemporaryBrowserImagesV1 } from "../🫧️images/🟦️.ts";
import { documentFileV1, BROWSER_DOCUMENT_FILE_V1 } from "../📚️library/🟦️.ts";
import cases from "./temporary-missing.json" with { type: "json" };
for (const row of cases) test(`temporary recovery excludes a ${row.kind} blob`, async () => {
  const content = new Uint8Array([5]), good = Buffer.from(blake3(content)).toString("hex"), bad = "a".repeat(64), told: string[] = [], pins: string[] = [];
  const goodBlob = { hash: good, mediaType: "application/octet-stream", encoding: "identity", bytes: content };
  const damagedBlob = { hash: bad, mediaType: "application/octet-stream", encoding: "identity", bytes: new Uint8Array([9]) };
  const blobs = { get: async (hash: string) => hash === good ? goodBlob : row.kind === "damaged" ? damagedBlob : undefined,
    pin: async (_holder: string, parts: readonly { hash: string }[]) => { pins.push(...parts.map(part => part.hash)); },
    hold: async () => [], acknowledge: async () => ({ released: 1, retained: 0 }) };
  const file = await withTemporaryBrowserImagesV1(blobs as never, [good + ":1b", bad + ":1b"], undefined,
    async hashes => documentFileV1({ name: "Drawing", schema: "drawing" }, new Uint8Array([3, 7]), await Promise.all(hashes.map(async hash => (await blobs.get(hash))!))), hash => told.push(hash));
  const magic = BROWSER_DOCUMENT_FILE_V1.magic.length, end = file.indexOf(10, magic), size = Number(new TextDecoder().decode(file.slice(magic, end)));
  const header = JSON.parse(new TextDecoder().decode(file.slice(end + 1, end + 1 + size)));
  using db = new Database(":memory:");
  const oracle = db.query("select 1 as expected").get() as { expected: number };
  expect(header.blobs.length).toBe(oracle.expected); expect(header.blobs.length).toBe(row.expected);
  expect(header.blobs.map((part: { hash: string }) => part.hash)).toEqual([good]);
  expect(told).toEqual([bad]); expect(pins).toEqual([good]);
});

test("a damaged pinned image can be omitted from a temporary recovery file",async()=>{
 const {IndexedDbDouble}=await import("../../👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts");
 const {browserBlobStore,BLOB_DATABASE_NAME,PINNED_BLOB_STORE}=await import("../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts");
 const db=new IndexedDbDouble(),store=browserBlobStore({factory:db.factory}),bytes=Uint8Array.of(5),hash=Buffer.from(blake3(bytes)).toString("hex");
 await store.pin("original",[{hash,mediaType:"image/png",encoding:"raw",bytes}]);db.corrupt(BLOB_DATABASE_NAME,PINNED_BLOB_STORE,hash);
 await expect(store.get(hash)).rejects.toMatchObject({code:"blob.hash-mismatch"});
 const missing:string[]=[];
 const result=await withTemporaryBrowserImagesV1(store,[hash+":1b"],undefined,async hashes=>hashes,hash=>missing.push(hash));
 expect(result).toEqual([]);expect(missing).toEqual([hash]);
 await expect(withTemporaryBrowserImagesV1(store,[hash+":1b"],undefined,async hashes=>hashes)).rejects.toMatchObject({code:"blob.hash-mismatch"});
});

test("an unrelated storage read failure is not reported as an omitted image",async()=>{
 const fault=new Error("storage unavailable"),missing:string[]=[];
 const blobs={get:async()=>{throw fault;},pin:async()=>{},hold:async()=>[],acknowledge:async()=>({released:0,retained:0})};
 await expect(withTemporaryBrowserImagesV1(blobs as never,["a".repeat(64)+":1b"],undefined,async hashes=>hashes,hash=>missing.push(hash))).rejects.toBe(fault);
 expect(missing).toEqual([]);
});
