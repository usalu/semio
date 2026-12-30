import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker";
const worker = await readFile(root + "/📁️folder/🟦️.ts", "utf8");
const fixture = JSON.parse(await readFile(root + "/🧪️tests/🗄️folder-hub-durability/folder-poll-owner.json", "utf8"));
const start = worker.indexOf("export async function pollFolderOnce");
const end = worker.indexOf("/** 🛟️ Slow", start);
const code = new Bun.Transpiler({loader:"ts"}).transformSync(worker.slice(start,end).replace(/^export /u,""));
for (const row of fixture) {
 const begin = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
 const state = { folderArchive: null, folderBootstrapped: false, docAbort: new AbortController(), runtimeKey: "test", openClientInstanceId: "original", closed:false, follows: () => false, status:{}, config:{documentId:"test"} };
 const artifacts = new Map<string, unknown>([[state.runtimeKey,state]]);
 const messages: unknown[] = [];
 const block = async () => { begin.resolve(); await finish.promise; };
 const archiveRequest = async () => {
  if (row.blockAt === "response") { await block(); return { status: 204 }; }
  return { status: 200, ok:true, arrayBuffer: async () => { await block(); return new ArrayBuffer(4); } };
 };
 const values = {
  artifacts, archiveRequest, emitEvent: (...args: unknown[]) => messages.push(args),
  publishTrackedArchiveV1: (...args: unknown[]) => messages.push(args),
  setStatus: () => undefined, seedConfigFacet: () => undefined,
  equalByteArrays: () => false, resumeBlockedFolderArchive: () => undefined,
  decodeDocumentArchiveBytes: () => undefined, resumeFollowedArchive: () => undefined,
 };
 const poll = new Function(...Object.keys(values), code + "\nreturn pollFolderOnce;")(...Object.values(values));
 const reading = poll(state,{kind:"folder"});
 await begin.promise;
 artifacts.set(state.runtimeKey, {});
 finish.resolve();
 await reading;
 assert.equal(state.folderBootstrapped, row.bootstrapped, row.blockAt);
 assert.equal(state.folderArchive, null, row.blockAt);
 assert.equal(messages.length, row.events, row.blockAt);
}
console.log(fixture.length, "exact worker poll revalidation scenarios passed with isolated ports");
