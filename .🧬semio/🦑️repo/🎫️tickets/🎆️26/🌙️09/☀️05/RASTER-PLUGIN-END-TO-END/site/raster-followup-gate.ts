/** 🔭️ What the earlier proof could not verify: remaining export formats, a document round trip, saving after a reload, a blank new document,
 * a marquee click, an import without a failure notice, another theme and a second window layout. Not yet run against a candidate. */
import replacementCase from "./raster-replacement.json" with { type: "json" };
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import startupRestoreCase from "./raster-startup-cancel.json" with { type: "json" };
import assert from "node:assert/strict";
import type { Page } from "playwright";
import { download, menu } from "./raster-archive-gate.ts";
import { keepAndName } from "./raster-local-catalog-gate.ts";
import { currentRasterDocumentIdV1, waitForDocumentOpening } from "./raster-opening-gate.ts";
import { offerPictureFixtureV1, patternImage, releasePictureFixturesV1 } from "./raster-pattern-fixture.ts";

type Follow = { exportPixels(page: Page): Promise<{ data: Buffer }>; waitForImport(page: Page, existing: string[]): Promise<void>; emptyExample(page: Page): Promise<void> };
const composite = '[data-surface-id$=":raster-composite"]';
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);
const layers = async (page: Page) => JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { name: string; imageKey?: string }[];
const names = async (page: Page) => (await layers(page)).map((layer) => layer.name);
const waitForLayerNames = async (page: Page, expected: string[]) => {
  const witness = await page.waitForFunction(({ selector, names }) => {
    const shown = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { name: string }[];
    return shown.length === names.length && shown.every((layer, index) => layer.name === names[index]);
  }, { selector: composite, names: expected }, { polling: 250, timeout: limit });
  await witness.dispose();
};
const notices = async (page: Page) => (await page.locator("[data-notice-code], [role=alert]").allTextContents()).join(" | ");
const run = async (page: Page, expression: string) => String(await page.evaluate(expression));
const settled = async (page: Page, count: number) => void (await (await page.waitForFunction(([selector, expected]) => JSON.parse(document.querySelector(selector as string)?.getAttribute("data-layers-json") ?? "null")?.length === expected, [composite, count] as const, { polling: 250, timeout: limit })).dispose());
const imported = async (page: Page, width = 64, height = 48) => {
  const before = (await layers(page)).flatMap((layer) => (layer.imageKey ? [layer.imageKey] : []));
  assert.match(await run(page, `window.__h.importImage(${width}, ${height}, "image/png")`), new RegExp(`^fed p${width}x${height}[.]png `, "u"));
  await (await page.waitForFunction(({ selector, prior }) => (JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).some((row) => row.imageKey && !prior.includes(row.imageKey)), { selector: composite, prior: before }, { polling: 250, timeout: limit })).dispose();
};

export async function verifyImportNotice(page: Page, gate: Follow): Promise<void> {
  await gate.emptyExample(page);
  await imported(page);
  await page.waitForTimeout(3000);
  assert.doesNotMatch(await notices(page), /could not be opened|konnte nicht/u, "A landed import must not report a failure");
}

export async function verifyMarqueeClick(page: Page, gate: Follow): Promise<void> {
  await gate.emptyExample(page);
  await imported(page);
  await page.locator(composite).first().click({ position: { x: 40, y: 200 } });
  await page.keyboard.press("m");
  await page.locator(composite).first().click({ position: { x: 300, y: 300 } });
  await page.waitForTimeout(3000);
  assert.doesNotMatch(await notices(page), /Image edit failed/u, "A click without a drag must stay quiet");
}

export async function verifyFormats(page: Page, gate: Follow): Promise<void> {
  await gate.emptyExample(page);
  await imported(page);
  const magic: Record<string, RegExp> = { WebP: /^52494646.{8}57454250/u, TIFF: /^(49492a00|4d4d002a)/u, BMP: /^424d/u, GIF: /^47494638/u, JSON: /^7b/u };
  for (const [format, expected] of Object.entries(magic)) {
    const head = await run(page, `window.__h.exportAs(${JSON.stringify(format)}).then(async (file) => file ? [...new Uint8Array(await file[1].slice(0, 12).arrayBuffer())].map((b) => b.toString(16).padStart(2, "0")).join("") : "none")`);
    assert.match(head, expected, format);
  }
}

