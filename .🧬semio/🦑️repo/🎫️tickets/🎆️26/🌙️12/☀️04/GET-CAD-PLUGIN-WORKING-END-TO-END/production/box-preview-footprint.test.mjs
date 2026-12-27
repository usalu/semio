import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Box2, Box3, Vector2, Vector3 } from "three";
import { boxFootprint, boxFootprintMoved, boxHeight } from "./box-preview-footprint.mjs";

const fixture = JSON.parse(readFileSync(new URL("./box-preview-footprint.json", import.meta.url), "utf8"));
const box = (cornerB, cornerA = fixture.origin) => ({ kind: "box-preview", role: "preview", cornerA, cornerB, height: 0.01 });

test("only one authored Box item may supply the footprint", () => {
  const expected = box(fixture.firstCorner);
  const result = { ...expected, role: "result" };
  const guide = { ...expected, kind: "segment" };
  expect(boxFootprint([result, guide])).toBeNull();
  expect(boxFootprint([expected, result, guide])?.origin).toEqual(fixture.origin);
  expect(boxFootprint([expected, box(fixture.nextCorner)])).toBeNull();
  expect(boxFootprint([box([3, fixture.origin[1], 0])])).toBeNull();
  expect(boxFootprint([box([3, 2, Infinity])])).toBeNull();
});

test("the moving footprint agrees with Three.js and keeps the originating corner", () => {
  const first = boxFootprint([box(fixture.firstCorner)]);
  const next = boxFootprint([box(fixture.nextCorner)]);
  for (const [footprint, expected] of [[first, fixture.firstExtent], [next, fixture.nextExtent]]) {
    const corners = [footprint.origin, footprint.corner].map(([x, y]) => new Vector2(x, y));
    const size = new Box2().setFromPoints(corners).getSize(new Vector2()).toArray();
    expect(footprint.extent).toEqual(expected);
    expect(footprint.extent).toEqual(size);
  }
  expect(boxFootprintMoved(first, next)).toBe(true);
  expect(boxFootprintMoved(first, boxFootprint([box([3, 2, 1])]))).toBe(false);
  expect(boxFootprintMoved(first, boxFootprint([box(fixture.nextCorner, [1.6, 1, 0])]))).toBe(false);
});

test("the height sample identifies real positive Box geometry", () => {
  const { origin, firstCorner, height } = fixture;
  const item = { ...box(firstCorner), height };
  const top = new Vector3(firstCorner[0], firstCorner[1], origin[2] + height);
  const extent = new Box3().setFromPoints([new Vector3(...origin), top]).getSize(new Vector3());
  expect(boxHeight([item])).toBe(extent.z);
  for (const invalid of [undefined, 0, -height, Infinity, NaN]) expect(boxHeight([{ ...item, height: invalid }])).toBeNull();
  expect(boxHeight([item, item])).toBeNull();
  expect(boxHeight([{ ...item, cornerB: [firstCorner[0], origin[1], origin[2]] }])).toBeNull();
});
