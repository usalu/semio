import assert from "node:assert/strict";
import { inkItemsAtPoint, inkItemsIntersectingRect } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/📐️ink-geometry/🟦️.ts";
import type { InkBounds, InkItem } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import { buildInkSpatialIndex, findInkSpatialItem, findInkSpatialMarqueeHits, findInkSpatialPointHits, findTopInkSpatialHit } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗂️ink-spatial-index/🟦️.ts";
import { topLevelMarqueeHitsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/👆️ink-pointer/📋️marquee-top-level.ts";

function medianBatchMs(run: () => unknown): number {
  run();
  const runs = Array.from({ length: 7 }, () => {
    const start = performance.now();
    run();
    return performance.now() - start;
  }).sort((a, b) => a - b);
  return Number(runs[Math.floor(runs.length / 2)]!.toFixed(3));
}

for (const count of [5_000, 20_000]) {
  const blocks: InkItem[] = Array.from({ length: count }, (_, id) => ({
    id: String(id), name: "Canvas block", kind: "math", tex: "x", displayMode: false,
    x: id % 120 * 180, y: Math.floor(id / 120) * 145, width: 110, height: 85,
    rotation: id % 5 === 0 ? 20 : 0, visible: id % 17 !== 0, locked: id % 13 === 0,
  }));
  const samples = Array.from({ length: 200 }, (_, id) => {
    const block = blocks[(id * 73 + 12) % count]!;
    return { x: block.x + (id % 2 ? 18 : 145), y: block.y + 44 };
  });
  const rectangles: InkBounds[] = samples.map(({ x, y }) => ({ x: x - 25, y: y - 25, width: 120, height: 120 }));
  const index = buildInkSpatialIndex(blocks);
  const formerPress = () => samples.map(({ x, y }) => inkItemsAtPoint(blocks, x, y, 4)[0]?.id ?? null);
  const indexPress = () => samples.map(({ x, y }) => findTopInkSpatialHit(index, x, y, 4)?.id ?? null);
  const formerContext = () => samples.map(({ x, y }) => inkItemsAtPoint(blocks, x, y).map(item => item.id));
  const indexedContext = () => samples.map(({ x, y }) => findInkSpatialPointHits(index, x, y).map(item => item.id));
  const formerMarquee = () => rectangles.map(rect => topLevelMarqueeHitsV1(blocks, inkItemsIntersectingRect(blocks, rect).map(id => findInkSpatialItem(index, id))).map(item => item.id));
  const indexMarquee = () => rectangles.map(rect => findInkSpatialMarqueeHits(index, rect, false).map(item => item.id));
  assert.deepEqual(indexPress(), formerPress());
  assert.deepEqual(indexedContext(), formerContext());
  assert.deepEqual(indexMarquee(), formerMarquee());
  console.log(JSON.stringify({ count, queries: samples.length, indexBuildMs: medianBatchMs(() => buildInkSpatialIndex(blocks)), formerPressMs: medianBatchMs(formerPress), indexPressMs: medianBatchMs(indexPress), formerContextMs: medianBatchMs(formerContext), indexContextMs: medianBatchMs(indexedContext), formerMarqueeMs: medianBatchMs(formerMarquee), indexMarqueeMs: medianBatchMs(indexMarquee) }));
}
