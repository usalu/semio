/** 🧪️ Synthetic falsification of the real WGPU projection contracts. */
import { expect, test } from "bun:test";
import type { Page } from "playwright";
import { observeRasterPage, observeRasterProjection, verifyRasterTarget } from "./wgpu-raster-observation.ts";

const canvas = { x: 0, y: 0, width: 800, height: 600 };
const document = JSON.stringify({ schema: "raster.document", id: "semio-demo", title: "Semio Raster Demo", layers: [{ kind: "pixel", id: "backdrop", imageKey: "semio-emblem" }] });
const ax = { windows: [{ windowId: "raster-composite", windowGeneration: 7, nodes: [
  { nodeId: 1, key: "raster.play.composite", role: "application", label: "Raster canvas", depth: 0, rect: [0, 0, 300, 200] },
  { nodeId: 2, key: "framework.scene.paint2d.documentSync", role: "group", depth: 0 },
  { nodeId: 3, key: "c0", role: "paragraph", depth: 1, label: document }
] }] };
const structure = { windowId: "raster-composite", viewport: { w: 300, h: 200, dpr: 1 }, nodes: [{ path: "root/componentScene", kind: "componentScene", visible: true, rect: [0, 0, 300, 200] }] };
const chrome = { generation: 4, hits: [{ controlId: "raster.play.composite", kind: "ComponentScene", windowId: "raster-composite", rect: [100, 120, 300, 200] }] };

test("🧭️ resolves one accepted Raster scene, complete document and measured hit", () => {
 const value = observeRasterProjection(ax, structure, chrome, canvas);
 expect(value).toMatchObject({ documentId: "semio-demo", imageKeys: ["semio-emblem"], windowId: "raster-composite", windowGeneration: 7, nodeId: 1, point: { x: 250, y: 220 } });
});

test("🛑️ refuses clipped payload, stale or ambiguous owners, unmeasured and occluded target", () => {
 const truncated = structuredClone(ax); truncated.windows[0]!.nodes[2]!.label = document.slice(0, -4);
 expect(() => observeRasterProjection(truncated, structure, chrome, canvas)).toThrow();
 expect(() => observeRasterProjection(ax, { ...structure, windowId: "other" }, chrome, canvas)).toThrow();
 expect(() => observeRasterProjection({ windows: [{ ...ax.windows[0]!, windowGeneration: 0 }] }, structure, chrome, canvas)).toThrow();
 expect(() => observeRasterProjection(ax, structure, { ...chrome, hits: [] }, canvas)).toThrow();
 expect(() => observeRasterProjection(ax, structure, { ...chrome, hits: [...chrome.hits, { controlId: "cover", kind: "Generic", windowId: "other", rect: [100, 120, 300, 200] }] }, canvas)).toThrow();
 expect(() => observeRasterProjection(ax, { ...structure, nodes: [...structure.nodes, ...structure.nodes] }, chrome, canvas)).toThrow();
});

test("🔁️ a changed window generation between frame-worker reads or before input is refused", async () => {
 const next = structuredClone(ax); next.windows[0]!.windowGeneration++;
 const fake = (tail: typeof ax) => ({
   evaluate: async () => [ax, structure, chrome, tail, structure, chrome].map(value => JSON.stringify(value)),
   locator: () => ({ boundingBox: async () => canvas }),
 }) as unknown as Page;
 const signal = new AbortController().signal;
 const observed = await observeRasterPage(fake(ax), signal);
 await expect(observeRasterPage(fake(next), signal)).rejects.toThrow();
 await expect(verifyRasterTarget(fake(next), observed, signal)).rejects.toThrow();
});
