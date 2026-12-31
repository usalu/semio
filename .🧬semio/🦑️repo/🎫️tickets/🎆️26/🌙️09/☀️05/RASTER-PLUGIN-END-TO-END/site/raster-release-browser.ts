import assert from "node:assert/strict";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit, type Browser, type BrowserContext, type Page } from "playwright";
import { traceRasterReopenV1 } from "./raster-reopen-timeline.ts";
import { createRasterLargeTimingV1 } from "./raster-r12-phases.ts";
import sharp from "sharp";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { browserArgs, readDownload } from "../🔬️raster-check-driver.ts";
import { verifyRasterContrast } from "../release-contrast-preview-workflow.ts";
import { launchRasterFirefox } from "./raster-firefox-launch.ts";
import { verifyRasterArchive } from "./raster-archive-gate.ts";
import { verifyRasterFileDropPage } from "./raster-file-drop-gate.ts";
import { verifyRasterLocalCatalog } from "./raster-local-catalog-gate.ts";
import { verifyRasterBitmapExports } from "./raster-bitmap-export-gate.ts";
import { verifyRasterDocumentExports } from "./raster-document-export-gate.ts";
import { verifyRasterDrawing } from "./raster-drawing-gate.ts";
import { verifyDocumentRoundTrip, verifyFormats, verifyImportNotice, verifyMarqueeClick, verifyNewDocument, verifyNewAfterStorageRefusal, verifyRasterConnectionInterruption, verifyReloadKeepsSaving, verifyThemeAndLayout, verifyImportSize } from "./raster-followup-gate.ts";
import { verifyRasterOpacity } from "./raster-opacity-gate.ts";
import { verifyRasterLayerDelete, verifyRasterSelection } from "./raster-selection-gate.ts";
import { verifyRasterWebpImport } from "./raster-webp-gate.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { verifyFortyLayers, verifyPendingPicture, verifySpacePan } from "./raster-relink-gate.ts";
import { verifyRasterContentToolsPage } from "./raster-content-tools-gate.ts";
import { parseRasterBrowserArgs } from "./raster-browser-cli.ts";
import { patternImage } from "./raster-pattern-fixture.ts";
import { waitForDocumentOpening, waitForNewRasterDocumentV1 } from "./raster-opening-gate.ts";
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";
import { assertRasterCloseHealthV1 } from "./raster-close-health.ts";

/** ⏱️ A proof over an unoptimised core starts slowly; only its time limits stretch. */
const bootLimit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const chromiumHeap = process.env.RASTER_CHROMIUM_HEAP_MIB;
if (chromiumHeap !== undefined) assert.match(chromiumHeap, /^[1-9][0-9]{2,3}$/u, "RASTER_CHROMIUM_HEAP_MIB must be a positive heap size in MiB");
const chromiumHeapArgs = chromiumHeap === undefined ? [] : [`--js-flags=--max-old-space-size=${chromiumHeap} --max-semi-space-size=8`];
const chromiumOptions = process.env.RASTER_STOCK_CHROME === "1"
  ? { channel: "chrome", headless: true, args: chromiumHeapArgs }
  : { headless: true, args: [...browserArgs, ...chromiumHeapArgs] };
const composite = '[data-surface-id$=":raster-composite"]';
const navigator = '[data-view-mode="navigator"][data-layers-json]';
let pngExportAttempt = 0;

/** 🖼️ Reads an editor export using an independent PNG decoder. */
export async function exportPixels(page: Page, touchMenu?: Readonly<{ open(): Promise<void>; name: string }>) {
  const attempt = ++pngExportAttempt;
  let phase = "prepare";
  await page.evaluate("window.__h.out.length = 0; window.__h.nativeDownload = true");
  if (process.env.RASTER_PNG_TRACE === "1") await page.evaluate(() => {
    const h = (window as any).__h;
    if (h.pngNoticeTrace) return;
    h.pngNoticeTrace = [];
    new MutationObserver(() => {
      for (const node of document.querySelectorAll("[data-notice-code]")) {
        const row = { code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 160) };
        if (row.text && !h.pngNoticeTrace.some((item: any) => item.code === row.code && item.text === row.text)) h.pngNoticeTrace.push(row);
      }
      h.pngNoticeTrace = h.pngNoticeTrace.slice(-12);
    }).observe(document.body, { childList: true, subtree: true, characterData: true });
  });
  const pending = page.waitForEvent("download", { timeout: bootLimit });
  const control = PNG_EXPORT_EXECUTE_SELECTOR;
  const trigger = async () => {
    phase = "file menu";
    if (touchMenu) await touchMenu.open();
    else {
      const fileMenu = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
      if (await fileMenu.getAttribute("aria-expanded") !== "true") await fileMenu.click({ timeout: bootLimit });
    }
    const command = page.getByRole("menu").getByRole("menuitem", { name: touchMenu?.name ?? /\bExport PNG\b/u }).first();
    if (touchMenu) await command.tap({ timeout: bootLimit });
    else await command.click({ timeout: bootLimit });
    phase = "waiting for enabled Execute or download";
    const execute = page.locator(control).filter({ visible: true }).first();
    const staged = await Promise.race([pending.then(() => false), execute.waitFor({ timeout: bootLimit }).then(() => true)]);
    if (staged) {
      phase = "executing export";
      if (touchMenu) await execute.tap({ timeout: bootLimit });
      else await execute.click({ timeout: bootLimit });
      phase = "waiting for download";
    }
  };
  try {
    const [download] = await Promise.all([pending, trigger()]);
    phase = "reading download";
    assert.match(download.suggestedFilename(), /[.]png$/iu);
    const bytes = await readDownload(download);
    await download.delete();
    const image = sharp(bytes);
    assert.equal((await image.metadata()).format, "png");
    return await image.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  } catch (error) {
    const status = await page.evaluate(selector => ({
      buttons: [...document.querySelectorAll(selector)].map(button => ({ id: button.id, disabled: button.getAttribute("aria-disabled") })),
      notices: [...document.querySelectorAll("[data-notice-code]")].map(node => node.getAttribute("data-notice-code")),
      saves: [...document.querySelectorAll("[data-semio-save-state]")].map(node => node.getAttribute("data-semio-save-state")),
    }), control).catch(() => undefined);
    console.log("PNG completion diagnostic", status);
    if (process.env.RASTER_PNG_TRACE === "1") console.log("PNG trace", JSON.stringify({ attempt, phase, state: await page.evaluate(() => ({
      controls: [...document.querySelectorAll('button[id*=".exportpng-" i][id$="-execute" i]')].map(button => ({ id: button.id, disabled: (button as HTMLButtonElement).disabled, ariaDisabled: button.getAttribute("aria-disabled"), title: button.getAttribute("title"), description: button.getAttribute("aria-description"), visible: button.getClientRects().length > 0 })),
      covers: [...document.querySelectorAll("[data-semio-document-switch]")].map(node => ({ visible: node.getClientRects().length > 0, text: node.textContent?.trim().slice(0, 200) })),
      notices: [...document.querySelectorAll('[data-notice-code],[role="alert"],[role="status"]')].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 160) })).filter(row => row.text).slice(-12),
      recentNotices: (window as any).__h?.pngNoticeTrace,
      log: (window as any).__h?.log?.slice(-10),
    })).catch(() => undefined) }));
    throw error;
  } finally {
    await page.evaluate("window.__h.nativeDownload = false").catch(() => undefined);
  }
}

/** 🧰️ Waits for the mounted application after an initial load or reopen. */
async function prepare(page: Page): Promise<void> {
  const finished = await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { polling: 250, timeout: bootLimit });
  await finished.dispose();
  assert.deepEqual(await page.locator("[data-semio-os-error]").allTextContents(), [], "Raster shell reported a startup error");
  await dismissIntroduction(page);
}

/** 🧮️ Waits for the mounted composite to publish the requested layer count. */
function waitForLayerCount(page: Page, count: number, timeout = bootLimit) {
  return page.waitForFunction(([selector, expected]) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "null")?.length === expected, [composite, count] as const, { polling: 250, timeout });
}

