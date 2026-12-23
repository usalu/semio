/** 🌐️ Runs the blob store fixture against the IndexedDB of a headless Chromium, with a routed page instead of a server and a
 * DevTools quota override for the refusal. Run from the repository root with `bun <this file>`. */
import { chromium } from "playwright";
import { resolve } from "node:path";

const module = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache");
const entry = resolve(import.meta.dir, "🗑️generated", "entry.ts");
await Bun.write(entry, `export * from "${module}/🗄️store/🟦️.ts";\nexport { blake3Hex as blobAddress } from "${resolve("🧰️framework/🔨️modules/🔏️hash/🟦️.ts")}";\n`);
const built = await Bun.build({ entrypoints: [entry], target: "browser", format: "esm" });
if (!built.success) throw new AggregateError(built.logs);
const code = await built.outputs[0]!.text();
const fixture = await Bun.file(`${module}/🧪️tests/🧫️fixtures/🔣️.json`).json();

const profile = resolve(import.meta.dir, "🗑️generated", "profile");
const browser = await chromium.launchPersistentContext(profile);
const page = await browser.newPage();
await page.route("https://blob.test/**", route => route.fulfill(route.request().url().endsWith("/store.js") ? { contentType: "text/javascript", body: code } : { contentType: "text/html", body: "<!doctype html><title>blob</title>" }));
const session = await browser.newCDPSession(page);
await session.send("Storage.overrideQuotaForOrigin", { origin: "https://blob.test", quotaSize: 3 * 1024 * 1024 });
await page.goto("https://blob.test/");

const run = (scenario: unknown, database: number) =>
  page.evaluate(
    async ({ scenario, fixture, database }) => {
      const api = await import(`https://blob.test/store.js`);
      await new Promise(done => (indexedDB.deleteDatabase(api.BLOB_DATABASE_NAME).onsuccess = done));
      const names = Object.keys(fixture.blobs);
      const content = (name: string) => Uint8Array.from({ length: fixture.blobs[name].length }, (_, at) => (fixture.blobs[name].seed * 31 + at * 7 + (at >> 8)) & 255);
      const blob = (name: string) => ({ hash: fixture.blobs[name].hash, mediaType: "application/octet-stream", bytes: content(name) });
      let clock = database;
      const opened: IDBDatabase[] = [];
      const factory = { open: (name: string, version: number) => { const request = indexedDB.open(name, version); request.addEventListener("success", () => opened.push(request.result)); return request; } };
      const open = () => api.browserBlobStore({ factory, budget: fixture.budget, now: () => ++clock });
      let store = open();
      const refused: string[] = [];
      for (const step of scenario.steps) {
        if (step.quota !== undefined) continue;
        else if (step.reopen) store = open();
        else if (step.pin) await store.pin(step.pin, step.blobs.map(blob)).catch((error: { code: string }) => refused.push(error.code));
        else if (step.hold) await store.hold(step.hold, step.blobs.map((name: string) => fixture.blobs[name].hash));
        else if (step.acknowledge) await store.acknowledge(step.acknowledge);
        else if (step.cache) await store.cache(step.cache.map(blob));
        else await store.get(fixture.blobs[step.read].hash);
      }
      const db = opened.at(-1)!;
      const rows = (store: string) => new Promise<{ hash: string; holders?: string[] }[]>(done => (db.transaction(store).objectStore(store).getAll().onsuccess = event => done((event.target as IDBRequest).result)));
      const named = (hash: string) => names.find(name => fixture.blobs[name].hash === hash)!;
      const result = { pinned: Object.fromEntries((await rows("pinned")).map(row => [named(row.hash), row.holders!.sort()])), cache: (await rows("cache")).map(row => named(row.hash)).sort(), refused };
      for (const each of opened) each.close();
      return result;
    },
    { scenario, fixture, database },
  );

let failed = 0;
for (const [index, scenario] of fixture.scenarios.entries()) {
  if (scenario.steps.some((step: { quota?: number }) => step.quota !== undefined)) continue;
  const result = await run(scenario, index);
  const same = JSON.stringify([Object.entries(result.pinned).sort(), result.cache]) === JSON.stringify([Object.entries(scenario.pinned).sort(), scenario.cache]);
  failed += same ? 0 : 1;
  console.log(same ? "pass" : `FAIL ${JSON.stringify(result)}`, scenario.name);
}

const quota = await page.evaluate(async () => {
  const api = await import(`https://blob.test/store.js`);
  await new Promise(done => (indexedDB.deleteDatabase(api.BLOB_DATABASE_NAME).onsuccess = done));
  return api.BLOB_DATABASE_NAME;
});
await page.reload();
await session.send("Storage.overrideQuotaForOrigin", { origin: "https://blob.test", quotaSize: 3 * 1024 * 1024 });
console.log("estimate", JSON.stringify(await page.evaluate(() => navigator.storage.estimate())));
const refusal = await page.evaluate(async () => {
  const api = await import(`https://blob.test/store.js`);
  const store = api.browserBlobStore({ factory: indexedDB });
  const noise = () => {
    const bytes = new Uint8Array(1024 * 1024);
    for (let at = 0; at < bytes.length; at += 65_536) crypto.getRandomValues(bytes.subarray(at, at + 65_536));
    return bytes;
  };
  const written: string[] = [];
  for (let at = 0; at < 64; at++) {
    const bytes = noise(), address = api.blobAddress(bytes);
    try {
      await store.pin("edit", [{ hash: address, mediaType: "", bytes }]);
      written.push(address);
    } catch (error) {
      let kept = 0;
      for (const each of written) if ((await store.get(each))?.pinned) kept++;
      return { code: (error as { code?: string }).code, written: written.length, kept };
    }
  }
  return { code: "not-refused", written: written.length, kept: written.length };
});
console.log(quota, "quota", JSON.stringify(refusal));
await browser.close();
process.exit(failed || refusal.code !== "storage.full" || refusal.kept !== refusal.written ? 1 : 0);
