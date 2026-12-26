/** 📴 Verifies that a previously loaded Pages editor can reopen a saved model after its host becomes unreachable. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json";
import {ready, until} from "./lib.ts";
import {command, families, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [folder, output] = process.argv.slice(2).map(path => resolve(path));
assert.ok(folder && output);
const {server, url} = await serveStaticSite(folder);
const browser = await chromium.launch({headless: true, args});
try {
  const session = await browser.newContext({locale: "en-GB", viewport: {width: 1600, height: 1000}});
  const page = await session.newPage();
  const context = siteContext(page, `${url}?plugin=energy`, output, "offline-reload", {count: 0});
  const family = families().find(entry => entry.family === "zones")!;
  const {zone, offlineZone, engineSuffix} = fixture.offlineReload;
  const hasZone = (name = zone.name) => until(async () => (await listed(context, family)).some(row => row.text.includes(name)), 30_000, 250);
  const prefetchedEngines = () => page.evaluate(suffix => performance.getEntriesByType("resource").filter(entry => new URL(entry.name).pathname.endsWith(suffix)).length, engineSuffix);

  await page.goto(context.url);
  assert.ok(await ready(context), "the initial visit loads the editor");
  assert.ok(await prefetchedEngines() > 0, "a cold visit prefetches the engine in the page");
  assert.ok(await command(context, "draw-zone", zone));
  assert.ok(await hasZone(), "the model contains the new zone");
  await page.waitForFunction(async () => {
    const response = await fetch("/semio-documents", {method: "HEAD"});
    return response.ok && response.status === 200;
  });
  await page.reload();
  assert.ok(await ready(context) && await hasZone(), "an online reload restores the saved zone");
  assert.equal(await prefetchedEngines(), 0, "a warm reload lets the simulation worker read the cached engine without prefetching it in the page");

  const release = await (await page.request.get(`${url}release.json`)).json() as {large: Record<string, string>};
  const engine = Object.entries(release.large).find(([path]) => path.endsWith(engineSuffix));
  assert.ok(engine, "the manifest identifies the engine's cache entry");
  assert.ok(await page.evaluate(async hash => (await caches.open("semio-site-release")).delete(`/semio-release/${hash}`), engine[1]));
  await page.reload();
  assert.ok(await ready(context) && await hasZone(), "an online reload can restore an evicted asset");
  assert.ok(await prefetchedEngines() > 0, "prefetch supplies the missing engine");

  await session.setOffline(true);
  await page.reload({timeout: 30_000});
  assert.ok(await ready(context) && await hasZone(), "an offline reload restores the same model");
  const receipt = await page.evaluate(async () => (await fetch("/semio-documents")).text());
  assert.ok(await command(context, "draw-zone", offlineZone));
  assert.ok(await hasZone(offlineZone.name), "editing stays available without the host");
  await page.waitForFunction(async receipt => await (await fetch("/semio-documents")).text() !== receipt, receipt);
  await page.reload({timeout: 30_000});
  assert.ok(await ready(context) && await hasZone(offlineZone.name), "another offline reload restores the edit");
  assert.deepEqual(context.errors, []);
  console.log("PASS a warm load skips redundant prefetch, an evicted asset is recovered, and an offline edit survives reload");
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}
