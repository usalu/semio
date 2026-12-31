import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import type { Page } from "playwright";
import fixture from "../psd-mounted-acceptance.json" with { type: "json" };
import { chooseRasterPsdV1 } from "./raster-psd-gate.ts";

type Layer = { id: string; name: string; kind: string; visible?: boolean; opacity?: number; imageKey?: string; mask?: { enabled: boolean; imageKey?: string }; children?: Layer[] };
type Position = { x: number; y: number };
type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = {
  emptyExample(page: Page): Promise<void>;
  exportPixels(page: Page): Promise<Pixels>;
  menu(page: Page, group: string, label: string): Promise<unknown>;
};

const surfaceSelector = '[data-surface-id$=":raster-composite"]';
const limit = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 🌳 Finds the fixture's distinct editable layers in document stack order. */
export function editablePsdLayersV1(layers: Layer[]): { base: Layer; group: Layer; top: Layer } | null {
  const bases = layers.filter(layer => layer.name === fixture.base.name);
  const groups = layers.filter(layer => layer.name === fixture.group);
  const [base] = bases, [group] = groups;
  const [top] = group?.children ?? [];
  if (bases.length !== 1 || groups.length !== 1 || !base || !group || !top || group.children?.length !== 1) return null;
  if (base.kind !== "pixel" || group.kind !== "group" || top.kind !== "pixel" || top.name !== fixture.layer.name) return null;
  if (layers.indexOf(base) >= layers.indexOf(group) || layers.some(layer => layer.name === fixture.layer.name)) return null;
  const ids = [base.id, group.id, top.id], images = [base.imageKey, top.imageKey, top.mask?.imageKey];
  return ids.every(Boolean) && new Set(ids).size === ids.length && images.every(Boolean) && new Set(images).size === images.length && top.mask?.enabled === true && typeof top.opacity === "number" && Math.abs(top.opacity - fixture.layer.opacity / 255) < 1e-6
    ? { base, group, top }
    : null;
}

/** 🎨 Verifies the complete composited export and remembers the imported artwork position. */
export function editablePsdPixelsV1({ data, info }: Pixels, rgba: number[], origin?: Position): Position {
  const { width, height, channels } = info;
  assert.equal(channels, 4);
  assert.equal(data.length, width * height * channels);
  assert.equal(rgba.length, fixture.width * fixture.height * channels);
  const first = Math.floor(data.findIndex((value, index) => index % 4 === 3 && value > 0) / channels);
  assert.ok(first >= 0, "The layered PSD must contribute opaque pixels");
  const actual = { x: first % width, y: Math.floor(first / width) };
  assert.ok(actual.x + fixture.width <= width && actual.y + fixture.height <= height, "The entire artwork must fit in the export");
  if (origin) assert.deepEqual(actual, origin, "Editing visibility must preserve the imported position");
  const expected = Buffer.alloc(data.length), artwork = Buffer.from(rgba);
  const rowBytes = fixture.width * channels;
  for (let row = 0; row < fixture.height; row++) {
    artwork.copy(expected, ((actual.y + row) * width + actual.x) * channels, row * rowBytes, (row + 1) * rowBytes);
  }
  assert.ok(data.equals(expected), "The complete export must match the independent layered PSD pixels");
  return actual;
}

/** 👁️ Imports editable layer contents and proves visibility history through the actual Raster UI. */
export async function verifyRasterEditablePsdV1(page: Page, gate: Gate): Promise<void> {
  const generated = fileURLToPath(new URL("../🗑️generated/psd-edit-", import.meta.url));
  const folder = await mkdtemp(generated);
  try {
    await promisify(execFile)("repo", ["tools", "exec", "--light", "python", "--", fileURLToPath(new URL("../psd-mounted-input.py", import.meta.url)), folder]);
    await gate.emptyExample(page);
    const surface = page.locator(surfaceSelector).first();
    const layers = async (): Promise<Layer[]> => JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]");
    const filename = "psd-mounted-acceptance.psd";
    await chooseRasterPsdV1(page, filename, await readFile(join(folder, filename)), "psd");
    const imported = await page.waitForFunction(({ selector, group }) => {
      const current = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as Layer[];
      return current.some(layer => layer.name === group) || [...document.querySelectorAll("[data-notice-code]")].some(node => node.textContent?.includes("PSD imported as a flattened image"));
    }, { selector: surfaceSelector, group: fixture.group }, { timeout: limit });
    await imported.dispose();
    const adopted = editablePsdLayersV1(await layers());
    assert.ok(adopted, "Import must publish the named base and group with an editable masked child");
    assert.equal(adopted.top.visible, true);
    const origin = editablePsdPixelsV1(await gate.exportPixels(page), fixture.initialRgba);

    const artifact = page.getByRole("tab", { name: "Artifact", exact: true })
      .or(page.getByRole("button", { name: "Artifact", exact: true })).filter({ visible: true }).first();
    const row = (id: string) => page.locator(`[role="treeitem"][id$=${JSON.stringify(id)}]`).filter({ visible: true }).first();
    if (!(await row(adopted.group.id).isVisible())) await artifact.press("Enter");
    await row(adopted.group.id).waitFor({ timeout: limit });
    if (await row(adopted.group.id).getAttribute("aria-expanded") === "false") await row(adopted.group.id).press("ArrowRight");
    const selected = row(adopted.top.id);
    await selected.press("Enter");
    await selected.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: limit });
    const inspection = page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first();
    if (await inspection.getAttribute("aria-pressed") !== "true") await inspection.click();
    const visible = page.locator('[id$=".visible.input"]:visible').first();
    assert.equal(await visible.getAttribute("aria-pressed"), "true");
    const check = async (after: boolean) => {
      const updated = await page.waitForFunction(({ selector, groupId, layerId, after }) => {
        const rows = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]") as Layer[];
        return rows.find(layer => layer.id === groupId)?.children?.find(layer => layer.id === layerId)?.visible === after;
      }, { selector: surfaceSelector, groupId: adopted.group.id, layerId: adopted.top.id, after }, { timeout: limit });
      await updated.dispose();
      const actual = editablePsdLayersV1(await layers());
      assert.ok(actual, "Editing visibility must preserve hierarchy and the separate mask");
      assert.deepEqual([actual.base.id, actual.group.id, actual.top.id, actual.top.mask?.imageKey], [adopted.base.id, adopted.group.id, adopted.top.id, adopted.top.mask?.imageKey]);
      editablePsdPixelsV1(await gate.exportPixels(page), after ? fixture.initialRgba : fixture.editedRgba, origin);
    };
    await visible.focus();
    await page.keyboard.press("Space");
    await check(false);
    const edited = await layers();
    const rejected = "psd-mounted-refusal.psd";
    await chooseRasterPsdV1(page, rejected, await readFile(join(folder, rejected)), "psd");
    await page.locator('[data-notice-code="raster.import.psd-invalid"]').waitFor({ timeout: limit });
    assert.deepEqual(await layers(), edited, "Refusing malformed PSD resources must preserve the complete editable layer tree");
    await check(false);
    await gate.menu(page, "Edit", "Undo");
    await check(true);
    await gate.menu(page, "Edit", "Redo");
    await check(false);
  } finally {
    await rm(folder, { force: true, recursive: true });
  }
}
