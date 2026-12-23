/** ✅️ The named browser checks of the raster editor.
 *  bun 🔬️raster-checks.ts <address> [name … | all]     bun 🔬️raster-checks.ts --list */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "playwright";
import sharp from "sharp";
import { decodeDocumentArchiveBytes } from "@semio-tech/framework-os";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";
import { action, boot, composite, downloadAction, readDownload, verifyExampleWindows, waitForImportedAsset } from "./🔬️raster-check-driver.ts";
import { assertPixels, centred, decode, difference, frameTimes, NotChecked, paintLatency, pattern, readClipboardImage, report, runCheck, solid, statistics, timed, writeClipboardImage, type Check, type CheckContext, type Pixels, type Result } from "./🔬️raster-check-harness.ts";
import * as app from "./🔬️raster-check-app.ts";

const SUBSET = "../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any";
const BLUE = [40, 120, 220] as const;
const WHITE = [255, 255, 255] as const;

//#region 🔖️Shared
const hash = (pixels: Pixels) => createHash("sha256").update(pixels.data).update(`${pixels.info.width}x${pixels.info.height}`).digest("hex");

async function canvasColours(page: Page, selector: string) {
  const canvas = page.locator(selector).filter({ visible: true }).first().locator("canvas").first();
  await canvas.waitFor();
  const colours = async () => {
    const { data } = await decode(await canvas.screenshot({ animations: "disabled" }));
    const seen = new Set<number>();
    for (let i = 0; i < data.length; i += 4) seen.add((data[i]! >> 3) * 1024 + (data[i + 1]! >> 3) * 32 + (data[i + 2]! >> 3));
    return seen.size;
  };
  await app.expectSoon(async () => (await colours()) >= 8, true, `${selector} shows no image content`);
}

/** 🧮️ Runs every step, then fails with all broken ones. */
function steps() {
  const failures: string[] = [];
  return {
    async step(name: string, run: () => Promise<void>) {
      try { await run(); return true; } catch (error) {
        if (error instanceof NotChecked) throw error;
        failures.push(`${name}: ${(error as Error).message.split("\n")[0]}`);
        return false;
      }
    },
    finish() { assert.equal(failures.length, 0, failures.join(" | ")); },
  };
}

/** ⏪️ Undo must show `before` again, redo `after`. */
async function undoRedo(page: Page, context: CheckContext, what: string, before: { tree: string; pixels: Pixels }, after: { tree: string; pixels: Pixels }) {
  for (const [verb, state] of [["undo", before], ["redo", after]] as const) {
    await action(page, verb);
    await app.expectSoon(async () => app.shape(await app.layers(page)), state.tree, `${verb} of ${what}: layers`);
    assertPixels(await app.exportPng(page), state.pixels, `${verb} of ${what}: pixels`, { max: 1 });
    context.observed(`${verb} of ${what}`);
  }
}

async function snapshot(page: Page) {
  return { tree: app.shape(await app.layers(page)), pixels: await app.exportPng(page) };
}

async function selectionOverlay(page: Page) {
  return app.surface(page).locator('canvas[aria-hidden="true"]').evaluateAll((list) => list.map((c) => (c as HTMLCanvasElement).toDataURL()).join("|"));
}

async function exportShell(page: Page, verb: string, label: string, form?: (page: Page) => Promise<void>) {
  const download = page.waitForEvent("download", { timeout: 600_000 });
  download.catch(() => undefined);
  await app.runPalette(page, label, verb);
  const execute = page.locator(`[id$="${verb}-execute"]:visible, [id$=".${verb}.execute"]:visible`).or(page.getByRole("button", { name: /^(Execute|Ausführen)$/u })).first();
  if (await execute.waitFor({ timeout: 4_000 }).then(() => true, () => false)) {
    await form?.(page);
    await execute.press("Enter");
  } else if (form) throw new NotChecked(`${label} opened no argument form`);
  const file = await download;
  return { name: file.suggestedFilename(), bytes: await readDownload(file) };
}