export async function verifyDocumentRoundTrip(page: Page, gate: Follow): Promise<void> {
  await gate.emptyExample(page);
  await imported(page);
  const expected = await names(page), pixels = (await gate.exportPixels(page)).data;
  assert.equal(await run(page, 'window.__h.exportAs("Document").then((file) => { window.__h.kept = file; return file ? "ok" : "none"; })'), "ok");
  await gate.emptyExample(page);
  assert.equal(await run(page, 'window.__h.pick("Import Document").then((picked) => picked === "ok" ? window.__h.give(window.__h.kept[1], window.__h.kept[0]).then((answer) => answer.startsWith("fed") ? "ok" : answer) : picked)'), "ok");
  const replace = page.getByRole("button", { name: "Continue without saving", exact: true }).filter({ visible: true }).first();
  if (await replace.waitFor({ timeout: 5000 }).then(() => true, () => false)) await replace.click();
  await waitForLayerNames(page, expected);
  assert.deepEqual(await names(page), expected);
  assert.ok((await gate.exportPixels(page)).data.equals(pixels), "The reopened document must keep its pixels");
}

export async function verifyReloadKeepsSaving(page: Page, gate: Follow): Promise<void> {
  await gate.emptyExample(page);
  await imported(page);
  const expected = await names(page), pixels = (await gate.exportPixels(page)).data;
  await page.waitForTimeout(5000);
  await page.reload({ waitUntil: "commit" });
  await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready]"), undefined, { polling: 250, timeout: limit })).dispose();
  await waitForLayerNames(page, expected);
  assert.deepEqual(await names(page), expected);
  await waitForDocumentOpening(page, limit);
  assert.ok((await gate.exportPixels(page)).data.equals(pixels), "A reload must keep the pixels");
  assert.doesNotMatch(await notices(page), /not being saved|wird nicht gespeichert|could not be loaded/u, "Saving must stay on");
}

/** 🧳️ Verifies fresh blank documents and exact predecessor recovery from the library and an archive. */
export async function verifyNewDocument(page: Page, gate: Follow): Promise<void> {
  await gate.emptyExample(page);
  await imported(page, replacementCase.image.width, replacementCase.image.height);
  const image = (await layers(page)).find(layer => layer.imageKey);
  assert.ok(image, "The prior drawing must contain the imported image");
  const layerLock = async () => {
    const { row } = await artifactLayer(page, image.name);
    await row.press("Enter");
    await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: limit });
    const control = page.getByLabel("Locked", { exact: true }).filter({ visible: true }).first();
    if (!(await control.isVisible())) {
      await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click({ timeout: limit });
    }
    await control.waitFor({ timeout: limit });
    return control;
  };
  const locked = '[aria-checked="true"],[aria-pressed="true"],:checked';
  const lock = await layerLock();
  await lock.click({ timeout: limit });
  await lock.and(page.locator(locked)).waitFor({ timeout: limit });
  const expectedLayers = await names(page);
  const expectedPixels = (await gate.exportPixels(page)).data;
  const firstOwner = await page.evaluate(currentRasterDocumentIdV1, { selector: composite });
  assert.ok(firstOwner, "The original Raster document must have a bound identity");
  const waitForNewOwner = async (previous: string): Promise<string> => {
    const witness = await page.waitForFunction(currentRasterDocumentIdV1, { selector: composite, previous }, { timeout: limit });
    const identity = await witness.jsonValue();
    await witness.dispose();
    assert.ok(typeof identity === "string" && identity.length > 0);
    return identity;
  };
  const catalogId = await keepAndName(page, replacementCase.catalogName);
  await page.evaluate("window.__h.nativeDownload = true");
  const archive = await download(page, "Export Document");
  await page.evaluate("window.__h.nativeDownload = false");
  assert.ok(archive.name.endsWith(replacementCase.archiveExtension));
  assert.ok(archive.bytes.length > 0);

  const dialog = page.getByRole("alertdialog", { name: /^(Save this document first[?]|Unsaved changes)$/u });
  const healthy = async (operation: Promise<string>) => {
    const unexpectedPrompt = dialog.waitFor({ timeout: limit }).then(() => {
      throw new Error("A browser-kept Raster drawing prompted for replacement: " + replacementCase.catalogName);
    });
    const identity = await Promise.race([operation, unexpectedPrompt]);
    await waitForDocumentOpening(page, limit);
    await dialog.waitFor({ state: "hidden", timeout: limit });
    return identity;
  };
  const blank = async (previous: string) => {
    const next = await healthy((async () => {
      await menu(page, "File", "New");
      return waitForNewOwner(previous);
    })());
    await settled(page, replacementCase.newLayerCount);
    assert.deepEqual(await layers(page), []);
    return next;
  };
  const verifyPredecessor = async () => {
    await waitForLayerNames(page, expectedLayers);
    await waitForDocumentOpening(page, limit);
    assert.ok((await gate.exportPixels(page)).data.equals(expectedPixels), "The recovered drawing must keep every previous pixel");
    await (await layerLock()).and(page.locator(locked)).waitFor({ timeout: limit });
  };

  const firstNew = await blank(firstOwner);
  const secondNew = await blank(firstNew);
  assert.notEqual(secondNew, firstOwner, "New from a blank document must issue another fresh identity");
  console.log("Passed distinct document identities across two File New commands");

  await menu(page, "File", "Recent Documents");
  const library = page.locator("[data-semio-documents]").filter({ visible: true }).last();
  const entry = library.locator("[data-document-open]").filter({ hasText: replacementCase.catalogName });
  await entry.waitFor({ timeout: limit });
  assert.equal(await entry.getAttribute("data-document-open"), catalogId);
  const reopened = await healthy((async () => {
    await entry.click({ timeout: limit });
    await library.waitFor({ state: "hidden", timeout: limit });
    return waitForNewOwner(secondNew);
  })());
  await verifyPredecessor();
  console.log("Passed exact browser-library reopen with the original layer still locked");

  await blank(reopened);
  assert.equal(await run(page, 'window.__h.pick("Import Document")'), "ok");
  const delivered = await page.evaluate(([base64, filename]) => {
    const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
    const harness = (window as Window & { __h?: { give(blob: Blob, name: string): Promise<string> } }).__h;
    return harness?.give(new Blob([bytes], { type: "application/octet-stream" }), filename);
  }, [archive.bytes.toString("base64"), archive.name]);
  assert.match(delivered ?? "", /^fed /u);
  await verifyPredecessor();
  console.log("Passed exact archive reopen with the original layer still locked");
}

