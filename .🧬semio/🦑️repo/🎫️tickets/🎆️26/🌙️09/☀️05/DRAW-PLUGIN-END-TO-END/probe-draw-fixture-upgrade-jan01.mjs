/** 🔄️ Exercises a loopback update between two separately pinned local Draw previews. */
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { observePagesUpgradeV1, preflightPagesPinV1 } from "./pages-smoke-pin-dec30.mjs";
import { parseReleaseManifestV1, requireDrawLaunchResponseV1, verifyDrawReleaseDocumentV1, verifyDrawReleaseEntryV1 } from '../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔒️release-pin.mjs';

const [origin, baselineVersion, baselineDigest, updateVersion, updateDigest] = process.argv.slice(2);
const pin = (version, manifestSha256) => preflightPagesPinV1(origin, version, fetch, { manifestSha256, previewUpgradeBaseline: true });
const manifestUrl = new URL("semio-release.json", origin).href;
const initial = await fetch(manifestUrl, { redirect: "error", cache: "no-store" });
assert(initial.ok);
const before = parseReleaseManifestV1(await initial.arrayBuffer(), baselineDigest);
assert.equal(before.kind, "preview");
assert.equal(before.version, baselineVersion);
assert.equal(before.entry, "assets/entry-13fpukA4.js");
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const page = await browser.newPage({ locale: "en", viewport: { width: 1440, height: 900 } });
  page.on("pageerror", error => console.error(error.message));
  const ready = async () => {
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 35000 });
    assert.equal(await page.locator("html").getAttribute("data-semio-os-ready"), "draw");
    await page.locator('[data-surface-role="editor"] canvas').first().waitFor({ state: "visible", timeout: 10000 });
  };
  const [manifestResponse, entryResponse, navigation] = await Promise.all([
    page.waitForResponse(response => response.url() === manifestUrl, { timeout: 35000 }),
    page.waitForResponse(response => response.url() === new URL(before.entry, origin).href, { timeout: 35000 }),
    page.goto(origin, { waitUntil: "domcontentloaded", timeout: 35000 }),
  ]);
  assert.equal(parseReleaseManifestV1(await manifestResponse.body(), baselineDigest).version, baselineVersion);
  await Promise.all([
    verifyDrawReleaseDocumentV1(requireDrawLaunchResponseV1(navigation, manifestUrl), before),
    verifyDrawReleaseEntryV1(entryResponse, origin, before),
  ]);
  await ready();
  await page.waitForFunction(() => navigator.serviceWorker.controller !== null, undefined, { timeout: 20000 });
  console.log("Older preview launched", before.version);
  assert.equal((await page.request.post(new URL("__draw_test_upgrade", origin).href)).status(), 204);
  const next = await pin(updateVersion, updateDigest);
  await page.evaluate(async () => { const registration = await navigator.serviceWorker.ready; await registration.update(); });
  const button = page.getByRole("button", { name: /reload to update/i });
  await button.waitFor({ timeout: 50000 });
  await observePagesUpgradeV1(page, origin, next, () => button.click());
  await ready();
  console.log("Current preview launched through upgrade", next.version);
} finally { await browser.close(); }
