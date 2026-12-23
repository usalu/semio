/** 🛤️ The first browser run of the raster editor as one path: every step reports pass or fail, its time and the console
 * errors it caused, and a failed step leaves the later ones running. Pixels come from the canvas and from the PNG export.
 *
 *   bun 🔬️raster-core-path.ts http://localhost:6060/            all steps
 *   bun 🔬️raster-core-path.ts http://localhost:6060/ clone crop only the named steps (plus opening and the document)
 *   bun 🔬️raster-core-path.ts --selftest                        the runner and its readings against a page of its own
 */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, type Locator, type Page } from "playwright";
import sharp from "sharp";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";
import { action, boot, browserArgs, downloadAction } from "./🔬️raster-check-driver.ts";
import { assertPixels, centred, decode, difference, frameTimes, pattern, watch, type Pixels } from "./🔬️raster-check-harness.ts";

const OUTPUT = join(import.meta.dir, "🗑️generated", "raster-core-path");

//#region 🔖️Runner
export type Step = { name: string; status: "passed" | "failed"; milliseconds: number; reason: string; consoleErrors: string[]; values: Record<string, unknown> };
type Watched = { consoleErrors: string[]; pageErrors: string[]; failedRequests: string[] };

/** 🏃️ Runs steps one after another; each is bounded by `limit`, and none of them stops the run. */
export function runner(watched: Watched) {
  const steps: Step[] = [];
  return {
    steps,
    async step(name: string, run: (values: Record<string, unknown>) => Promise<void>, limit = 180_000): Promise<boolean> {
      const values: Record<string, unknown> = {}, errors = watched.consoleErrors.length, pageErrors = watched.pageErrors.length, started = performance.now();
      let reason = "", expired: ReturnType<typeof setTimeout> | undefined;
      try {
        await Promise.race([run(values), new Promise<never>((_, reject) => { expired = setTimeout(() => reject(new Error(`exceeded ${limit / 1000} s`)), limit); })]);
        if (watched.pageErrors.length > pageErrors) reason = `uncaught page error: ${watched.pageErrors[pageErrors]}`;
      } catch (error) {
        reason = (error instanceof Error ? error.message : String(error)).replace(/\u001b\[[0-9;]*m/g, "").split("\n").slice(0, 4).join(" ").slice(0, 600);
      } finally { clearTimeout(expired); }
      const step: Step = { name, status: reason ? "failed" : "passed", milliseconds: Math.round(performance.now() - started), reason, consoleErrors: watched.consoleErrors.slice(errors), values };
      steps.push(step);
      console.log(`[${step.status.toUpperCase()}] ${name} (${step.milliseconds} ms)${reason ? `: ${reason}` : ""}`);
      for (const [key, value] of Object.entries(values)) console.log(`    ${key}: ${JSON.stringify(value)}`);
      for (const line of step.consoleErrors.slice(0, 5)) console.log(`    console error: ${line}`);
      return !reason;
    },
  };
}
//#endregion 🔖️Runner

//#region 🔖️Canvas
/** 🖼️ The pixels of a canvas element: read from the canvas itself, or, where a GPU canvas hands out nothing outside its
 * frame, from a capture of the element. */
export async function canvasPixels(canvas: Locator): Promise<Pixels & { from: "canvas" | "capture" }> {
  const read = await canvas.evaluate((element: HTMLCanvasElement) => {
    const copy = document.createElement("canvas");
    copy.width = element.width; copy.height = element.height;
    const context = copy.getContext("2d", { willReadFrequently: true })!;
    context.drawImage(element, 0, 0);
    const data = context.getImageData(0, 0, copy.width, copy.height).data;
    if (!data.some((value, index) => index % 4 === 3 && value > 0)) return null;
    let text = "";
    for (let index = 0; index < data.length; index += 32768) text += String.fromCharCode(...data.subarray(index, index + 32768));
    return { width: copy.width, height: copy.height, base64: btoa(text) };
  });
  if (read) return { data: Buffer.from(read.base64, "base64"), info: { width: read.width, height: read.height }, from: "canvas" };
  return { ...(await decode(await canvas.screenshot({ animations: "disabled" }))), from: "capture" };
}

const differing = (a: Pixels, b: Pixels) => difference(a, b).differing;

/** 📷️ An opaque picture that does not compress away: red rises to the right, green downwards, with noise in every channel. */
export function photo(side: number): Promise<Buffer> {
  const data = Buffer.alloc(side * side * 4);
  let seed = 2463534242;
  for (let at = 0; at < data.length; at += 4) {
    seed ^= seed << 13; seed >>>= 0; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0;
    const x = (at / 4) % side, y = Math.floor(at / 4 / side);
    data[at] = Math.min(255, Math.floor((x * 200) / side) + (seed & 31));
    data[at + 1] = Math.min(255, Math.floor((y * 200) / side) + ((seed >>> 8) & 31));
    data[at + 2] = 96 + ((seed >>> 16) & 63);
    data[at + 3] = 255;
  }
  return sharp(data, { raw: { width: side, height: side, channels: 4 } }).png().toBuffer();
}

/** 🔎️ How the area that changed between two readings of a canvas shows the photo's two gradients: the share of the canvas
 * that changed, and by how many levels red rises from its left to its right quarter and green from its top to its bottom. */
export function gradients(before: Pixels, after: Pixels) {
  const { width, height } = after.info;
  let left = width, top = height, right = -1, bottom = -1, changed = 0;
  for (let at = 0; at < after.data.length; at += 4) {
    if (before.info.width === width && Math.abs(after.data[at]! - before.data[at]!) + Math.abs(after.data[at + 1]! - before.data[at + 1]!) + Math.abs(after.data[at + 2]! - before.data[at + 2]!) < 12) continue;
    const x = (at / 4) % width, y = Math.floor(at / 4 / width);
    changed++; left = Math.min(left, x); top = Math.min(top, y); right = Math.max(right, x); bottom = Math.max(bottom, y);
  }
  if (right < 0) return { changedShare: 0, red: 0, green: 0 };
  const quarterX = Math.max(1, (right - left) >> 2), quarterY = Math.max(1, (bottom - top) >> 2);
  const mean = (x0: number, x1: number, y0: number, y1: number, channel: number) => {
    let sum = 0, count = 0;
    for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) { sum += after.data[(y * width + x) * 4 + channel]!; count++; }
    return sum / count;
  };
  return {
    changedShare: changed / (width * height),
    red: Math.round(mean(right - quarterX, right, top, bottom, 0) - mean(left, left + quarterX, top, bottom, 0)),
    green: Math.round(mean(left, right, bottom - quarterY, bottom, 1) - mean(left, right, top, top + quarterY, 1)),
  };
}

