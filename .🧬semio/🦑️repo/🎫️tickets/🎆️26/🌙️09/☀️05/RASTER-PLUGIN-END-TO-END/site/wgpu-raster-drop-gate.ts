/** 🧊️ Ticket-only WGPU file-drop witness; the real Raster projection adapter is deliberately unbound. */
import assert from "node:assert/strict";
import type { Page } from "playwright";
import sharp from "sharp";
import fixture from "./raster-file-drop.json" with { type: "json" };
import { patternImage } from "./raster-pattern-fixture.ts";

type Node = { path: string; kind: string; visible: boolean; rect: number[] };
export type Structure = { windowId?: string | null; viewport: { w: number; h: number; dpr: number }; nodes: Node[] };
export type Accessibility = { windows: { windowId: string; windowGeneration: number; nodes: { nodeId: number; key: string; role: string }[] }[] };
type Box = { x: number; y: number; width: number; height: number };
export type RasterBinding = { windowId: string; windowGeneration: number; nodeId: number; nodeKey: string; scenePath: string; documentId: string; imageKeys: string[]; point: { x: number; y: number } };
type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };

/** 🔎️ Adapter methods must read actual accepted Raster state and source-cut provenance, never guessed layout. */
export interface RasterWgpuPort {
  startProvenance(page: Page, signal: AbortSignal): Promise<void>;
  verifySource(page: Page, expectedCut: string, signal: AbortSignal): Promise<void>;
  prepare(page: Page, signal: AbortSignal): Promise<void>;
  observe(page: Page, structure: Structure, signal: AbortSignal): Promise<RasterBinding>;
  verifyTarget(page: Page, structure: Structure, accepted: Accessibility, canvas: Box, binding: RasterBinding, signal: AbortSignal): Promise<void>;
  waitForNewImage(page: Page, before: RasterBinding, signal: AbortSignal): Promise<void>;
  exportPixels(page: Page, signal: AbortSignal): Promise<Pixels>;
}

/** 🧭️ Rejects missing, duplicate, hidden or uncorrelated target projection evidence. */
export function requireRasterBinding(structure: Structure, accessibility: Accessibility, canvas: Box, binding: RasterBinding): void {
  assert.ok(structure && Array.isArray(structure.nodes) && structure.viewport, "Unexpected WGPU structure projection");
  assert.ok(accessibility && Array.isArray(accessibility.windows), "Unexpected WGPU accessibility projection");
  assert.ok(structure.nodes.length <= 16_384 && accessibility.windows.length <= 256, "WGPU projection exceeds the gate bound");
  assert.ok([structure.viewport.w, structure.viewport.h, structure.viewport.dpr].every(value => Number.isFinite(value) && value > 0), "Invalid WGPU viewport projection");
  assert.ok(binding.documentId && binding.windowId && binding.nodeKey && binding.scenePath && Array.isArray(binding.imageKeys), "Incomplete Raster owner projection");
  assert.equal(structure.windowId, binding.windowId, "WGPU structure answers a different window");
  assert.ok(binding.imageKeys.length <= 4096 && new Set(binding.imageKeys).size === binding.imageKeys.length && binding.imageKeys.every(key => typeof key === "string" && key.length > 0), "Raster image identities are ambiguous");
  const scenes = structure.nodes.filter(node => node.path === binding.scenePath && node.kind === "componentScene" && node.visible === true);
  assert.equal(scenes.length, 1, "Expected one visible accepted Raster scene");
  assert.ok(Array.isArray(scenes[0]!.rect) && scenes[0]!.rect.length === 4 && scenes[0]!.rect.every(Number.isFinite) && scenes[0]!.rect[2]! > 0 && scenes[0]!.rect[3]! > 0, "Raster scene has no valid projected rectangle");
  const windows = accessibility.windows.filter(window => window.windowId === binding.windowId && window.windowGeneration === binding.windowGeneration);
  assert.equal(windows.length, 1, "Raster accepted window identity changed or is ambiguous");
  assert.ok(Array.isArray(windows[0]!.nodes), "Unexpected WGPU accepted-node projection");
  assert.equal(windows[0]!.nodes.filter(node => node.nodeId === binding.nodeId && node.key === binding.nodeKey).length, 1, "Raster accepted node identity changed or is ambiguous");
  assert.ok([canvas.x, canvas.y, canvas.width, canvas.height, binding.point.x, binding.point.y].every(Number.isFinite) && canvas.width > 0 && canvas.height > 0, "Invalid canvas or drop coordinates");
  assert.ok(binding.point.x >= canvas.x && binding.point.x < canvas.x + canvas.width && binding.point.y >= canvas.y && binding.point.y < canvas.y + canvas.height, "Raster drop point lies outside WGPU canvas");
}

