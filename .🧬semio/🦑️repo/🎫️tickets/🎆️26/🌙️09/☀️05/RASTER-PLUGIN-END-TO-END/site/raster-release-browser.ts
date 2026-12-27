import assert from "node:assert/strict";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Browser, type Page } from "playwright";
import sharp from "sharp";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { verifyRasterContrast } from "../release-contrast-preview-workflow.ts";
import { verifyRasterArchive } from "./raster-archive-gate.ts";
import { verifyRasterBitmapExports } from "./raster-bitmap-export-gate.ts";
import { verifyRasterDocumentExports } from "./raster-document-export-gate.ts";
import { verifyRasterDrawing } from "./raster-drawing-gate.ts";
import { verifyRasterOpacity } from "./raster-opacity-gate.ts";
import { verifyRasterSelection } from "./raster-selection-gate.ts";
import { verifyRasterWebpImport } from "./raster-webp-gate.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const bootLimit = 180_000;
const composite = '[data-surface-id$=":raster-composite"]';
const navigator = '[data-view-mode="navigator"][data-layers-json]';

/** 🖼️ Reads an editor export using an independent PNG decoder. */
async function exportPixels(page: Page) {
  const data = await page.evaluate(`(async () => {
    window.__h.out.length = 0;
    const file = await window.__h.exportAs("PNG");
    if (!file) throw new Error("Raster did not export a PNG");
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result);
      reader.onerror = () => reject(reader.error);
      reader.readAsDataURL(file[1]);
    });
  })()`);
  assert.ok(typeof data === "string");
  assert.match(data, /^data:[^,]*;base64,/u);
  const image = sharp(Buffer.from(data.slice(data.indexOf(",") + 1), "base64"));
  assert.equal((await image.metadata()).format, "png");
  return image.ensureAlpha().raw().toBuffer({ resolveWithObject: true });
}

/** 🧰️ Waits for the mounted application after an initial load or reopen. */
async function prepare(page: Page): Promise<void> {
  const finished = await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { polling: 250, timeout: bootLimit });
  await finished.dispose();
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "Raster shell reported a startup error");
  await dismissIntroduction(page);
}

/** 🧩️ Starts each scenario in the editor's normal empty example. */
async function emptyExample(page: Page): Promise<void> {
  const picker = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).first();
  await picker.press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: "No example", exact: true }).click();
  const witness = await page.waitForFunction(selector => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name: string }[];
    return layers.length === 1 && layers[0]?.name === "Background";
  }, composite, { polling: 250, timeout: bootLimit });
  await witness.dispose();
}

/** 🪞️ Opens Inspection without toggling it when already open. */
async function inspection(page: Page): Promise<void> {
  const inspector = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
  if (await inspector.getAttribute("aria-pressed") !== "true") await inspector.click();
}

/** 🧾️ Reads the current compositor image identities so only an adopted new layer can settle import. */
async function imageKeys(page: Page): Promise<string[]> {
  const layers = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
  return layers.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
}

/** 📎️ Checks that the requested editor command was available and dispatched. */
async function menu(page: Page, group: string, label: string): Promise<void> {
  const answer = await page.evaluate(`window.__h.menu(${JSON.stringify(group)},${JSON.stringify(label)})`);
  assert.equal(answer, "ok", label);
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first();
  if (await execute.waitFor({ timeout: 3000 }).then(() => true, () => false)) await execute.click();
}

/** 🧰️ Waits for the renderer to adopt a different imported layer before exporting. */
async function waitForImport(page: Page, existing: string[], selector = composite): Promise<void> {
  const witness = await page.waitForFunction(({ selector, prior }) => {
    const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[];
    return layers.some(row => row.imageKey && !prior.includes(row.imageKey));
  }, { selector, prior: existing }, { polling: 250, timeout: bootLimit });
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
  await inspection(page);
  await page.getByText("Merge Down", { exact: true }).filter({ visible: true }).first().click({ timeout: bootLimit });
}

