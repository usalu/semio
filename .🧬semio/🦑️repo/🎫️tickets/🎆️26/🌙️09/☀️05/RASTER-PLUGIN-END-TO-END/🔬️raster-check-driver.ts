import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import { readFile } from "node:fs/promises";
import type { Download, Locator, Page } from "playwright";
import sharp from "sharp";
import { EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID } from "@semio-tech/framework-manifest/definitions-action-ids-and-shell-brand";
import { dismissIntroduction, seatLocale, unfoldActionsRail } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";

/** 🎯️ The browser driver shared by the raster workflow scripts and checks. */
export const composite = '[data-surface-id$=":raster-composite"]';
export const navigator = '[data-view-mode="navigator"][data-layers-json]';
export const browserArgs = ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])];

export async function boot(page: Page, address: string, archiveLoadFailures: readonly string[] = []) {
  const timeout = 180_000;
  const response = await page.goto(address, { waitUntil: "commit", timeout: 15_000 });
  console.log("[STAGE] navigation committed");
  assert(response?.ok(), "Raster preview did not return a successful response");
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout, polling: 100 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "Raster shell reported a startup error");
  console.log("[STAGE] shell ready");
  const dump = async (label: string) => console.log("[STATE]", label, JSON.stringify(await page.evaluate(() => ({ windows: Array.from(document.querySelectorAll("[data-window-id], [id*='window']")).slice(0, 40).map(e => ({ id: e.id, window: e.getAttribute("data-window-id") })), surfaces: Array.from(document.querySelectorAll("[data-surface-id]")).map(e => e.getAttribute("data-surface-id")), text: document.body.innerText.slice(0, 6000) }))));
  await dump("shell-ready");
  await dismissIntroduction(page);
  console.log("[STAGE] introduction dismissed; waiting for Composite and Navigator");
  await dump("locale-seated");
  const surfaces = [composite, navigator];
  try {
    await Promise.all(surfaces.map(selector => page.locator(selector).first().locator("canvas").first().waitFor({ state: "visible", timeout: 30_000 })));
  }
  catch (error) { await dump("canvas-timeout").catch(() => undefined); throw error; }
  const englishExample = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true }).first();
  if (!await englishExample.isVisible()) {
    const result = await seatLocale(page, "en");
    console.log("[STAGE] English locale selection", result);
  }
  await englishExample.waitFor({ state: "visible", timeout: 30_000 });
  console.log("[STAGE] English Example control visible");
  assert.deepEqual(archiveLoadFailures, [], "Raster editor archive load must retain the original caller's work authority");
  if (process.env.RASTER_WORKFLOW_TRACE_TRANSPORT !== "1") {
    await page.waitForFunction((selectors) => selectors.every(selector => {
      const assets = document.querySelector(selector)?.getAttribute("data-assets-json") ?? "{}";
      return Object.hasOwn(JSON.parse(assets), "semio-emblem");
    }), surfaces, { timeout, polling: 100 });
    await page.getByText(/^Image rendering failed:/).first().waitFor({ state: "hidden", timeout });
  }
}