export async function verifyThemeAndLayout(page: Page): Promise<void> {
  const editor = page.locator(composite).first().getByRole("application", { name: "Image editor", exact: true });
  await editor.waitFor({ timeout: limit });
  await page.keyboard.press("Tab");
  await editor.focus();
  const focus = await editor.evaluate(element => {
    const { outlineStyle, outlineWidth, outlineOffset } = getComputedStyle(element);
    return { focused: element.matches(":focus-visible"), outlineStyle, width: parseFloat(outlineWidth), offset: parseFloat(outlineOffset) };
  });
  assert.ok(focus.focused && focus.outlineStyle !== "none" && focus.width >= 2 && focus.offset < 0, "Keyboard focus must draw a visible inset outline on the image editor");
  const edit = page.getByRole("menubar").getByRole("menuitem", { name: "Edit", exact: true });
  await edit.click({ timeout: limit });
  const copy = page.getByRole("menu").getByRole("menuitem", { name: "Copy", exact: true });
  await copy.waitFor({ timeout: limit });
  const shortcut = await copy.getAttribute("aria-keyshortcuts");
  assert.ok(shortcut === "Meta+C" || shortcut === "Control+C", "The Copy menu item must expose its shortcut without changing its accessible name");
  await page.keyboard.press("Escape");
  await copy.waitFor({ state: "hidden", timeout: limit });
  const background = () => page.evaluate("document.documentElement.dataset.uiTheme");
  const before = await background();
  assert.equal(await run(page, 'window.__h.menu("View", "Set Theme")'), "ok");
  const theme = page.getByRole("combobox", { name: "Theme", exact: true }).filter({ visible: true }).first();
  await theme.press("ArrowDown");
  const options = page.getByRole("option");
  await options.nth((await options.count()) - 1).click();
  await page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).first().click();
  await page.waitForTimeout(3000);
  assert.notEqual(await background(), before, "Another theme must change the page");
  const navigator = page.locator('[data-view-mode="navigator"]');
  const shown = await navigator.count();
  assert.equal(await run(page, 'window.__h.menu("Window", "Navigator")'), "ok");
  await page.waitForTimeout(3000);
  assert.ok(await navigator.count() >= shown, "The window menu must bring the Navigator forward");
  await page.setViewportSize({ width: 420, height: 800 });
  await page.waitForTimeout(3000);
  await page.setViewportSize({ width: 1600, height: 1050 });
  await page.waitForTimeout(3000);
  assert.ok(await page.locator(composite).count() > 0, "The canvas must survive a narrow window");
}