async function reopen(page: Page, archive: { name: string; bytes: Buffer }) {
  const window = '[data-surface-window-kind-id="raster-composite"][data-surface-session-instance-id]';
  const previous = await page.locator(window).first().getAttribute("data-surface-session-instance-id");
  await app.chooseFile(page, () => action(page, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID), { name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
  const selector = `${window}:not([data-surface-session-instance-id=${JSON.stringify(previous)}]) ${composite}`;
  const discard = page.getByRole("alertdialog", { name: "Unsaved changes", exact: true }).getByRole("button", { name: "Close and discard", exact: true });
  await page.locator(selector).or(discard).first().waitFor({ timeout: 150_000 });
  if (await discard.isVisible()) await discard.press("Enter");
  await page.locator(selector).waitFor({ timeout: 90_000 });
  return selector;
}

/** 🎯️ One blue square of 80 on white of 200, selected by colour range. */
async function selectedSquare(context: CheckContext) {
  const page = await app.open(context);
  const art = await sharp(await solid(200, 200, WHITE)).composite([{ input: await solid(80, 80, BLUE), left: 60, top: 60 }]).png().toBuffer();
  await app.stack(page, [["Art", art]]);
  await app.inspect(page, "Art");
  await app.commit(app.inspectorInput(page, "foreground", "Foreground"), "#2878dc");
  const original = await app.exportPng(page);
  assertPixels(original, await decode(art), "prepared square");
  return { page, art, original };
}

async function selectColour(page: Page) {
  await app.inspect(page, "Art");
  await app.inspectorRow(page, "select-none", "Deselect").catch(() => undefined);
  const empty = await selectionOverlay(page);
  await app.inspectorRow(page, "select-color-range", "Select Color Range");
  await app.expectChange(() => selectionOverlay(page), empty, "Select Color Range drew no selection");
}

async function refine(page: Page, key: string, label: string) {
  const previous = await selectionOverlay(page);
  await app.inspectorRow(page, key, label);
  await app.expectChange(() => selectionOverlay(page), previous, `${label} left the selection outline unchanged`);
}

async function invertSelected(page: Page) {
  const before = await app.assetKey(page, "Art");
  await app.inspectorRow(page, "invert", "Invert Pixels");
  await app.expectChange(() => app.assetKey(page, "Art"), before, "Invert Pixels");
  const pixels = await app.exportPng(page);
  await action(page, "undo");
  await app.expectSoon(() => app.assetKey(page, "Art"), before, "undo of Invert Pixels");
  return pixels;
}

/** 🔳️ White 200 with the blue 80 square, inverted inside a centred square of `side`. */
async function invertedWithin(side: number) {
  const inner = Math.min(side, 80);
  const layers = [await solid(200, 200, WHITE), await solid(80, 80, BLUE)];
  const flipped = [await solid(side, side, [0, 0, 0]), await solid(inner, inner, [215, 135, 35])];
  if (side >= 80) return centred(200, 200, [...layers, ...flipped]);
  return centred(200, 200, [...layers, flipped[1]!]);
}
//#endregion 🔖️Shared

const checks: Check[] = [];
const check = (name: string, title: string, run: Check["run"], extra: Partial<Check> = {}) => checks.push({ name, title, run, ...extra });

//#region 🔖️WindowsAndExamples
check("windows", "every raster window renders with content", async (context) => {
  const page = await app.open(context);
  const all = steps();
  await all.step("composite", async () => { await canvasColours(page, composite); context.observed("composite canvas"); });
  await all.step("navigator", async () => { await canvasColours(page, '[data-view-mode="navigator"][data-layers-json]'); context.observed("navigator canvas"); });
  await all.step("Artifact panel", async () => {
    await app.panel(page, "Artifact", true);
    for (const layer of await app.layers(page)) await app.row(page, layer.id).waitFor();
    context.observed("artifact rows");
    await app.panel(page, "Artifact", false);
  });
  await all.step("Catalogue panel", async () => {
    await app.panel(page, "Catalogue", true);
    await page.getByText("pixel — paintable bitmap layer", { exact: true }).first().waitFor();
    context.observed("catalogue rows");
    await app.panel(page, "Catalogue", false);
  });
  await all.step("Masks panel", async () => {
    await app.panel(page, "Masks", true);
    await page.getByText("No masks", { exact: true }).first().waitFor();
    context.observed("masks panel");
    await app.panel(page, "Masks", false);
  });
  await all.step("Inspection panel", async () => {
    await app.inspect(page, "Backdrop");
    context.observed("inspection shows the layer");
    await app.panel(page, "Inspection", false);
  });
  await all.step("viewer windows", async () => {
    await page.locator('[id="playground.navbar.roles.viewer"]').press("Enter");
    for (const kind of ["framework.window.image", "raster-view-navigator"]) await canvasColours(page, `[data-surface-role="viewer"][data-surface-window-kind-id="${kind}"] [data-layers-json]`);
    context.observed("viewer image and navigator");
  });
  all.finish();
});

check("examples", "every example loads and can be switched to and back", async (context) => {
  const page = await app.open(context);
  const demo = await app.exportPng(page);
  await verifyExampleWindows(page);
  context.observed("Demo and Emblem Study render in editor and viewer");
  for (const [label, tree] of [["Emblem Study", "Emblem"], ["No example", "Background"], ["Demo", "Backdrop,Brighten"], ["Emblem Study", "Emblem"], ["Demo", "Backdrop,Brighten"]] as const) {
    await app.chooseExample(page, label);
    await app.expectSoon(async () => app.shape(await app.layers(page)), tree, `layers of ${label}`, 90_000);
  }
  assertPixels(await app.exportPng(page), demo, "Demo after switching away and back");
  context.observed("Demo pixels identical after switching back");
});
//#endregion 🔖️WindowsAndExamples

//#region 🔖️ImportExport
async function checkImportedJpeg(context: CheckContext, jpeg: Buffer, name: string) {
  const page = await app.open(context);
  await app.blankDocument(page);
  await app.importImage(page, jpeg, name, "image/jpeg");
  const upright = await sharp(jpeg).rotate().png().toBuffer();
  const meta = await sharp(upright).metadata();
  const actual = await app.exportPng(page);
  const expected = await centred(512, 512, [upright]);
  const box = { left: Math.floor((512 - meta.width!) / 2), top: Math.floor((512 - meta.height!) / 2), width: meta.width!, height: meta.height! };
  const region = async (pixels: Pixels) => sharp(pixels.data, { raw: { ...pixels.info, channels: 4 } }).extract(box).raw().toBuffer({ resolveWithObject: true });
  const inside = assertPixels(await region(actual), await region(expected), `${name} against sharp`, { max: 6, mean: 1 });
  context.note(`${name}: decoder difference ${inside.text}`);
  assertPixels(actual, expected, `${name} placement`, { max: 6, mean: 0.5 });
  context.observed(`${name} equals sharp within max 6, mean 1`);
  await action(page, "undo");
  await app.expectSoon(async () => app.shape(await app.layers(page)), "Background", `undo of importing ${name}`);
}

check("import-jpeg", "JPEG import equals the sharp decode (max 6, mean 1 per channel)", async (context) => {
  await checkImportedJpeg(context, await sharp(await pattern(96, 64)).jpeg({ quality: 95, chromaSubsampling: "4:4:4" }).toBuffer(), "photo.jpg");
});

check("import-jpeg-orientation", "a rotated JPEG arrives upright", async (context) => {
  await checkImportedJpeg(context, await sharp(await pattern(96, 64)).withMetadata({ orientation: 6 }).jpeg({ quality: 95, chromaSubsampling: "4:4:4" }).toBuffer(), "rotated.jpg");
});

check("import-gif", "GIF import shows exactly the first frame", async (context) => {
  const frame = async (left: readonly number[], right: readonly number[]) => sharp(await solid(64, 48, left)).composite([{ input: await solid(32, 48, right), left: 32, top: 0 }]).png().toBuffer();
  const gif = await sharp([await frame([255, 0, 0], [0, 0, 255]), await frame([0, 255, 0], [0, 255, 0])], { join: { animated: true } }).gif().toBuffer();
  assert.equal((await sharp(gif).metadata()).pages, 2, "the fixture GIF must be animated");
  const page = await app.open(context);
  await app.blankDocument(page);
  await app.importImage(page, gif, "two-frames.gif", "image/gif");
  assertPixels(await app.exportPng(page), await centred(512, 512, [await sharp(gif).png().toBuffer()]), "GIF first frame against sharp");
  context.observed("GIF first frame equals sharp exactly");
});

async function exportScene(context: CheckContext) {
  const page = await app.open(context);
  const base = await pattern(200, 120);
  const veil = await solid(80, 80, [40, 200, 90, 128]);
  await app.stack(page, [["Base", base], ["Veil", veil]]);
  return { page, expected: await centred(200, 120, [base, veil]) };
}

check("export-png", "PNG export equals the sharp composite (max 1)", async (context) => {
  const { page, expected } = await exportScene(context);
  assertPixels(await app.exportPng(page), expected, "PNG export", { max: 1, mean: 0.2 });
  context.observed("PNG export equals sharp");
});

async function checkJpegExport(page: Page, context: CheckContext, expected: Pixels, background: string, file: { name: string; bytes: Buffer }) {
  assert.match(file.name, /\.jpe?g$/i);
  assert.equal((await sharp(file.bytes).metadata()).format, "jpeg");
  const flat = await sharp(expected.data, { raw: { ...expected.info, channels: 4 } }).flatten({ background }).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  return { actual: await decode(file.bytes), flat };
}

check("export-jpeg", "JPEG export equals the sharp composite on white (quality 90: mean 2, max 40)", async (context) => {
  const { page, expected } = await exportScene(context);
  const { actual, flat } = await checkJpegExport(page, context, expected, "#ffffff", await exportShell(page, "exportJpeg", "Export JPEG"));
  const result = assertPixels(actual, flat, "JPEG export", { max: 40, mean: 2 });
  context.note(`JPEG q90 difference: ${result.text}`);
  context.observed("JPEG export within tolerance");
});

check("export-jpeg-options", "JPEG quality and background colour are applied (quality 60: mean 4, max 70)", async (context) => {
  const page = await app.open(context);
  await app.blankDocument(page);
  const base = await pattern(96, 64);
  await app.importImage(page, base);
  const file = await exportShell(page, "exportJpeg", "Export JPEG", async (form) => {
    const field = (id: string) => form.locator(`input[id$=".arg.${id}"]:visible, [id$=".arg.${id}"]:visible input`);
    const quality = field("quality").or(form.getByRole("spinbutton", { name: "Quality", exact: true })).or(form.getByRole("textbox", { name: "Quality", exact: true })).first();
    const background = field("background").or(form.getByRole("textbox", { name: "Background Colour (#rrggbb)", exact: true })).first();
    if (!(await quality.count()) || !(await background.count())) throw new NotChecked("the form has no fields named Quality and Background Colour (#rrggbb)");
    await quality.fill("60");
    await background.fill("#336699");
  });
  const { actual, flat } = await checkJpegExport(page, context, await centred(512, 512, [base]), "#336699", file);
  assertPixels(actual, flat, "JPEG export with options", { max: 70, mean: 4 });
  context.observed("background and quality");
});
//#endregion 🔖️ImportExport

//#region 🔖️Clipboard
check("clipboard-layer", "copy, cut and paste of a layer inside the app", async (context) => {
  const page = await app.open(context);
  await app.blankDocument(page);
  const source = await pattern(96, 96);
  await app.rename(page, await app.importImage(page, source), "Square");
  await app.selectLayer(page, "Square");
  await app.panel(page, "Inspection", false);
  const editor = app.editorOf(page);
  const full = await app.exportPng(page);
  const all = steps();
  await all.step("copy", async () => {
    await page.evaluate(() => navigator.clipboard.writeText(""));
    await editor.focus();
    await editor.press("ControlOrMeta+c");
    await app.expectSoon(async () => (await readClipboardImage(page)) !== null, true, "copy put no image/png on the system clipboard", 30_000);
    assertPixels(await decode((await readClipboardImage(page))!), await decode(source), "copied PNG");
    context.observed("copy publishes the layer's pixels");
  });
  await all.step("paste", async () => {
    await editor.focus();
    await editor.press("ControlOrMeta+v");
    await app.expectSoon(async () => app.shape(await app.layers(page)), "Background,Square,Square", "paste must add a layer of the same name");
    assertPixels(await app.exportPng(page), full, "after paste");
    await action(page, "undo");
    await app.expectSoon(async () => app.shape(await app.layers(page)), "Background,Square", "undo of paste");
    context.observed("paste and its undo");
  });
  await all.step("cut and paste back", async () => {
    await app.selectLayer(page, "Square");
    await editor.focus();
    await editor.press("ControlOrMeta+x");
    await app.expectSoon(async () => app.shape(await app.layers(page)), "Background", "cut must remove the layer");
    assertPixels(await app.exportPng(page), await centred(512, 512, []), "after cut");
    await editor.focus();
    await editor.press("ControlOrMeta+v");
    await app.expectSoon(async () => app.shape(await app.layers(page)), "Background,Square", "paste after cut");
    assertPixels(await app.exportPng(page), full, "pasted pixels");
    context.observed("cut then paste restores the pixels");
  });
  all.finish();
});

check("clipboard-system-image", "an image pasted from the system clipboard becomes a layer", async (context) => {
  const page = await app.open(context);
  await app.blankDocument(page);
  const image = await solid(80, 40, [200, 40, 160]);
  await writeClipboardImage(page, image);
  const before = new Set((await app.layers(page)).map((layer) => layer.id));
  const editor = app.editorOf(page);
  await editor.focus();
  await editor.press("ControlOrMeta+v");
  await app.addedLayer(page, before, "pasting a system image");
  assertPixels(await app.exportPng(page), await centred(512, 512, [image]), "pasted system image");
  context.observed("pasted pixels equal the clipboard image");
  await action(page, "undo");
  await app.expectSoon(async () => app.shape(await app.layers(page)), "Background", "undo of the image paste");
  context.observed("one undo removes it");
});
//#endregion 🔖️Clipboard

//#region 🔖️Layers
async function threeSquares(context: CheckContext) {
  const page = await app.open(context);
  const red = await solid(200, 200, [220, 40, 40]), green = await solid(140, 140, [40, 180, 80]), blue = await solid(80, 80, BLUE);
  await app.stack(page, [["red", red], ["green", green], ["blue", blue]]);
  const picture = (...order: Buffer[]) => centred(200, 200, order);
  const start = await snapshot(page);
  assertPixels(start.pixels, await picture(red, green, blue), "prepared stack", { max: 1 });
  return { page, red, green, blue, picture, start };
}

/** 🧲️ For checks of other commands: pointer multi-selection, else the Extend Selection Down shortcut (`upper` is listed above `lower`). */
async function selectPair(context: CheckContext, page: Page, lower: string, upper: string) {
  try { await selectBoth(page, lower, upper); } catch (error) {
    context.note(`pointer multi-selection failed (see layers-multi-select), used alt+shift+arrowdown: ${(error as Error).message.split("\n")[0]}`);
    await app.selectLayer(page, upper);
    const editor = app.editorOf(page);
    await editor.focus();
    await editor.press("Alt+Shift+ArrowDown");
    await app.expectSoon(() => app.selected(page), [lower, upper].sort(), "extending the selection by keyboard", 10_000);
  }
}

async function selectBoth(page: Page, first: string, second: string) {
  await app.selectLayer(page, first);
  const other = await app.layerRow(page, second);
  for (const modifier of ["ControlOrMeta", "Shift"] as const) {
    if ((await other.getAttribute("aria-selected")) !== "true") await other.click({ modifiers: [modifier] });
    await page.waitForTimeout(500);
  }
  await app.expectSoon(() => app.selected(page), [first, second].sort(), "multi-selection", 10_000);
}

check("layers-drag-reorder", "dragging a row reorders the stack, with undo and redo", async (context) => {
  const { page, red, green, blue, picture, start } = await threeSquares(context);
  const top = await app.layerRow(page, "blue");
  await (await app.layerRow(page, "red")).dragTo(top, { targetPosition: { x: 40, y: 2 } });
  await app.expectSoon(async () => app.shape(await app.layers(page)), "green,blue,red", "drop above the top row");
  const moved = await snapshot(page);
  assertPixels(moved.pixels, await picture(green, blue, red), "after the drag", { max: 1 });
  context.observed("drag reorders the visible result");
  await undoRedo(page, context, "drag reorder", start, moved);
});

check("layers-multi-select", "two layers can be selected together and acted on", async (context) => {
  const { page, start } = await threeSquares(context);
  await selectBoth(page, "green", "blue");
  context.observed("both rows report selected");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "lower", "Move Layers Down");
  await app.expectSoon(async () => app.shape(await app.layers(page)), "green,blue,red", "Move Layers Down acts on the whole selection");
  await undoRedo(page, context, "moving a selection", start, await snapshot(page));
});

check("layers-group-ungroup", "group and ungroup keep the picture, with undo and redo", async (context) => {
  const { page, start } = await threeSquares(context);
  await selectPair(context, page, "green", "blue");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "group", "Group Layers");
  await app.expectSoon(async () => /^red,[^,()]+\(green,blue\)$/.test(app.shape(await app.layers(page))), true, "group of green and blue");
  const grouped = await snapshot(page);
  assertPixels(grouped.pixels, start.pixels, "grouping must not change the picture", { max: 1 });
  await undoRedo(page, context, "group", start, grouped);
  const group = (await app.layers(page)).find((layer) => layer.children)!.name;
  await app.selectLayer(page, group);
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "ungroup", "Ungroup Layers");
  await app.expectSoon(async () => app.shape(await app.layers(page)), "red,green,blue", "ungroup");
  const ungrouped = await snapshot(page);
  assertPixels(ungrouped.pixels, start.pixels, "ungrouping", { max: 1 });
  await undoRedo(page, context, "ungroup", grouped, ungrouped);
});