export async function action(page: Page, verb: string) {
  if (verb === "undo" || verb === "redo") {
    const history = page.getByText("History", { exact: true }).filter({ visible: true }).first();
    const label = page.getByText(verb === "undo" ? "Undo" : "Redo", { exact: true }).filter({ visible: true }).first();
    if (!(await label.isVisible()) && await history.isVisible()) await pressLabel(history);
    await pressLabel(label);
    return;
  }
  const selector = `[id="action.${verb}"]:visible`;
  const row = page.locator(selector).first();
  const transferActions: Readonly<Record<string, string>> = {
    importPng: "Import Image",
    exportPng: "Downloads the visible image as PNG with transparency. Layers remain editable.",
    [IMPORT_ARTIFACT_DOCUMENT_ACTION_ID]: "Import Document…",
    [EXPORT_ARTIFACT_DOCUMENT_ACTION_ID]: "Export Document",
  };
  const directLabel = transferActions[verb];
  if (directLabel) {
    const label = page.getByText(directLabel, { exact: true }).filter({ visible: true }).first();
    if (!(await label.isVisible())) {
      const transfer = page.getByText("Transfer", { exact: true }).filter({ visible: true }).first();
      if (!(await transfer.isVisible())) {
        const command = page.getByRole("button", { name: "Command", exact: true });
        if (await command.getAttribute("aria-pressed") !== "true") await command.press("Enter");
        await transfer.or(label).first().waitFor({ state: "visible", timeout: 15_000 });
      }
      if (!(await label.isVisible())) await pressLabel(transfer);
    }
    await pressLabel(label);
    return;
  }
  if (!(await row.isVisible())) await unfoldActionsRail(page);
  await row.waitFor({ state: "visible", timeout: 30_000 });
  const staged = (await row.textContent())?.trim().endsWith("…");
  await pressActionRow(row);
  if (staged) {
    const stage = page.locator(`[data-slot="window-action-pane"] [id$=".action.${verb}.execute"]:visible`).first();
    await stage.waitFor({ state: "visible", timeout: 8_000 });
    await pressActionRow(stage);
  }
}

export async function pressLabel(label: Locator) {
  await label.waitFor({ state: "visible", timeout: 10_000 });
  const control = label.locator("xpath=ancestor-or-self::*[self::button or @role='button' or @role='treeitem'][1]");
  await control.press("Enter", { timeout: 10_000 });
}

export async function pressActionRow(row: Locator) {
  const label = row.locator("button[data-slot=tree-label]").first();
  if (await label.count()) await label.press("Enter", { timeout: 20_000 });
  else await row.press("Enter", { timeout: 20_000 });
}

export async function readDownload(download: Download) {
  const chunks: Buffer[] = [];
  for await (const chunk of await download.createReadStream()) chunks.push(Buffer.from(chunk));
  return Buffer.concat(chunks);
}

export async function downloadAction(page: Page, verb: string) {
  const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), action(page, verb)]);
  return { name: download.suggestedFilename(), bytes: await readDownload(download) };
}

export async function png(page: Page) {
  const { name, bytes } = await downloadAction(page, "exportPng");
  assert.match(name, /\.png$/i);
  console.log("[PNG] bytes",bytes.length,"sha256",createHash("sha256").update(bytes).digest("hex"));
  const decoded = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert(decoded.info.width > 0 && decoded.info.height > 0);
  return decoded;
}

export async function waitForCanvasColor(surface: Locator, target: readonly [number, number, number]) {
  const canvas = surface.locator("canvas").first();
  const deadline = Date.now() + 30_000;
  while (Date.now() < deadline) {
    const screenshot = await canvas.screenshot({ animations: "disabled", scale: "css", timeout: 10_000 });
    const { data, info } = await sharp(screenshot).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    let matches = 0, x = 0, y = 0;
    for (let index = 0; index < data.length; index += 4) {
      if (!target.every((channel, offset) => Math.abs(data[index + offset]! - channel) <= 3)) continue;
      const pixel = index / 4;
      matches += 1;
      x += pixel % info.width + 0.5;
      y += Math.floor(pixel / info.width) + 0.5;
    }
    if (matches >= 16) return { x: x / matches / info.width, y: y / matches / info.height };
  }
  assert.fail(`The visible Raster canvas did not show RGB ${target.join(", ")}`);
}

export async function importedAsset(page: Page) {
  const layers = await page.locator(composite).first().getAttribute("data-layers-json");
  const key = (JSON.parse(layers ?? "[]") as Array<{ imageKey?: string }>).find((layer) => layer.imageKey)?.imageKey;
  assert(key, "The rendered imported layer has no image asset");
  return key;
}

export async function waitForImportedAsset(page: Page, key: string, changed = false, surfaceSelector = composite) {
  const witness = await page.waitForFunction(({ selector, expected, changed }) => {
    const layers = document.querySelector(selector)?.getAttribute("data-layers-json");
    return (JSON.parse(layers ?? "[]") as Array<{ imageKey?: string }>)
      .find(layer => layer.imageKey && (changed ? layer.imageKey !== expected : layer.imageKey === expected))?.imageKey ?? false;
  }, { selector: surfaceSelector, expected: key, changed }, { polling: 100, timeout: process.env.RASTER_WORKFLOW_TRACE_TRANSPORT === "1" ? 120_000 : 60_000 });
  const imageKey = await witness.jsonValue();
  await witness.dispose();
  assert(imageKey, "The renderer did not publish the expected image asset");
  return imageKey;
}

