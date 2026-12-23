/** 🖼️ Artboard cases shared with Rust; Three.js boxes independently check membership, containment and union. */
import { expect, test } from "bun:test";
import { Box2, Vector2 } from "three";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🧮️geometry/🖼️artboards/🔣️.json";
import { ARTBOARD_PRESETS, artboardAt, artboardContains, artboardDragFrame, artboardDuplicateOrigin, artboardExportSelection, artboardNextName, artboardOf, artboardTransformedFrame, artboardUnion, type ArtboardFrame } from "../../🟦️.ts";

const box = ([x, y, width, height]: ArtboardFrame) => new Box2(new Vector2(x, y), new Vector2(x + width, y + height));
const frames = fixture.place.frames as unknown as ArtboardFrame[];

test("presets", () => expect(ARTBOARD_PRESETS).toEqual(fixture.presets));

for (const row of fixture.drag) test(`drag: ${row.name}`, () => {
  expect(artboardDragFrame(row.start as [number, number], row.end as [number, number], row.square, row.centred)).toEqual(row.expected as ArtboardFrame | null);
});

for (const row of fixture.transform) test(`transform: ${row.name}`, () => {
  expect(artboardTransformedFrame(row.frame as unknown as ArtboardFrame, row.matrix as [number, number, number, number, number, number])).toEqual(row.expected as unknown as ArtboardFrame);
});

test("points, ownership and containment agree with Three.js boxes", () => {
  for (const { point, expected } of fixture.place.points) {
    expect(artboardAt(frames, point as [number, number])).toBe(expected);
    expect(frames.map(box).findLastIndex(frame => frame.containsPoint(new Vector2(...(point as [number, number]))))).toBe(expected ?? -1);
  }
  for (const row of fixture.place.bounds) {
    const bounds = row.bounds as unknown as ArtboardFrame;
    expect(artboardOf(frames, bounds)).toBe(row.owner);
    expect(frames.map(frame => artboardContains(frame, bounds))).toEqual(row.inside);
    expect(frames.map(frame => box(frame).containsBox(box(bounds)))).toEqual(row.inside);
  }
});

test("union and duplicate placement", () => {
  const union = frames.map(box).reduce((all, next) => all.union(next), new Box2());
  expect(artboardUnion(frames)).toEqual(fixture.place.union as unknown as ArtboardFrame);
  expect([union.min.x, union.min.y, union.max.x - union.min.x, union.max.y - union.min.y]).toEqual(fixture.place.union);
  expect(artboardDuplicateOrigin(frames, 1)).toEqual(fixture.place.duplicate as [number, number]);
});

test("names and export selection", () => {
  for (const row of fixture.names) expect(artboardNextName(row.names, row.stem)).toBe(row.expected);
  for (const row of fixture.selection) expect(artboardExportSelection(row.ids, row.requested)).toEqual(row.expected);
});