check("layers-drop-into-group", "a layer goes into a group by dropping on its row and by the Move into row", async (context) => {
  const { page, red, green, blue, picture } = await threeSquares(context);
  await selectPair(context, page, "green", "blue");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "group", "Group Layers");
  await app.expectSoon(async () => (await app.layers(page)).length, 2, "group of green and blue");
  const group = (await app.layers(page)).find((layer) => layer.children)!;
  const grouped = await snapshot(page);
  const inside = `${group.name}(green,blue,red)`;
  const target = await app.layerRow(page, group.name);
  const box = (await target.boundingBox())!;
  await (await app.layerRow(page, "red")).dragTo(target, { targetPosition: { x: 40, y: box.height / 2 } });
  await app.expectSoon(async () => app.shape(await app.layers(page)), inside, "drop on the middle of a group row");
  const dropped = await snapshot(page);
  assertPixels(dropped.pixels, await picture(green, blue, red), "red on top inside the group", { max: 1 });
  context.observed("drop into a group");
  await undoRedo(page, context, "drop into a group", grouped, dropped);
  await action(page, "undo");
  await app.selectLayer(page, "red");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, `move-into.${group.id}`, `Move into ${group.name}`);
  await app.expectSoon(async () => app.shape(await app.layers(page)), inside, "Move into row");
  assertPixels(await app.exportPng(page), dropped.pixels, "picture after Move into", { max: 1 });
  context.observed("Move into row");
});