/** 🧩️ Starts each scenario on a blank canvas with one pixel layer, added from the empty image's own button by keyboard. */
export async function emptyExample(page: Page): Promise<void> {
  if (await page.evaluate((selector) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").length, composite)) {
    assert.equal(await page.evaluate('window.__h.menu("File", "New")'), "ok", "New");
    await waitForNewRasterDocumentV1(page, "en-US", bootLimit);
  } else {
    await (await waitForLayerCount(page, 0)).dispose();
    await waitForDocumentOpening(page, bootLimit);
  }
  const add = page.getByRole("button", { name: "Add pixel layer", exact: true }).filter({ visible: true }).first();
  await add.focus();
  const ownedFocus = await add.evaluate(button => button === document.activeElement);
  await add.press("Enter");
  await (await waitForLayerCount(page, 1).catch(async (error: unknown) => {
    const status = await page.evaluate(() => ({
      active: document.activeElement?.outerHTML.slice(0, 250),
      covers: [...document.querySelectorAll("[data-semio-document-switch],[inert]")].filter(node => node.getClientRects().length > 0).map(node => node.getAttribute("class")?.slice(0, 120)),
      notices: [...document.querySelectorAll("[data-notice-code]")].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 160) })),
    })).catch(() => undefined);
    console.log("Add pixel layer after opening", { ownedFocus, status });
    throw error;
  })).dispose();
}

/** 🪞️ Opens one inspector tab without toggling it when already open. */
async function inspection(page: Page, tab: "Inspection" | "Arrange" | "Filters" = "Inspection"): Promise<void> {
  const inspector = page.getByRole("button", { name: tab, exact: true }).filter({ visible: true }).first();
  if (await inspector.getAttribute("aria-pressed") !== "true") await inspector.click();
}

/** 🧾️ Reads the current compositor image identities so only an adopted new layer can settle import. */
async function imageKeys(page: Page): Promise<string[]> {
  const layers = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
  return layers.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
}

/** 📎️ Checks that the requested editor command was available and dispatched, and runs the form it opened: a form left open by an earlier command is not run again. */
async function menu(page: Page, group: string, label: string): Promise<void> {
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  const open = async () => await execute.count() ? await execute.getAttribute("id") : null;
  const before = await open();
  const answer = await page.evaluate(`window.__h.menu(${JSON.stringify(group)},${JSON.stringify(label)})`);
  assert.equal(answer, "ok", label);
  for (let waited = 0; waited < 3000; waited += 100) {
    const shown = await open();
    if (shown !== null && shown !== before) return execute.and(page.locator(':not([aria-disabled="true"])')).click({ timeout: bootLimit });
    await page.waitForTimeout(100);
  }
}

/** 🧰️ Waits for the renderer to adopt a different imported layer before exporting. */
export async function waitForImport(page: Page, existing: string[], selector = composite): Promise<void> {
  const witness = await page.waitForFunction(({ selector, prior }) => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
    return layers.some(row => row.imageKey && !prior.includes(row.imageKey));
  }, { selector, prior: existing }, { polling: 250, timeout: bootLimit }).catch(async (error: unknown) => {
    console.log("No new picture appeared: " + await page.evaluate((target) => JSON.stringify({ layers: document.querySelector(target)?.getAttribute("data-layers-json")?.slice(0, 600), notices: [...document.querySelectorAll("[role=alert],[role=status],[data-notice-code]")].map((node) => node.textContent?.trim().slice(0, 160)).filter(Boolean), focus: document.activeElement?.outerHTML.slice(0, 200) }), selector));
    throw error;
  });
  await witness.dispose();
}

/** 🗂️ Waits for the renderer to expose the flattened or merged image layer. */
async function waitForSingleImage(page: Page): Promise<void> {
  const witness = await page.waitForFunction(selector => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
    return layers.filter(layer => layer.imageKey).length === 1;
  }, composite, { polling: 250, timeout: bootLimit });
  await witness.dispose();
}

/** 🔽️ Merges the selected new pixel layer using the Inspection control. */
async function mergeDown(page: Page): Promise<void> {
  await inspection(page, "Arrange");
  await page.getByText("Merge Down", { exact: true }).filter({ visible: true }).first().click({ timeout: bootLimit });
}

/** 💾️ Waits for the static host to commit a document revision after the edit. */
async function savedAfter(page: Page, revision: number): Promise<number> {
  const read = () => page.evaluate(async (previous) => {
    const name = "semio-static-store";
    if (!(await indexedDB.databases()).some((database) => database.name === name)) return previous < 0 ? { newest: 0 } : false;
    return new Promise<{ newest: number } | false>((done, fail) => {
      const request = indexedDB.open(name);
      request.onerror = () => fail(request.error);
      request.onsuccess = () => {
        const database = request.result;
        if (!database.objectStoreNames.contains("documents")) {
          database.close();
          done(previous < 0 ? { newest: 0 } : false);
          return;
        }
        const rows = database.transaction("documents").objectStore("documents").openCursor();
        let newest = 0;
        rows.onerror = () => { database.close(); fail(rows.error); };
        rows.onsuccess = () => {
          const row = rows.result;
          if (row) {
            newest = Math.max(newest, Number(row.value.revision) || 0);
            row.continue();
          } else {
            database.close();
            done(newest > previous ? { newest } : false);
          }
        };
      };
    });
  }, revision);
  const deadline = Date.now() + bootLimit;
  for (let found = await read(); ; found = await read()) {
    if (found) return (found as { newest: number }).newest;
    assert.ok(Date.now() < deadline, `No revision newer than ${revision} was saved`);
    await page.waitForTimeout(500);
  }
}

/** 🧯️ Holds a known file read so cancellation is observable even on fast machines. */
async function verifyImportCancellation(page: Page): Promise<void> {
  const filename = "held-import.jpeg";
  const before = await page.locator(composite).first().getAttribute("data-layers-json");
  assert.equal(await page.evaluate('window.__h.menu("File", "Open Tasks")'), "ok");
  await page.locator("[data-semio-task-manager-window]").waitFor({ state: "visible", timeout: bootLimit });
  const queued = await page.evaluate(`(async () => {
    const blob = await window.__h.pattern(1600, 1200).convertToBlob({ type: "image/jpeg", quality: 0.92 });
    const slice = Blob.prototype.slice;
    const readFile = FileReader.prototype.readAsArrayBuffer;
    const delayed = new WeakSet();
    const readers = new Map();
    let release;
    const gate = new Promise((resolve) => { release = resolve; });
    window.__h.resumeHeldRead = () => {
      Blob.prototype.slice = slice;
      FileReader.prototype.readAsArrayBuffer = readFile;
      release();
      for (const [reader, part] of readers) if (reader.onload) readFile.call(reader, part);
    };
    FileReader.prototype.readAsArrayBuffer = function (part) {
      if (!delayed.has(part)) return readFile.call(this, part);
      readers.set(this, part);
      window.__h.importReadHeld = true;
    };
    Blob.prototype.slice = function (start, end, type) {
      const part = slice.call(this, start, end, type);
      if (this.name === "held-import.jpeg" && start > 0) {
        delayed.add(part);
        const read = part.arrayBuffer.bind(part);
        part.arrayBuffer = async () => {
          window.__h.importReadHeld = true;
          await gate;
          return read();
        };
      }
      return part;
    };
    const picked = await window.__h.pick("Import Image");
    return picked === "ok" ? window.__h.give(blob, ${JSON.stringify(filename)}) : picked;
  })()`);
  assert.match(String(queued), /^fed held-import.jpeg /u);
  const row = page.locator('[data-semio-task-manager-lane="documentTransfer"]').filter({ hasText: filename });
  try {
    const held = await page.waitForFunction("window.__h.importReadHeld === true", undefined, { timeout: bootLimit });
    await held.dispose();
    await row.locator("[data-semio-task-manager-cancel]").click();
  } finally {
    await page.evaluate("window.__h.resumeHeldRead()");
  }
  await row.waitFor({ state: "detached", timeout: bootLimit });
  assert.equal(await page.locator(composite).first().getAttribute("data-layers-json"), before, "Cancelled import must leave the layer list unchanged");
  const imported = await page.evaluate('window.__h.importImage(64, 48, "image/png")');
  assert.match(String(imported), /^fed p64x48.png /u);
  const layers = JSON.parse(before ?? "[]") as { imageKey?: string }[];
  const existing = layers.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
  await waitForImport(page, existing);
  await waitForImport(page, existing, navigator);
  const result = await exportPixels(page);
  assert.equal(result.info.width, 512);
  assert.equal(result.info.height, 512);
  const exact = Buffer.alloc(result.info.width * result.info.height * 4);
  const left = (result.info.width - 64) / 2, top = (result.info.height - 48) / 2;
  for (let y = 0; y < 48; y++) {
    for (let x = 0; x < 64; x++) {
      const at = ((top + y) * result.info.width + left + x) * 4;
      exact[at] = (x * 7 + y * 3) & 255;
      exact[at + 1] = (x ^ y) & 255;
      exact[at + 2] = ((x * y) >> 4) & 255;
      exact[at + 3] = 255;
    }
  }
  assert.ok(result.data.equals(exact), "The import after cancellation must preserve every pixel");
  console.log("Passed cancellation of an admitted import and pixel-exact import in the same session.");
}