/** 🛑️ Cancels a slow folder restore before retrying the same saved drawing. */
async function verifyStartupRestoreCancellation(page: Page): Promise<void> {
  const opening = page.locator("[data-semio-document-opening]");
  const switching = page.locator("[data-semio-document-switch]");
  const openingCancel = opening.getByRole("button", { name: startupRestoreCase.cancelLabel, exact: true });
  const switchCancel = page.locator("[data-semio-document-switch-cancel]");
  const photoShown = () => page.locator(composite).evaluateAll((surfaces, extent) => surfaces.some(surface => {
    const layers = JSON.parse(surface.getAttribute("data-layers-json") ?? "[]") as { width: number; height: number }[];
    return layers.some(layer => layer.width === extent.width && layer.height === extent.height);
  }), startupRestoreCase.image);
  assert.ok(await photoShown(), "The saved drawing must contain the imported photo before the reload");

  await page.reload({ waitUntil: "commit" });
  await openingCancel.or(switchCancel).filter({ visible: true }).first().waitFor({ state: "visible", timeout: limit });
  const shown = await openingCancel.isVisible() ? opening : switching;
  await shown.getByRole("progressbar").waitFor({ state: "visible", timeout: limit });
  await shown.getByRole("button", { name: startupRestoreCase.cancelLabel, exact: true }).click({ timeout: limit });
  await opening.waitFor({ state: "hidden", timeout: limit });
  await switching.waitFor({ state: "hidden", timeout: limit });
  assert.deepEqual({ openingVisible: await opening.isVisible(), photographRestored: await photoShown() }, startupRestoreCase.afterCancel);
  console.log("Passed startup restore progress and cancellation before the photo could activate.");
}

/** 📏️ A photo of each size arrives as a layer, its undo and redo are exact, and it is still there after a reload. */
export async function verifyImportSize(page: Page, gate: Follow, width: number, height: number): Promise<void> {
  let last = performance.now();
  const step = (name: string) => { const now = performance.now(); console.log(`Step ${width}x${height} ${name} ${Math.round(now - last)} ms`); last = now; };
  await gate.emptyExample(page);
  const blank = (await gate.exportPixels(page)).data;
  step("blank and first export");
  const fit = Math.min(1, Math.sqrt(4_194_304 / (width * height)));
  const expected = [Math.floor(width * fit), Math.floor(height * fit)];
  const file = await patternImage(width, height, "png");
  assert.ok(file.byteLength <= 16 * 1024 * 1024, "The fixture must exercise the pixel limit within the documented file limit");
  assert.match(await offerPictureFixtureV1(page, `p${width}x${height}.png`, "image/png", file), new RegExp(`^fed p${width}x${height}[.]png `, "u"));
  const offer = page.locator('[data-notice-code="shell.documentTransfer.picture-too-large"]').first();
  const offered = await Promise.race([offer.waitFor({ timeout: limit }).then(() => true), settled(page, 2).then(() => false)]);
  if (offered) {
    assert.ok(fit < 1, "A photo within the limit is taken as it is");
    await offer.getByRole("button", { name: `Import at ${expected[0]!.toLocaleString("en-US")} × ${expected[1]!.toLocaleString("en-US")}` }).click();
  }
  await settled(page, 2);
  await releasePictureFixturesV1(page);
  step("import until the layer is shown");
  const arrived = (JSON.parse(await page.locator(composite).first().getAttribute("data-layers-json") ?? "[]") as { width: number; height: number }[]).at(-1)!;
  console.log(`Step ${width}x${height} arrived ${arrived.width}x${arrived.height}${offered ? " after accepting the offer" : ""}; notices: ${await notices(page)}`);
  assert.deepEqual([arrived.width, arrived.height], expected, "The photo arrives at its size, or at the size fitted to 4,194,304 pixels");
  if (offered) assert.doesNotMatch(await notices(page), /scaled down/u, "An accepted offer is not announced a second time");
  else if (fit < 1) assert.match(await notices(page), new RegExp(`to ${arrived.width} × ${arrived.height} pixels`, "u"), "The reduction is said, with the new size");
  const picture = (await gate.exportPixels(page)).data;
  assert.ok(!picture.equals(blank), "The imported photo must be visible");
  step("export");
  assert.equal(await run(page, 'window.__h.menu("Edit", "Undo")'), "ok");
  await settled(page, 1);
  step("undo");
  assert.ok((await gate.exportPixels(page)).data.equals(blank), "Undo must restore the exact blank image");
  step("export");
  assert.equal(await run(page, 'window.__h.menu("Edit", "Redo")'), "ok");
  await settled(page, 2);
  step("redo");
  assert.ok((await gate.exportPixels(page)).data.equals(picture), "Redo must restore the exact photo");
  step("export");
  await page.waitForTimeout(5000);
  step("fixed wait for saving");
  if (width === startupRestoreCase.image.width && height === startupRestoreCase.image.height) {
    await verifyStartupRestoreCancellation(page);
    step("cancel startup restore");
  }
  await page.reload({ waitUntil: "commit" });
  await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready]"), undefined, { polling: 250, timeout: limit })).dispose();
  await settled(page, 2);
  step("reload until both layers are shown");
  assert.ok((await gate.exportPixels(page)).data.equals(picture), "A reload must keep the photo");
  step("export");
}
