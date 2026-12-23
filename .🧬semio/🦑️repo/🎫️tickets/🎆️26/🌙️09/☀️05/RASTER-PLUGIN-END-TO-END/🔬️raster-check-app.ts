/** 🖌️ Raster editor operations of the browser checks, on top of the shared driver. */
import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";
import { action, boot, composite, downloadAction, navigator, pressLabel } from "./🔬️raster-check-driver.ts";
import { decode, NotChecked, type CheckContext } from "./🔬️raster-check-harness.ts";

export type Locale = "en" | "de";

/** 🗣️ Visible names the checks address, per language. */
export const TEXT = {
  en: { artifact: "Artifact", inspection: "Inspection", masks: "Masks", catalogue: "Catalogue", example: "Example", noExample: "No example", demo: "Demo", emblem: "Emblem Study", editor: "Image editor", applied: "Edit applied", command: "Command", tool: "Tool", size: "Size", foreground: "Foreground" },
  de: { artifact: "Dokument", inspection: "Inspektion", masks: "Masken", catalogue: "Katalog", example: "Beispiel", noExample: "Kein Beispiel", demo: "Demo", emblem: "Emblemstudie", editor: "Bildeditor", applied: "", command: "Befehl", tool: "Werkzeug", size: "Größe", foreground: "Vordergrund" },
} as const;

export type Layer = { id: string; name: string; kind?: string; visible?: boolean; opacity?: number; blendMode?: string; imageKey?: string | null; children?: Layer[] };

export const surface = (page: Page) => page.locator(composite).first();
export const editorOf = (page: Page, locale: Locale = "en") => surface(page).getByRole("application", { name: TEXT[locale].editor });

export async function layers(page: Page, selector = composite): Promise<Layer[]> {
  return JSON.parse((await page.locator(selector).first().getAttribute("data-layers-json")) ?? "[]");
}

export const flatten = (list: readonly Layer[]): Layer[] => list.flatMap((layer) => [layer, ...flatten(layer.children ?? [])]);

/** 🌳️ The layer tree as text, bottom first: `name` or `name(children)`. */
export const shape = (list: readonly Layer[]): string => list.map((layer) => layer.name + (layer.children ? `(${shape(layer.children)})` : "")).join(",");

export async function layerNamed(page: Page, name: string) {
  const layer = flatten(await layers(page)).find((entry) => entry.name === name);
  assert(layer, `no layer named ${name}; present: ${shape(await layers(page))}`);
  return layer;
}

/** ⏳️ Polls an observation until it equals the expectation, so a failure names what was seen. */
export async function expectSoon<T>(read: () => Promise<T>, expected: T, what: string, timeout = 60_000) {
  const deadline = Date.now() + timeout;
  let seen: T;
  do {
    seen = await read();
    if (JSON.stringify(seen) === JSON.stringify(expected)) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  } while (Date.now() < deadline);
  assert.fail(`${what}: saw ${JSON.stringify(seen!)}, expected ${JSON.stringify(expected)}`);
}

export async function expectChange(read: () => Promise<unknown>, previous: unknown, what: string, timeout = 60_000) {
  const before = JSON.stringify(previous);
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    if (JSON.stringify(await read()) !== before) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  assert.fail(`${what}: nothing changed within ${timeout / 1000} s`);
}

export async function open(context: CheckContext, options: { locale?: Locale } = {}) {
  const locale = options.locale ?? "en";
  const page = await context.open({ locale: locale === "en" ? "en-US" : "de-DE" });
  if (locale === "en") await boot(page, context.address);
  else await bootLocalized(page, context.address, locale);
  return page;
}

/** 🚀️ Boots without seating a language and without any pointer event. */
export async function bootLocalized(page: Page, address: string, locale: Locale) {
  const response = await page.goto(address, { waitUntil: "commit", timeout: 15_000 });
  assert(response?.ok(), "Raster preview did not return a successful response");
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 180_000, polling: 100 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "Raster shell reported a startup error");
  const veil = page.locator('[data-slot="introduction-veil"]');
  for (let attempt = 0; attempt < 20 && (await veil.count()); attempt++) {
    const skip = veil.getByRole("button", { name: /skip|überspringen/iu }).first();
    if (await skip.count()) await skip.press("Enter").catch(() => undefined);
    else await page.keyboard.press("Escape");
    await page.waitForTimeout(500);
  }
  assert.equal(await veil.count(), 0, "the introduction cannot be dismissed with the keyboard");
  for (const selector of [composite, navigator]) await page.locator(selector).first().locator("canvas").first().waitFor({ state: "visible", timeout: 60_000 });
  await page.getByRole("combobox", { name: TEXT[locale].example, exact: true }).filter({ visible: true }).first().waitFor({ timeout: 30_000 });
}