check("layers-move", "move up and move down change the picture, with undo and redo", async (context) => {
  const { page, red, green, blue, picture, start } = await threeSquares(context);
  await app.selectLayer(page, "red");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "raise", "Move Layers Up");
  await app.expectSoon(async () => app.shape(await app.layers(page)), "green,red,blue", "move up");
  const raised = await snapshot(page);
  assertPixels(raised.pixels, await picture(green, red, blue), "after move up", { max: 1 });
  await undoRedo(page, context, "move up", start, raised);
  await app.selectLayer(page, "red");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "lower", "Move Layers Down");
  await app.expectSoon(async () => app.shape(await app.layers(page)), "red,green,blue", "move down");
  const lowered = await snapshot(page);
  assertPixels(lowered.pixels, await picture(red, green, blue), "after move down", { max: 1 });
  await undoRedo(page, context, "move down", raised, lowered);
});

check("layers-merge", "merging the selection keeps the picture, with undo and redo", async (context) => {
  const { page, green, blue, start } = await threeSquares(context);
  await selectPair(context, page, "green", "blue");
  await app.panel(page, "Inspection", true);
  await app.inspectorRow(page, "merge", "Merge Selected Layers");
  await app.expectSoon(async () => (await app.layers(page)).length, 2, "merge must leave two layers", 120_000);
  const merged = await snapshot(page);
  assertPixels(merged.pixels, start.pixels, "merging must not change the picture", { max: 1 });
  await undoRedo(page, context, "merge", start, merged);
  await app.deleteLayer(page, "red");
  assertPixels(await app.exportPng(page), await centred(140, 140, [green, blue]), "the merged layer alone", { max: 1 });
  context.observed("merged pixels equal the two layers");
});
//#endregion 🔖️Layers

