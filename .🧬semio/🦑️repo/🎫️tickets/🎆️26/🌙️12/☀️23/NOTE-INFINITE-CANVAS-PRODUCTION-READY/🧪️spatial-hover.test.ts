import { expect, test } from "bun:test";
import fc from "fast-check";
import { filter, findLast } from "lodash";
import { flattenInkItems, inkItemExtent, inkItemHits } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/📐️ink-geometry/🟦️.ts";
import type { InkDocument, InkItem } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import { buildInkSpatialIndex, findInkSpatialMarqueeHits, findInkSpatialPointHits, findTopInkSpatialHit } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗂️ink-spatial-index/🟦️.ts";

import { inkConnectorEndAt } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🔗️ink-connect/🟦️.ts";
import anchorFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🖋️ink-canvas-surface/✍️text-commit.json";

const offset = fc.integer({ min: -35, max: 35 });
const block = fc.record({
  x: fc.integer({ min: -820, max: 820 }),
  y: fc.integer({ min: -820, max: 820 }),
  width: fc.integer({ min: 1, max: 80 }),
  height: fc.integer({ min: 1, max: 80 }),
  rotation: fc.integer({ min: -360, max: 360 }),
  visible: fc.boolean(),
  locked: fc.boolean(),
  stroke: fc.boolean(),
  strokeWidth: fc.integer({ min: 1, max: 90 }),
});

test("indexed top hit matches reverse paint order for rotated, grouped, thick and hidden items", () => {
  fc.assert(fc.property(fc.array(block, { minLength: 4, maxLength: 32 }), offset, offset, fc.integer({ min: 1, max: 24 }), (rows, dx, dy, pressSlop) => {
    const items: InkItem[] = rows.map(({ stroke, strokeWidth, ...model }, index) => {
      const base = { ...model, id: String(index), name: String(index) };
      return stroke
        ? { ...base, kind: "stroke", points: [[0, 0], [model.width, model.height]], strokeWidth, color: [0, 0, 0, 1] }
        : { ...base, kind: "math", tex: "", displayMode: false };
    });
    const blocks: InkItem[] = [{ ...items[0]!, id: "group", kind: "group", children: items.slice(0, 3) }, ...items.slice(3)];
    const index = buildInkSpatialIndex(blocks);
    const paintOrder = flattenInkItems(blocks);
    for (const { x, y, width, height } of items) {
      for (const [px, py] of [[x, y], [x + width / 2 + dx, y + height / 2 + dy], [x + width, y + height]]) {
        for (const slop of [0, pressSlop]) {
          const expected = (item: InkItem) => item.visible && inkItemHits(item, px!, py!, slop);
          expect(findTopInkSpatialHit(index, px!, py!, slop)?.id ?? null).toBe(findLast(paintOrder, expected)?.id ?? null);
          expect(findInkSpatialPointHits(index, px!, py!, slop).map(item => item.id)).toEqual(filter(paintOrder, expected).map(item => item.id).reverse());
        }
      }
    }
  }), { seed: 268124, numRuns: 300 });
});

test("indexed marquee agrees with a separate collection oracle", () => {
  fc.assert(fc.property(fc.array(block, { minLength: 4, maxLength: 60 }), block, fc.boolean(), (rows, range, contained) => {
    const items: InkItem[] = rows.map((row, id) => ({ ...row, id: String(id), name: String(id), kind: "math", tex: "", displayMode: false }));
    const blocks: InkItem[] = [{ ...items[0]!, id: "group", kind: "group", children: items.slice(0, 3) }, ...items.slice(3)];
    const { x, y, width, height } = range;
    const rect = { x, y, width: width * 12, height: height * 12 };
    const expected = filter(blocks, (item) => {
      if (!item.visible || item.locked) return false;
      const bounds = inkItemExtent(item);
      const west = bounds.x - rect.x;
      const east = west + bounds.width;
      const north = bounds.y - rect.y;
      const south = north + bounds.height;
      return contained
        ? Math.min(west, north) >= 0 && east <= rect.width && south <= rect.height
        : east > 0 && west < rect.width && south > 0 && north < rect.height;
    });
    expect(findInkSpatialMarqueeHits(buildInkSpatialIndex(blocks), rect, contained).map(item => item.id)).toEqual(expected.map(item => item.id));
  }), { seed: 268124, numRuns: 300 });
});

test("connector anchor candidates match an independent inverse-rotation paint search", () => {
  fc.assert(fc.property(fc.array(block, { minLength: 4, maxLength: 30 }), offset, offset, fc.constantFrom(0.125, 0.5, 1, 2, 8), (rows, dx, dy, zoom) => {
    const items: InkItem[] = rows.map(({ stroke, strokeWidth, ...model }, position) => {
      const base = { ...model, id: String(position), name: String(position) };
      if (stroke) return { ...base, kind: "stroke", points: [[0, 0]], strokeWidth, color: [0, 0, 0, 1] };
      if (position % 5 === 0) return { ...base, kind: "widget", widget: "note.connector", state: "" };
      return { ...base, kind: "math", tex: "", displayMode: false };
    });
    const blocks: InkItem[] = [{ ...items[0]!, id: "group", kind: "group", children: items.slice(0, 3) }, ...items.slice(3)];
    const doc = { blocks } as InkDocument;
    const index = buildInkSpatialIndex(blocks);
    const padding = 14 / zoom;
    for (const sample of items) {
      const exclude = sample.id;
      const x = sample.x + sample.width / 2 + dx;
      const y = sample.y + sample.height / 2 + dy;
      const expected = findLast(items, (item) => {
        if (!item.visible || item.id === exclude || item.kind !== "math") return false;
        const radius = -item.rotation! * Math.PI / 180;
        const fromCenterX = x - item.x - item.width / 2;
        const fromCenterY = y - item.y - item.height / 2;
        const localX = Math.cos(radius) * fromCenterX - Math.sin(radius) * fromCenterY;
        const localY = Math.sin(radius) * fromCenterX + Math.cos(radius) * fromCenterY;
        return Math.abs(localX) <= item.width / 2 + padding && Math.abs(localY) <= item.height / 2 + padding;
      });
      const hit = inkConnectorEndAt(doc, x, y, zoom, exclude, index);
      expect("blockId" in hit ? hit.blockId : null).toBe(expected?.id ?? null);
      expect(hit).toEqual(inkConnectorEndAt(doc, x, y, zoom, exclude));
    }
  }), { seed: 268124, numRuns: 300 });
});

test("neutral connector pointer samples agree with a separate paint search", () => {
  const law = anchorFixture.spatialConnector;
  const items = Array.from({ length: law.count }, (_, index) => ({ id: "anchor-" + index, x: 40 + index * law.spacing, width: 40 }));
  items.push({ id: "anchor-top", x: 67, width: 15 });
  const result = law.points.map(({ at: [screenX, screenY] }) => {
    const x = screenX! / law.zoom;
    const y = screenY! / law.zoom;
    const padding = 14 / law.zoom;
    return findLast(items, (item) => x >= item.x - padding && x <= item.x + item.width + padding && y >= 70 - padding && y <= 110 + padding)?.id ?? null;
  });
  expect(result).toEqual(law.points.map(({ target }) => target));
});