export async function chooseExample(page: Page, label: string, locale: Locale = "en") {
  await page.getByRole("combobox", { name: TEXT[locale].example, exact: true }).filter({ visible: true }).first().press("ArrowDown");
  await page.getByRole("listbox").getByRole("option", { name: label, exact: true }).click({ force: true });
}

export async function blankDocument(page: Page) {
  await chooseExample(page, TEXT.en.noExample);
  await expectSoon(async () => shape(await layers(page)), "Background", "No example must leave only the Background layer", 90_000);
}

export const transfer = (page: Page, verb: string) => action(page, verb);

export async function chooseFile(page: Page, trigger: () => Promise<void>, file: { name: string; mimeType: string; buffer: Buffer }) {
  const [chooser] = await Promise.all([page.waitForEvent("filechooser", { timeout: 30_000 }), trigger()]);
  await chooser.setFiles(file);
}

/** 📥️ Imports through the picker and returns the one layer that appeared. */
export async function importImage(page: Page, buffer: Buffer, name = "check.png", mimeType = "image/png", timeout = 90_000) {
  const before = new Set(flatten(await layers(page)).map((layer) => layer.id));
  await chooseFile(page, () => action(page, "importPng"), { name, mimeType, buffer });
  return addedLayer(page, before, `importing ${name}`, timeout);
}

export async function addedLayer(page: Page, before: ReadonlySet<string>, what: string, timeout = 90_000) {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    const added = flatten(await layers(page)).filter((layer) => !before.has(layer.id));
    if (added.length === 1 && (added[0]!.imageKey || added[0]!.children)) return added[0]!;
    assert(added.length <= 1, `${what} added ${added.length} layers`);
    await page.waitForTimeout(50);
  }
  assert.fail(`${what} added no layer within ${timeout / 1000} s`);
}

export async function exportPng(page: Page) {
  const { name, bytes } = await downloadAction(page, "exportPng");
  assert.match(name, /\.png$/i);
  return decode(bytes);
}

//#region 🔖️Panels
export async function panel(page: Page, name: string, open: boolean) {
  const tab = page.getByRole("tab", { name, exact: true }).or(page.getByRole("button", { name, exact: true })).filter({ visible: true }).first();
  await tab.waitFor();
  const shown = (await tab.getAttribute("aria-selected")) === "true" || (await tab.getAttribute("aria-pressed")) === "true";
  if (shown !== open) await tab.press("Enter");
  return tab;
}

export function row(page: Page, id: string) {
  return page.locator(`[role="treeitem"][id$="/${id}"]:visible, [role="treeitem"][id="${id}"]:visible`).first();
}

export async function selected(page: Page) {
  const ids: string[] = [];
  for (const layer of flatten(await layers(page))) if ((await row(page, layer.id).count()) && (await row(page, layer.id).getAttribute("aria-selected")) === "true") ids.push(layer.name);
  return ids.sort();
}

export async function layerRow(page: Page, name: string) {
  await panel(page, TEXT.en.artifact, true);
  const target = row(page, (await layerNamed(page, name)).id);
  await target.waitFor();
  return target;
}

export async function selectLayer(page: Page, name: string) {
  const target = await layerRow(page, name);
  if ((await target.getAttribute("aria-selected")) !== "true") await target.press("Enter");
  await expectSoon(() => target.getAttribute("aria-selected"), "true", `selecting ${name}`, 30_000);
}

/** 🔍️ The inspection panel, once it shows the given layer. */
export async function inspect(page: Page, name: string) {
  await selectLayer(page, name);
  await panel(page, TEXT.en.inspection, true);
  await expectSoon(() => inspectorInput(page, "name", "Name").inputValue(), name, "inspection must follow the selection", 30_000);
}

export function inspectorInput(page: Page, key: string, label: string) {
  return page.locator(`[id$="raster-inspector.${key}.input"]:visible`).or(page.getByRole("textbox", { name: label, exact: true }).or(page.getByRole("spinbutton", { name: label, exact: true })).filter({ visible: true })).first();
}

