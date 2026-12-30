/** 💾️ Proves each packed WFC editor reopens its complete browser-local document. */
import assert from "node:assert/strict";
import { packedReceiptDigestV1, servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import type { Page } from "playwright";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";
import { SITE_MANIFEST } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { clickCommandRow, clickUncovered, fillStagedArgument, submitStagedVerb, unfoldActionsRail } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts";
import cases from "./wfc-browser-cases.json" with { type: "json" };
import { packedPersistenceProof } from "./wfc-packed-persistence-proof.ts";

type Snapshot = Record<string, unknown> & { schema: string; seed: number };
const [folder, pin, engine = "chromium", locale = "en"] = process.argv.slice(2);
assert.ok(folder && pin && /^[a-f0-9]{64}$/u.test(pin), "Pass a candidate directory and exact receipt SHA-256");
assert.ok(engine === "chromium" || engine === "webkit", "Expected chromium or webkit");
assert.ok(locale === "en" || locale === "de", "Expected en or de");
const root = resolve(folder), workspace = resolve(import.meta.dir, "../../../../../../.."), output = join(import.meta.dir, "🗑️generated", "all-local-reopen");
const receipt = await readFile(join(root, SITE_MANIFEST));
packedReceiptDigestV1(receipt, pin);
const candidate = JSON.parse(receipt.toString("utf8")) as { files: { path: string }[] };
assert.deepEqual(cases.variants.map(row => row.variant), ["bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"]);
for (const row of cases.variants) assert.ok(candidate.files.some(file => file.path === row.variant + "/index.html"), "Candidate lacks " + row.variant);
await mkdir(output, { recursive: true });
ensureRepositoryBrowserPathV1(workspace, process.env);
const { chromium, webkit } = await import("playwright");
const browser = await (engine === "chromium" ? chromium : webkit).launch({ headless: true });
const hosted = await servePackedSiteV1(root, pin).catch(async error => { await browser.close(); throw error; });
const { origin } = hosted;
const timeout = 120000;
let cancelled = false;
const interrupt = () => { cancelled = true; void browser.close(); };
process.once("SIGINT", interrupt); process.once("SIGTERM", interrupt);

async function ready(page: Page, variant: string) {
  await page.waitForFunction(() => document.querySelector("[data-shell-ready], [data-shell-error], [data-shell-not-found]"), null, { timeout });
  assert.equal(await page.locator("[data-shell-error], [data-shell-not-found]").count(), 0, "Shell must not fail");
  assert.equal(await page.locator("#semio-site").evaluate(node => JSON.parse(node.textContent ?? "{}").current), variant);
  await page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout });
}
async function closePanels(page: Page) {
  const ids = await page.locator('[data-slot="panel"]:visible').evaluateAll(nodes => nodes.map(node => node.id.replace(/^framework\.panelTab\./u, "")));
  for (const id of ids) for (const button of await page.locator('[data-slot="panel-tab-button"]').all()) if (await button.getAttribute("id") === id && await button.isVisible()) { await button.click(); break; }
}
async function activate(page: Page, window: string) {
  const selector = '[data-slot="mode-dock-tab"][data-window-id^="' + window + '"]';
  const active = page.locator(selector + '[data-active="true"]').first();
  if (!(await active.count())) assert.equal(await clickUncovered(page, selector + ' [role="tab"]'), "ok", "Activate " + window);
  await active.waitFor({ state: "visible", timeout });
}
async function open(page: Page, id: string) {
  const result = await clickCommandRow(page, id);
  if (result === "absent") { await closePanels(page); await unfoldActionsRail(page); return clickUncovered(page, '[data-slot="window-action-pane"] [id="action.' + id + '"]'); }
  return result;
}
async function stage(page: Page, key: string, value: string) {
  const slider = page.locator('[id$=".arg.' + key + '"][role="slider"]:visible, [id$=".arg.' + key + '"] [role="slider"]:visible').first();
  if (!(await slider.count())) return fillStagedArgument(page, key, value, "__unused_live_id__");
  await slider.focus();
  let current = Number(await slider.getAttribute("aria-valuenow"));
  for (let turn = 0; turn < 512 && current !== Number(value); turn++) { await slider.press(current < Number(value) ? "ArrowRight" : "ArrowLeft"); const next = Number(await slider.getAttribute("aria-valuenow")); if (current === next) break; current = next; }
  return key + "=" + current;
}
async function command(page: Page, id: string, args: Record<string, string>) {
  await closePanels(page); assert.equal(await open(page, id), "ok", "Open " + id);
  for (const [key, value] of Object.entries(args)) assert.equal(await stage(page, key, value), key + "=" + value, "Set " + id + "." + key);
}
async function selectJson(page: Page) {
  const select = page.locator('select[id$=".arg.format"]:visible, select[id$=".arg.format.input"]:visible, select[id$="format"]:visible, select[name="format"]:visible').first();
  if (await select.count()) { await select.selectOption("json"); return; }
  const combo = page.locator('[role="combobox"][id$=".arg.format"]:visible, [role="combobox"][id$=".arg.format.input"]:visible, [role="combobox"][id="format"]:visible, [role="combobox"][id$=".format"]:visible').first();
  await combo.waitFor({ state: "visible", timeout }); await combo.click();
  const option = page.locator('[role="option"][data-value="json"]:visible').first();
  if (await option.count()) await option.click(); else await page.getByRole("option", { name: /^json$/i }).first().click({ timeout });
}
async function snapshot(page: Page, variant: string): Promise<Snapshot> {
  await closePanels(page); assert.equal(await open(page, "exportMedia"), "ok", "Open JSON export"); await selectJson(page);
  const download = page.waitForEvent("download", { timeout });
  assert.equal(await submitStagedVerb(page, "exportMedia"), "ok", "Submit JSON export");
  const stream = await (await download).createReadStream(); assert.ok(stream, "JSON export stream missing");
  const chunks: Buffer[] = []; for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const value = JSON.parse(Buffer.concat(chunks).toString("utf8"));
  assert.equal(value.schema, "s.wfc." + variant, "Wrong document schema");
  assert.ok(Number.isSafeInteger(value.seed), "Export must contain an integer seed");
  return value;
}
async function waitSnapshot(page: Page, variant: string, accepts: (value: Snapshot) => boolean): Promise<Snapshot> {
  const end = Date.now() + 60000;
  do { const value = await snapshot(page, variant); if (accepts(value)) return value; await page.waitForTimeout(1000); } while (Date.now() < end);
  throw new Error("Timed out waiting for authored snapshot of " + variant);
}