//#region 🔖️SelectionBlendCrop
check("selection-refinement", "colour range, grow, shrink, radius, invert and feather", async (context) => {
  const { page, original } = await selectedSquare(context);
  const all = steps();
  const exact = async (name: string, side: number, run: () => Promise<void>) => all.step(name, async () => {
    await selectColour(page);
    await run();
    assertPixels(await invertSelected(page), await invertedWithin(side), name, { max: 1 });
    context.observed(name);
  });
  await exact("colour range", 80, async () => {});
  await exact("grow by 4", 88, () => refine(page, "select-grow", "Grow Selection"));
  await exact("shrink by 4", 72, () => refine(page, "select-shrink", "Shrink Selection"));
  await all.step("invert selection", async () => {
    await selectColour(page);
    await refine(page, "select-invert", "Invert Selection");
    assertPixels(await invertSelected(page), await centred(200, 200, [await solid(200, 200, [0, 0, 0]), await solid(80, 80, BLUE)]), "inverted selection", { max: 1 });
    context.observed("invert selection");
  });
  await all.step("feather", async () => {
    await selectColour(page);
    await refine(page, "select-feather", "Feather Selection");
    const actual = await invertSelected(page);
    const mask = await sharp({ create: { width: 200, height: 200, channels: 3, background: "#000000" } }).composite([{ input: await solid(80, 80, WHITE), left: 60, top: 60 }]).png().toBuffer();
    const coverage = await sharp(mask).blur({ sigma: 2, precision: "float", minAmplitude: 0.001 }).extractChannel(0).raw().toBuffer();
    const expected = { data: Buffer.from(original.data), info: original.info };
    for (let i = 0; i < coverage.length; i++) for (let c = 0; c < 3; c++) { const value = original.data[i * 4 + c]!; expected.data[i * 4 + c] = Math.round(value + ((255 - 2 * value) * coverage[i]!) / 255); }
    assertPixels(actual, expected, "feather against sharp.blur", { max: 8, mean: 1 });
    context.observed("feather");
  });
  await all.step("radius 10", async () => {
    await app.inspect(page, "Art");
    await app.commit(app.inspectorInput(page, "selection-radius", "Selection radius"), "10");
    await selectColour(page);
    await refine(page, "select-grow", "Grow Selection");
    assertPixels(await invertSelected(page), await invertedWithin(100), "grow by 10", { max: 1 });
    context.observed("radius 10");
  });
  all.finish();
}, { timeout: 900_000 });

const BLEND = [["multiply", "Multiply"], ["screen", "Screen"], ["overlay", "Overlay"], ["darken", "Darken"], ["lighten", "Lighten"], ["colorDodge", "Color dodge"], ["colorBurn", "Color burn"], ["hardLight", "Hard light"], ["softLight", "Soft light"], ["difference", "Difference"], ["exclusion", "Exclusion"], ["hue", "Hue"], ["saturation", "Saturation"], ["color", "Color"], ["luminosity", "Luminosity"], ["normal", "Normal"]] as const;

check("blend-modes", "all 16 blend modes against librsvg feBlend (max 2; dodge and burn 5)", async (context) => {
  const colour = (i: number) => [[40, 90, 160, 210][i % 4]!, [200, 130, 60, 100][Math.floor(i / 4)]!, [70, 220, 30, 150][(i + Math.floor(i / 4)) % 4]!];
  const back = Array.from({ length: 16 }, (_, i) => colour(i)), front = Array.from({ length: 16 }, (_, i) => colour((i * 7 + 3) % 16));
  const tiles = async (colours: number[][]) => sharp(await solid(128, 128, WHITE)).composite(await Promise.all(colours.map(async (c, i) => ({ input: await solid(32, 32, c), left: (i % 4) * 32, top: Math.floor(i / 4) * 32 })))).png().toBuffer();
  const oracle = async (mode: string) => {
    if (mode === "normal") return decode(await tiles(front));
    const css = mode.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase());
    const cells = back.map((b, i) => `<filter id="f${i}" x="${(i % 4) * 32}" y="${Math.floor(i / 4) * 32}" width="32" height="32" filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB"><feFlood flood-color="rgb(${b})" result="back"/><feFlood flood-color="rgb(${front[i]})" result="front"/><feBlend in="front" in2="back" mode="${css}"/></filter><rect x="${(i % 4) * 32}" y="${Math.floor(i / 4) * 32}" width="32" height="32" filter="url(#f${i})"/>`).join("");
    return decode(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128">${cells}</svg>`));
  };
  const page = await app.open(context);
  await app.stack(page, [["Back", await tiles(back)], ["Front", await tiles(front)]]);
  const all = steps();
  const entry = async () => JSON.stringify(await app.layerNamed(page, "Front"));
  for (const [mode, label] of BLEND) {
    await all.step(label, async () => {
      await app.inspect(page, "Front");
      const previous = await entry();
      await app.choose(page, "Blend mode", label);
      await app.expectChange(entry, previous, `choosing ${label}`, 30_000);
      assertPixels(await app.exportPng(page), await oracle(mode), label, { max: mode === "colorDodge" || mode === "colorBurn" ? 5 : 2 });
      context.observed(label);
    });
  }
  await all.step("undo and redo of the last mode change", async () => {
    await action(page, "undo");
    assertPixels(await app.exportPng(page), await oracle("luminosity"), "undo", { max: 2 });
    await action(page, "redo");
    assertPixels(await app.exportPng(page), await oracle("normal"), "redo", { max: 2 });
  });
  all.finish();
}, { timeout: 900_000 });

check("crop", "crop to selection and crop by numbers, with undo and redo", async (context) => {
  const { page, art, original } = await selectedSquare(context);
  const tree = app.shape(await app.layers(page));
  await selectColour(page);
  let previous = await app.assetKey(page, "Art");
  await app.inspectorRow(page, "crop-to-selection", "Crop to Selection");
  await app.expectChange(() => app.assetKey(page, "Art"), previous, "Crop to Selection");
  const cropped = await snapshot(page);
  assertPixels(cropped.pixels, await decode(await solid(80, 80, BLUE)), "crop to selection");
  context.observed("crop to selection");
  await undoRedo(page, context, "crop to selection", { tree, pixels: original }, cropped);
  await action(page, "undo");
  await app.inspect(page, "Art");
  for (const [key, label, value] of [["width", "Pixel width", "90"], ["height", "Pixel height", "60"], ["x", "Crop X", "30"], ["y", "Crop Y", "40"]] as const) await app.commit(app.inspectorInput(page, `image-grid-${key}`, label), value);
  previous = await app.assetKey(page, "Art");
  await app.inspectorRow(page, "crop-pixels", "Crop Pixels");
  await app.expectChange(() => app.assetKey(page, "Art"), previous, "Crop Pixels");
  assertPixels(await app.exportPng(page), await decode(await sharp(art).extract({ left: 30, top: 40, width: 90, height: 60 }).png().toBuffer()), "crop by numbers against sharp.extract");
  context.observed("crop by numbers");
});
//#endregion 🔖️SelectionBlendCrop

