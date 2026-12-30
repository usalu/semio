import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import assert from "node:assert/strict";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost";
const load = path => import(pathToFileURL(resolve(root, path)).href);
const { buildInkSpatialIndex } = await load("🗂️ink-spatial-index/🟦️.ts");
const { applyInkDraft, pushInkDraft } = await load("🩹️ink-draft/🟦️.ts");
for (const size of [1000, 5000]) {
  const blocks = Array.from({ length: size }, (_, i) => ({ id: `b${i}`, kind: "text", x: (i % 100) * 200, y: Math.floor(i / 100) * 200, width: 100, height: 60, rotation: 0, visible: true, locked: false, name: "", paragraphs: [] }));
  const scene = { id: "fixture", blocks, assets: {}, camera: { x: 0, y: 0, zoom: 1 } };
  let draft = [];
  const start = performance.now();
  for (let frame = 1; frame <= 8; frame++) {
    const block = { ...blocks[0], x: frame };
    draft = pushInkDraft(draft, [{ operation: "updateBlock", blockId: block.id, block }]);
    const synchronous = applyInkDraft(scene, draft);
    const rendered = applyInkDraft(scene, draft);
    assert.notEqual(synchronous.blocks, scene.blocks);
    assert.notEqual(rendered.blocks, scene.blocks);
    const index = buildInkSpatialIndex(rendered.blocks);
    assert.equal(index.items.length, size);
    assert.equal(index.items[0].x, frame);
  }
  console.log(JSON.stringify({ size, frames: 8, indexedItems: size * 8, elapsedMs: Math.round((performance.now() - start) * 100) / 100 }));
}
