import { expect, test } from "bun:test";
import { contentWorld, treeFiles, TREE } from "../../../../../🏪️store/📦️blob/🌳️closure/🧪️tests/🌳️tree/🟦️.ts";
import { openPortableArchiveBlobV1, stagePortableArchiveBlobV1 } from "../🌐️browser/🟦️.ts";
import { stagePortableArchive } from "../🟦️.ts";
import { PAGED_BLOB_BYTES } from "../../../../../🏪️store/📦️blob/📄️pages/🟦️.ts";
import ownerCases from "./🧫️owner.json";

const signal = () => new AbortController().signal;
test("an already immutable archive Blob uses the real portable page path", async () => {
  const source = Uint8Array.of(1, 0, 0, 0), canonical = new Blob([source]);
  source.fill(255);
  const portable = await stagePortableArchiveBlobV1(canonical, [], TREE, async () => undefined, { signal: signal() });
  expect((await openPortableArchiveBlobV1(portable, { signal: signal() })).archive).toEqual(Uint8Array.of(1, 0, 0, 0));
});
test("an immutable archive Blob still observes cancellation and owner retirement", async () => {
  const blob = new Blob([Uint8Array.of(1, 0, 0, 0)]), aborted = new AbortController();
  aborted.abort();
  await expect(stagePortableArchiveBlobV1(blob, [], TREE, async () => undefined, { signal: aborted.signal })).rejects.toBeDefined();
  await expect(stagePortableArchiveBlobV1(blob, [], TREE, async () => undefined, { signal: signal(), current: () => false })).rejects.toThrow("source changed");
  const { store, read } = contentWorld(), [file] = treeFiles(1, 1000, store);
  let current = true;
  await expect(stagePortableArchiveBlobV1(blob, [file!.root], TREE, read, { signal: signal(), current: () => current, progress: () => { current = false; } })).rejects.toThrow("source changed");
});
test("browser AP1 bytes match the independently assembled schema and restore its authorized closure", async () => {
  const canonical = Uint8Array.of(1, 0, 0, 0), { store, read } = contentWorld();
  const [file] = treeFiles(1, 1000, store), roots = [file!.root];
  const progress: number[] = [];
  const blob = await stagePortableArchiveBlobV1(canonical, roots, TREE, read, { signal: signal(), progress: bytes => progress.push(bytes) });
  const prefix = Buffer.alloc(16), content = store.get(file!.root.hash)!;
  prefix.write("SEMIOAP1"); prefix.writeBigUInt64BE(BigInt(canonical.length), 8);
  const length = Buffer.alloc(4); length.writeUInt32BE(content.length);
  expect(Buffer.from(await blob.arrayBuffer())).toEqual(Buffer.concat([prefix, Buffer.from(canonical), length, Buffer.from(content)]));
  const opened = await openPortableArchiveBlobV1(blob, { signal: signal() });
  expect(opened.archive).toEqual(canonical);
  const received = new Map<string, Uint8Array>();
  await opened.restore(roots, TREE, { put: async (hash, bytes) => { received.set(hash, bytes); }, get: async hash => received.get(hash) }, signal());
  expect(received.get(file!.root.hash)).toEqual(content);
  expect(progress.at(-1)).toBe(content.length);
});
test("a cancelled open or export never completes", async () => {
  const cancelled = new AbortController(); cancelled.abort();
  await expect(openPortableArchiveBlobV1(new Blob([]), { signal: cancelled.signal })).rejects.toBeDefined();
  await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), [], TREE, async () => undefined, { signal: cancelled.signal })).rejects.toBeDefined();
});
test("failed or cancelled closure staging never returns a Blob", async () => {
  const { store, read } = contentWorld(), [file] = treeFiles(1, 1000, store), roots = [file!.root];
  await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), roots, TREE, async () => undefined, { signal: signal() })).rejects.toBeDefined();
  const controller = new AbortController();
  await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), roots, TREE, read, { signal: controller.signal, progress: () => controller.abort() })).rejects.toBeDefined();
});

test("a retired capture cannot finish the real paged Blob staging", async () => {
 let current=false;
 await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), [], TREE, async()=>undefined, {signal:signal(),current:()=>current})).rejects.toThrow("source changed");
 const {store}=contentWorld(), [file]=treeFiles(1,1000,store); current=true; let reads=0;
 await expect(stagePortableArchiveBlobV1(Uint8Array.of(1), [file!.root], TREE, async link=>{reads++;current=false;return store.get(link.hash)}, {signal:signal(),current:()=>current})).rejects.toThrow("source changed");
 expect(reads).toBe(1);
});

test("the real page consumer waits for receiver acceptance and stops on owner replacement", async () => {
 const bytes=new Uint8Array(PAGED_BLOB_BYTES+3), captured={}, replacement={}; let owner=captured; const reads:number[]=[];
 const source={size:bytes.length,current:()=>owner===captured,async read(offset:number,length:number){reads.push(offset);return bytes.slice(offset,offset+length)}};
 const held=Promise.withResolvers<void>(), entered=Promise.withResolvers<void>(); let writes=0;
 const staging=stagePortableArchive(source,[],TREE,async()=>undefined,signal(),async()=>{writes++;if(writes===2){entered.resolve();await held.promise}});
 await entered.promise; expect(reads).toEqual([0]); owner=replacement;held.resolve();
 await expect(staging).rejects.toThrow("source changed");expect(reads).toEqual([0]);
});
test("a final progress callback cannot complete after its capture retires", async () => {
 const {store,read}=contentWorld(), [file]=treeFiles(1,1000,store);let current=true;
 await expect(stagePortableArchiveBlobV1(Uint8Array.of(1),[file!.root],TREE,read,{signal:signal(),current:()=>current,progress:()=>{current=false}})).rejects.toThrow("source changed");
});

test("the real page loop follows the neutral owner and abort cases", async () => {
 for (const row of ownerCases.cases) {
  const controller=new AbortController();let current=row.currentBefore,writes=0;
  const source={size:1,current:()=>current,read:async()=>Uint8Array.of(7)};
  const result=stagePortableArchive(source,[],TREE,async()=>undefined,controller.signal,async()=>{if(++writes===1){current=row.currentAfter;if(row.aborted)controller.abort()}});
  if(row.advance) await expect(result).resolves.toBeUndefined(); else await expect(result).rejects.toBeDefined();
 }
});

test("open refuses if its final progress callback retires or aborts the source", async () => {
 const blob=await stagePortableArchiveBlobV1(Uint8Array.of(1),[],TREE,async()=>undefined,{signal:signal()});
 let current=true;
 await expect(openPortableArchiveBlobV1(blob,{signal:signal(),current:()=>current,progress:()=>{current=false}})).rejects.toThrow("source changed");
 const controller=new AbortController();
 await expect(openPortableArchiveBlobV1(blob,{signal:controller.signal,progress:()=>controller.abort()})).rejects.toBeDefined();
});