/** 🆕️ Requires one added image while the exact document and accepted window remain current. */
export function requireSingleAddedImage(before: RasterBinding, after: RasterBinding): string {
  assert.equal(after.documentId, before.documentId, "The active Raster document changed");
  assert.equal(after.windowId, before.windowId, "The Raster window changed");
  assert.equal(after.windowGeneration, before.windowGeneration, "The Raster window generation changed");
  assert.equal(after.nodeId, before.nodeId, "The Raster accepted node changed");
  assert.equal(after.nodeKey, before.nodeKey, "The Raster accepted node key changed");
  assert.equal(after.scenePath, before.scenePath, "The Raster scene changed");
  const old = new Set(before.imageKeys), next = new Set(after.imageKeys);
  assert.equal(old.size, before.imageKeys.length, "Duplicate prior image identities");
  assert.equal(next.size, after.imageKeys.length, "Duplicate new image identities");
  assert.ok([...old].every(key => next.has(key)), "An earlier image disappeared");
  const added = [...next].filter(key => !old.has(key));
  assert.equal(added.length, 1, "Expected exactly one newly imported image");
  return added[0]!;
}

async function structure(page: Page): Promise<Structure> {
  const value = await page.evaluate(async () => {
    const bridge = (window as unknown as { semioWgpuIntrospection?: { dumpStructure?: (windowId: string) => Promise<string> } }).semioWgpuIntrospection;
    if (!bridge?.dumpStructure) throw Error("Missing frame-worker WGPU structure introspection");
    return await bridge.dumpStructure("raster-composite");
  });
  assert.ok(typeof value === "string" && value.length <= 4 * 1024 * 1024, "WGPU structure dump exceeds the gate bound");
  return JSON.parse(value) as Structure;
}
async function accessibility(page: Page, windowId: string): Promise<Accessibility> {
  const value = await page.evaluate(async id => {
    const bridge = (window as unknown as { semioWgpuIntrospection?: { dumpAccessibility?: (windowId: string) => Promise<string> } }).semioWgpuIntrospection;
    if (!bridge?.dumpAccessibility) throw Error("Missing frame-worker WGPU accessibility introspection");
    return await bridge.dumpAccessibility(id);
  }, windowId);
  assert.ok(typeof value === "string" && value.length <= 4 * 1024 * 1024, "WGPU accessibility dump exceeds the gate bound");
  return JSON.parse(value) as Accessibility;
}

/** 🎨️ Requires the bounded changed rectangle to equal the decoded source pixel for pixel. */
export async function requireDropPixels(previous: Pixels, placed: Pixels, expected: Pixels): Promise<void> {
  assert.deepEqual(placed.info, previous.info);
  const { width, height, channels } = placed.info, { width: sourceWidth, height: sourceHeight } = expected.info;
  assert.ok(Number.isSafeInteger(width) && Number.isSafeInteger(height) && width > 0 && height > 0 && width * height <= 4_194_304 && channels === 4, "Export extent exceeds the gate bound");
  assert.equal(previous.data.length, width * height * 4); assert.equal(placed.data.length, previous.data.length);
  assert.ok(Number.isSafeInteger(sourceWidth) && Number.isSafeInteger(sourceHeight) && sourceWidth > 0 && sourceHeight > 0 && expected.info.channels === 4 && expected.data.length === sourceWidth * sourceHeight * 4, "Fixture pixel extent is invalid");
  let changed = 0, left = width, top = height;
  for (let at = 0; at < placed.data.length; at += 4) if (!placed.data.subarray(at, at + 4).equals(previous.data.subarray(at, at + 4))) { const pixel = at / 4; left = Math.min(left, pixel % width); top = Math.min(top, Math.floor(pixel / width)); changed++; }
  assert.equal(changed, sourceWidth * sourceHeight, "Unexpected changed-pixel count after drop");
  assert.ok(left + sourceWidth <= width && top + sourceHeight <= height, "Changed rectangle leaves the exported image");
  const actual = await sharp(placed.data, { raw: { width, height, channels: 4 } }).extract({ left, top, width: sourceWidth, height: sourceHeight }).raw().toBuffer();
  assert.ok(actual.equals(expected.data), "Exported dropped pixels differ from the independently decoded fixture");
}