const appears = (seen: ReturnType<typeof gradients>) => seen.changedShare > 0.05 && seen.red > 25 && seen.green > 25;

/** 💬️ What the person is told: every alert, status and failure line now visible. */
const messages = (page: Page) => page.locator('[role="alert"]:visible, [role="status"]:visible').or(page.getByText(/fail|refus|too large|not supported|limit|nicht|zu groß|fehlgeschlagen/iu).filter({ visible: true }))
  .allInnerTexts().then((texts) => [...new Set(texts.map((text) => text.trim().replace(/\s+/g, " ").slice(0, 200)).filter(Boolean))].slice(0, 8), () => []);
//#endregion 🔖️Canvas

//#region 🔖️Path
async function corePath(address: string, wanted: readonly string[]) {
  const app = await import("./🔬️raster-check-app.ts");
  const watched: Watched = { consoleErrors: [], pageErrors: [], failedRequests: [] };
  const run = runner(watched);
  await mkdir(OUTPUT, { recursive: true });
  const browser = await chromium.launch({ channel: "chromium", headless: process.env.RASTER_BROWSER_HEADED !== "1", downloadsPath: OUTPUT, args: browserArgs });
  const context = await browser.newContext({ viewport: { width: 1600, height: 1050 }, locale: "en-US", acceptDownloads: true });
  await context.grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(address).origin });
  let page: Page = await context.newPage();
  const prepare = (next: Page) => { next.setDefaultTimeout(30_000); next.on("dialog", (dialog) => void dialog.accept()); watch(next, watched); };
  prepare(page);
  const step: typeof run.step = async (name, body, limit) => {
    if (wanted.length && !wanted.includes(name) && name !== "open" && name !== "new-document") return true;
    if (page.isClosed()) { page = await context.newPage(); prepare(page); await boot(page, address); }
    const passed = await run.step(name, body, limit);
    if (!passed) await page.screenshot({ path: join(OUTPUT, `${name}.png`), timeout: 8_000 }).catch(() => undefined);
    if (!passed) await page.mouse.up().catch(() => undefined);
    if (!passed) await page.keyboard.press("Escape").catch(() => undefined);
    return passed;
  };
  const shown = () => canvasPixels(app.surface(page).locator("canvas").first());
  const tree = async () => app.shape(await app.layers(page));
  const at = async (share: { x: number; y: number }) => { const box = await app.canvasBox(page); return { x: box.x + box.width * share.x, y: box.y + box.height * share.y }; };
  const overlay = () => app.surface(page).locator('canvas[aria-hidden="true"]').evaluateAll((list) => list.map((c) => (c as HTMLCanvasElement).toDataURL()).join("|"));
  const gesture = async (points: readonly { x: number; y: number }[], steps = 4, beforeRelease?: () => Promise<void>) => {
    await page.mouse.move(points[0]!.x, points[0]!.y);
    await page.mouse.down();
    for (const point of points.slice(1)) await page.mouse.move(point.x, point.y, { steps });
    await beforeRelease?.();
    await page.mouse.up();
  };
  const undoRedo = async (what: string, verb: "undo" | "redo", expected: Pixels) => {
    await action(page, verb);
    await app.expectSoon(async () => difference(await app.exportPng(page), expected).max <= 1, true, `${verb} of ${what}: exported pixels`, 60_000);
  };

  let painted: { before: Pixels; after: Pixels } | undefined;
  await step("open", async (values) => {
    await boot(page, address);
    const first = await shown();
    values.canvas = { ...first.info, readFrom: first.from };
  }, 240_000);
  await step("new-document", async () => {
    await app.blankDocument(page);
    await app.rename(page, await app.importImage(page, await pattern(512, 512), "paper.png"), "Paper");
    await app.deleteLayer(page, "Background");
    assertPixels(await app.exportPng(page), await decode(await pattern(512, 512)), "the imported picture", { max: 1 });
  });
  await step("paint-stroke", async (values) => {
    await app.selectLayer(page, "Paper");
    await app.utility(page, "b", "paintBrush");
    const before = await app.exportPng(page), screen = await shown(), key = await app.assetKey(page, "Paper");
    await gesture([await at({ x: 0.4, y: 0.4 }), await at({ x: 0.6, y: 0.5 }), await at({ x: 0.45, y: 0.6 })], 8);
    await app.expectChange(() => app.assetKey(page, "Paper"), key, "the stroke's pixels");
    const after = await app.exportPng(page);
    values.exportedPixelsChanged = differing(after, before);
    values.canvasPixelsChanged = differing(await shown(), screen);
    assert(differing(after, before) > 0, "the export did not change");
    assert(differing(await shown(), screen) > 0, "the canvas did not change");
    painted = { before, after };
  });
  await step("undo", async () => { assert(painted, "no stroke to undo"); await undoRedo("the stroke", "undo", painted.before); });
  await step("redo", async () => { assert(painted, "no stroke to redo"); await undoRedo("the stroke", "redo", painted.after); });
  let selected: { overlay: string; pixels: Pixels } | undefined;
  await step("select", async () => {
    await app.selectLayer(page, "Paper");
    await app.utility(page, "m", "selectMarquee");
    const empty = await overlay();
    await gesture([await at({ x: 0.4, y: 0.4 }), await at({ x: 0.6, y: 0.6 })]);
    await app.expectSoon(async () => (await overlay()) !== empty, true, "the selection outline", 30_000);
    selected = { overlay: await overlay(), pixels: await app.exportPng(page) };
  });
  await step("crop-to-selection", async (values) => {
    assert(selected, "no selection to crop to");
    const key = await app.assetKey(page, "Paper");
    await app.inspect(page, "Paper");
    await app.inspectorRow(page, "crop-to-selection", "Crop to Selection");
    await app.expectChange(() => app.assetKey(page, "Paper"), key, "Crop to Selection");
    const cropped = await app.exportPng(page);
    values.croppedSize = cropped.info;
    assert(cropped.info.width < selected.pixels.info.width || differing(cropped, selected.pixels) !== 0, "cropping changed nothing");
  });
  await step("undo-crop-restores-selection", async (values) => {
    assert(selected, "no selection was cropped");
    await undoRedo("Crop to Selection", "undo", selected.pixels);
    await app.utility(page, "m", "selectMarquee");
    await app.expectSoon(async () => (await overlay()) === selected!.overlay, true, "the selection after undo", 30_000);
    values.selection = "restored";
  });
  await step("retouch-clone", async (values) => {
    await app.selectLayer(page, "Paper");
    await app.utility(page, "s", "retouchClone");
    await app.editorOf(page).press("ControlOrMeta+d").catch(() => undefined);
    const before = await app.exportPng(page), key = await app.assetKey(page, "Paper"), source = await at({ x: 0.3, y: 0.3 });
    await page.keyboard.down("Alt");
    await page.mouse.click(source.x, source.y);
    await page.keyboard.up("Alt");
    let preview: Pixels | undefined;
    await gesture([await at({ x: 0.55, y: 0.55 }), await at({ x: 0.65, y: 0.6 })], 12, async () => { await page.waitForTimeout(500); preview = await decode(await app.surface(page).screenshot()); });
    await app.expectChange(() => app.assetKey(page, "Paper"), key, "the clone stroke");
    await page.waitForTimeout(1_000);
    const released = await decode(await app.surface(page).screenshot());
    values.previewAgainstReleasedOnScreen = difference(preview!, released).text;
    assert(differing(await app.exportPng(page), before) > 0, "the clone stroke changed nothing");
    await undoRedo("the clone stroke", "undo", before);
  });
  await step("add-and-reorder-layers", async () => {
    const paper = await pattern(512, 512), dot = await sharp({ create: { width: 128, height: 128, channels: 4, background: { r: 220, g: 40, b: 40, alpha: 1 } } }).png().toBuffer();
    await app.rename(page, await app.importImage(page, dot, "dot.png"), "Dot");
    await app.expectSoon(tree, "Paper,Dot", "the added layer on top");
    const above = await app.exportPng(page);
    await (await app.layerRow(page, "Paper")).dragTo(await app.layerRow(page, "Dot"), { targetPosition: { x: 40, y: 2 } });
    await app.expectSoon(tree, "Dot,Paper", "the reordered stack");
    const below = await app.exportPng(page);
    assert(differing(above, below) > 0, "reordering changed no pixel");
    assertPixels(below, await centred(512, 512, [dot, paper]), "the reordered stack against sharp", { max: 1 });
  });
  let saved: { name: string; bytes: Buffer; pixels: Pixels; tree: string } | undefined;
  await step("save", async (values) => {
    const pixels = await app.exportPng(page), layersNow = await tree();
    const file = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
    values.archiveBytes = file.bytes.length;
    saved = { ...file, pixels, tree: layersNow };
  });
  await step("reopen", async () => {
    assert(saved, "nothing was saved");
    await page.reload({ waitUntil: "commit" });
    await boot(page, address);
    const window = '[data-surface-window-kind-id="raster-composite"][data-surface-session-instance-id]';
    const previous = await page.locator(window).first().getAttribute("data-surface-session-instance-id");
    await app.chooseFile(page, () => action(page, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID), { name: saved!.name, mimeType: "application/octet-stream", buffer: saved!.bytes });
    const reopened = `${window}:not([data-surface-session-instance-id=${JSON.stringify(previous)}])`;
    const discard = page.getByRole("alertdialog", { name: "Unsaved changes", exact: true }).getByRole("button", { name: "Close and discard", exact: true });
    await page.locator(reopened).or(discard).first().waitFor({ timeout: 150_000 });
    if (await discard.isVisible()) await discard.press("Enter");
    await page.locator(reopened).waitFor({ timeout: 90_000 });
    await app.expectSoon(tree, saved.tree, "layers after reopening", 90_000);
    assertPixels(await app.exportPng(page), saved.pixels, "pixels after save and reopen");
  }, 300_000);

  for (const side of [500, 1000, 1500, 3000]) {
    await step(`large-import-${side}`, async (values) => {
      await app.blankDocument(page);
      const image = await photo(side);
      values.pngBytes = image.length;
      values.imageTextCharacters = Math.ceil(image.length / 3) * 4;
      const before = await shown();
      const started = performance.now();
      await app.chooseFile(page, () => action(page, "importPng"), { name: `photo-${side}.png`, mimeType: "image/png", buffer: image });
      let seen = gradients(before, before);
      while (!appears(seen) && performance.now() - started < 90_000) {
        await page.waitForTimeout(200);
        seen = gradients(before, await shown());
      }
      Object.assign(values, {
        visible: appears(seen),
        millisecondsUntilVisible: appears(seen) ? Math.round(performance.now() - started) : null,
        canvas: seen,
        layers: await tree(),
        surfaceAssetCharacters: (await app.surface(page).getAttribute("data-assets-json"))?.length ?? 0,
        messages: await messages(page),
      });
      assert(appears(seen), `the ${side} × ${side} picture did not appear within 90 s; the person sees: ${JSON.stringify(values.messages)}`);
    }, 150_000);
  }

  for (const side of [1500, 330]) {
    const label = side === 1500 ? "20 layers at 1500×1500" : "20 layers at 330×330 (the size that fits about 2.3 megapixels)";
    const built = await step(`timing-document-${side}`, async (values) => {
      await app.blankDocument(page);
      const image = await pattern(side, side);
      for (let index = 0; index < 20; index++) await app.importImage(page, image, `layer-${index}.png`, "image/png", 120_000);
      values.document = label;
    }, 900_000);
    if (!built) continue;
    await step(`timing-stroke-2000-points-${side}`, async (values) => {
      await app.utility(page, "b", "paintBrush");
      const box = await app.canvasBox(page);
      await page.mouse.move(box.x + box.width * 0.2, box.y + box.height * 0.2);
      await page.mouse.down();
      const result = await frameTimes(page, async () => {
        for (let index = 0; index < 2000; index++) await page.mouse.move(box.x + box.width * (0.2 + 0.6 * Math.abs(((index / 250) % 2) - 1)), box.y + box.height * (0.2 + 0.6 * (index / 2000)));
      });
      await page.mouse.up();
      Object.assign(values, { document: label, frameMilliseconds: result.frameInterval, longTasks: result.longTasks });
    }, 900_000);
    await step(`timing-layer-drag-${side}`, async (values) => {
      await app.utility(page, "v", "selectLayers");
      const from = await at({ x: 0.5, y: 0.5 });
      await page.mouse.move(from.x, from.y);
      await page.mouse.down();
      const result = await frameTimes(page, async () => { for (let index = 1; index <= 200; index++) await page.mouse.move(from.x + index, from.y + index / 2); });
      await page.mouse.up();
      Object.assign(values, { document: label, frameMilliseconds: result.frameInterval, longTasks: result.longTasks });
    }, 600_000);
    break;
  }
  await browser.close().catch(() => undefined);
  return { steps: run.steps, watched };
}
//#endregion 🔖️Path