//#region 🔖️Persistence
check("stroke-persistence", "a long stroke and 100 strokes survive save, reload and reopen", async (context) => {
  const page = await app.open(context);
  page.on("dialog", (dialog) => void dialog.accept());
  await app.blankDocument(page);
  await app.rename(page, await app.importImage(page, await solid(512, 512, WHITE)), "Paper");
  await app.inspect(page, "Paper");
  await app.commit(app.inspectorInput(page, "foreground", "Foreground"), "#2878dc");
  await app.panel(page, "Inspection", false);
  await app.panel(page, "Artifact", false);
  await app.utility(page, "b", "paintBrush");
  for (let i = 0; i < 30; i++) await app.editorOf(page).press("[");
  const box = await app.canvasBox(page);
  const cx = box.x + box.width / 2, cy = box.y + box.height / 2;
  const long = [{ x: cx - 100, y: cy - 100 }, ...Array.from({ length: 12 }, (_, i) => ({ x: cx + (i % 2 ? -100 : 100), y: cy - 100 + (i + 1) * 7 }))];
  context.metric("long stroke (6000 points) milliseconds", (await timed(() => app.drag(page, "Paper", long, 500))).milliseconds);
  const durations: number[] = [];
  for (let i = 0; i < 100; i++) {
    const x = cx - 100 + (i % 10) * 20, y = cy + 10 + Math.floor(i / 10) * 10;
    durations.push((await timed(() => app.drag(page, "Paper", [{ x, y }, { x: x + 8, y: y + 3 }]))).milliseconds);
  }
  context.metric("100 strokes, milliseconds each", statistics(durations));
  const tree = app.shape(await app.layers(page));
  const painted = await app.exportPng(page);
  assert(!difference(painted, await centred(512, 512, [await solid(512, 512, WHITE)])).text.startsWith("max 0,"), "the strokes changed no exported pixel");
  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
  assert(decodeDocumentArchiveBytes(archive.bytes), "the saved archive cannot be decoded");
  context.metric("archive bytes", archive.bytes.length);
  await page.reload({ waitUntil: "commit" });
  await boot(page, context.address);
  const selector = await reopen(page, archive);
  await app.expectSoon(async () => app.shape(await app.layers(page, selector)), tree, "layers after reopening", 90_000);
  assertPixels(await app.exportPng(page), painted, "pixels after save, reload and reopen");
  context.observed("reopened pixels are identical");
}, { timeout: 1_800_000 });
//#endregion 🔖️Persistence

//#region 🔖️Keyboard
const TOOL_KEYS = [["v", "selectLayers"], ["m", "selectMarquee"], ["l", "selectLasso"], ["w", "selectWand"], ["b", "paintBrush"], ["e", "paintEraser"], ["g", "paintBucket"], ["i", "sampleColor"], ["o", "selectEllipse"], ["p", "paintPencil"], ["Shift+G", "paintGradient"], ["s", "retouchClone"], ["j", "retouchHeal"], ["r", "retouchSmudge"], ["k", "retouchDodge"], ["Shift+K", "retouchBurn"], ["u", "addShape"], ["t", "addText"], ["q", "transformMove"], ["c", "transformCrop"], ["Shift+T", "transformFree"], ["b", "paintBrush"]] as const;

