import {expect,test} from "bun:test";
import {IndexedDbDouble} from "../../👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import {browserBlobStore} from "../../👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import {EncodeJob} from "../../../../../../🔨️modules/🔲️pixels/🧱️tiles/🟦️.ts";
import {imageReferenceLines} from "../../../../../../🔨️modules/📡️replication/🎮️mutation/🖼️image-reference/🟦️.ts";
import {keepBrowserImagesV1} from "../🫧️images/🟦️.ts";
import {browserBlobHolderV1} from "../📚️library/🟦️.ts";

const encoded=new Map<string,Uint8Array>();
const job=new EncodeJob(1,1);job.step(Uint8Array.of(1,2,3,255),encoded,Number.MAX_SAFE_INTEGER);
const lines=imageReferenceLines([job.result!]);

test("every blob an image names is pinned under the document and survives the cache",async()=>{
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 await blobs.cache([...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes})));
 const kept=await keepBrowserImagesV1(blobs,"doc",lines);
 expect(kept.length).toBeGreaterThan(0);
 for(const hash of kept)expect((await blobs.get(hash))!.pinned).toBe(true);
 expect(await blobs.holders()).toEqual([browserBlobHolderV1("doc")]);
 await keepBrowserImagesV1(blobs,"copy",lines);
 await blobs.acknowledge(browserBlobHolderV1("doc"));
 for(const hash of kept)expect((await blobs.get(hash))!.pinned).toBe(true);
});

test("an image that is not on this device refuses the save",async()=>{
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 await expect(keepBrowserImagesV1(blobs,"doc",lines)).rejects.toThrow("not on this device");
 expect(await blobs.holders()).toEqual([]);
});


test("an archive restore can only hand off the identical tree from its own holder", async () => {
 const blobs=browserBlobStore({factory:new IndexedDbDouble().factory});
 const input=[...encoded].map(([hash,bytes])=>({hash,mediaType:"application/octet-stream",bytes}));
 const hashes=new Set(encoded.keys());
 await blobs.cache(input);
 await expect(keepBrowserImagesV1(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes})).rejects.toThrow("browser-archive.source-custody");
 await blobs.pin("foreign",input);
 await expect(keepBrowserImagesV1(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes})).rejects.toThrow("browser-archive.source-custody");
 await blobs.pin("restore",input);
 await expect(keepBrowserImagesV1(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes:new Set()})).rejects.toThrow("browser-archive.source-roster");
 expect(await blobs.holders()).toEqual(["foreign","restore"]);
 expect(await keepBrowserImagesV1(blobs,"doc",lines,undefined,undefined,{holder:"restore",hashes})).toEqual([...hashes].sort());
 expect(await blobs.holders()).toEqual(["browser:doc","foreign","restore"]);
});

test("a write that must not wait on a file stores and still names the missing one",async()=>{
 const told:string[]=[],blobs={get:async()=>undefined,pin:async()=>{},hold:async()=>[]};
 const line="a".repeat(64)+":1b";
 const kept=await keepBrowserImagesV1(blobs,"doc",[line],undefined,undefined,undefined,hash=>told.push(hash));
 expect([kept,told]).toEqual([["a".repeat(64)],["a".repeat(64)]]);
});