export async function inspectorRow(page: Page, key: string, label: string) {
  const target = page.locator(`[role="treeitem"][id$="raster-inspector.${key}"]:visible`).or(page.getByText(label, { exact: true }).filter({ visible: true })).first();
  await target.waitFor();
  if ((await target.getAttribute("role")) === "treeitem") {
    assert.notEqual(await target.getAttribute("aria-disabled"), "true", `inspection row "${label}" is disabled`);
    await target.press("Enter");
  } else await pressLabel(target);
}

export async function commit(input: Locator, value: string) {
  await input.fill(value);
  await input.press("Tab");
}

export async function choose(page: Page, label: string, option: string) {
  await page.getByRole("combobox", { name: label, exact: true }).filter({ visible: true }).first().click();
  await page.getByRole("option", { name: option, exact: true }).click();
}

export async function rename(page: Page, layer: Layer, name: string) {
  await panel(page, TEXT.en.artifact, true);
  await row(page, layer.id).press("Enter");
  await panel(page, TEXT.en.inspection, true);
  const input = inspectorInput(page, "name", "Name");
  await expectSoon(() => input.inputValue(), layer.name, "inspection must show the layer being renamed", 30_000);
  await commit(input, name);
  await expectSoon(async () => flatten(await layers(page)).find((entry) => entry.id === layer.id)?.name, name, "renaming a layer");
}

export async function deleteLayer(page: Page, name: string) {
  await inspect(page, name);
  await inspectorRow(page, "delete", "Delete Layer");
  await expectSoon(async () => flatten(await layers(page)).some((layer) => layer.name === name), false, `deleting ${name}`);
}

/** 🧱️ A document holding exactly the given images as named layers, bottom first. */
export async function stack(page: Page, images: readonly (readonly [string, Buffer])[]) {
  await blankDocument(page);
  for (const [name, buffer] of images) await rename(page, await importImage(page, buffer, `${name}.png`), name);
  await deleteLayer(page, "Background");
  await expectSoon(async () => shape(await layers(page)), images.map(([name]) => name).join(","), "the prepared layer stack");
}
//#endregion 🔖️Panels

export async function utility(page: Page, key: string, id: string, locale: Locale = "en") {
  const editor = editorOf(page, locale);
  await editor.focus();
  await editor.press(key);
  await surface(page).and(page.locator(`[data-scene-utility="${id}"]:not([data-tool-transition])`)).waitFor();
}

export async function canvasBox(page: Page) {
  const box = await surface(page).locator("canvas").first().boundingBox();
  if (!box) throw new NotChecked("the composite canvas is not visible");
  return box;
}

export async function assetKey(page: Page, name: string) {
  return (await layerNamed(page, name)).imageKey ?? null;
}

/** ✏️ One brush gesture through the given canvas points; returns once the layer's pixels changed. */
export async function drag(page: Page, name: string, points: readonly { x: number; y: number }[], steps = 4) {
  const before = await assetKey(page, name);
  await page.mouse.move(points[0]!.x, points[0]!.y);
  await page.mouse.down();
  for (const point of points.slice(1)) await page.mouse.move(point.x, point.y, { steps });
  await page.mouse.up();
  await expectChange(() => assetKey(page, name), before, `stroke on ${name}`);
}

export async function commandPalette(page: Page, label: string, id: string) {
  await page.keyboard.press("ControlOrMeta+p");
  const input = page.locator('[id$="ui.search.input"]');
  await input.waitFor({ timeout: 10_000 });
  await input.fill(label);
  const item = page.locator(`[data-command-item-id$=".${id}"], [data-command-item-id="${id}"]`).first();
  await item.waitFor({ timeout: 10_000 });
  assert.equal((await item.getAttribute("aria-label"))?.replace(/…$/u, ""), label, `palette label of ${id}`);
  return { input, item };
}

export async function runPalette(page: Page, label: string, id: string) {
  const { input, item } = await commandPalette(page, label, id);
  for (let step = 0; step < 30 && (await item.getAttribute("aria-selected")) !== "true"; step++) await input.press("ArrowDown");
  assert.equal(await item.getAttribute("aria-selected"), "true", `${id} cannot be reached with the arrow keys`);
  await input.press("Enter");
}