/** 🎛️ Adds a neutral adjustment through the command controls and verifies preview and history. */
async function verifyAdjustment(page: Page): Promise<void> {
  assert.equal(await page.evaluate('window.__h.menu("Actions", "Add Layer")'), "ok");
  const kind = page.getByRole("combobox", { name: "Layer Kind", exact: true }).filter({ visible: true }).first();
  await kind.waitFor({ timeout: bootLimit });
  if (await kind.evaluate(control => control.tagName === "SELECT")) await kind.selectOption({ label: "Brightness/Contrast" });
  else {
    await kind.press("ArrowDown");
    await page.getByRole("option", { name: "Brightness/Contrast", exact: true }).filter({ visible: true }).first().click();
  }
  await page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first().click();
  await inspection(page);
  await verifyRasterContrast(page);
  console.log("Passed live contrast preview, Sharp channel comparison and pixel-exact undo.");
}

/** 🌫️ Repeats the 700-pixel blur that previously trapped and checks its persisted undo and redo. */
async function verifyBlur(page: Page): Promise<void> {
  await emptyExample(page);
  const baseline = await savedAfter(page, -1);
  assert.match(String(await page.evaluate('window.__h.importImage(700, 700, "image/png")')), /^fed p700x700\.png /u);
  await waitForImport(page, []);
  const revision = await savedAfter(page, baseline);
  const before = await exportPixels(page);
  const source = await imageKeys(page);
  await inspection(page, "Filters");
  const filter = page.locator('[id$=".filter-kind.input"]:visible').first();
  await filter.waitFor();
  if (await filter.evaluate(control => control.tagName === "SELECT")) await filter.selectOption("blur");
  else {
    await filter.press("ArrowDown");
    await page.getByRole("option", { name: "Blur", exact: true }).filter({ visible: true }).first().click();
  }
  const amount = page.locator('input[id$=".filter-amount.input"]:visible').first();
  await amount.fill("5");
  await amount.press("Tab");
  const apply = page.getByText("Apply Filter", { exact: true }).filter({ visible: true }).first();
  await apply.locator("xpath=ancestor-or-self::*[self::button or @role='button' or @role='treeitem'][1]").press("Enter");
  const filteredRevision = await savedAfter(page, revision);
  await waitForImport(page, source);
  const after = await exportPixels(page);
  assert.deepEqual(after.info, before.info);
  assert.ok(!after.data.equals(before.data), "Blur must change the imported image");
  const blurred = await imageKeys(page);
  await menu(page, "Edit", "Undo");
  const afterUndo = await savedAfter(page, filteredRevision);
  await waitForImport(page, blurred);
  assert.ok((await exportPixels(page)).data.equals(before.data), "Undo must restore the exact pre-blur image");
  await menu(page, "Edit", "Redo");
  await savedAfter(page, afterUndo);
  await waitForImport(page, source);
  assert.ok((await exportPixels(page)).data.equals(after.data), "Redo must restore the exact blurred image");
  await page.reload();
  await prepare(page);
  await waitForImport(page, source);
  assert.ok((await exportPixels(page)).data.equals(after.data), "Reload must reopen the blurred document");
  console.log("Passed radius-five blur, exact undo and redo, and reopened pixels.");
}

/** 📷️ Checks that rejecting an oversized photograph leaves the editor ready for the next import. */
async function verifyImageExtent(page: Page): Promise<void> {
  await emptyExample(page);
  const baseline = await savedAfter(page, -1);
  const initial = await imageKeys(page);
  const delivered = await page.evaluate(`(async () => {
    const canvas = new OffscreenCanvas(6000, 4000);
    const drawing = canvas.getContext("2d");
    drawing.fillStyle = "#24698a";
    drawing.fillRect(0, 0, canvas.width, canvas.height);
    const photo = await canvas.convertToBlob({ type: "image/jpeg" });
    const picked = await window.__h.pick("Import Image");
    return picked === "ok" ? window.__h.give(photo, "over-pixel-limit.jpeg") : picked;
  })()`);
  assert.match(String(delivered), /^fed over-pixel-limit\.jpeg /u);
  const notice = page.locator('[data-notice-code="shell.documentTransfer.picture-too-large"]').first();
  await notice.waitFor({ state: "visible", timeout: bootLimit });
  const told = String(await notice.textContent());
  assert.match(told, /6,000 × 4,000 pixels/u, "The refusal names the photo's size");
  const limit = Number(/at most ([0-9,]+) pixels/u.exec(told)?.[1]?.replaceAll(",", ""));
  const offered = /Import at ([0-9,]+) × ([0-9,]+)/u.exec(told)!.slice(1).map((value) => Number(value.replaceAll(",", "")));
  assert.ok(offered[0]! * offered[1]! <= limit, "The offered copy fits the stated limit");
  assert.deepEqual(await imageKeys(page), initial, "A rejected photo must not change the document");
  await notice.getByRole("button", { name: /^Import at/u }).click();
  await waitForImport(page, initial);
  const size = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]").at(-1);
  assert.deepEqual([size.width, size.height], offered, "The offered copy arrives at the offered size");
  const revision = await savedAfter(page, baseline);
  const arrived = await exportPixels(page);
  await menu(page, "Actions", "Flatten Image");
  await waitForSingleImage(page);
  await savedAfter(page, revision);
  const edited = await exportPixels(page);
  assert.ok(edited.data.equals(arrived.data), "The scaled photo must survive an edit unchanged");
  const key = await imageKeys(page);
  await page.reload({ waitUntil: "commit", timeout: bootLimit });
  await prepare(page);
  await waitForSingleImage(page);
  assert.deepEqual(await imageKeys(page), key, "Reload must reopen the edited scaled photo");
  assert.ok((await exportPixels(page)).data.equals(edited.data), "Reload must keep the scaled photo's pixels");
  const health = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
  assert.equal(health.stopped, false);
  assert.deepEqual(health.log.filter(line => /trap|panic|stall|uncaught|unhandled/iu.test(line)), []);
  console.log("Passed the visible limit refusal and a successful import immediately afterward.");
}

/** 🔢️ Waits until the composite shows exactly this many pictures. */
async function waitForLayers(page: Page, count: number): Promise<void> {
  const deadline = Date.now() + bootLimit;
  while ((await imageKeys(page)).length !== count) {
    assert.ok(Date.now() < deadline, `Expected ${count} pictures`);
    await page.waitForTimeout(250);
  }
}

