import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const releaseModule = join(process.cwd(), "🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/📦️release/🟦️.ts");
const { servePublishedPlay } = await import(releaseModule);
const { openNormRoutePageV1, watchRouteV1 } = await import(join(process.cwd(), "✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🏃️driver/🟦️.ts"));
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const root = await mkdtemp(join(generated, "play-cdn-"));
try {
  await Promise.all(["play", "modules"].map(family => mkdir(join(root, family))));
  const host = "modules.assets.semio-tech.com";
  await Promise.all([
    writeFile(join(root, "play/CNAME"), "play.semio-tech.com"),
    writeFile(join(root, "play/index.html"), "<!doctype html><title>Play release routing</title>"),
    writeFile(join(root, "modules/CNAME"), host),
    writeFile(join(root, "modules/_headers"), "/*\n  Access-Control-Allow-Origin: *\n"),
    writeFile(join(root, "modules/probe.txt"), "held release response"),
  ]);
  const service = servePublishedPlay(root, ["play", "modules"]);
  try {
    const browser = await chromium.launch({ channel: "chrome", headless: true });
    try {
      const page = await openNormRoutePageV1(browser, undefined, {PLAY_E2E_RELEASE_ORIGINS:JSON.stringify(service.origins)});
      const watch = watchRouteV1(page, service.baseURL);
      await page.goto(service.baseURL);
      const response = await page.evaluate(async url => {
        const result = await fetch(url);
        return { status: result.status, text: await result.text() };
      }, `https://${host}/probe.txt?published=1`);
      assert.deepEqual(response, { status: 200, text: "held release response" });
      assert.equal(await page.evaluate(async url => (await fetch(url)).status, `https://${host}/missing.wasm`), 404);
      const missing = "https://media.assets.semio-tech.com/icons/icon.svg";
      assert.equal(await page.evaluate(async url => fetch(url).then(() => false, () => true), missing), true);
      assert.deepEqual([...watch.failedRequests].sort(), [
        `${missing}: net::ERR_FAILED`,
        `https://${host}/missing.wasm: HTTP 404`,
      ]);
      console.log("Chrome read a held module and Play recorded both a mapped 404 and an unmapped asset failure.");
    } finally { await browser.close(); }
  } finally { await service.stop(); }
} finally { await rm(root, { force: true, recursive: true }); }
