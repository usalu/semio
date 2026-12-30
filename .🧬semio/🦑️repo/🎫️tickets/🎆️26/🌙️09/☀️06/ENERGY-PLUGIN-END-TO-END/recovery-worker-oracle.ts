/** 🧪️ Runs the built Pages classic storage worker against an isolated test IndexedDB. */
import {strict as assert} from "node:assert";
import {readFileSync, mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
import {runInNewContext} from "node:vm";
import {resolve, join} from "node:path";
import {fileURLToPath} from "node:url";
import {recoveryIndexedDbV1} from "./recovery-idb-fixture.ts";
import {writeStaticSiteStorageWorker} from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import storeSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json" with {type: "json"};
import {indexedTransactionDoneV1, settledIndexedRequestV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/📥️records/🟦️.ts";
import {inspectCheckpoint} from "./acceptance/checkpoint-fault.ts";
import fixture from "./recovery-storage.fixture.json";

const {IDBKeyRange, indexedDB} = await recoveryIndexedDbV1();

const output = resolve(import.meta.dirname, "🗑️generated/recovery-worker"); mkdirSync(output, {recursive: true});
const BROWSER_STORE_POLICY_V1 = storeSchema.definitions.Policy.const;
Object.defineProperty(globalThis, "IDBKeyRange", {value: IDBKeyRange});
const workerEntry = fileURLToPath(new URL("../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🗄️browser-storage/storage-worker.ts", import.meta.url));
const writerImports: string[] = [];
const dependencyCheck = await Bun.build({entrypoints: [workerEntry], target: "browser", format: "iife", plugins: [{
  name: "recovery writer closure witness",
  setup(builder) {
    builder.onLoad({filter: /browser-store[/\\]🟦️\.ts$/u}, args => {writerImports.push(args.path); return undefined;});
  },
}]});
assert.ok(dependencyCheck.success, dependencyCheck.logs.join("\n"));
assert.deepEqual(writerImports, [], "Read-only recovery must not import the browser writer runtime");
await writeStaticSiteStorageWorker(output, {trees: [], large: {}}, "<!doctype html>");
const source = readFileSync(join(output, "storage-worker.js"), "utf8");
const listeners: Record<string, (event: any) => void> = {};
const origin = "https://recovery.test";
const clients = ["owner", "peer", "reader"].map(id => ({id}));
runInNewContext(source, {addEventListener: (type: string, handler: (event: any) => void) => {listeners[type] = handler;}, location: {origin}, navigator: {languages: ["en"]}, clients: {matchAll: async () => clients, claim: async () => {}}, indexedDB, IDBKeyRange, console, URL, URLSearchParams, TextEncoder, TextDecoder, Uint8Array, Uint32Array, ArrayBuffer, AbortController, Request, Response, Headers, crypto, structuredClone, setTimeout, clearTimeout});
assert.ok(listeners.fetch, "built worker did not register a fetch handler");
const [uri, documentId] = JSON.parse(fixture.target);
const otherKey = fixture.rows[0]!.key, [otherUri, otherId] = JSON.parse(otherKey);
const route = (u: string, id: string | null, raw = false) => `${origin}${raw ? "/semio-documents/raw" : "/semio-backbone"}?${new URLSearchParams(id === null ? {uri: u} : {uri: u, documentId: id})}`;
const request = async (clientId: string, url: string, method = "GET", body?: Uint8Array) => {
  let response: Promise<Response> | undefined; const pending: Promise<unknown>[] = [];
  listeners.fetch!({request: new Request(url, {method, ...(body ? {body} : {})}), clientId, respondWith: (reply: Promise<Response>) => {response = reply;}, waitUntil: (work: Promise<unknown>) => pending.push(work)});
  assert.ok(response, "worker did not handle request"); const reply = await response; await Promise.all(pending); return reply;
};
const main = route(uri, documentId), other = route(otherUri, otherId), raw = route(uri, documentId, true);
const readBytes = async (response: Response) => [...new Uint8Array(await response.arrayBuffer())];
const first = new Uint8Array(fixture.rows[1]!.bytes), second = new Uint8Array(fixture.rows[0]!.bytes), latest = new Uint8Array([19,18,17,16,15,14]);
const saved = `${origin}/semio-documents`, libraryRaw = `${saved}/raw?${new URLSearchParams({store: "browser", documentId})}`;
assert.equal((await request("reader", saved, "HEAD")).status, 204);
assert.equal((await request("reader", libraryRaw)).status, 404);
assert.ok(!(await indexedDB.databases()).some(row => row.name === BROWSER_STORE_POLICY_V1.name));
assert.equal((await request("owner", main, "PUT", first)).status, 200);
assert.equal((await request("reader", other, "PUT", second)).status, 200);
assert.deepEqual(await readBytes(await request("owner", main)), [...first]);
assert.deepEqual(await readBytes(await request("peer", main)), [...first]);
assert.equal((await request("peer", main, "PUT", latest)).status, 200);
assert.deepEqual(await readBytes(await request("reader", other)), [...second]);
const database = await new Promise<IDBDatabase>((resolve, reject) => {const open = indexedDB.open("semio-site"); open.onsuccess = () => resolve(open.result); open.onerror = () => reject(open.error);});
const get = (key: string) => new Promise<any>((resolve, reject) => {const tx = database.transaction("documents"), query = tx.objectStore("documents").get(key); query.onsuccess = () => resolve(query.result); query.onerror = () => reject(query.error);});
const before = await get(fixture.target), untouched = await get(otherKey);
assert.equal(before.version, 2); assert.deepEqual([...new Uint8Array(before.bytes)], [...latest]);
await new Promise<void>((resolve, reject) => {const tx = database.transaction("documents", "readwrite"), store = tx.objectStore("documents"), query = store.get(fixture.target); query.onsuccess = () => {const row = query.result; store.put({...row, bytes: row.bytes.slice(0, Math.floor(row.bytes.byteLength / 2))}, fixture.target);}; tx.oncomplete = () => resolve(); tx.onabort = tx.onerror = () => reject(tx.error);});
const cut = await get(fixture.target); assert.equal(cut.version, before.version); assert.equal(cut.changedAtMs, before.changedAtMs);
assert.deepEqual([...new Uint8Array(cut.bytes)], [...latest.slice(0, 3)]);
assert.deepEqual(await readBytes(await request("reader", raw)), [...latest.slice(0, 3)]);
const stale = await request("owner", main, "PUT", new Uint8Array([42])); assert.equal(stale.status, 409); assert.equal((await stale.json()).code, "document.changed");
const unowned = await request("", main, "PUT", new Uint8Array([43])); assert.equal(unowned.status, 409); assert.equal((await unowned.json()).code, "document.changed");
assert.deepEqual(await readBytes(await request("reader", main)), [...latest.slice(0, 3)]);
assert.deepEqual(await readBytes(await request("reader", other)), [...second]);
const still = await get(otherKey); assert.deepEqual([...new Uint8Array(still.bytes)], [...second]); assert.equal(still.version, untouched.version); assert.equal(still.changedAtMs, untouched.changedAtMs);
assert.equal((await request("reader", other, "PUT", new Uint8Array([7, 6, 5]))).status, 200);
assert.deepEqual(await readBytes(await request("reader", other)), [7, 6, 5]);
assert.deepEqual(await readBytes(await request("reader", raw)), [...latest.slice(0, 3)]);
database.close();

const opening = indexedDB.open(BROWSER_STORE_POLICY_V1.name, BROWSER_STORE_POLICY_V1.format);
opening.onupgradeneeded = () => {for (const name of BROWSER_STORE_POLICY_V1.sets) opening.result.createObjectStore(name);};
const seededLibrary = await settledIndexedRequestV1(opening);
{
  const transaction = seededLibrary.transaction(["catalogue", "checkpoints", "heads"], "readwrite");
  const committed = indexedTransactionDoneV1(transaction);
  for (const {id, name, deleted, revisions} of [
    {id: documentId, name: "Energy <retained>", deleted: false, revisions: [first, latest]},
    {id: otherId, name: "Energy trash", deleted: true, revisions: [second]},
  ]) {
    const createdAt = 1_800_000_000_000;
    transaction.objectStore("catalogue").put({id, name, schema: "energy.model", createdAt, changedAt: createdAt + revisions.length, deleted}, [id]);
    for (const [index, bytes] of revisions.entries()) {
      const revision = index + 1, savedAt = createdAt + revision;
      const sha256 = createHash("sha256").update(bytes).digest("hex");
      transaction.objectStore("checkpoints").put({sha256, savedAt, bytes}, [id, revision]);
      if (revision === revisions.length) transaction.objectStore("heads").put({revision, sha256, savedAt, bytes: bytes.byteLength}, [id]);
    }
  }
  await committed;
}
assert.equal((await request("reader", saved, "HEAD")).status, 200);
const listing = await (await request("reader", saved)).text();
assert.ok(listing.includes("Energy &#60;retained&#62;"));
assert.ok(listing.includes(`store=browser&#38;documentId=${documentId}`));
assert.ok(listing.includes(`uri=hub%3Aenergy&#38;documentId=${documentId}`));
assert.ok(!listing.includes("Energy trash"));
assert.equal((await request("reader", `${saved}/raw?store=browser&documentId=${otherId}`)).status, 404);
assert.equal((await request("reader", libraryRaw, "PUT", first)).status, 405);
assert.deepEqual(await readBytes(await request("reader", libraryRaw, "HEAD")), []);
assert.deepEqual(await readBytes(await request("reader", libraryRaw)), [...latest]);
assert.deepEqual(await readBytes(await request("reader", raw)), [...latest.slice(0, 3)]);

const about = {database: BROWSER_STORE_POLICY_V1.name, document: documentId};
const unaffected = {database: BROWSER_STORE_POLICY_V1.name, document: otherId};
const untouchedCheckpoint = await inspectCheckpoint(unaffected, indexedDB);
const head = await inspectCheckpoint(about, indexedDB);
assert.equal(head?.revision, 2);
await assert.rejects(inspectCheckpoint({...about, truncate: 1}, indexedDB));
assert.deepEqual(await inspectCheckpoint(about, indexedDB), head);
assert.deepEqual(await inspectCheckpoint({...about, truncate: 2}, indexedDB), {...head, checkpointBytes: 3});
assert.deepEqual(await inspectCheckpoint(unaffected, indexedDB), untouchedCheckpoint);
assert.deepEqual(await readBytes(await request("reader", libraryRaw)), [...latest.slice(0, 3)]);
assert.equal(await settledIndexedRequestV1(seededLibrary.transaction("meta").objectStore("meta").get(["damaged", documentId])), undefined);
seededLibrary.close();
const verifyWriter = process.argv.includes("--writer");
if (verifyWriter) {
  const {createBrowserStoreV1} = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts");
  const {openIndexedRecordStoreV1} = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts");
  const library = await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB), {now: () => 1_800_000_000_000});
  try {
    const recovered = await library.read(documentId);
    assert.equal(recovered?.recovered, true);
    assert.equal(recovered?.revision, 2);
    assert.deepEqual(recovered?.bytes, first);
  } finally {library.close();}
}
const newer = await new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open(BROWSER_STORE_POLICY_V1.name, BROWSER_STORE_POLICY_V1.format + 1);
  request.onsuccess = () => resolve(request.result);
  request.onerror = () => reject(request.error);
});
newer.close();
const mixed = await (await request("reader", saved)).text();
assert.ok(mixed.includes('role="alert"') && mixed.includes("The document library could not be read"));
assert.equal((await request("reader", libraryRaw)).status, 503);
assert.deepEqual(await readBytes(await request("reader", raw)), [...latest.slice(0, 3)]);
assert.equal((await indexedDB.databases()).find(row => row.name === BROWSER_STORE_POLICY_V1.name)?.version, BROWSER_STORE_POLICY_V1.format + 1);
console.log(`PASS classic worker ${createHash("sha256").update(source).digest("hex")}: exact backups in both stores, stale-client refusal and isolated checkpoint damage${verifyWriter ? ", plus browser-library recovery" : ""}`);