/** 🇩🇪️ The same refusal and offer on a German page, on the empty start document. */
async function verifyGermanPictureOffer(page: Page): Promise<void> {
  await page.locator(composite).first().locator("canvas").first().waitFor({ state: "visible", timeout: bootLimit });
  await page.waitForTimeout(3000);
  const picks = () => page.evaluate("window.__h.picks.length") as Promise<number>;
  const before = await picks();
  await page.getByRole("menubar").getByRole("menuitem", { name: "Datei", exact: true }).click();
  await page.getByRole("menu").getByRole("menuitem", { name: /Bild importieren/u }).first().click();
  const deadline = Date.now() + bootLimit;
  while (await picks() === before) {
    assert.ok(Date.now() < deadline, "Bild importieren opens a file chooser");
    await page.waitForTimeout(250);
  }
  assert.match(String(await page.evaluate(`(async () => {
    const canvas = new OffscreenCanvas(6000, 4000);
    canvas.getContext("2d").fillRect(0, 0, 6000, 4000);
    return window.__h.give(await canvas.convertToBlob({ type: "image/jpeg" }), "zu-gross.jpeg");
  })()`)), /^fed zu-gross\.jpeg /u);
  const notice = page.locator('[data-notice-code="shell.documentTransfer.picture-too-large"]').first();
  await notice.waitFor({ state: "visible", timeout: bootLimit });
  assert.match(String(await notice.textContent()), /„zu-gross\.jpeg“ hat 6\.000 × 4\.000 Pixel.*höchstens [0-9.]+ Pixel/u);
  await notice.getByRole("button", { name: /^Mit [0-9.]+ × [0-9.]+ importieren$/u }).waitFor({ timeout: bootLimit });
}

/** 🖼️ Exercises the large-image archive regressions against two nonempty image layers. */
async function verifyLargeEdit(page: Page, command: "Flatten Image" | "Merge Down"): Promise<void> {
  const timing = createRasterLargeTimingV1(process.env.RASTER_EDIT_PHASES === "1", command);
  let phaseComplete = false;
  try {
  timing.mark("begin");
  const snapshot = async (phase: string) => {
    if (process.env.RASTER_EDIT_TRACE !== "1") return;
    const inventories = await page.locator(composite + "," + navigator).evaluateAll(surfaces => surfaces.map(surface => {
      type Layer = { imageKey?: string; mask?: { imageKey?: string }; children?: Layer[] };
      const layers = JSON.parse(surface.getAttribute("data-layers-json") ?? "[]") as Layer[];
      const assets = JSON.parse(surface.getAttribute("data-assets-json") ?? "{}") as Record<string, unknown>;
      const allKeys = (rows: Layer[]): string[] => rows.flatMap(layer => [layer.imageKey, layer.mask?.imageKey].filter((key): key is string => !!key).concat(allKeys(layer.children ?? [])));
      const referenced = new Set(allKeys(layers));
      return { mode: surface.getAttribute("data-view-mode"), referenced: referenced.size, assets: Object.keys(assets).length, unused: Object.entries(assets).filter(([key]) => !referenced.has(key)).map(([, extent]) => extent) };
    }));
    console.log("Large edit asset inventory", command, phase, JSON.stringify(inventories));
  };
  await emptyExample(page);
  timing.mark("emptyReady");
  let revision = await savedAfter(page, -1);
  timing.mark("baselineRevision");
  const startedImport = performance.now();
  const prior = await imageKeys(page);
  const encoding = command === "Flatten Image" ? "png" : "jpeg";
  console.log(`Preparing 4000x3000 ${encoding} fixture outside the browser`);
  let bytes: Buffer | undefined = await patternImage(4000, 3000, encoding);
  timing.mark("largeFixtureReady");
  let mediaType = `image/${encoding}`;
  const fixtureRoute = "**/__raster_fixture__/image";
  const fulfill = async (route: import("playwright").Route) => {
    if (!bytes) return route.abort();
    await route.fulfill({ status: 200, contentType: mediaType, body: bytes });
  };
  await page.route(fixtureRoute, fulfill);
  const give = async (name: string) => page.evaluate(async (fileName) => {
    const h = (window as any).__h;
    const picked = await h.pick("Import Image");
    return picked === "ok" ? h.give(await (await fetch("/__raster_fixture__/image", { cache: "no-store" })).blob(), fileName) : picked;
  }, name);
  const releasePicker = async () => page.evaluate(() => {
    const h = (window as any).__h;
    for (const input of h.picks) input.value = "";
    h.picks.length = 0;
  });
  try {
    const imported = await give(`p4000x3000.${encoding}`);
    timing.mark("firstFileGiven");
    const file = new RegExp("^fed p4000x3000[.]" + encoding + " ([0-9]+)$", "u").exec(String(imported));
    assert.ok(file && Number(file[1]) <= 16 * 1024 * 1024, "The big photo must fit the documented import file limit");
    const offer = page.locator('[data-notice-code="shell.documentTransfer.picture-too-large"]').first();
    await offer.getByRole("button", { name: "Import at 2,364 × 1,773", exact: true }).click({ timeout: bootLimit });
    timing.mark("resizeApproved");
    await waitForImport(page, prior);
    timing.mark("firstImageVisible");
    revision = await savedAfter(page, revision);
    timing.mark("firstRevision");
    await releasePicker();
    bytes = undefined;
    const first = await imageKeys(page);
    bytes = await patternImage(700, 700, "png");
    timing.mark("secondFixtureReady");
    mediaType = "image/png";
    assert.match(String(await give("p700x700.png")), /^fed p700x700\.png /u);
    timing.mark("secondFileGiven");
    await waitForImport(page, first);
    timing.mark("secondImageVisible");
    revision = await savedAfter(page, revision);
    timing.mark("secondRevision");
    await releasePicker();
  } finally {
    bytes = undefined;
    await page.unroute(fixtureRoute, fulfill);
  }
  assert.equal((await imageKeys(page)).length, 2, "Both image layers must be rendered before the edit");
  await snapshot("imported");
  timing.mark("initialExportStart");
  const before = await exportPixels(page);
  timing.mark("initialExportDone");
  const pictures = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { name: string; width: number; height: number }[];
  console.log(`Exported ${before.info.width}x${before.info.height} from layers ${pictures.map((layer) => `${layer.width}x${layer.height}`).join(", ")}`);
  assert.ok(pictures.some((layer) => layer.width * layer.height >= 4_000_000), "The imported document must exercise the large-image path");
  const started = performance.now();
  timing.mark("actionStart");
  if (command === "Merge Down") await mergeDown(page);
  else await menu(page, "Actions", command);
  timing.mark("actionDispatched");
  await waitForSingleImage(page);
  timing.mark("editVisible");
  const [editedImage] = await imageKeys(page);
  await snapshot("edited");
  await savedAfter(page, revision);
  timing.mark("editRevision");
  timing.mark("editExportStart");
  const after = await exportPixels(page);
  timing.mark("editExportDone");
  assert.deepEqual(after.info, before.info);
  if (!after.data.equals(before.data)) {
    let differing = 0, largest = 0;
    for (let at = 0; at < after.data.length; at += 4) {
      let delta = 0;
      for (let channel = 0; channel < 4; channel++) delta = Math.max(delta, Math.abs(after.data[at + channel]! - before.data[at + channel]!));
      if (delta > 0) differing++;
      largest = Math.max(largest, delta);
    }
    assert.fail(`${command} changed ${differing} of ${after.data.length / 4} exported pixels, largest channel difference ${largest}`);
  }
  timing.mark("editCompared");
  timing.mark("undoStart");
  await menu(page, "Edit", "Undo");
  await waitForLayers(page, 2);
  timing.mark("undoVisible");
  await snapshot("undo");
  timing.mark("undoExportStart");
  assert.ok((await exportPixels(page)).data.equals(before.data), "Undo must keep the visible composite");
  timing.mark("undoExportDone");
  timing.mark("redoStart");
  await menu(page, "Edit", "Redo");
  await waitForSingleImage(page);
  timing.mark("redoVisible");
  timing.mark("redoExportStart");
  assert.ok((await exportPixels(page)).data.equals(after.data), "Redo must restore the edited composite");
  timing.mark("redoExportDone");
  await snapshot("redo");
  const phaseSamples = process.env.RASTER_REOPEN_PHASE_SAMPLES;
  if (phaseSamples === "1") {
    await page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  } else if (phaseSamples === "guest") {
    await page.addInitScript(() => {
      globalThis.Worker = new Proxy(Worker, {
        construct(target, args, newTarget) {
          const url = new URL(String(args[0]), location.href);
          if (url.pathname.endsWith("/" + encodeURIComponent("🟨️shard-worker") + ".js")) {
            url.searchParams.set("diagnostics", "1");
            args[0] = url;
          }
          return Reflect.construct(target, args, newTarget);
        },
      });
    });
  }
  const { reload, committed, mounted, restored } = await traceRasterReopenV1(page, async () => {
    const reload = performance.now();
    timing.mark("reloadStart");
    await page.reload({ waitUntil: "commit", timeout: bootLimit });
    const committed = performance.now();
    timing.mark("reloadCommit");
    await prepare(page);
    const mounted = performance.now();
    timing.mark("shellMounted");
    await waitForSingleImage(page);
    assert.deepEqual(await imageKeys(page), [editedImage], "Reload must reopen the edited layer state");
    timing.mark("restored");
    return { reload, committed, mounted, restored: performance.now() };
  });
  await snapshot("reload");
  const exportStarted = performance.now();
  timing.mark("reopenExportStart");
  const reopened = await exportPixels(page);
  timing.mark("reopenExportDone");
  if (process.env.RASTER_EDIT_TRACE === "1") {
    console.log("Large edit reopen stages", command, JSON.stringify({
      commitMs: Math.round(committed - reload),
      mountMs: Math.round(mounted - committed),
      restoreMs: Math.round(restored - mounted),
      exportMs: Math.round(performance.now() - exportStarted),
    }));
  }
  assert.deepEqual(reopened.info, after.info);
  assert.ok(reopened.data.equals(after.data), command + " changed the composite after reopening");
  timing.mark("verified");
  phaseComplete = true;
  console.log("Passed " + command + ". Import, save, and first export " + Math.round(started - startedImport)
    + " ms. Edit, save, and export " + Math.round(reload - started)
    + " ms. Reopen and export " + Math.round(performance.now() - reload) + " ms.");
  } finally { timing.finish(phaseComplete); }
}

