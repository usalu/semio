/** 🧭️ Strict ticket-only reader for the actual WGPU Raster Composite projections. */
import assert from "node:assert/strict";
import type { Page } from "playwright";
import type { RasterBinding, Structure } from "./wgpu-raster-drop-gate.ts";

type Rect = readonly [number, number, number, number];
type AxNode = { nodeId: number; key: string; role: string; depth: number; label?: string; hidden?: boolean; rect?: number[] };
type Ax = { windows: { windowId: string; windowGeneration: number; nodes: AxNode[] }[] };
type Hit = { controlId: string; kind: string; windowId?: string; rect: number[] };
type Chrome = { generation: number; hits: Hit[] };
type Box = { x: number; y: number; width: number; height: number };
const windowId = "raster-composite", surfaceId = "raster.play.composite", carrier = "framework.scene.paint2d.documentSync";

function rect(value: unknown): Rect {
  assert.ok(Array.isArray(value) && value.length === 4 && value.every(Number.isFinite) && value[2] > 0 && value[3] > 0, "Invalid projected Raster rectangle");
  return value as unknown as Rect;
}
function sameRect(a: Rect, b: Rect): boolean { return a.every((value, index) => Math.abs(value - b[index]!) <= 1.5) }
function contains(r: Rect, x: number, y: number): boolean { return x >= r[0] && y >= r[1] && x < r[0] + r[2] && y < r[1] + r[3] }

/** 📋️ Extracts only a complete projected document and a uniquely measured, unobscured Raster scene. */
export function observeRasterProjection(ax: Ax, structure: Structure & { windowId?: string | null }, chrome: Chrome, canvas: Box): RasterBinding {
  assert.ok(Array.isArray(ax?.windows) && ax.windows.length <= 256, "Unexpected accessibility window projection");
  const windows = ax.windows.filter(window => window.windowId === windowId);
  assert.equal(windows.length, 1, "Raster Composite is not uniquely visible");
  const window = windows[0]!;
  assert.ok(Number.isSafeInteger(window.windowGeneration) && window.windowGeneration > 0 && Array.isArray(window.nodes) && window.nodes.length <= 16_384, "Raster presented generation or nodes are invalid");
  const applications = window.nodes.filter(node => node.role === "application" && node.label === "Raster canvas" && node.hidden !== true);
  assert.equal(applications.length, 1, "Raster canvas accessibility node is missing or ambiguous");
  const application = applications[0]!;
  assert.ok(Number.isSafeInteger(application.nodeId) && application.nodeId >= 0 && typeof application.key === "string" && application.key.length > 0, "Raster node address is not exact");
  const local = rect(application.rect);
  assert.equal(structure?.windowId, windowId, "Structure answers a different window");
  assert.ok(Array.isArray(structure.nodes) && structure.nodes.length <= 16_384, "Unexpected structure projection");
  const scenes = structure.nodes.filter(node => node.kind === "componentScene" && node.visible === true && sameRect(rect(node.rect), local));
  assert.equal(scenes.length, 1, "Raster scene and accessibility rectangle are not unique");
  const anchors = window.nodes.map((node, index) => ({ node, index })).filter(entry => entry.node.key === carrier);
  assert.equal(anchors.length, 1, "Raster document carrier is missing or ambiguous");
  const anchor = anchors[0]!, depth = anchor.node.depth;
  assert.ok(Number.isSafeInteger(depth) && depth >= 0, "Raster document carrier depth is invalid");
  let text = "", chunks = 0;
  for (let at = anchor.index + 1; at < window.nodes.length && window.nodes[at]!.depth > depth; at++) {
    const node = window.nodes[at]!;
    if (node.role === "paragraph") { assert.equal(typeof node.label, "string", "Raster document chunk has no text"); text += node.label; chunks++; assert.ok(text.length <= 1024 * 1024, "Raster document projection exceeds the gate bound"); }
  }
  assert.ok(chunks > 0, "Raster document carrier is empty");
  let document: unknown; try { document = JSON.parse(text) } catch { throw Error("Raster document projection is incomplete or invalid") }
  assert.ok(document && typeof document === "object" && !Array.isArray(document), "Raster document projection has an invalid shape");
  const raster = document as { schema?: unknown; id?: unknown; layers?: unknown };
  assert.equal(raster.schema, "raster.document", "The presented scene does not contain a Raster document");
  assert.ok(typeof raster.id === "string" && raster.id.length > 0 && Array.isArray(raster.layers), "Raster document identity or layers are missing");
  const images = new Set<string>(); let visited = 0;
  const walk = (layers: unknown[], depth: number): void => {
    assert.ok(depth <= 64, "Raster layer nesting exceeds the gate bound");
    for (const value of layers) {
      assert.ok(++visited <= 4096 && value && typeof value === "object" && !Array.isArray(value), "Invalid or oversized Raster layer projection");
      const layer = value as { id?: unknown; kind?: unknown; imageKey?: unknown; children?: unknown };
      assert.ok(typeof layer.id === "string" && layer.id.length > 0, "Raster layer identity is missing");
      assert.ok(layer.kind === "pixel" || layer.kind === "group" || layer.kind === "adjustment", "Unexpected Raster layer kind");
      if (layer.imageKey != null) { assert.ok(typeof layer.imageKey === "string" && layer.imageKey.length > 0, "Raster image identity is invalid"); images.add(layer.imageKey); }
      if (layer.kind === "group") { assert.ok(Array.isArray(layer.children), "Raster group children are missing"); walk(layer.children, depth + 1); }
    }
  };
  walk(raster.layers, 0);
  assert.ok(Number.isSafeInteger(chrome?.generation) && chrome.generation > 0 && Array.isArray(chrome.hits) && chrome.hits.length <= 4096, "Chrome hit ledger is unavailable");
  const hits = chrome.hits.filter(hit => hit.controlId === surfaceId && hit.kind === "ComponentScene" && hit.windowId === windowId);
  assert.equal(hits.length, 1, "Raster Composite hit rectangle is missing or ambiguous");
  const hit = rect(hits[0]!.rect), point = { x: hit[0] + hit[2] / 2, y: hit[1] + hit[3] / 2 };
  assert.ok([canvas.x, canvas.y, canvas.width, canvas.height].every(Number.isFinite) && canvas.width > 0 && canvas.height > 0 && contains([canvas.x, canvas.y, canvas.width, canvas.height], point.x, point.y), "Measured Raster target is outside the WGPU canvas");
  const top = [...chrome.hits].reverse().find(item => { try { return contains(rect(item.rect), point.x, point.y) } catch { return false } });
  assert.equal(top, hits[0], "Measured Raster target is obscured by a later hit");
  return { windowId, windowGeneration: window.windowGeneration, nodeId: application.nodeId, nodeKey: application.key, scenePath: scenes[0]!.path, documentId: raster.id, imageKeys: [...images].sort(), point };
}

