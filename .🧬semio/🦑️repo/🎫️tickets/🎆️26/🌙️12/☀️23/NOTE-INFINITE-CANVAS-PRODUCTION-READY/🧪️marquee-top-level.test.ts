import { expect, test } from "bun:test";
import Ajv from "ajv";
import { topLevelMarqueeHitsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/👆️ink-pointer/📋️marquee-top-level.ts";
import { findInkItem, inkItemsIntersectingRect } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/📐️ink-geometry/🟦️.ts";
import type { InkDocument, InkItem } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧾️ink-model/🟦️.ts";
import fixture from "./🧫️marquee-top-level.json";
import schema from "./🧫️marquee-top-level.schema.json";

test("marquee preserves the existing predicate and geometry", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  for (const row of fixture.membership) {
    const blocks = row.blocks.map(id => ({ id }));
    const hits = row.hits.map(id => id === null ? null : { id });
    const oracle = hits.filter(hit => hit !== null && blocks.some(block => block.id === hit.id)).map(hit => hit!.id);
    expect(topLevelMarqueeHitsV1(blocks, hits).map(hit => hit.id), row.blocks.join(",")).toEqual(row.expected);
    expect(oracle).toEqual(row.expected);
  }
  const blocks = fixture.blocks as unknown as InkItem[];
  const document = { blocks } as InkDocument;
  for (const row of fixture.cases) {
    const hits = inkItemsIntersectingRect(blocks, fixture.rect, row.contained).map(id => findInkItem(document, id));
    const oracle = hits.filter(hit => hit !== null && blocks.some(block => block.id === hit.id)).map(hit => hit!.id);
    expect(topLevelMarqueeHitsV1(blocks, hits).map(hit => hit.id), row.id).toEqual(row.expected);
    expect(oracle).toEqual(row.expected);
  }
});

test("5,000 top-level hits require one top-level id read per block", () => {
  let reads = 0;
  const blocks = Array.from({ length: fixture.count }, (_, i) => ({ get id() { reads++; return String(i); } }));
  const hits = Array.from({ length: fixture.count }, (_, i) => ({ id: String(i) }));
  const expected = hits.filter(hit => blocks.some(block => block.id === hit.id));
  const oldReads = reads;
  reads = 0;
  const actual = topLevelMarqueeHitsV1(blocks, hits);
  expect(actual).toEqual(expected);
  expect(oldReads).toBe(fixture.count * (fixture.count + 1) / 2);
  expect(reads).toBe(fixture.count);
});
