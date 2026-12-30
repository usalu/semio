import assert from "node:assert/strict";
import { test } from "node:test";
import lodash from "lodash";
import { findInkItem } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/📐️ink-geometry/🟦️.ts";
import { applyEventsLocal, applyInkCanvasEventLocal } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🌳️ink-document-ops/🟦️.ts";
import { applyInkDraft, pushInkDraft } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🩹️ink-draft/🟦️.ts";
import { buildInkSpatialIndex, findInkSpatialItem } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🗂️ink-spatial-index/🟦️.ts";
import type { InkCanvasEvent, InkDocument, InkItem } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import fixture from "./🧫️large-selection.json";

test("canvas selection looks up every block in a 5,000-block scene", () => {
  const { count, child, group, missing, duplicate } = fixture;
  const items = Array.from({ length: count }, (_, position) => ({
    id: String(position), kind: "text", x: (position % 100) * 200, y: Math.floor(position / 100) * 100,
    width: 180, height: 80, paragraphs: [],
  } as unknown as InkItem));
  const nested = { ...items[0], id: child } as InkItem;
  items[0] = { ...items[0], kind: "group", id: group, children: [nested] } as InkItem;
  items.push({ ...nested, id: duplicate, x: nested.x + 100 });
  const index = buildInkSpatialIndex(items);
  const document = { blocks: items } as InkDocument;
  const firstById = lodash.keyBy([items[0], nested, ...items.slice(1)].reverse(), "id");
  for (const id of [child, group, missing, ...items.map((item) => item.id)]) {
    const actual = findInkSpatialItem(index, id);
    assert.equal(actual, firstById[id] ?? null);
    assert.equal(actual, findInkItem(document, id));
  }
});

test("bulk optimistic edits preserve order and leave untouched branches mounted", () => {
  const child = { id: fixture.child, kind: "math", x: 0, y: 0 } as InkItem;
  const group = { kind: "group", id: fixture.group, children: [child] } as InkItem;
  const items = Array.from({ length: fixture.count }, (_, position) => ({ ...child, id: String(position) }));
  const initial = { blocks: [group, ...items] } as InkDocument;
  const added = { ...child, id: "pasted" };
  const events: InkCanvasEvent[] = [
    { operation: "addBlock", block: added },
    { operation: "addBlock", block: { ...added, id: "next" } },
    { operation: "addBlock", block: { ...added, id: "between" }, index: 1 },
    { operation: "updateBlock", blockId: added.id, block: { ...added, x: 70 } },
    ...items.map((block): InkCanvasEvent => ({ operation: "removeBlock", blockId: block.id })),
    { operation: "removeBlock", blockId: "next" },
  ];
  const actual = applyEventsLocal(initial, events);
  assert.deepEqual(actual, events.reduce(applyInkCanvasEventLocal, initial));
  assert.equal(actual.blocks[0], group);
  assert.deepEqual(actual.blocks.map((block) => block.id), [fixture.group, "between", "pasted"]);
});

test("a bulk draft checks which pasted blocks already arrived in one scan", () => {
  const items = Array.from({ length: fixture.count }, (_, position) => ({ id: String(position), kind: "math", x: 0, y: 0 } as InkItem));
  const additions = [items[0]!, ...items.map((block) => ({ ...block, id: `pasted-${block.id}` }))];
  let walks = 0;
  const observed = new Proxy(items, {
    get(target, key, receiver) {
      if (key === Symbol.iterator) walks++;
      return Reflect.get(target, key, receiver);
    },
  });
  const scene = { blocks: observed } as InkDocument;
  const draft = pushInkDraft([], additions.map((block) => ({ operation: "addBlock", block })), null);
  const actual = applyInkDraft(scene, draft);
  assert.deepEqual(actual.blocks, lodash.uniqBy([...items, ...additions], "id"));
  assert.ok(walks <= 2, `the draft walked the published canvas ${walks} times`);
});
