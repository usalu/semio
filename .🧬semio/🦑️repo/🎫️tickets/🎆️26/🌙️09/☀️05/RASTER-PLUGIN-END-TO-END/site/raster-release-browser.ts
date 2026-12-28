import assert from "node:assert/strict";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, type Browser, type Page } from "playwright";
import sharp from "sharp";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { verifyRasterContrast } from "../release-contrast-preview-workflow.ts";
import { verifyRasterArchive } from "./raster-archive-gate.ts";
import { verifyRasterBitmapExports } from "./raster-bitmap-export-gate.ts";
import { verifyRasterDocumentExports } from "./raster-document-export-gate.ts";
import { verifyRasterDrawing } from "./raster-drawing-gate.ts";
import { verifyDocumentRoundTrip, verifyFormats, verifyImportNotice, verifyMarqueeClick, verifyNewDocument, verifyReloadKeepsSaving, verifyThemeAndLayout, verifyImportSize } from "./raster-followup-gate.ts";
import { verifyRasterOpacity } from "./raster-opacity-gate.ts";
import { verifyRasterSelection } from "./raster-selection-gate.ts";
import { verifyRasterWebpImport } from "./raster-webp-gate.ts";
import sourceOffer from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { verifyFortyLayers, verifyPendingPicture, verifySpacePan } from "./raster-relink-gate.ts";
import { parseRasterBrowserArgs } from "./raster-browser-cli.ts";

/** ⏱️ A proof over an unoptimised core starts slowly; only its time limits stretch. */
const bootLimit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const chromiumHeap = process.env.RASTER_CHROMIUM_HEAP_MIB;
if (chromiumHeap !== undefined) assert.match(chromiumHeap, /^[1-9][0-9]{2,3}$/u, "RASTER_CHROMIUM_HEAP_MIB must be a positive heap size in MiB");
const chromiumArgs = chromiumHeap === undefined ? browserArgs : [...browserArgs, `--js-flags=--max-old-space-size=${chromiumHeap} --max-semi-space-size=8`];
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
  assert.deepEqual(await page.locator("[data-semio-os-error]").allTextContents(), [], "Raster shell reported a startup error");
  await dismissIntroduction(page);
}