async function keyboard(context: CheckContext, locale: app.Locale) {
  const table = JSON.parse(await readFile(new URL(`${SUBSET}/✏️editor/🔌️app-assembly/🧪️tests/shortcuts.json`, import.meta.url), "utf8")) as { shortcuts: { keys: string; action: string; en: string; de: string }[] };
  const press = Object.fromEntries(table.shortcuts.map((s) => [s.action, s.keys.split(",")[0]!.split("+").map((k) => ({ mod: "ControlOrMeta", alt: "Alt", shift: "Shift", delete: "Delete", arrowup: "ArrowUp", arrowdown: "ArrowDown" } as Record<string, string>)[k] ?? k).join("+")]));
  const text = app.TEXT[locale];
  const page = await context.open({ locale: locale === "en" ? "en-US" : "de-DE" });
  await page.addInitScript(() => { (globalThis as any).__pointer = 0; addEventListener("pointerdown", (e) => { if (e.isTrusted) (globalThis as any).__pointer++; }, true); });
  await app.bootLocalized(page, context.address, locale);
  const all = steps();
  const editor = app.editorOf(page, locale);
  const key = async (chord: string) => { await editor.focus(); await page.keyboard.press(chord); };
  const run = (name: string) => key(press[name]!);
  const tree = async () => app.flatten(await app.layers(page)).map((l) => `${l.id}${l.children ? "(" + l.children.length + ")" : ""}`).join(",");
  const count = async () => app.flatten(await app.layers(page)).length;
  const changes = async (name: string, read: () => Promise<unknown>) => all.step(`${press[name]} ${name}`, async () => { const previous = await read(); await run(name); await app.expectChange(read, previous, name, 30_000); context.observed(name); });

  await all.step("language", async () => {
    assert.equal(await page.evaluate(() => document.documentElement.lang.slice(0, 2)), locale, "document language");
    for (const name of [text.artifact, text.inspection]) await page.getByRole("tab", { name, exact: true }).or(page.getByRole("button", { name, exact: true })).filter({ visible: true }).first().waitFor({ timeout: 10_000 });
    context.observed("language");
  });
  for (const [what, target] of [["editor canvas", editor], ["example picker", page.getByRole("combobox", { name: text.example, exact: true }).first()]] as const) {
    await all.step(`Tab reaches the ${what}`, async () => {
      for (let i = 0; i < 250; i++) {
        if (await target.evaluate((element) => element === document.activeElement)) { context.metric(`Tab presses to the ${what}`, i); context.observed(`Tab reaches the ${what}`); return; }
        await page.keyboard.press("Tab");
      }
      assert.fail("not reached within 250 Tab presses");
    });
  }
  for (const [chord, utility] of TOOL_KEYS) {
    await all.step(`tool key ${chord}`, async () => {
      await key(chord);
      await app.surface(page).and(page.locator(`[data-scene-utility="${utility}"]`)).waitFor({ timeout: 15_000 });
      context.observed(utility);
    });
  }
  await app.panel(page, text.artifact, true);
  const selection = async () => app.selected(page);
  await changes("selectLayerBelow", selection);
  await changes("selectLayerAbove", selection);
  await changes("deleteSelection", tree);
  await all.step("Backspace deletes too", async () => { await key("ControlOrMeta+z"); await app.expectSoon(count, 2, "undo by keyboard", 30_000); await key("Alt+ArrowUp"); await key("Backspace"); await app.expectSoon(count, 1, "Backspace", 30_000); });
  await changes("duplicateSelection", count);
  await all.step("undo and redo keys", async () => { const n = await count(); await key("ControlOrMeta+z"); await app.expectSoon(count, n - 1, "undo", 30_000); await key("ControlOrMeta+Shift+z"); await app.expectSoon(count, n, "redo", 30_000); context.observed("undo, redo"); });
  await changes("duplicateSelection", count);
  await changes("lowerLayers", tree);
  await changes("raiseLayers", tree);
  await changes("layersToBottom", tree);
  await changes("layersToTop", tree);
  await changes("extendLayersBelow", selection);
  await changes("groupLayers", tree);
  await changes("ungroupLayers", tree);
  await run("selectLayerBelow");
  await changes("extendLayersBelow", selection);
  await changes("extendLayersAbove", selection);
  await changes("mergeLayers", tree);
  await changes("selectAllPixels", () => selectionOverlay(page));
  await changes("invertPixelSelection", () => selectionOverlay(page));
  await run("selectAllPixels");
  await changes("deselectPixels", () => selectionOverlay(page));
  await all.step("open the tool options", async () => { const tool = page.getByRole("button", { name: text.tool, exact: true }).filter({ visible: true }).first(); await key("b"); if ((await tool.getAttribute("aria-pressed")) !== "true") await tool.press("Enter"); });
  const size = () => page.getByRole("slider", { name: text.size, exact: true }).filter({ visible: true }).first().getAttribute("aria-valuenow", { timeout: 10_000 });
  const foreground = () => page.getByRole("combobox", { name: text.foreground, exact: true }).filter({ visible: true }).first().getAttribute("data-published-value", { timeout: 10_000 });
  await changes("increaseBrushSize", size);
  await changes("decreaseBrushSize", size);
  await changes("swapColors", foreground);
  await all.step("copy, cut, paste keys", async () => {
    await run("selectLayerBelow");
    const n = await count();
    await key("ControlOrMeta+c"); await page.waitForTimeout(1500);
    await key("ControlOrMeta+v"); await app.expectSoon(count, n + 1, "paste", 30_000);
    await key("ControlOrMeta+x"); await app.expectSoon(count, n, "cut", 30_000);
    context.observed("clipboard keys");
  });
  await all.step("command palette lists every command in this language", async () => {
    const missing: string[] = [];
    for (const shortcut of table.shortcuts) {
      await editor.focus();
      await app.commandPalette(page, shortcut[locale], shortcut.action).then(() => context.observed(`palette ${shortcut.action}`), () => missing.push(shortcut[locale]));
      await page.keyboard.press("Escape");
    }
    assert.equal(missing.length, 0, `not found: ${missing.join(", ")}`);
  });
  await all.step("export through the palette", async () => {
    await editor.focus();
    const file = await exportShell(page, "exportPng", locale === "en" ? "Export PNG" : "PNG exportieren");
    assert((await decode(file.bytes)).info.width > 0);
    context.observed("export by keyboard");
  });
  await all.step("no pointer was used", async () => assert.equal(await page.evaluate(() => (globalThis as any).__pointer), 0, "pointerdown events"));
  all.finish();
}
check("keyboard-en", "main commands by keyboard, English", (context) => keyboard(context, "en"), { timeout: 900_000 });
check("keyboard-de", "main commands by keyboard, German", (context) => keyboard(context, "de"), { timeout: 900_000 });
//#endregion 🔖️Keyboard

//#region 🔖️Speed
async function speed(context: CheckContext, side: number) {
  const page = await app.open(context);
  await app.blankDocument(page);
  const image = await pattern(side, side);
  const layer = async () => app.addedLayer(page, before, "import", 600_000);
  const before = new Set((await app.layers(page)).map((l) => l.id));
  let started = 0;
  await app.chooseFile(page, () => action(page, "importPng"), { name: "large.png", mimeType: "image/png", buffer: image }).then(() => { started = performance.now(); });
  const imported = await layer();
  context.metric("import milliseconds", Math.round(performance.now() - started));
  await app.rename(page, imported, "Large");
  await app.inspect(page, "Large");
  await app.commit(app.inspectorInput(page, "foreground", "Foreground"), "#ff006e");
  await app.panel(page, "Inspection", false);
  await app.panel(page, "Artifact", false);
  await app.utility(page, "b", "paintBrush");
  const tool = page.getByRole("button", { name: "Tool", exact: true }).filter({ visible: true }).first();
  if ((await tool.getAttribute("aria-pressed")) !== "true") await tool.press("Enter");
  const slider = page.getByRole("slider", { name: "Size", exact: true }).filter({ visible: true }).first();
  await slider.press("Home");
  for (let i = 0; i < 39; i++) await slider.press("ArrowRight");
  await tool.press("Enter");
  const box = await app.canvasBox(page);
  const painted = ([r, g, b]: readonly number[]) => r! > 200 && g! < 60 && Math.abs(b! - 110) < 60;
  const unpainted = (rgb: readonly number[]) => !painted(rgb);
  const move: number[] = [], undo: number[] = [];
  for (let i = 0; i < 8; i++) {
    const x = box.x + box.width / 2 - 90, y = box.y + box.height / 2 - 200 + i * 55;
    const probe = { x: x + 90, y };
    const previous = await app.assetKey(page, "Large");
    await page.mouse.move(x, y);
    await page.mouse.down();
    const latency = await paintLatency(page, probe, painted, () => page.mouse.move(x + 180, y), 30_000);
    await page.mouse.up();
    await app.expectChange(() => app.assetKey(page, "Large"), previous, "speed stroke", 300_000);
    if (latency !== null) move.push(latency);
    if (i < 5) {
      await app.editorOf(page).focus();
      const reverted = await paintLatency(page, probe, unpainted, () => page.keyboard.press("ControlOrMeta+z"), 120_000);
      if (reverted !== null) undo.push(reverted);
      await app.expectSoon(() => app.assetKey(page, "Large"), previous, "undo", 120_000);
    }
  }
  context.metric("pointer move to painted pixels, milliseconds", move.length >= 4 ? statistics(move) : "not checked");
  context.metric("undo key to reverted pixels, milliseconds", undo.length >= 3 ? statistics(undo) : "not checked");
  const previous = await app.assetKey(page, "Large");
  const frames = await frameTimes(page, async () => {
    const x = box.x + box.width / 2 - 150, y = box.y + box.height / 2 + 240;
    await page.mouse.move(x, y);
    await page.mouse.down();
    for (let i = 1; i <= 180; i++) { await page.mouse.move(x + i * 1.6, y + Math.sin(i / 8) * 25); await page.waitForTimeout(8); }
    await page.mouse.up();
  });
  await app.expectChange(() => app.assetKey(page, "Large"), previous, "the frame-time stroke painted nothing", 300_000);
  context.metric("frame interval while painting, milliseconds", frames.frameInterval);
  context.metric("long tasks while painting, milliseconds", frames.longTasks);
  for (const [name, run] of [["PNG", () => exportShell(page, "exportPng", "Export PNG")], ["JPEG", () => exportShell(page, "exportJpeg", "Export JPEG")]] as const) {
    try {
      const { value, milliseconds } = await timed(run);
      const meta = await sharp(value.bytes).metadata();
      assert.equal(`${meta.width}x${meta.height}`, `${side}x${side}`, "exported size");
      context.metric(`${name} export milliseconds, command to file`, milliseconds);
    } catch (error) {
      context.metric(`${name} export milliseconds, command to file`, "not checked");
      context.note(`${name} export: ${(error as Error).message.split("\n")[0]}`);
    }
  }
}
check("speed-1000", "speed on a 1000x1000 document", (context) => speed(context, 1000), { measure: true, timeout: 900_000 });
check("speed-4000", "speed on a 4000x4000 document", (context) => speed(context, 4000), { measure: true, timeout: 2_400_000 });
//#endregion 🔖️Speed