/** 📡️ Reads only the live frame-worker introspection projection; no events or state are injected. */
export async function observeRasterPage(page: Page, signal: AbortSignal): Promise<RasterBinding> {
  signal.throwIfAborted();
  const observed = await page.evaluate(async () => {
    const host = (window as unknown as { semioWgpuIntrospection?: { dumpAccessibility?: () => Promise<string>; dumpStructure?: (windowId: string) => Promise<string>; dumpChrome?: () => Promise<string> } }).semioWgpuIntrospection;
    if (!host?.dumpAccessibility || !host.dumpStructure || !host.dumpChrome) throw Error("Missing WGPU frame-worker projection APIs");
    return [await host.dumpAccessibility(), await host.dumpStructure("raster-composite"), await host.dumpChrome(), await host.dumpAccessibility(), await host.dumpStructure("raster-composite"), await host.dumpChrome()];
  });
  signal.throwIfAborted(); assert.ok(observed.every(value => typeof value === "string" && value.length <= 4 * 1024 * 1024), "WGPU projection exceeds the gate bound");
  const canvas = await page.locator("#semio-wgpu-canvas").boundingBox(); assert.ok(canvas, "WGPU canvas is not measured");
  const first = observeRasterProjection(JSON.parse(observed[0]!), JSON.parse(observed[1]!), JSON.parse(observed[2]!), canvas);
  const second = observeRasterProjection(JSON.parse(observed[3]!), JSON.parse(observed[4]!), JSON.parse(observed[5]!), canvas);
  assert.deepEqual(second, first, "Raster accepted owner or target changed during observation");
  return second;
}

/** 🎯️ Rechecks the original window/node address, source and measured target immediately before a drop. */
export async function verifyRasterTarget(page: Page, binding: RasterBinding, signal: AbortSignal): Promise<void> {
  assert.deepEqual(await observeRasterPage(page, signal), binding, "Raster target changed before drop");
}

/** ⏳️ Waits for exactly one added image while refusing a document, window, or node replacement. */
export async function waitForRasterImage(page: Page, before: RasterBinding, signal: AbortSignal): Promise<void> {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    signal.throwIfAborted();
    const current = await observeRasterPage(page, signal);
    assert.equal(current.documentId, before.documentId, "Raster document changed during drop");
    assert.equal(current.windowId, before.windowId); assert.equal(current.windowGeneration, before.windowGeneration);
    assert.equal(current.nodeId, before.nodeId); assert.equal(current.nodeKey, before.nodeKey);
    const prior = new Set(before.imageKeys), now = new Set(current.imageKeys);
    assert.ok([...prior].every(key => now.has(key)), "An earlier Raster image disappeared");
    const added = [...now].filter(key => !prior.has(key));
    if (added.length === 1) return;
    assert.equal(added.length, 0, "Raster drop produced ambiguous image changes");
    await page.waitForTimeout(100);
  }
  throw Error("Raster did not publish the dropped image before the deadline");
}

/** 🧩️ The proven observation half of `RasterWgpuPort`; provenance, preparation and export remain unbound. */
export const rasterWgpuObservation = {
  observe: (page: Page, _structure: Structure, signal: AbortSignal) => observeRasterPage(page, signal),
  verifyTarget: (page: Page, _structure: Structure, _accepted: unknown, _canvas: Box, binding: RasterBinding, signal: AbortSignal) => verifyRasterTarget(page, binding, signal),
  waitForNewImage: waitForRasterImage,
};
