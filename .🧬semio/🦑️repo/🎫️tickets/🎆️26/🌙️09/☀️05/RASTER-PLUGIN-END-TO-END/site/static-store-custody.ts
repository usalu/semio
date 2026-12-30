/** 🗄️ Checks static-site byte custody through real IndexedDB and a separate browser context. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { chromium } from "playwright";
import fixture from "./static-store-custody.json" with { type: "json" };

const routes = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts");
const bundle = await Bun.build({ entrypoints: [routes], target: "browser", format: "esm" });
assert.ok(bundle.success, bundle.logs.join("\n"));
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    return new URL(request.url).pathname === "/routes.js"
      ? new Response(bundle.outputs[0]!, { headers: { "content-type": "text/javascript" } })
      : new Response("<!doctype html><title>Static document verification</title>", { headers: { "content-type": "text/html" } });
  },
});
const browser = await chromium.launch();
try {
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const witness = await page.evaluate(async ({ path, first, next, original }) => {
    const { installStaticRoutesV1 } = await import(new URL("/routes.js", location.href).href);
    const site = { version: 1, entries: [], files: [] };
    const scope = () => ({ fetch: window.fetch.bind(window), location, indexedDB, crypto });
    const firstTab = scope(), secondTab = scope();
    installStaticRoutesV1(site, firstTab);
    installStaticRoutesV1(site, secondTab);
    const address = new URL(path, location.href);
    const push = (client: typeof firstTab, data: number[]) =>
      client.fetch(address, { method: "PUT", body: Uint8Array.from(data) });
    const payload = async (response: Response) => [...new Uint8Array(await response.arrayBuffer())];
    const stored = <T>(store: string, key: string) => new Promise<T>((success, failure) => {
      const open = indexedDB.open("semio-static-store");
      open.onerror = () => failure(open.error);
      open.onsuccess = () => {
        const db = open.result, transaction = db.transaction(store), load = transaction.objectStore(store).get(key);
        transaction.oncomplete = () => { db.close(); success(load.result as T); };
        transaction.onabort = () => { db.close(); failure(transaction.error); };
      };
    });
    const key = address.searchParams.get("uri") + "\n" + address.searchParams.get("documentId");
    const created = (await push(firstTab, first)).status;
    const initial = await stored<{ revision: number; body: Blob }>("documents", key);
    const originalSeen = await payload(await secondTab.fetch(address));
    const updated = (await push(firstTab, next)).status;
    const stale = (await push(secondTab, first)).status;
    const current = await stored<{ revision: number; body: Blob }>("documents", key);
    const reopened = await payload(await secondTab.fetch(address));
    const write = await firstTab.fetch(new URL("/semio-blob/?hash=fixture&mediaType=image%2Fpng", location.href), { method: "PUT", body: Uint8Array.from(original) });
    const blob = await stored<{ type: string; body: Blob }>("blobs", "fixture");
    const fetched = await firstTab.fetch(new URL("/semio-blob/fixture", location.href));
    return {
      created, originalSeen, updated, stale, reopened, write: write.status,
      revision: current.revision, blobRows: [initial.body instanceof Blob, current.body instanceof Blob, blob.body instanceof Blob],
      type: fetched.headers.get("content-type"), original: await payload(fetched),
    };
  }, fixture);
  assert.deepEqual(witness, fixture.expected);
  console.log("Passed IndexedDB Blob custody, exact bytes and stale-writer rejection.");
} finally {
  await browser.close();
  await server.stop(true);
}