try {
  for (const row of cases.variants) {
    if (cancelled) { process.exitCode = 1; break; }
    const context = await browser.newContext({ locale, acceptDownloads: true, viewport: { width: 1280, height: 800 } });
    context.setDefaultTimeout(timeout); context.setDefaultNavigationTimeout(timeout);
    const errors: string[] = [];
    try {
      const page = await context.newPage();
      page.on("pageerror", error => errors.push(error.message));
      page.on("requestfailed", request => { if (!request.failure()?.errorText.includes("ERR_ABORTED")) errors.push("request " + request.url() + ": " + request.failure()?.errorText); });
      page.on("response", response => { if (response.status() >= 400) errors.push("HTTP " + response.status() + ": " + response.url()); });
      const address = new URL("/" + row.variant + "/", origin).href;
      console.log(JSON.stringify({ engine, locale, variant: row.variant, stage: "opening", candidate: pin }));
      assert.equal((await page.goto(address))?.status(), 200); await ready(page, row.variant);
      await activate(page, row.authorWindow);
      const before = await snapshot(page, row.variant);
      const form = row.forms.find(form => "seed" in form.args); assert.ok(form, "Existing journey seed form missing");
      const preferred = Number(form.args.seed); assert.ok(Number.isSafeInteger(preferred), "Journey seed must be an integer");
      const seed = before.seed === preferred ? preferred + 1 : preferred;
      await closePanels(page); await activate(page, row.authorWindow); await command(page, form.action, { seed: String(seed) });
      assert.equal(await submitStagedVerb(page, form.action), "ok", "Submit seed change");
      const edited = await waitSnapshot(page, row.variant, value => value.seed === seed);
      await page.locator('[data-semio-save-state="saved"]').waitFor({ state: "visible", timeout });
      console.log(JSON.stringify({ engine, locale, variant: row.variant, stage: "saved-reloading" }));
      assert.equal((await page.reload({ waitUntil: "domcontentloaded" }))?.status(), 200); assert.equal(page.url(), address);
      await ready(page, row.variant); await activate(page, row.authorWindow);
      const reopened = await waitSnapshot(page, row.variant, value => isDeepStrictEqual(value, edited));
      assert.ok(packedPersistenceProof(row.variant, before, edited, reopened, seed), "Complete authored document must survive reopen");
      assert.deepEqual(errors, [], "No uncaught browser or resource errors");
      const result = { candidate: pin, engine, locale, variant: row.variant, seed, exactSnapshot: true, result: "browser-local-reopen-passed" };
      await writeFile(join(output, engine + "-" + locale + "-" + row.variant + ".json"), JSON.stringify({ result, before, edited, reopened }, null, 2));
      console.log(JSON.stringify(result));
    } catch (error) { console.error(row.variant, error); process.exitCode = 1; } finally { await context.close(); }
  }
} finally { process.off("SIGINT", interrupt); process.off("SIGTERM", interrupt); try { await browser.close(); } finally { await hosted.close(); } }
