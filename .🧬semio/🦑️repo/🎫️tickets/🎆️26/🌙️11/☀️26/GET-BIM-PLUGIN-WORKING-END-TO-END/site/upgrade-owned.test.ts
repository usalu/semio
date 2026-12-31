import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { selectOwnedAssetV1, oldAssetCacheKeyV1 } from "./upgrade-owned.mjs";
const hash = (b: Uint8Array) => createHash("sha256").update(b).digest("hex");
test("requires an exact owned receipt entry and bytes", () => {
 const bytes = Buffer.from("0123456789abcdef-more"), path = "/old/asset";
 const baseline = { files: [{ path: path.slice(1), bytes: bytes.length, sha256: hash(bytes) }] };
 const release = { trees: ["/old/"], large: { [path]: hash(bytes).slice(0, 16) } };
 expect(selectOwnedAssetV1(release, baseline, ["old"], () => bytes)).toEqual({ path, sha256: hash(bytes), bytes: bytes.length, rangeSha256: hash(bytes.subarray(0, 16)) });
 expect(() => selectOwnedAssetV1(release, baseline, ["other"], () => bytes)).toThrow();
 expect(() => selectOwnedAssetV1(release, baseline, ["old"], () => Buffer.from("tampered"))).toThrow();
 expect(() => selectOwnedAssetV1({ ...release, large: {} }, baseline, ["old"], () => bytes)).toThrow();
 expect(() => selectOwnedAssetV1(release, { files: [...baseline.files, ...baseline.files] }, ["old"], () => bytes)).toThrow();
});

import { Database } from "bun:sqlite";
import vectors from "./upgrade-owned-vectors.json";
import cancellationVectors from "./upgrade-cancel-vectors.json";
test("neutral ownership vectors match SQLite path comparison", () => {
 using db = new Database(":memory:");
 const sql = db.query("select substr(?1,1,length(?2)+2) = char(47) || ?2 || char(47) as owned");
 const bytes = Buffer.from("0123456789abcdef-more");
 for (const row of vectors) {
  const baseline = { files: [{ path: row.path.slice(1), bytes: bytes.length, sha256: hash(bytes) }] };
  const release = { trees: ["/old/"], large: { [row.path]: hash(bytes).slice(0, 16) } };
  let actual = true; try { selectOwnedAssetV1(release, baseline, [row.tree], () => bytes); } catch { actual = false; }
  expect(actual).toBe(row.owned);
  expect(Boolean((sql.get(row.path, row.tree) as { owned: number }).owned)).toBe(row.owned);
 }
});

import { oldRootPinsV1 } from "./upgrade-custody.mjs";
test("committed root pins come from pinned Git and current pins from baseline", async () => {
 const files = ["index.html", "release.json", "storage-worker.js"].map(path => ({ path, bytes: 3, sha256: hash(Buffer.from("new")), executable: false }));
 const baseline = { head: "1".repeat(40), files };
 const committed = await oldRootPinsV1(baseline, "committed", async (head: string, path: string) => { expect(head).toBe(baseline.head); return Buffer.from(path); });
 expect(committed.get("release.json").sha256).toBe(hash(Buffer.from("release.json")));
 const transferred = { ...baseline, head: "2".repeat(40), committedHead: baseline.head };
 const preserved = await oldRootPinsV1(transferred, "committed", async (head: string, path: string) => Buffer.from(head + ":" + path));
 expect(preserved.get("release.json").sha256).toBe(hash(Buffer.from(baseline.head + ":release.json")));
 await expect(oldRootPinsV1({ ...transferred, committedHead: "HEAD" }, "committed", async () => Buffer.from("x"))).rejects.toThrow();

 const current = await oldRootPinsV1(baseline, "current", () => { throw Error("unexpected Git read"); });
 expect(current.get("release.json").sha256).toBe(files[1].sha256);
 await expect(oldRootPinsV1({ ...baseline, head: "HEAD" }, "committed", async () => Buffer.from("x"))).rejects.toThrow();
 await expect(oldRootPinsV1({ ...baseline, files: [...files, files[1]] }, "current", async () => Buffer.from("x"))).rejects.toThrow();
});

test("aborting historical custody stops at the current Git read and rejects the proof", async () => {
 const baseline = { head: "1".repeat(40), files: [] };
 using db = new Database(":memory:");
 const oracle = db.query("select min(?1, 3) reads");
 for (const row of cancellationVectors) {
  expect((oracle.get(row.abortAfter) as {reads:number}).reads).toBe(row.reads);
  const controller = new AbortController();
  const reason = new Error("cancelled custody");
  let reads = 0;
  if (row.abortAfter === 0) controller.abort(reason);
  const pending = oldRootPinsV1(baseline, "committed", async (_head: string, path: string) => {
   reads++;
   if (reads === row.abortAfter) controller.abort(reason);
   return Buffer.from(path);
  }, controller.signal);
  await expect(pending).rejects.toBe(reason);
  expect(reads).toBe(row.reads);
 }
});


test("old cache key follows the exact verified descriptor width", () => {
 const bytes=Buffer.from("a historical asset with data"),full=hash(bytes),path="/old/asset",asset={path,sha256:full,bytes:bytes.length,rangeSha256:hash(bytes.subarray(0,16))};
 expect(oldAssetCacheKeyV1({large:{[path]:full.slice(0,16)}},asset)).toBe(full.slice(0,16));
 expect(oldAssetCacheKeyV1({large:{[path]:full}},asset)).toBe(full);
 expect(()=>oldAssetCacheKeyV1({large:{[path]:"0".repeat(64)}},asset)).toThrow();
});
