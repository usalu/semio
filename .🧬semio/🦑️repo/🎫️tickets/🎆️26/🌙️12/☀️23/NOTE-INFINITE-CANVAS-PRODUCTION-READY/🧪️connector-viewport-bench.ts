import { performance } from "node:perf_hooks";
import assert from "node:assert/strict";
import { buildInkSpatialIndex } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗂️ink-spatial-index/🟦️.ts";
import { buildInkLinkSpatialIndex, queryInkLinkSpatialIndex } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗂️ink-spatial-index/🔗️links.ts";
import type { InkItem, InkPreviewNode } from "./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";

const stroke = { token: "foreground" } as const;
function connector(id: string, a: number, b: number, y: number): InkItem {
  return {
    id, kind: "widget", widget: "connector", state: "{}", visible: true, locked: false, name: id,
    x: a, y, width: b - a, height: 1,
    preview: { key: id, type: "link", from: { x: a, y }, to: { x: b, y }, routing: "straight", stroke, strokeWidth: 2 },
  };
}

function links(item: InkItem): readonly Extract<InkPreviewNode, { type: "link" }>[] {
  return item.kind === "widget" && item.preview?.type === "link" ? [item.preview] : [];
}

function median(values: number[]) {
  return values.sort((a, b) => a - b)[Math.floor(values.length / 2)];
}

for (const count of [1000, 10000, 20000]) {
  const blocks = Array.from({ length: count }, (_, position) => connector("distant-" + position, 10000 + position * 120, 10080 + position * 120, 300));
  blocks.push(connector("crossing", -3000, 3000, 80));
  const spatial = buildInkSpatialIndex(blocks);
  const builds: number[] = [];
  let built = buildInkLinkSpatialIndex(spatial, links);
  for (let i = 0; i < 7; i++) {
    const start = performance.now();
    built = buildInkLinkSpatialIndex(spatial, links);
    builds.push(performance.now() - start);
  }
  const queries: number[] = [];
  for (let i = 0; i < 1000; i++) {
    const viewport = { x: -40 + i % 100, y: 0, width: 440, height: 320 };
    const start = performance.now();
    const found = queryInkLinkSpatialIndex(built, viewport);
    queries.push(performance.now() - start);
    assert.deepEqual(found, [count]);
  }
  console.log(JSON.stringify({ connectors: blocks.length, candidates: 1, buildMedianMs: median(builds), queryMedianMs: median(queries) }));
}