/** 🌍️ Opens the source offer from the German editor in a fresh browser context. */
async function verifyGermanSourceOffer(page: Page): Promise<void> {
  assert.equal(await page.locator("html").getAttribute("lang"), "de");
  const context = page.context();
  await context.route(sourceOffer.url, route => route.fulfill({ contentType: "text/plain", body: "Raster source" }));
  await page.getByRole("menubar").getByRole("menuitem", { name: "Hilfe", exact: true }).click();
  const [popup] = await Promise.all([
    context.waitForEvent("page", { timeout: 5000 }),
    page.getByRole("menuitem", { name: sourceOffer.label.de, exact: true }).click({ timeout: bootLimit }),
  ]);
  await popup.waitForURL(sourceOffer.url);
  await popup.close();
  console.log("Passed German boot, localized Help, and the source-code link.");
}

/** 🪟️ Runs one scenario with clean browser storage and captures any worker or page fault. */
async function withReleasePage(browser: Browser, origin: string, locale: string, body: (page: Page) => Promise<void>, nativeChooser = false, setupContext?: (context: BrowserContext) => Promise<void>): Promise<void> {
  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1050 }, acceptDownloads: true });
  let sample: ReturnType<typeof setInterval> | undefined;
  let peak: number | undefined;
  const stopTrace = process.env.RASTER_FOOTPRINT_TRACE === "1" ? (await import("./raster-footprint-trace.ts")).traceRasterFootprintV1() : undefined;
  try {
    await setupContext?.(context);
    if (nativeChooser) await context.addInitScript(() => { (window as any).__rasterNativeChooser = true; });
    if (process.env.RASTER_REOPEN_CPU_TRACE === "1") {
      await context.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_HOP_TRACE", "1"); } catch {} });
    }
    const traceClosePhases = process.env.RASTER_NATIVE_CLOSE_PHASES === "1";
    if (traceClosePhases) await context.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
    await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
    if (process.env.RASTER_RESIZE_TRACE === "1") await context.addInitScript((await import("./resize-observer-trace.ts")).installResizeObserverTrace);
    if (process.env.RASTER_GPU_TRACE === "1") await context.addInitScript((await import("./raster-gpu-trace.ts")).installRasterGpuTraceV1);
    if (process.env.RASTER_IMPORT_LIFECYCLE === "1") await (await import("./raster-import-lifecycle-trace.ts")).installRasterImportLifecycleTraceV1(context);
    const page = await context.newPage();
    if (process.env.RASTER_NATIVE_REFUSAL_TRACE === "1") await (await import("./raster-native-refusal-trace.ts")).installRasterNativeRefusalTraceV1(page);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.stack ?? error.message));
    let archiveSamples = 0;
    const closePhases: string[] = [];
    page.on("console", message => {
      if (traceClosePhases && /\[TRACE\] turn phase|\[TRACE\] count ui\.render|SEMIO_ARCHIVE_DIAG/u.test(message.text())) {
        closePhases.push(message.text().slice(0, 360));
        if (closePhases.length > 24) closePhases.shift();
      }
      if (traceClosePhases && message.text().includes("[RASTER-NATIVE-REFUSAL] trap")) console.log("Raster recent guest phases", JSON.stringify(closePhases));
      if (process.env.RASTER_IMPORT_LIFECYCLE === "1" && message.text().startsWith("[RASTER-IMPORT-LIFECYCLE]")) { console.log(message.text()); return; }
      if (["1", "guest"].includes(process.env.RASTER_REOPEN_PHASE_SAMPLES ?? "") && archiveSamples < 24 && message.text().includes("SEMIO_ARCHIVE_DIAG")) {
        archiveSamples++;
        console.log("Raster restore phase", new Date().toISOString(), message.text().slice(0, 600));
      }
      if (process.env.RASTER_NATIVE_REFUSAL_TRACE === "1" && /RASTER-NATIVE-REFUSAL|original-turn\.authority/u.test(message.text())) { console.log(message.text()); return; }
      if (process.env.RASTER_GPU_TRACE === "1" && message.text().startsWith("[RASTER-GPU-TRACE]")) { console.log(message.text()); return; }
      if (process.env.RASTER_RESIZE_TRACE === "1" && message.text().startsWith("[RESIZE-OBSERVER-TRACE]")) { console.log(message.text()); return; }
      if (/view\.refused/u.test(message.text())) errors.push(message.text().slice(0, 600));
      if (message.type() !== "error" && message.type() !== "warning") return;
      const text = message.text(), at = message.location();
      console.log(`Browser ${message.type()}: ${text.slice(0, 600)} (${at.url.split("/").pop()}:${at.lineNumber})`);
      if (/TypeError|ReferenceError|is not a function|is not iterable|of undefined|of null/u.test(text)) errors.push(text.slice(0, 600));
    });
    const started = performance.now();
    const measureMemory = browser.browserType().name() === "chromium" && process.platform !== "win32";
    const footprint = async () => {
      try {
        const session = await browser.newBrowserCDPSession();
        try {
          const { processInfo } = await session.send("SystemInfo.getProcessInfo");
          const result = Bun.spawnSync(["ps", "-o", "rss=", "-p", processInfo.map((entry) => entry.id).join(",")]);
          if (result.exitCode !== 0) return undefined;
          return Math.round(result.stdout.toString().split("\n").reduce((sum, row) => sum + (Number.parseInt(row, 10) || 0), 0) / 1024);
        } finally { await session.detach(); }
      } catch { return undefined; }
    };
    let sampling = false;
    if (measureMemory) sample = setInterval(() => {
      if (sampling) return;
      sampling = true;
      void footprint().then(resident => {
        if (resident !== undefined) peak = Math.max(peak ?? 0, resident);
      }).finally(() => { sampling = false; });
    }, 2000);
    const response = await page.goto(origin, { waitUntil: "commit", timeout: bootLimit });
    assert.ok(response?.ok(), "Raster did not return a successful entry response");
    await prepare(page);
    console.log(`Proof measurement: started in ${Math.round(performance.now() - started)} ms`);
    try {
      await body(page);
    } catch (failure) {
      let diagnosticTimer: ReturnType<typeof setTimeout> | undefined;
      try {
        const state = await Promise.race([
          page.evaluate(selector => {
            const visible = (element: Element) => Boolean(element.getClientRects().length);
            const summary = (element: Element) => ({
              id: element.id.slice(0, 180),
              label: (element.getAttribute("aria-label") ?? element.textContent?.trim() ?? "").slice(0, 120),
              visible: visible(element),
              selected: element.getAttribute("aria-selected"),
              pressed: element.getAttribute("aria-pressed"),
              expanded: element.getAttribute("aria-expanded"),
            });
            const surfaces = [...document.querySelectorAll(selector)].slice(0, 4).map(element => ({
              id: element.getAttribute("data-surface-id"),
              visible: visible(element),
              tool: element.getAttribute("data-scene-utility"),
              layers: (JSON.parse(element.getAttribute("data-layers-json") ?? "[]") as { id?: string; name?: string; imageKey?: string }[])
                .slice(0, 10).map(({ id, name, imageKey }) => ({ id, name, hasImage: Boolean(imageKey) })),
            }));
            const health = (window as unknown as { __h?: { faults(): { stopped: boolean; log: string[] } } }).__h?.faults();
            return {
              focus: document.activeElement ? summary(document.activeElement) : null,
              health: health && { stopped: health.stopped, log: health.log.slice(-8).map(line => line.slice(0, 360)) },
              surfaces,
              layers: [...document.querySelectorAll('[role="treeitem"]')].slice(0, 12).map(summary),
              windows: [...document.querySelectorAll("[data-tree-window-key]")].slice(0, 8).map(element => ({
                key: element.getAttribute("data-tree-window-key"), total: element.getAttribute("data-tree-window-total"),
                length: element.getAttribute("data-tree-window-length"), height: element.getBoundingClientRect().height,
              })),
              panels: [...document.querySelectorAll('[role="tab"],button')].map(summary)
                .filter(row => /^(Artifact|Artefakt|Layers|Ebenen)$/u.test(row.label)).slice(0, 8),
              notices: [...document.querySelectorAll("[data-notice-code]")].slice(-8).map(element => ({
                code: element.getAttribute("data-notice-code"), label: element.textContent?.trim().slice(0, 150),
              })),
            };
          }, composite).catch(() => undefined),
          new Promise<undefined>(resolve => { diagnosticTimer = setTimeout(resolve, 4_000); }),
        ]);
        console.log("Raster release failure snapshot", JSON.stringify({ state, errors: errors.slice(-8) }));
      } finally {
        clearTimeout(diagnosticTimer);
      }
      throw failure;
    }
    const health = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
    assert.equal(health.stopped, false);
    assert.deepEqual(health.log.filter((line) => line !== "uncaught ResizeObserver loop completed with undelivered notifications."), []);
    assert.deepEqual(errors, []);
    const reported = errors.length;
    const previousLayers = await page.evaluate(selector => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { id?: string; name?: string; imageKey?: string }[];
      return { count: layers.length, rows: layers.slice(0, 6).map(({ id, name, imageKey }) => ({ id, name, imageKey })) };
    }, composite);
    const hadLayers = previousLayers.count > 0;
    const open = measureMemory ? await footprint() : undefined;
    const closeMenu = String(await page.evaluate(locale.startsWith("de") ? 'window.__h.menu("Datei", "Neu")' : 'window.__h.menu("File", "New")'));
    if (closeMenu === "ok" && !hadLayers) {
      const discard = page.getByRole("alertdialog").getByRole("button", { name: /^(Continue without saving|Ohne Speichern fortfahren)$/u }).first();
      if (await discard.waitFor({ timeout: 5000 }).then(() => true, () => false)) await discard.click();
    }
    const assertCloseHealth = async () => {
      const closing = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
      assertRasterCloseHealthV1({menu:closeMenu,stopped:closing.stopped,log:closing.log,errors:errors.slice(reported)});
    };
    await assertCloseHealth();
    if (hadLayers) {
      const closeTimeout = process.env.RASTER_CLOSE_SNAPSHOT === "1" ? 15_000 : bootLimit;
      try {
        if (await waitForNewRasterDocumentV1(page, locale, closeTimeout)) console.log("File New settled after the discard prompt");
      } catch (failure) {
        const state = await page.evaluate(selector => ({
          menu: (window as any).__h?.lastMenuAction,
          composites: [...document.querySelectorAll(selector)].slice(0, 6).map(node => {
            const window = node.closest('[data-slot="window"]');
            const layers = JSON.parse(node.getAttribute("data-layers-json") ?? "null") as { id?: string; name?: string; imageKey?: string }[] | null;
            return {
              surface: node.getAttribute("data-surface-id"),
              window: window?.id,
              document: node.closest("[data-surface-document-id]")?.getAttribute("data-surface-document-id"),
              active: window?.getAttribute("data-active") === "true",
              visible: node.getClientRects().length > 0,
              layers: layers?.length,
              rows: layers?.slice(0, 6).map(({ id, name, imageKey }) => ({ id, name, imageKey })),
            };
          }),
          opening: [...document.querySelectorAll("[data-semio-document-switch]")].some(node => node.getClientRects().length > 0),
          dialogs: [...document.querySelectorAll("[role=dialog],[role=alertdialog],dialog[open]")].filter(node => node.getClientRects().length > 0).slice(-4).map(node => node.textContent?.trim().slice(0, 180)),
          notices: [...document.querySelectorAll("[data-notice-code]")].slice(-8).map(node => ({ code: node.getAttribute("data-notice-code"), label: node.textContent?.trim().slice(0, 140) })),
        }), composite).catch(() => undefined);
        console.log("File New settlement snapshot", JSON.stringify({ previousLayers, state }));
        throw failure;
      }
      console.log("File New mounted and settled an empty document");
    }
    await page.waitForTimeout(8000);
    const closed = open === undefined ? undefined : await footprint();
    if (open !== undefined && closed !== undefined) console.log(`Proof measurement: this browser held ${open} MiB with the document open, ${closed} MiB after closing it`);
    await assertCloseHealth();
  } finally {
    clearInterval(sample);
    stopTrace?.();
    if (peak !== undefined) console.log(`Proof measurement: browser resident memory peaked at ${peak} MiB`);
    await context.close().catch(() => undefined);
  }
}

