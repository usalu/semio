/** 🏠️ Keeps an Energy drawing while its service worker is replaced in the open editor. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready, until} from "./lib.ts";
import {command, families, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [site, output] = process.argv.slice(2);
assert.ok(site && output, "Expected the Pages and generated output directories");
const {server, url} = await serveStaticSite(resolve(site));
const browser = await chromium.launch({headless: true, args});
try {
  const page = await browser.newPage({locale: "en-GB", viewport: {width: 1600, height: 1000}});
  const failed = {count: 0};
  const context = siteContext(page, `${url}?plugin=energy`, resolve(output), "live-storage-update", failed);
  const zones = () => listed(context, families().find(entry => entry.family === "zones")!);
  const archives = () => page.evaluate(async () => {
    if (!(await indexedDB.databases()).some(entry => entry.name === "semio-site" && entry.version === 2)) return [];
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open("semio-site");
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    try {
      return await new Promise<{key: string; version: number}[]>((resolve, reject) => {
        const store = database.transaction("documents").objectStore("documents");
        const keys = store.getAllKeys(), values = store.getAll();
        values.onsuccess = () => resolve(values.result.map((value, index) => ({key: String(keys.result[index]), version: value.version ?? 0})));
        values.onerror = () => reject(values.error);
      });
    } finally {database.close();}
  });
  const draw = async (x: string, name: string) => {
    assert.ok(await command(context, "draw-zone", {x, y: "0", width: "3", depth: "3", height: "3", name}));
    assert.ok(await until(async () => (await zones()).some(row => row.text.includes(name)), 30_000, 300));
  };

  await page.goto(context.url);
  assert.ok(await ready(context));
  const starting = new Map((await archives()).map(row => [row.key, row.version]));
  await draw("20", "Before worker update");
  const savedBefore = await until(async () => {
    const saved = await archives();
    return saved.find(row => row.version > (starting.get(row.key) ?? 0));
  }, 20_000, 250);
  assert.ok(savedBefore?.value, "the first drawing has a saved document revision");
  const before = savedBefore.value;
  await page.evaluate(() => navigator.serviceWorker.register("/storage-worker.js?acceptance=update").then(() => null));
  await page.waitForFunction(() => new URL(navigator.serviceWorker.controller?.scriptURL ?? location.href).searchParams.has("acceptance"));
  await draw("24", "After worker update");
  assert.ok(await until(async () => (await archives()).some(row => row.key === before.key && row.version > before.version), 20_000, 250), "the open editor saved its existing archive after replacement");
  await page.reload();
  assert.ok(await ready(context));
  assert.ok(await until(async () => {
    const names = (await zones()).map(row => row.text);
    return ["Before worker update", "After worker update"].every(name => names.some(text => text.includes(name)));
  }, 30_000, 300), "both drawings reopen from the saved archive");
  assert.deepEqual(context.refused, []);
  assert.deepEqual(context.errors, []);
  console.log("PASS the existing Energy editor saved through worker replacement and reopened both drawings");
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