//#region 🔖️Cancel
const cancelButton = (page: Page) => page.locator("[data-semio-task-manager-cancel]:not([disabled]):visible").first();

check("cancel-import", "cancelling a running import leaves the document unchanged", async (context) => {
  const page = await app.open(context);
  await app.blankDocument(page);
  const before = await snapshot(page);
  const image = await pattern(4096, 4096);
  await app.runPalette(page, "Open Tasks", "os.openTaskManager");
  await app.chooseFile(page, () => action(page, "importPng"), { name: "cancel.png", mimeType: "image/png", buffer: image });
  if (!(await cancelButton(page).waitFor({ timeout: 20_000 }).then(() => true, () => false))) throw new NotChecked("no cancellable task appeared for the import");
  if (app.shape(await app.layers(page)) !== before.tree) throw new NotChecked("the import finished before Cancel could be pressed");
  await cancelButton(page).press("Enter");
  await page.locator("[data-semio-task-manager-cancel]").first().waitFor({ state: "detached", timeout: 60_000 });
  await page.waitForTimeout(20_000);
  assert.equal(app.shape(await app.layers(page)), before.tree, "layers after cancelling the import");
  assertPixels(await app.exportPng(page), before.pixels, "picture after cancelling the import");
  try { await app.importImage(page, image, "control.png", "image/png", 300_000); }
  catch (error) { throw new NotChecked(`the same file does not import without Cancel, so the cancel proves nothing: ${(error as Error).message}`); }
  context.observed("cancelled import changed nothing; the same file imports without Cancel");
});

check("cancel-archive-export", "cancelling a running archive export leaves the document unchanged", async (context) => {
  const page = await app.open(context);
  await app.blankDocument(page);
  await app.importImage(page, await pattern(1100, 1100, true), "noise.png", "image/png", 300_000);
  const before = await snapshot(page);
  await app.runPalette(page, "Open Tasks", "os.openTaskManager");
  let downloads = 0;
  page.on("download", () => downloads++);
  await action(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
  if (!(await cancelButton(page).waitFor({ timeout: 20_000 }).then(() => true, () => false))) throw new NotChecked(downloads ? "the archive downloaded before a cancel control appeared" : "no cancellable task appeared for the export");
  if (downloads) throw new NotChecked("the export finished before Cancel could be pressed");
  await cancelButton(page).press("Enter");
  await page.waitForTimeout(20_000);
  assert.equal(downloads, 0, "a cancelled export still downloaded a file");
  assert.equal(await page.locator("[data-semio-task-manager-cancel]").count(), 0, "the cancelled task is still listed after 20 s");
  assert.equal(app.shape(await app.layers(page)), before.tree, "layers after cancelling the export");
  assertPixels(await app.exportPng(page), before.pixels, "picture after cancelling the export");
  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID).catch((error: Error) => { throw new NotChecked(`the export does not finish without Cancel either: ${error.message}`); });
  assert(decodeDocumentArchiveBytes(archive.bytes));
  context.observed("cancelled export downloaded nothing and changed nothing");
});
//#endregion 🔖️Cancel

const [address, ...wanted] = process.argv.slice(2);
if (address === "--list") {
  for (const c of checks) console.log(`${c.name}\t${c.title}`);
} else {
  assert(address, "usage: bun 🔬️raster-checks.ts <address> [name … | all]");
  const unknown = wanted.filter((name) => name !== "all" && !checks.some((c) => c.name === name));
  assert.equal(unknown.length, 0, `unknown checks: ${unknown.join(", ")}`);
  const output = join(import.meta.dir, "🗑️generated", "raster-checks");
  const results: Result[] = [];
  for (const c of checks) {
    if (wanted.length && !wanted.includes("all") && !wanted.includes(c.name)) continue;
    console.log(`[RUN] ${c.name}: ${c.title}`);
    const result = await runCheck(c, address, output, async (browserContext) => {
      const host = new URL(address).host;
      await browserContext.routeWebSocket((url) => url.host === host && url.pathname === "/" && url.searchParams.has("token"), (socket) => {
        const upstream = socket.connectToServer();
        upstream.onMessage((message) => { if (typeof message !== "string" || !/"type"\s*:\s*"(?:update|full-reload|prune)"/.test(message)) socket.send(message); });
      });
    });
    report(result);
    results.push(result);
  }
  const tally = (outcome: string) => results.filter((r) => r.outcome === outcome).length;
  console.log(`[TOTAL] pass ${tally("pass")}, fail ${tally("fail")}, not checked ${tally("not checked")}, measured ${tally("measured")}`);
  process.exit(tally("fail") + tally("not checked") ? 1 : 0);
}