/** 🖼️ Proves PNG import, drawing and exact history on the mounted candidate. */
export async function verifyRasterSmoke(folder: string, signal?: AbortSignal, engine: "chromium" | "firefox" | "webkit" = "chromium"): Promise<void> {
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = engine === "firefox"
      ? await launchRasterFirefox(options => firefox.launch(options))
      : await (engine === "chromium" ? chromium.launch(chromiumOptions) : webkit.launch({ headless: true }));
    console.log(`Raster smoke browser ${engine} ${browser.version()}`);
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    try {
      signal?.throwIfAborted();
      await withReleasePage(browser, origin, "en-US", page => verifyRasterDrawing(page, { emptyExample, exportPixels, menu, waitForImport }, "Enter", "settled"));
      signal?.throwIfAborted();
      console.log(`Passed Raster proof in ${engine}: startup, PNG import, drawing and exact undo/redo.`);
    } finally {
      signal?.removeEventListener("abort", stop);
      await browser.close();
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

/** 🖌️ Runs the separate settled-tool gate against a packed candidate. */
export async function verifyRasterSettledTools(folder: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const { verifyRasterSettledToolsPage } = await import("./raster-settled-tools-gate.ts");
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = await chromium.launch(chromiumOptions);
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    try {
      await withReleasePage(browser, origin, "en-US", page => verifyRasterSettledToolsPage(page, { emptyExample, exportPixels, menu, waitForImport }));
      signal?.throwIfAborted();
    } finally {
      signal?.removeEventListener("abort", stop);
      await browser.close();
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

/** 🖼️ Runs the separate TIFF chooser gate against a packed candidate. */
export async function verifyRasterTiffChooser(folder: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const { verifyRasterTiffChooserPage } = await import("./raster-tiff-chooser-gate.ts");
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = await chromium.launch(chromiumOptions);
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    try {
      await withReleasePage(browser, origin, "en-US", page => verifyRasterTiffChooserPage(page, { emptyExample, exportPixels, waitForImport }), true);
      signal?.throwIfAborted();
    } finally { signal?.removeEventListener("abort", stop); await browser.close(); }
  } finally { server.closeAllConnections(); server.close(); }
}

/** 🧪️ Runs every release check before reporting any accumulated failures. */
export async function verifyRasterRelease(folder: string, signal?: AbortSignal): Promise<void> {
  await verifyRasterScenarios(folder, undefined, 1, signal, false, true);
}

/** 📋️ Proves pixel-exact clipboard commands before the licensed publication can proceed. */
export async function verifyRasterClipboardRelease(folder: string, signal?: AbortSignal): Promise<void> {
  await verifyRasterScenarios(folder, /^Isolated clipboard and history$/u, 1, signal, true);
}

const drawing = { emptyExample, exportPixels, menu, waitForImport };
type RasterPageScenario = { name: string; locale?: string; nativeChooser?: boolean; run: (page: Page) => Promise<void> };

function rasterPageScenariosV1(fullRelease: boolean): readonly RasterPageScenario[] {
  return [
    { name: "New document", run: page => verifyNewDocument(page, drawing) },
    { name: "New document after browser storage refusal", run: page => verifyNewAfterStorageRefusal(page, drawing) },
    { name: "Editing through a brief connection interruption", run: page => verifyRasterConnectionInterruption(page, drawing) },
    { name: "Import 2000x2000, cancel startup and reload", run: page => verifyImportSize(page, drawing, 2000, 2000) },
    { name: "Placeholder while importing", run: page => verifyPendingPicture(page, drawing) },
    { name: "Enter drawing and history", run: page => verifyRasterDrawing(page, drawing, "Enter") },
    { name: "Space drawing and history", run: page => verifyRasterDrawing(page, drawing, "Space") },
    { name: "Layer opacity and history", run: page => verifyRasterOpacity(page, drawing) },
    { name: "Layer visibility and history", run: async page => {
      const { verifyRasterVisibility } = await import("./raster-visibility-gate.ts");
      await verifyRasterVisibility(page, drawing);
    } },
    { name: "Move selected layer and history", run: async page => {
      const { verifyRasterMove } = await import("./raster-move-gate.ts");
      await verifyRasterMove(page, drawing);
    } },
    { name: "Rectangle selection and history", run: page => verifyRasterSelection(page, drawing) },
    { name: "Keyboard layer deletion and history", run: page => verifyRasterLayerDelete(page, drawing) },
    { name: "Lossless WebP import", run: page => verifyRasterWebpImport(page, drawing) },
    ...(fullRelease || process.env.RASTER_SVG_GATE === "1" ? [{ name: "SVG chooser and native drop", nativeChooser: true, run: async (page: Page) => { const { verifyRasterSvgPage } = await import("./raster-svg-gate.ts"); await verifyRasterSvgPage(page, drawing); } }] : []),
    ...(fullRelease || process.env.RASTER_PSD_GATE === "1" ? ([
    { name: "Flattened PSD chooser and history", format: "psd" },
    { name: "Flattened PackBits PSB chooser and history", format: "psb" },
    { name: "Flattened ZIP PSD chooser and history", format: "zip" },
    { name: "Flattened ZIP-prediction PSB chooser and history", format: "prediction" },
  ] as const).map(({ name, format }) => ({ name, nativeChooser: true, run: async (page: Page) => {
    const { verifyRasterPsdFlattenedV1 } = await import("./raster-psd-gate.ts");
    await verifyRasterPsdFlattenedV1(page, drawing, format);
  } })) : []),
  ...(fullRelease || process.env.RASTER_PSD_GATE === "1" ? [{ name: "Editable layered PSD import and visibility history", nativeChooser: true, run: async (page: Page) => {
    const { verifyRasterEditablePsdV1 } = await import("./raster-editable-psd-gate.ts");
    await verifyRasterEditablePsdV1(page, drawing);
  } }] : []),
  ...(fullRelease || process.env.RASTER_CANVAS_ORIENTATION_GATE === "1" ? [{ name: "Canvas rotation, flips and exact history", nativeChooser: true, run: async (page: Page) => {
    const { verifyRasterCanvasOrientationV1 } = await import("./raster-canvas-orientation-gate.ts");
    await verifyRasterCanvasOrientationV1(page, drawing);
  } }] : []),
  { name: "Native file drop", run: page => verifyRasterFileDropPage(page, drawing) },
    { name: "File drop with a browser MIME alias", run: page => verifyRasterFileDropPage(page, drawing, true) },
    ...([{ orientation: 2, name: "EXIF-mirrored PNG chooser" }, { orientation: 6, name: "EXIF-oriented PNG chooser" }] as const).map(({ orientation, name }) => ({
      name, nativeChooser: true, run: async (page: Page) => {
        const { verifyRasterOrientedPngChooser } = await import("./raster-png-orientation-gate.ts");
        await verifyRasterOrientedPngChooser(page, drawing, orientation);
      },
    })),
    { name: "Byte-limit PNG resize via native chooser", nativeChooser: true, run: async page => {
      const { verifyRasterByteLimitResizeChooser } = await import("./raster-byte-limit-resize-gate.ts");
      await verifyRasterByteLimitResizeChooser(page, { ...drawing, imageKeys });
    } },
    { name: "Native TIFF chooser", nativeChooser: true, run: async page => {
      const { verifyRasterTiffChooserPage } = await import("./raster-tiff-chooser-gate.ts");
      await verifyRasterTiffChooserPage(page, drawing);
    } },
    { name: "Extensionless TIFF chooser", nativeChooser: true, run: async page => {
      const { verifyRasterTiffChooserPage } = await import("./raster-tiff-chooser-gate.ts");
      await verifyRasterTiffChooserPage(page, drawing, "extensionless");
    } },
    { name: "Flatten Image", run: page => verifyLargeEdit(page, "Flatten Image") },
    { name: "Merge Down", run: page => verifyLargeEdit(page, "Merge Down") },
    { name: "Import cancellation and live adjustment", run: async page => {
      await emptyExample(page);
      await verifyImportCancellation(page);
      await verifyAdjustment(page);
    } },
    { name: "Blur and history", run: verifyBlur },
    { name: "Oversized photograph refusal", run: verifyImageExtent },
    { name: "German source offer", locale: "de-DE", run: verifyGermanSourceOffer },
    { name: "Oversized photograph offer in German", locale: "de-DE", run: verifyGermanPictureOffer },
    { name: "Import without a failure notice", run: page => verifyImportNotice(page, drawing) },
    { name: "Marquee click without a drag", run: page => verifyMarqueeClick(page, drawing) },
    { name: "Shape and Text editing", run: page => verifyRasterContentToolsPage(page, drawing) },
    { name: "WebP, TIFF, BMP, GIF and JSON export", run: page => verifyFormats(page, drawing) },
    { name: "Document export and import", run: page => verifyDocumentRoundTrip(page, drawing) },
    { name: "Reload keeps work and saving", run: page => verifyReloadKeepsSaving(page, drawing) },
    { name: "Theme, windows and a narrow window", run: verifyThemeAndLayout },
    { name: "Forty layers", run: page => verifyFortyLayers(page, drawing) },
    { name: "Wand contiguous and global selection", run: async page => {
      const { verifyRasterWand } = await import("./raster-wand-gate.ts");
      await verifyRasterWand(page, drawing);
    } },
    { name: "Held Crop Enter and history", run: async page => {
      const { verifyRasterHeldCrop } = await import("./raster-held-crop-gate.ts");
      await verifyRasterHeldCrop(page, drawing);
    } },
    { name: "Held stroke keyboard history", run: async page => {
      const { verifyRasterHeldStroke } = await import("./raster-held-stroke-gate.ts");
      await verifyRasterHeldStroke(page, drawing);
    } },
    { name: "Keyboard layer reorder", run: async page => {
      const { verifyRasterKeyboardReorder } = await import("./raster-reorder-keyboard-gate.ts");
      await verifyRasterKeyboardReorder(page, drawing);
    } },
    ...(fullRelease || process.env.RASTER_BLEND_PREVIEW === "1" ? [{ name: "Blend mode live preview and history", run: async (page:Page) => {
      const { verifyRasterBlendPreviewV1 } = await import("./raster-blend-preview-gate.ts");
      await verifyRasterBlendPreviewV1(page, drawing);
    } }] : []),
    ...(fullRelease || process.env.RASTER_KEYBOARD_RENAME === "1" ? [{ name: "Keyboard layer rename", run: async (page: Page) => {
      const { verifyRasterKeyboardRenameV1 } = await import("./raster-keyboard-rename-gate.ts");
      await verifyRasterKeyboardRenameV1(page, drawing);
    } }] : []),
    ...(fullRelease || process.env.RASTER_SPARSE_THUMBNAIL === "1" ? [{ name: "Sparse layer thumbnails", run: async (page: Page) => {
      const { verifyRasterSparseThumbnailV1 } = await import("./raster-sparse-thumbnail-gate.ts");
      await verifyRasterSparseThumbnailV1(page, drawing);
    } }] : []),
    ...(fullRelease || process.env.RASTER_REDUCED_MOTION === "1" ? [{ name: "Reduced motion during image import", run: async (page: Page) => {
      await page.emulateMedia({ reducedMotion: "reduce" });
      const { verifyRasterReducedMotion } = await import("./raster-reduced-motion-gate.ts");
      await verifyRasterReducedMotion(page, drawing);
    } }] : []),
    { name: "Space pan", run: page => verifySpacePan(page, drawing) },
    ...([[512, 384], [1600, 1200], [4000, 3000]] as const).map(([width, height]) => ({ name: `Import ${width}x${height}, undo, redo and reload`, run: (page: Page) => verifyImportSize(page, drawing, width, height) })),
  ];

}

/** 📋️ Lists the editor scenarios scheduled for a full packed release run. */
function rasterReleaseBrowserScenariosV1(fullRelease: boolean): readonly { name: string; run: (browser: Browser, origin: string, folder: string) => Promise<void> }[] {
  return [
    { name: "Editable project archive", run: (browser, origin) => verifyRasterArchive(browser, origin, fullRelease) },
    {
      name: "Large editable project archive and JSON-size guidance",
      run: async (browser, origin) => {
        const { verifyRasterLargeArchive } = await import("./raster-large-archive-gate.ts");
        await verifyRasterLargeArchive(browser, origin);
      },
    },
    { name: "Recent Documents after reload", run: verifyRasterLocalCatalog },
    { name: "JPEG and WebP downloads", run: verifyRasterBitmapExports },
    { name: "PDF and SVG downloads", run: verifyRasterDocumentExports },
    ...(fullRelease || process.env.RASTER_PSD_GATE === "1" ? [{
      name: "Layered PSD Open, export and reopen",
      run: async (browser: Browser, origin: string) => {
        const { verifyRasterPsdOpenAndExportV1 } = await import("./raster-psd-mounted-gate.ts");
        await verifyRasterPsdOpenAndExportV1(browser, origin);
      },
    }] : []),
    ...(fullRelease || process.env.RASTER_SCALED_EXPORT === "1" ? [{
      name: "Scaled PNG and JPEG exports",
      run: async (browser: Browser, origin: string) => {
        const { verifyRasterScaledExportsV1 } = await import("./raster-scaled-export-gate.ts");
        await verifyRasterScaledExportsV1(browser, origin);
      },
    }] : []),
    ...(fullRelease || process.env.RASTER_RECOVERY_HANDOFF === "1" ? [{
      name: "Two-tab retained follower handoff",
      run: async (browser: Browser, origin: string, folder: string) => {
        const { verifyRasterPeerHandoffV1 } = await import("./raster-peer-handoff-gate.ts");
        await verifyRasterPeerHandoffV1(browser, origin, folder);
      },
    }, {
      name: "Two-tab original writer archive proof",
      run: async (browser: Browser, origin: string, folder: string) => {
        const { verifyRasterPeerWriterAckV1 } = await import("./raster-peer-handoff-gate.ts");
        await verifyRasterPeerWriterAckV1(browser, origin, folder);
      },
    }] : []),
  ];
}

export function rasterReleaseScenarioNamesV1(fullRelease = false): readonly string[] {
  return [...rasterPageScenariosV1(fullRelease), ...rasterReleaseBrowserScenariosV1(fullRelease)].map(({ name }) => name);
}

export async function verifyRasterScenarios(folder: string, filter: RegExp | undefined, repeat: number, signal?: AbortSignal, clipboard = false, fullRelease = false): Promise<void> {
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const runBrowser = async (work: (browser: Browser) => Promise<void>) => {
      const browser = await chromium.launch(chromiumOptions);
      const stop = () => { void browser.close().catch(() => undefined); };
      signal?.addEventListener("abort", stop, { once: true });
      try {
        signal?.throwIfAborted();
        if (process.env.RASTER_FOOTPRINT_TRACE === "1") {
          const session = await browser.newBrowserCDPSession();
          try {
            const { gpu } = await session.send("SystemInfo.getInfo");
            console.log("Chromium adapter", gpu.devices.map(({ vendorString, deviceString }) => ({ vendorString, deviceString })), gpu.featureStatus?.webgpu);
          } finally { await session.detach(); }
        }
        await work(browser);
      } finally {
        signal?.removeEventListener("abort", stop);
        await browser.close();
      }
    };
    const pageScenarios = rasterPageScenariosV1(fullRelease);
    const scenarios = pageScenarios.map(({ name, locale, nativeChooser, run }) => ({
      name, run: () => runBrowser(browser => withReleasePage(browser, origin, locale ?? "en-US", run, nativeChooser)),
    }));
    scenarios.push(...rasterReleaseBrowserScenariosV1(fullRelease).map(({ name, run }) => ({ name, run: () => runBrowser(browser => run(browser, origin, resolve(folder))) })));
    if (clipboard) scenarios.push({
      name: "Isolated clipboard and history",
      run: async () => {
        const { installRasterMemoryClipboardV1, verifyRasterClipboardV1 } = await import("./raster-clipboard-gate.ts");
        await runBrowser(browser => withReleasePage(
          browser, origin, "en-US", page => verifyRasterClipboardV1(page, drawing, "release"), false,
          async context => { await context.addInitScript(installRasterMemoryClipboardV1); },
        ));
      },
    });
    const failures = [];
    const selected = scenarios.filter(({ name }) => !filter || filter.test(name));
    assert.ok(selected.length > 0, "No Raster browser scenarios matched RASTER_SCENARIOS");
    for (const { name, run } of selected.flatMap((scenario) => Array<typeof scenario>(repeat).fill(scenario))) {
      signal?.throwIfAborted();
      console.log("Verifying " + name);
      const started = performance.now();
      try {
        await run();
        console.log(`Passed ${name} in ${Math.round(performance.now() - started)} ms`);
      } catch (error) {
        signal?.throwIfAborted();
        failures.push(new Error(name, { cause: error }));
        console.error(error);
      }
    }
    if (failures.length) throw new AggregateError(failures, "Raster release acceptance failed");
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

if (import.meta.main) {
  const { folder, mode } = parseRasterBrowserArgs(process.argv.slice(2));
  const controller = new AbortController();
  const stop = () => controller.abort(new Error("Raster browser verification cancelled"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  try {
    if (mode === "firefox-smoke") await verifyRasterSmoke(folder, controller.signal, "firefox");
    else if (mode === "webkit-smoke") await verifyRasterSmoke(folder, controller.signal, "webkit");
    else {
      const only = process.env.RASTER_SCENARIOS, repeat = Number(process.env.RASTER_REPEAT ?? 1);
      assert.ok(Number.isSafeInteger(repeat) && repeat > 0, "RASTER_REPEAT must be a positive integer");
      await verifyRasterScenarios(folder, only ? new RegExp(only, "u") : undefined, repeat, controller.signal);
    }
  } finally {
    process.removeListener("SIGINT", stop);
    process.removeListener("SIGTERM", stop);
  }
}