export async function artifactLayer(page: Page, layer: string | Locator, panelName = "Artifact", timeout = 30_000) {
  const row = typeof layer === "string"
    ? page.getByRole("treeitem").filter({ has: page.getByText(layer, { exact: true }), visible: true }).first()
    : layer.filter({ visible: true });
  const panel = page.getByRole("tab", { name: panelName, exact: true })
    .or(page.getByRole("button", { name: panelName, exact: true })).filter({ visible: true }).first();
  if (!(await row.isVisible()) && !(await panel.evaluate(element =>
    element.matches('[aria-selected="true"],[aria-pressed="true"],[aria-expanded="true"]')
  ))) await panel.press("Enter");
  await row.waitFor({ state: "visible", timeout });
  return { row, panel };
}

export async function stroke(page: Page, surface: Locator, point: { x: number; y: number }, previousAsset: string, surfaceSelector = composite) {
  const layers = JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as Array<{ name: string; imageKey?: string }>;
  const name = layers.find(layer => layer.imageKey === previousAsset)?.name;
  assert(name, "The imported image must have an editable layer in the current document");
  const { row, panel } = await artifactLayer(page, name);
  await row.press("Enter");
  await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ state: "visible", timeout: 30_000 });
  await panel.press("Enter");
  const editor = surface.getByRole("application", { name: "Image editor" });
  await editor.focus();
  if (await surface.getAttribute("data-scene-utility") !== "paintBrush") await page.keyboard.press("b");
  await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({ state: "visible", timeout: 30_000 });
  const box = await surface.locator("canvas").first().boundingBox();
  assert(box, "Raster canvas is not visible");
  const x = box.x + box.width * point.x, y = box.y + box.height * point.y;
  assert(await editor.evaluate((element, point) => element.contains(document.elementFromPoint(point.x, point.y)), { x, y }), "The imported image is covered by another control");
  await page.mouse.move(x - 6, y);
  await page.mouse.down();
  await page.mouse.move(x + 6, y + 6, { steps: 6 });
  const releaseStarted = performance.now();
  await page.mouse.up();
  const [asset] = await Promise.all([
    waitForImportedAsset(page, previousAsset, true, surfaceSelector).then((key) => {
      if (process.env.RASTER_WORKFLOW_TRACE_BRUSH === "1") console.log("[DIAG-BRUSH] Published asset", key);
      return { key, milliseconds: performance.now() - releaseStarted };
    }),
    surface.getByRole("status").filter({ hasText: /^Edit applied$/ }).waitFor({ timeout: 30_000 }),
  ]).catch(async (error: unknown) => {
    if (process.env.RASTER_WORKFLOW_TRACE_BRUSH === "1") console.log("[DIAG-BRUSH] Timeout", JSON.stringify(await page.evaluate(({ selector, x, y }) => {
      const surface = document.querySelector(selector), hit = document.elementFromPoint(x, y);
      return { point: { x, y }, canvas: surface?.querySelector("canvas")?.getBoundingClientRect().toJSON(), surface: surface?.outerHTML.slice(0, 6000), selected: [...document.querySelectorAll('[role="treeitem"][aria-selected="true"]')].map(node => ({ text: node.textContent?.trim().slice(0, 200), id: node.id, html: node.outerHTML.slice(0, 1200) })), hit: hit?.outerHTML.slice(0, 1200), cover: [...document.querySelectorAll("[data-semio-document-switch],[inert]")].map(node => node.outerHTML.slice(0, 300)), notices: [...document.querySelectorAll('[data-notice-code],[role="alert"],[role="status"]')].map(node => ({ code: node.getAttribute("data-notice-code"), text: node.textContent?.trim().slice(0, 200) })).filter(row => row.text), receipts: [...document.querySelectorAll("[data-semio-command-receipt]")].map(node => node.getAttribute("data-semio-command-receipt")), log: (window as any).__h?.log?.slice(-10) };
    }, { selector: surfaceSelector, x, y })));
    throw error;
  });
  console.log(`[STAGE] Stroke release to published image asset: ${Math.round(asset.milliseconds)} ms`);
  return asset.key;
}

