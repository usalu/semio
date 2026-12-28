/** 🧪️ The presence census of a read lists the store the owner records are written to (`ownerRecordDirectory`), not the writer directory of one selection: the census of the wrong directory reported "0 of 5947" in every read, so a restarted read neither took stored owners first nor prefetched their presence.
 * @see ../../../🟨️.mjs */
import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{join}from"node:path";

test("every listing and record path of the owner records uses the store they are written to",()=>{
 const source=readFileSync(join(import.meta.dir,"..","..","..","🟨️.mjs"),"utf8");
 const listed=[...source.matchAll(/(?:ownerRecordsPresentV1\(|const cachePath = |function ownerCachePathV1[^\n]*?return )join\((\w+)\(/gu)].map(match=>match[1]);
 expect(listed.length).toBeGreaterThanOrEqual(3);
 expect(new Set(listed)).toEqual(new Set(["ownerRecordDirectory"]));
});