//#region 🔖️Selftest
/** 🧪️ The runner, the canvas reading and the frame statistics against a page of its own; no app and no server. */
async function selftest() {
  const watched: Watched = { consoleErrors: [], pageErrors: [], failedRequests: [] };
  const run = runner(watched);
  const browser = await chromium.launch({ channel: "chromium", headless: true, args: browserArgs });
  const page = await (await browser.newContext()).newPage();
  watch(page, watched);
  await page.setContent(`<!doctype html><canvas id="art" width="40" height="20" style="width:40px;height:20px"></canvas><canvas id="empty" width="8" height="8" style="width:8px;height:8px;background:#00ff00"></canvas>
<script>const art = document.getElementById("art").getContext("2d"); art.fillStyle = "#2878dc"; art.fillRect(0, 0, 40, 20); art.clearRect(0, 0, 10, 20);</script>`);
  await run.step("reads a canvas", async (values) => {
    const pixels = await canvasPixels(page.locator("#art"));
    values.readFrom = pixels.from;
    assert.equal(pixels.from, "canvas");
    assert.deepEqual([...pixels.data.subarray(0, 4), ...pixels.data.subarray(20 * 4, 20 * 4 + 4)], [0, 0, 0, 0, 40, 120, 220, 255]);
  });
  await run.step("falls back to a capture", async () => {
    const pixels = await canvasPixels(page.locator("#empty"));
    assert.equal(pixels.from, "capture");
    assert.deepEqual([...pixels.data.subarray(0, 4)], [0, 255, 0, 255]);
  });
  await run.step("a failing step", async () => { await page.evaluate(() => console.error("expected")); await page.waitForTimeout(100); assert.equal(1, 2, "expected failure"); });
  await run.step("a step past its limit", async () => new Promise<void>(() => {}), 500);
  await run.step("still runs and times frames", async (values) => {
    const result = await frameTimes(page, async () => {
      await page.waitForTimeout(300);
      await page.evaluate(() => { const end = performance.now() + 120; while (performance.now() < end); });
      await page.waitForTimeout(300);
    });
    values.frames = result.frameInterval;
    assert((result.frameInterval as { max: number }).max >= 100, "the slow frame is missing");
  });
  await run.step("tells a shown photo from an empty canvas", async () => {
    const grey = { data: Buffer.alloc(120 * 80 * 4, 200), info: { width: 120, height: 80 } };
    const picture = await decode(await sharp(await photo(40)).toBuffer());
    const placed = await decode(await sharp(grey.data, { raw: { ...grey.info, channels: 4 } }).composite([{ input: await photo(40), left: 30, top: 20 }]).png().toBuffer());
    assert.equal(picture.info.width, 40);
    assert(appears(gradients(grey, placed)), JSON.stringify(gradients(grey, placed)));
    assert(!appears(gradients(grey, grey)));
  });
  await browser.close();
  assert.deepEqual(run.steps.map((step) => step.status), ["passed", "passed", "failed", "failed", "passed", "passed"]);
  assert.deepEqual(run.steps[2]!.consoleErrors, ["expected"]);
  console.log("[SELFTEST] the runner and its readings work");
}
//#endregion 🔖️Selftest

const [address, ...wanted] = process.argv.slice(2);
if (address === "--selftest") await selftest();
else {
  assert(address, "usage: bun 🔬️raster-core-path.ts <address> [step …] | --selftest");
  const { steps, watched } = await corePath(address, wanted);
  const failed = steps.filter((step) => step.status === "failed");
  await writeFile(join(OUTPUT, "result.json"), JSON.stringify({ address, steps, pageErrors: watched.pageErrors, failedRequests: watched.failedRequests }, null, 2));
  console.log(`[TOTAL] ${steps.length - failed.length} passed, ${failed.length} failed; details in ${join(OUTPUT, "result.json")}`);
  process.exit(failed.length ? 1 : 0);
}