/** 🧲️ Runs a synthetic MIME-alias drop only when a real projection/export adapter is supplied. */
export async function verifyRasterWgpuDrop(page: Page, port: RasterWgpuPort, expectedCut: string, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  await port.verifySource(page, expectedCut, signal);
  await page.waitForFunction(() => !!document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 90_000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0, "WGPU host reported a boot error");
  const canvas = page.locator("#semio-wgpu-canvas"); assert.equal(await canvas.count(), 1, "Expected exactly one WGPU canvas");
  await page.waitForFunction(async () => { const bridge = (window as unknown as { semioWgpuIntrospection?: { dumpFrameStats?: (windowId: string) => Promise<string> } }).semioWgpuIntrospection; if (!bridge?.dumpFrameStats) return false; const stats = JSON.parse(await bridge.dumpFrameStats("raster-composite")) as { windowId?: string; drawCalls?: number; sceneDraws?: number }; return stats.windowId === "raster-composite" && ((typeof stats.drawCalls === "number" && stats.drawCalls > 0) || (typeof stats.sceneDraws === "number" && stats.sceneDraws > 0)); }, null, { timeout: 30_000 });
  await port.prepare(page, signal);
  const initial = await structure(page), before = await port.observe(page, initial, signal), box = await canvas.boundingBox();
  assert.ok(box, "WGPU canvas has no client rectangle"); const accepted = await accessibility(page, before.windowId); requireRasterBinding(initial, accepted, box, before);
  await port.verifyTarget(page, initial, accepted, box, before, signal);
  const previous = await port.exportPixels(page, signal), png = await patternImage(fixture.width, fixture.height, "png", signal);
  const expected = await sharp(png).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  const transfer = await page.evaluateHandle(({ base64, filename, type }) => {
    const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0)); const data = new DataTransfer();
    data.items.add(new File([bytes], filename, { type }));
    if (data.files[0]?.type !== type) throw Error("Browser discarded the requested MIME alias"); return data;
  }, { base64: png.toString("base64"), filename: fixture.filename, type: fixture.alternateMime });
  try {
    const dispatch = async (type: "dragover" | "drop") => page.evaluate(({ x, y, type, transfer }) => {
      const target = document.querySelector("#semio-wgpu-canvas");
      if (!(target instanceof HTMLCanvasElement) || document.elementFromPoint(x, y) !== target || !(transfer instanceof DataTransfer)) throw Error("Accepted point is not on the WGPU canvas");
      target.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, dataTransfer: transfer }));
    }, { x: before.point.x, y: before.point.y, type, transfer });
    await dispatch("dragover");
    await page.waitForFunction(() => document.querySelector("#semio-wgpu-canvas")?.hasAttribute("data-file-drop-target"), null, { timeout: 30_000 });
    await dispatch("drop");
    await page.waitForFunction(() => !document.querySelector("#semio-wgpu-canvas")?.hasAttribute("data-file-drop-target"), null, { timeout: 30_000 });
    await port.waitForNewImage(page, before, signal);
    const current = await structure(page), after = await port.observe(page, current, signal), currentBox = await canvas.boundingBox();
    assert.ok(currentBox); requireRasterBinding(current, await accessibility(page, after.windowId), currentBox, after); requireSingleAddedImage(before, after);
    await requireDropPixels(previous, await port.exportPixels(page, signal), expected);
  } finally { await transfer.dispose(); }
}
