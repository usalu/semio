import { strict as assert } from "node:assert";
import { resolve } from "node:path";

const worker = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker";
const { IndexedDbDouble } = await import(resolve(worker, "🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts"));
const { indexedDbDocumentRecordsV1 } = await import(resolve(worker, "📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts"));
const records = indexedDbDocumentRecordsV1(new IndexedDbDouble().factory);
const key = "/@browser/demo\none", archive = new TextEncoder().encode("old");
const head = { key, path: "/@browser/demo", documentId: "one", format: 1, bytes: archive.length, savedAtMs: 1 };
await records.commit(head, archive);
const prior = { head: { ...head }, archive: archive.slice() };
await records.remove({ kind: "removed", key, atMs: 2 });
await records.commit(head, archive);
const candidate = new TextEncoder().encode("new");
const accepted = await records.commitIfUnchanged({ ...head, bytes: candidate.length, savedAtMs: 3 }, candidate, prior, new AbortController().signal);
assert.equal(accepted, true, "reproduction: exact byte comparison currently accepts delete/recreate ABA");
assert.deepEqual(await records.archive(key), candidate);
console.log("Confirmed current owner accepts stale exact-copy witness after delete/recreate; guard required.");