/** 🧩️ Starts each scenario on a blank canvas with one pixel layer, added from the empty image's own button by keyboard. */
export async function emptyExample(page: Page): Promise<void> {
  const layers = (expected: number) => page.waitForFunction(([selector, count]) => JSON.parse(document.querySelector(selector as string)?.getAttribute("data-layers-json") ?? "null")?.length === count, [composite, expected] as const, { polling: 250, timeout: bootLimit });
  if (await page.evaluate((selector) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").length, composite)) {
    assert.equal(await page.evaluate('window.__h.menu("File", "New")'), "ok", "New");
    const discard = page.getByRole("button", { name: "Continue without saving", exact: true }).filter({ visible: true }).first();
    if (await discard.waitFor({ timeout: 5000 }).then(() => true, () => false)) await discard.click();
  }
  await (await layers(0)).dispose();
  const add = page.getByRole("button", { name: "Add pixel layer", exact: true }).filter({ visible: true }).first();
  await add.focus();
  await add.press("Enter");
  await (await layers(1)).dispose();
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
async function waitForImport(page: Page, existing: string[], selector = composite): Promise<void> {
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
  const arrived = await exportPixels(page);
  const revision = await savedAfter(page, -1);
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
  await emptyExample(page);
  let revision = await savedAfter(page, -1);
  const startedImport = performance.now();
  const prior = await imageKeys(page);
  const encoding = command === "Flatten Image" ? "png" : "jpeg";
  const imported = await page.evaluate(`window.__h.importImage(4000, 3000, "image/${encoding}")`);
  const file = new RegExp("^fed p4000x3000[.]" + encoding + " ([0-9]+)$", "u").exec(String(imported));
  assert.ok(file && Number(file[1]) <= 16 * 1024 * 1024, "The big photo must fit the documented import file limit");
  const offer = page.locator('[data-notice-code="shell.documentTransfer.picture-too-large"]').first();
  await offer.getByRole("button", { name: "Import at 2,364 × 1,773", exact: true }).click({ timeout: bootLimit });
  await waitForImport(page, prior);
  revision = await savedAfter(page, revision);
  const first = await imageKeys(page);
  assert.match(String(await page.evaluate('window.__h.importImage(700, 700, "image/png")')), /^fed p700x700\.png /u);
  await waitForImport(page, first);
  revision = await savedAfter(page, revision);
  assert.equal((await imageKeys(page)).length, 2, "Both image layers must be rendered before the edit");
  const before = await exportPixels(page);
  const pictures = JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { name: string; width: number; height: number }[];
  console.log(`Exported ${before.info.width}x${before.info.height} from layers ${pictures.map((layer) => `${layer.width}x${layer.height}`).join(", ")}`);
  assert.ok(pictures.some((layer) => layer.width * layer.height >= 4_000_000), "The imported document must exercise the large-image path");
  const started = performance.now();
  if (command === "Merge Down") await mergeDown(page);
  else await menu(page, "Actions", command);
  await waitForSingleImage(page);
  const [editedImage] = await imageKeys(page);
  await savedAfter(page, revision);
  const after = await exportPixels(page);
  assert.deepEqual(after.info, before.info);
  let differing = 0, largest = 0;
  for (let i = 0; i < after.data.length; i += 4) {
    const delta = Math.max(...[0, 1, 2, 3].map((channel) => Math.abs(after.data[i + channel]! - before.data[i + channel]!)));
    if (delta) differing++;
    largest = Math.max(largest, delta);
  }
  console.log(`${command} changed ${differing} of ${after.data.length / 4} exported pixels, largest channel difference ${largest}`);
  assert.ok(after.data.equals(before.data), command + " changed the visible composite");
  await menu(page, "Edit", "Undo");
  await waitForLayers(page, 2);
  assert.ok((await exportPixels(page)).data.equals(before.data), "Undo must keep the visible composite");
  await menu(page, "Edit", "Redo");
  await waitForSingleImage(page);
  assert.ok((await exportPixels(page)).data.equals(after.data), "Redo must restore the edited composite");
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
async function withReleasePage(browser: Browser, origin: string, locale: string, body: (page: Page) => Promise<void>, nativeChooser = false): Promise<void> {
  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1050 } });
  let sample: ReturnType<typeof setInterval> | undefined;
  try {
    if (nativeChooser) await context.addInitScript(() => { (window as any).__rasterNativeChooser = true; });
    await context.addInitScript({ path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url)) });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.stack ?? error.message));
    page.on("console", message => {
      if (/view\.refused/u.test(message.text())) errors.push(message.text().slice(0, 600));
      if (message.type() !== "error" && message.type() !== "warning") return;
      const text = message.text(), at = message.location();
      console.log(`Browser ${message.type()}: ${text.slice(0, 600)} (${at.url.split("/").pop()}:${at.lineNumber})`);
      if (/TypeError|ReferenceError|is not a function|is not iterable|of undefined|of null/u.test(text)) errors.push(text.slice(0, 600));
    });
    const started = performance.now();
    let peak: number | undefined;
    const measureMemory = browser.browserType().name() === "chromium" && process.platform !== "win32";
    if (measureMemory) sample = setInterval(() => {
      try {
        const result = Bun.spawnSync(["ps", "-axo", "rss=,command="]);
        if (result.exitCode !== 0) return;
        const rows = result.stdout.toString().split("\n").filter(row => /ms-playwright\/chromium/u.test(row));
        peak = Math.max(peak ?? 0, rows.reduce((sum, row) => sum + Number.parseInt(row, 10), 0));
      } catch { clearInterval(sample); }
    }, 2000);
    const response = await page.goto(origin, { waitUntil: "commit", timeout: bootLimit });
    assert.ok(response?.ok(), "Raster did not return a successful entry response");
    await prepare(page);
    console.log(`Proof measurement: started in ${Math.round(performance.now() - started)} ms`);
    await body(page);
    const health = await page.evaluate("window.__h.faults()") as { stopped: boolean; log: string[] };
    assert.equal(health.stopped, false);
    assert.deepEqual(health.log.filter((line) => line !== "uncaught ResizeObserver loop completed with undelivered notifications."), []);
    assert.deepEqual(errors, []);
    const reported = errors.length;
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
    const open = measureMemory ? await footprint() : undefined;
    if (String(await page.evaluate(locale.startsWith("de") ? 'window.__h.menu("Datei", "Neu")' : 'window.__h.menu("File", "New")')) === "ok") {
      const discard = page.getByRole("button", { name: /^(Continue without saving|Ohne Speichern fortfahren)$/u }).first();
      if (await discard.waitFor({ timeout: 5000 }).then(() => true, () => false)) await discard.click();
      await page.waitForTimeout(8000);
      const closed = open === undefined ? undefined : await footprint();
      if (open !== undefined && closed !== undefined) console.log(`Proof measurement: this browser held ${open} MB with the document open, ${closed} MB after closing it`);
    }
    const closing = await page.evaluate("window.__h.faults()") as { log: string[] };
    for (const line of [...closing.log, ...errors.slice(reported)]) console.log(`While closing the document: ${line.slice(0, 300)}`);
    if (peak !== undefined) console.log(`Proof measurement: browser resident memory peaked at ${Math.round(peak / 1024)} MB`);
  } finally {
    clearInterval(sample);
    await context.close().catch(() => undefined);
  }
}

