import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { photoHistoryWitness } from "./photo-history-witness.ts";
test("captured admission history exposes exactly the missing middle photo", async () => {
 const f = await Bun.file(new URL("./🧫️photo-history-witness.json", import.meta.url)).json();
 const value = photoHistoryWitness(f.historyRows, f.names);
 expect(value.streams).toHaveLength(1);
 expect(value.frameIds).toHaveLength(2);
 expect(value.names.map((n: {matched:boolean}) => n.matched)).toEqual([true, false, true]);
 expect(value.ok).toBe(false);
});
test("foreign prior does not count as a frame, and duplicate frame refuses success", () => {
 const base = ["  create-stream stream { id=s name=a kind=image-sequence frames [index:UINT timestamp-ms:NUM asset-id:TEXT] { 0 0 f0 } }","  set-frame-prior prior { asset-id=f0 file-name=a }","  add-stream-frame id=s kind=image-sequence frame { index=1 timestamp-ms=1 asset-id=f1 }","  set-frame-prior prior { asset-id=f1 file-name=b }","  set-frame-prior prior { asset-id=foreign file-name=c }"];
 expect(photoHistoryWitness(base, ["a","b","c"]).ok).toBe(false);
 expect(photoHistoryWitness([...base, "  add-stream-frame id=s kind=image-sequence frame { index=2 timestamp-ms=2 asset-id=f0 }"], ["a","b","c"]).ok).toBe(false);
});

test("barrier history frame/prior join agrees with SQLite", async () => {
 const f = await Bun.file(new URL("./🧫️photo-history-witness.json", import.meta.url)).json();
 const value = photoHistoryWitness(f.barrierRows, f.names);
 const db = new Database(":memory:");
 db.run("create table frames(stream text, asset text)"); db.run("create table priors(asset text, name text)");
 for (const frame of value.frames) db.run("insert into frames values(?,?)", [frame.stream,frame.assetId]);
 for (const prior of value.priors) db.run("insert into priors values(?,?)", [prior.assetId,prior.fileName]);
 const got = db.query("select count(distinct frames.asset) as n from frames join priors using(asset) where priors.name in (?,?,?)").get(...f.names) as {n:number};
 expect(got.n).toBe(3); expect(value.ok).toBe(true); db.close();
});

test("different names cannot all claim one frame asset", () => {
 const lines = ["  create-stream stream { id=s name=a kind=image-sequence frames [index:UINT timestamp-ms:NUM asset-id:TEXT] { 0 0 f0 } }","  add-stream-frame id=s kind=image-sequence frame { index=1 timestamp-ms=1 asset-id=f1 }","  add-stream-frame id=s kind=image-sequence frame { index=2 timestamp-ms=2 asset-id=f2 }",...(["a","b","c"].map(name => `  set-frame-prior prior { asset-id=f0 file-name=${name} }`))];
 expect(photoHistoryWitness(lines, ["a","b","c"]).ok).toBe(false);
});
