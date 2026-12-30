/** 💾️ Proves a browser-local Grid2D edit survives reload on an exact packed Pages candidate. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import type { Page } from "playwright";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { clickCommandRow, fillStagedArgument, submitStagedVerb } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import site from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🌐️site/🔣️.json" with { type: "json" };
import { currentPublicationBytes } from "./wfc-packed-budget.ts";
import fixture from "./packed-local-reopen.json" with { type: "json" };
import { localReopenProof } from "./packed-local-reopen-proof.ts";

const [folder, pin, browserName = "chromium"] = process.argv.slice(2);
assert.ok(folder, "Pass the published packed WFC directory, its receipt SHA-256, and optionally chromium or webkit");
assert.ok(pin && /^[a-f0-9]{64}$/u.test(pin), "Pass the exact published receipt SHA-256");
assert.ok(browserName === "chromium" || browserName === "webkit", "Expected chromium or webkit");
const root = resolve(folder), workspace = resolve(import.meta.dir, "../../../../../../..");
const receipt = await readFile(join(root, SITE_MANIFEST));
assert.equal(createHash("sha256").update(receipt).digest("hex"), pin, "Candidate receipt differs from pin");
const manifest = JSON.parse(receipt.toString("utf8")) as { version: number; assetReleases?: string[]; files: { path: string; bytes: number; sha256: string }[] };
assert.equal(manifest.version, 1, "Dedicated publication manifest required");
const candidate = await readSitePromotionCandidateV1(root, pin), paths = new Set(candidate.files.map(file => file.path));
for (const path of ["index.html", "404.html", ".nojekyll", ...site.editors.map(editor => editor.variant + "/index.html")]) assert.ok(paths.has(path), `Candidate missing ${path}`);
assert.deepEqual(site.editors.map(editor => editor.variant), ["bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"]);
assert.ok(currentPublicationBytes(manifest) <= site.budgetBytes, "Candidate exceeds the WFC site budget");
ensureRepositoryBrowserPathV1(workspace, process.env);
const { chromium, webkit } = await import("playwright");
const browser = await (browserName === "chromium" ? chromium : webkit).launch({ headless: true });
const { server, origin } = await serveStaticSite(root).catch(async error => { await browser.close(); throw error; });
const timeout = 120000;

async function ready(page: Page) {
  await page.waitForFunction(() => document.querySelector("[data-shell-ready], [data-shell-error], [data-shell-not-found]"), null, { timeout });
  assert.equal(await page.locator("[data-shell-error], [data-shell-not-found]").count(), 0, "Shell must not fail");
  assert.ok(await page.locator("[data-shell-ready]").count(), "Shell must be ready");
  assert.equal(await page.locator("#semio-site").evaluate(node => JSON.parse(node.textContent ?? "{}").current), "grid2d");
  try { await page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout }); } catch (error) { console.log(JSON.stringify({ stage: "save-state-timeout", states: await page.locator('[data-semio-save-state]').evaluateAll(nodes => nodes.map(n => ({ state: n.getAttribute('data-semio-save-state'), text: n.textContent, html: n.outerHTML }))), text: (await page.locator('body').innerText()).slice(0, 8000) })); throw error; }
}

async function closePanels(page: Page) {
  const ids = await page.locator('[data-slot="panel"]:visible').evaluateAll(nodes => nodes.map(node => node.id.replace(/^framework\.panelTab\./u, "")));
  for (const id of ids) {
    const target = page.locator('[data-slot="panel-tab-button"]').all();
    for (const button of await target) if (await button.getAttribute("id") === id && await button.isVisible()) { await button.click(); break; }
  }
}

async function command(page: Page, id: string, args: Record<string, string>) {
  await closePanels(page);
  assert.equal(await clickCommandRow(page, id), "ok", `Open ${id}`);
  for (const [key, value] of Object.entries(args)) assert.equal(await fillStagedArgument(page, key, value, "__unused__"), `${key}=${value}`, `Set ${id}.${key}`);
}
async function submit(page: Page, id: string) { assert.equal(await submitStagedVerb(page, id), "ok", `Submit ${id}`); }
async function snapshot(page: Page): Promise<{ tiles: { id: string }[]; [key: string]: unknown }> {
  await command(page, "exportMedia", { format: "json" });
  const download = page.waitForEvent("download", { timeout });
  await submit(page, "exportMedia");
  const stream = await (await download).createReadStream();
  assert.ok(stream, "JSON export must produce a stream");
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const value = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  assert.ok(Array.isArray(value.tiles), "Grid2D export must contain tiles");
  return value;
}
async function waitSnapshot(page: Page, accepts: (value: Awaited<ReturnType<typeof snapshot>>) => boolean) {
  const deadline = Date.now() + 60000;
  do {
    const value = await snapshot(page);
    if (accepts(value)) return value;
    await page.waitForTimeout(1000);
  } while (Date.now() < deadline);
  throw new Error("Timed out waiting for the authored Grid2D snapshot");
}

try {
  const context = await browser.newContext({ locale: "en", acceptDownloads: true });
  context.setDefaultTimeout(timeout);
  context.setDefaultNavigationTimeout(timeout);
  try {
    const page = await context.newPage(), errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const address = new URL("/grid2d/", origin).href;
    console.log(JSON.stringify({ browser: browserName, stage: "opening", candidate: pin }));
    assert.equal((await page.goto(address))?.status(), 200);
    await ready(page);
    console.log(JSON.stringify({ browser: browserName, stage: "browser-document-ready" }));
    const before = await snapshot(page);
    assert.equal(before.tiles.filter(tile => tile.id === fixture.tileId).length, 0, "Probe tile must be new");
    await command(page, "create-tile", { id: fixture.tileId, weight: fixture.weight });
    await submit(page, "create-tile");
    const edited = await waitSnapshot(page, value => value.tiles.filter(tile => tile.id === fixture.tileId).length === 1);
    await page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout });
    console.log(JSON.stringify({ browser: browserName, stage: "saved-reloading" }));
    assert.equal((await page.reload({ waitUntil: "domcontentloaded" }))?.status(), 200);
    assert.equal(page.url(), address, "Reload must use the same unmodified route");
    await ready(page);
    const reopened = await waitSnapshot(page, value => localReopenProof(before, edited, value, fixture.tileId));
    assert.ok(localReopenProof(before, edited, reopened, fixture.tileId), "The complete edited snapshot must survive browser-local reopen");
    const file = {
      name: "browser-local-reopen-original.json",
      mimeType: "application/json",
      buffer: Buffer.from(JSON.stringify(before)),
    };
    const [chooser] = await Promise.all([
      page.waitForEvent("filechooser", { timeout: 15000 }),
      command(page, "loadMediaRequest", {}),
    ]);
    await chooser.setFiles(file);
    await waitSnapshot(page, value => isDeepStrictEqual(value, before));
    await page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout });
    console.log(JSON.stringify({ browser: browserName, stage: "imported-reloading" }));
    assert.equal((await page.reload({ waitUntil: "domcontentloaded" }))?.status(), 200);
    assert.equal(page.url(), address, "Imported document must reopen on its original route");
    await ready(page);
    const imported = await waitSnapshot(page, value => isDeepStrictEqual(value, before));
    assert.deepEqual(imported, before, "The complete imported snapshot must survive browser-local reopen");
    assert.deepEqual(errors, [], "No uncaught page errors");
    console.log(JSON.stringify({ browser: browserName, candidate: pin, route: "/grid2d/", tile: fixture.tileId, result: "browser-local-reopen-passed", importReopen: true }));
  } finally { await context.close(); }
} finally {
  await browser.close();
  server.closeAllConnections();
  await new Promise<void>(done => server.close(() => done()));
}