/** 🖼️ Proves PNG import, drawing and exact history on the mounted candidate. */
export async function verifyRasterSmoke(folder: string, signal?: AbortSignal, engine: "chromium" | "firefox" = "chromium"): Promise<void> {
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = engine === "firefox" ? await firefox.launch({ headless: true }) : await chromium.launch({ headless: true, args: chromiumArgs });
    const stop = () => { void browser.close().catch(() => undefined); };
    signal?.addEventListener("abort", stop, { once: true });
    try {
      await withReleasePage(browser, origin, "en-US", page => verifyRasterDrawing(page, { emptyExample, exportPixels, menu, waitForImport }, "Enter", "settled"));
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

/** 🖌️ Runs the separate settled-tool gate against a packed candidate. */
export async function verifyRasterSettledTools(folder: string, signal?: AbortSignal): Promise<void> {
  signal?.throwIfAborted();
  const { verifyRasterSettledToolsPage } = await import("./raster-settled-tools-gate.ts");
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    const browser = await chromium.launch({ headless: true, args: chromiumArgs });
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
    const browser = await chromium.launch({ headless: true, args: chromiumArgs });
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
  signal?.throwIfAborted();
  const { server, origin } = await serveStaticSite(resolve(folder));
  try {
    let browser: Browser | undefined;
    const sharedBrowser = async () => browser ??= await chromium.launch({ headless: true, args: chromiumArgs });
    const stop = () => { void browser?.close().catch(() => undefined); };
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
      { name: "Oversized photograph offer in German", locale: "de-DE", run: verifyGermanPictureOffer },
      { name: "Import without a failure notice", run: page => verifyImportNotice(page, drawing) },
      { name: "Marquee click without a drag", run: page => verifyMarqueeClick(page, drawing) },
      { name: "WebP, TIFF, BMP, GIF and JSON export", run: page => verifyFormats(page, drawing) },
      { name: "Document export and import", run: page => verifyDocumentRoundTrip(page, drawing) },
      { name: "Reload keeps work and saving", run: page => verifyReloadKeepsSaving(page, drawing) },
      { name: "New document", run: page => verifyNewDocument(page, drawing) },
      { name: "Theme, windows and a narrow window", run: verifyThemeAndLayout },
      { name: "Forty layers", run: page => verifyFortyLayers(page, drawing) },
      { name: "Placeholder while importing", run: page => verifyPendingPicture(page, drawing) },
      { name: "Space pan", run: page => verifySpacePan(page, drawing) },
      ...([[512, 384], [1600, 1200], [2000, 2000], [4000, 3000]] as const).map(([width, height]) => ({ name: `Import ${width}x${height}, undo, redo and reload`, run: (page: Page) => verifyImportSize(page, drawing, width, height) })),
    ];
    const scenarios = pageScenarios.map(({ name, locale, run }) => ({
      name, run: async () => {
        const fresh = await chromium.launch({ headless: true, args: chromiumArgs });
        try { await withReleasePage(fresh, origin, locale ?? "en-US", run); } finally { await fresh.close(); }
      },
    }));
    scenarios.push(
      { name: "Editable project archive", run: async () => verifyRasterArchive(await sharedBrowser(), origin) },
      { name: "JPEG and WebP downloads", run: async () => verifyRasterBitmapExports(await sharedBrowser(), origin) },
      { name: "PDF and SVG downloads", run: async () => verifyRasterDocumentExports(await sharedBrowser(), origin) },
    );
    try {
      const failures = [];
      const only = process.env.RASTER_SCENARIOS, repeat = Number(process.env.RASTER_REPEAT ?? 1);
      assert.ok(Number.isSafeInteger(repeat) && repeat > 0, "RASTER_REPEAT must be a positive integer");
      const filter = only ? new RegExp(only, "u") : undefined;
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
      signal?.removeEventListener("abort", stop);
      await browser?.close();
    }
  } finally {
    server.closeAllConnections();
    server.close();
  }
}

if (import.meta.main) {
  const { folder, mode } = parseRasterBrowserArgs(process.argv.slice(2));
  if (mode === "firefox-smoke") await verifyRasterSmoke(folder, undefined, "firefox");
  else await verifyRasterRelease(folder);
}