export async function verifyExampleWindows(page: Page) {
  const fixture = new URL("../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🖼️semio-emblem.png", import.meta.url);
  const decoded = await sharp(await readFile(fixture)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert(decoded.info.width > 0 && decoded.info.height > 0);
  const palette = (data: Uint8Array) => {
    const result = new Set<string>();
    for (let i = 0; i < data.length; i += 4) {
      const r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
      if (data[i + 3]! > 240 && Math.max(r, g, b) - Math.min(r, g, b) > 40) result.add([r, g, b].map(v => Math.floor(v / 64)).join(":"));
    }
    return result;
  };
  const expected = palette(decoded.data);
  assert(expected.size >= 2, "Example fixture has insufficient colored pixels");
  const check = async (role: string, kinds: readonly string[], layerName: string) => {
    for (const kind of kinds) {
      const selector = `[data-surface-role=${JSON.stringify(role)}][data-surface-window-kind-id=${JSON.stringify(kind)}] [data-layers-json]`;
      const host = page.locator(selector).filter({ visible: true }).first();
      await page.waitForFunction(({ selector, name }) => {
        return Array.from(document.querySelectorAll(selector)).some(element => {
          if (!element.getClientRects().length) return false;
          const layers = JSON.parse(element.getAttribute("data-layers-json") ?? "[]") as { name?: string; imageKey?: string }[];
          const assets = JSON.parse(element.getAttribute("data-assets-json") ?? "{}") as Record<string, { width: number; height: number }>;
          return layers.some(layer => {
            const asset = layer.imageKey ? assets[layer.imageKey] : undefined;
            return layer.name === name && asset && asset.width > 0 && asset.height > 0;
          });
        });
      }, { selector, name: layerName }, { timeout: 90_000 });
      const canvas = host.locator("canvas").first();
      await canvas.waitFor({ state: "visible", timeout: 30_000 });
      const deadline = Date.now() + 30_000;
      let matched = false;
      while (Date.now() < deadline) {
        const pixels = await sharp(await canvas.screenshot({ animations: "disabled", timeout: 10_000 })).ensureAlpha().raw().toBuffer();
        if ([...palette(pixels)].filter(color => expected.has(color)).length >= 2) { matched = true; break; }
        await page.waitForTimeout(250);
      }
      assert(matched, `${role} ${kind} did not render the example fixture`);
    }
  };
  const example = page.getByRole("combobox", { name: "Example", exact: true }).filter({ visible: true });
  const fixtures = new Map([["Demo", "Backdrop"], ["Emblem Study", "Emblem"]]);
  const options = page.getByRole("listbox").getByRole("option");
  for (const [label, layerName] of fixtures) {
    await example.click();
    await options.first().waitFor({ state: "visible", timeout: 15_000 });
    assert.deepEqual((await options.allTextContents()).map(text => text.trim()).sort(),
      ["No example", ...fixtures.keys()].sort(), "The example picker must expose the full Raster example registry");
    await page.getByRole("listbox").getByRole("option", { name: label, exact: true }).click();
    await check("editor", ["raster-composite", "raster-navigator"], layerName);
    await page.locator('[id="playground.navbar.roles.viewer"]').press("Enter");
    await check("viewer", ["framework.window.image", "raster-view-navigator"], layerName);
    await page.locator('[id="playground.navbar.roles.editor"]').press("Enter");
    await check("editor", ["raster-composite", "raster-navigator"], layerName);
    console.log("[STAGE] React example content verified in editor and viewer", label);
  }
  await example.click();
  await page.getByRole("listbox").getByRole("option", { name: "Demo", exact: true }).click();
  await check("editor", ["raster-composite", "raster-navigator"], "Backdrop");
}