/** 💾️ Waits for the static host to commit a document revision after the edit. */
async function savedAfter(page: Page, revision: number): Promise<number> {
  const saved = await page.waitForFunction(async (previous) => {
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
  }, revision, { polling: 1000, timeout: bootLimit });
  try {
    const value = await saved.jsonValue();
    assert.ok(value);
    return value.newest;
  }
  finally { await saved.dispose(); }
}

/** 🧯️ Holds a known file read so cancellation is observable even on fast machines. */
async function verifyImportCancellation(page: Page): Promise<void> {
  const filename = "held-import.jpeg";
  const before = await page.locator(composite).first().getAttribute("data-layers-json");
  assert.equal(await page.evaluate('window.__h.menu("File", "Open Tasks")'), "ok");
  await page.locator("[data-semio-task-manager-window]").waitFor({ state: "visible", timeout: bootLimit });
  const queued = await page.evaluate(`(async () => {
    const blob = await window.__h.pattern(4000, 3000).convertToBlob({ type: "image/jpeg", quality: 0.92 });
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
  await inspection(page);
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
  const notice = page.locator("[data-notice-code]").filter({ hasText: /16,777,216/u }).first();
  await notice.waitFor({ state: "visible", timeout: bootLimit });
  assert.deepEqual(await imageKeys(page), initial, "A rejected photo must not change the document");
  const health = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
  assert.equal(health.stopped, false);
  assert.deepEqual(health.log.filter(line => /trap|panic|stall|uncaught|unhandled/iu.test(line)), []);
  assert.match(String(await page.evaluate('window.__h.importImage(64, 48, "image/png")')), /^fed p64x48\.png /u);
  await waitForImport(page, initial);
  console.log("Passed the visible limit refusal and a successful import immediately afterward.");
}

/** 🖼️ Exercises the large-image archive regressions against two nonempty image layers. */
async function verifyLargeEdit(page: Page, command: "Flatten Image" | "Merge Down"): Promise<void> {
  await emptyExample(page);
  let revision = await savedAfter(page, -1);
  const startedImport = performance.now();
  const prior = await imageKeys(page);
  const encoding = command === "Flatten Image" ? "png" : "jpeg";
  const imported = await page.evaluate(`window.__h.importImage(4000, 3000, "image/${encoding}")`);
  const file = new RegExp("^fed p4000x3000[.]" + encoding + " ([0-9]+)$", "u").exec(String(imported));
  assert.ok(file && Number(file[1]) <= 16 * 1024 * 1024, "The big photo must fit the documented import file limit");
  await waitForImport(page, prior);
  revision = await savedAfter(page, revision);
  const first = await imageKeys(page);
  assert.match(String(await page.evaluate('window.__h.importImage(700, 700, "image/png")')), /^fed p700x700\.png /u);
  await waitForImport(page, first);
  revision = await savedAfter(page, revision);
  assert.equal((await imageKeys(page)).length, 2, "Both image layers must be rendered before the edit");
  const before = await exportPixels(page);
  assert.ok(before.info.width * before.info.height >= 4_000_000, "The imported document must exercise the large-image path");
  const started = performance.now();
  if (command === "Merge Down") await mergeDown(page);
  else await menu(page, "Actions", command);
  await waitForSingleImage(page);
  const [editedImage] = await imageKeys(page);
  await savedAfter(page, revision);
  const after = await exportPixels(page);
  assert.deepEqual(after.info, before.info);
  assert.ok(after.data.equals(before.data), command + " changed the visible composite");
  const reload = performance.now();
  await page.reload({ waitUntil: "commit", timeout: bootLimit });
  await prepare(page);
  await waitForSingleImage(page);
  assert.deepEqual(await imageKeys(page), [editedImage], "Reload must reopen the edited layer state");
  const reopened = await exportPixels(page);
  assert.deepEqual(reopened.info, after.info);
  assert.ok(reopened.data.equals(after.data), command + " changed the composite after reopening");
  console.log("Passed " + command + ". Import, save, and first export " + Math.round(started - startedImport)
    + " ms. Edit, save, and export " + Math.round(reload - started)
    + " ms. Reopen and export " + Math.round(performance.now() - reload) + " ms.");
}

/** 🌍️ Opens the source offer from the German editor in a fresh browser context. */
async function verifyGermanSourceOffer(page: Page): Promise<void> {
  assert.equal(await page.locator("html").getAttribute("lang"), "de");
  const context = page.context();
  await context.route(sourceOffer.url, route => route.fulfill({ contentType: "text/plain", body: "Raster source" }));
  await page.getByRole("menubar").getByRole("button", { name: "Hilfe", exact: true }).click();
  const [popup] = await Promise.all([
    context.waitForEvent("page", { timeout: 5000 }),
    page.getByRole("menuitem", { name: sourceOffer.label.de, exact: true }).click({ timeout: bootLimit }),
  ]);
  await popup.waitForURL(sourceOffer.url);
  await popup.close();
  console.log("Passed German boot, localized Help, and the source-code link.");
}

/** 🪟️ Runs one scenario with clean browser storage and captures any worker or page fault. */
async function withReleasePage(browser: Browser, origin: string, locale: string, body: (page: Page) => Promise<void>): Promise<void> {
  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1050 } });
  try {
    await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const response = await page.goto(origin, { waitUntil: "commit", timeout: bootLimit });
    assert.ok(response?.ok(), "Raster did not return a successful entry response");
    await prepare(page);
    await body(page);
    const health = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
    assert.equal(health.stopped, false);
    assert.deepEqual(health.log, []);
    assert.deepEqual(errors, []);
  } finally {
    await context.close().catch(() => undefined);
  }
}

/** 🖼️ Proves PNG import, drawing and exact history on the mounted candidate. */
export async function verifyRasterSmoke(folder: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = await chromium.launch({ headless: true, args: browserArgs });
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    try {
      await withReleasePage(browser, origin, "en-US", page => verifyRasterDrawing(page, { emptyExample, exportPixels, menu, waitForImport }, "Enter"));
      signal?.throwIfAborted();
      console.log("Passed Raster proof: startup, PNG import, drawing and exact undo/redo.");
    } finally {
      signal?.removeEventListener("abort", stop);
      await browser.close();
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

/** 🧪️ Runs every release check before reporting any accumulated failures. */
export async function verifyRasterRelease(folder: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = await chromium.launch({ headless: true, args: browserArgs });
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    const drawing = { emptyExample, exportPixels, menu, waitForImport };
    const pageScenarios: { name: string; locale?: string; run: (page: Page) => Promise<void> }[] = [
      { name: "Enter drawing and history", run: page => verifyRasterDrawing(page, drawing, "Enter") },
      { name: "Space drawing and history", run: page => verifyRasterDrawing(page, drawing, "Space") },
      { name: "Layer opacity and history", run: page => verifyRasterOpacity(page, drawing) },
      { name: "Rectangle selection and history", run: page => verifyRasterSelection(page, drawing) },
      { name: "Lossless WebP import", run: page => verifyRasterWebpImport(page, drawing) },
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
    ];
    const scenarios = pageScenarios.map(({ name, locale, run }) => ({
      name, run: () => withReleasePage(browser, origin, locale ?? "en-US", run),
    }));
    scenarios.push(
      { name: "Editable project archive", run: () => verifyRasterArchive(browser, origin) },
      { name: "JPEG and WebP downloads", run: () => verifyRasterBitmapExports(browser, origin) },
      { name: "PDF and SVG downloads", run: () => verifyRasterDocumentExports(browser, origin) },
    );
    try {
      const failures = [];
      for (const { name, run } of scenarios) {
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
      signal?.removeEventListener("abort", stop);
      await browser.close();
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

if (import.meta.main) {
  const folder = process.argv[2];
  if (!folder) throw new Error("Provide the packed Raster site to verify");
  await verifyRasterRelease(folder);
}
