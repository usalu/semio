// 🔮️ The scene fixture recomputed with the third-party `polygon-clipping` and `d3-polygon` libraries: areas,
// overlaps, picking, the rotate handle, a turned copy and a dropped part.

import { describe, expect, it } from "bun:test";
import { polygonArea, polygonContains } from "d3-polygon";
import polygonClipping from "polygon-clipping";

import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

import stockHit from "../🧫️fixtures/🔣️stock-hit.json" with { type: "json" };

type Point = [number, number];
type Placement = { partId: string; copy: number; pose: { x: number; y: number; angle: number } };

const key = (placement: Placement) => `${placement.partId}#${placement.copy}`;
const placements = fixture.document.placements as Placement[];
const sheet = fixture.document.stock[0]!.outline.Rectangle;

const local = (partId: string): Point[] => {
  const outline = fixture.document.parts.find((part) => part.id === partId)!.outline;
  return [outline.start as Point, ...outline.segments.map((segment) => segment.Line.to as Point)];
};

const transform = (ring: Point[], pose: Placement["pose"]): Point[] => {
  const turn = (pose.angle * Math.PI) / 180;
  return ring.map(([x, y]) => [x * Math.cos(turn) - y * Math.sin(turn) + pose.x, x * Math.sin(turn) + y * Math.cos(turn) + pose.y]);
};
const posed = (partId: string, pose: Placement["pose"]): Point[] => transform(local(partId), pose);

const size = (ring: Point[]) => Math.abs(polygonArea(ring));
const measure = (shape: ReturnType<typeof polygonClipping.union>) => shape.reduce((total, polygon) => total + polygon.reduce((sum, ring, index) => sum + (index === 0 ? 1 : -1) * size(ring.slice(0, -1) as Point[]), 0), 0);
const shared = (a: Point[], b: Point[]) => measure(polygonClipping.intersection([a], [b]));
const box = (ring: Point[]) => [Math.min(...ring.map((p) => p[0])), Math.min(...ring.map((p) => p[1])), Math.max(...ring.map((p) => p[0])), Math.max(...ring.map((p) => p[1]))] as const;

describe("nest2d scene oracle", () => {
  const rings = placements.map((placement) => ({ id: key(placement), ring: posed(placement.partId, placement.pose) }));

  it("agrees on utilisation and used length", () => {
    const material = rings.reduce((total, shape) => total + size(shape.ring), 0);
    expect(material / (sheet.width * sheet.height)).toBeCloseTo(fixture.figures.utilisation, 9);
    expect(Math.max(...rings.map((shape) => box(shape.ring)[2]))).toBeCloseTo(fixture.figures.usedLength, 9);
  });

  it("finds the same overlapping pairs", () => {
    const found = rings.flatMap((a, index) => rings.slice(index + 1).filter((b) => shared(a.ring, b.ring) > 1e-9).map((b) => [a.id, b.id]));
    expect(found).toEqual(fixture.overlapping);
  });

  it("keeps the candidate cutout inside an overlapping part's preview", () => {
    const placement = placements.find((row) => key(row) === fixture.preview.key)!;
    const part = posed(placement.partId, placement.pose);
    const path = fixture.preview.hole;
    const hole = transform([path.start as Point, ...path.segments.map((segment) => segment.Line.to as Point)], placement.pose);
    expect(hole[0]).toEqual(fixture.preview.holeStart);
    expect(hole.every((point) => polygonContains(part, point))).toBe(true);
    expect(measure(polygonClipping.difference([part], [hole]))).toBeCloseTo(size(part) - size(hole), 9);
    expect(rings.some(({ id, ring }) => id !== fixture.preview.key && shared(part, ring) > 0)).toBe(true);
  });

  it("picks the smallest copy under each point", () => {
    for (const probe of fixture.hits) {
      const found = rings.filter((shape) => polygonContains(shape.ring, probe.point as Point)).sort((a, b) => size(a.ring) - size(b.ring))[0];
      expect(found?.id ?? null).toBe(probe.key);
    }
  });

  it("puts the rotate handle over the middle of the selection", () => {
    const [left, bottom, right, top] = box(rings.filter((shape) => fixture.handle.selected.includes(shape.id)).flatMap((shape) => shape.ring));
    expect([(left + right) / 2, (bottom + top) / 2]).toEqual(fixture.handle.pivot);
    expect([(left + right) / 2, top]).toEqual(fixture.handle.top);
  });

  it("turns a copy about the centre of its bounds", () => {
    const rotate = fixture.operations.find((operation) => operation.command === "rotate")!;
    const copy = rotate.keys[0]!.slice("copy:".length);
    const before = placements.find((placement) => key(placement) === copy)!;
    const [x, y, angle] = (rotate.poses as unknown as Record<string, number[]>)[copy]!;
    const after = posed(before.partId, { x: x!, y: y!, angle: angle! });
    const first = box(posed(before.partId, before.pose));
    const second = box(after);
    expect((second[0] + second[2]) / 2).toBeCloseTo((first[0] + first[2]) / 2, 9);
    expect((second[1] + second[3]) / 2).toBeCloseTo((first[1] + first[3]) / 2, 9);
    expect(size(after)).toBeCloseTo(size(posed(before.partId, before.pose)), 9);
  });

  it("drops a part inside the stock, clear of every copy and centred on the pointer", () => {
    const [x, y, angle] = fixture.drop.pose;
    const ring = posed(fixture.drop.part, { x: x!, y: y!, angle: angle! });
    const [left, bottom, right, top] = box(ring);
    expect([(left + right) / 2, (bottom + top) / 2]).toEqual(fixture.drop.at);
    expect(shared(ring, [[0, 0], [sheet.width, 0], [sheet.width, sheet.height], [0, sheet.height]])).toBeCloseTo(size(ring), 9);
    for (const shape of rings) expect(shared(ring, shape.ring)).toBeCloseTo(0, 9);
  });
});

it("projects a new stock copy without moving the committed sheets and holds the drop mapping", () => {
  const { stock, committed, preview, nextPreview, sheets, gap, canvasExtent, candidateWorld, dropWorld, dropLocal, peerWidth } = fixture.projection;
  const expected = [...committed, ...preview];
  let x = 0;
  const projected = expected.map(({ stockId, stockCopy }) => {
    const { width, height } = stock.find(({ id }) => id === stockId)!;
    const ring: Point[] = [[x, 0], [x + width, 0], [x + width, height], [x, height]];
    const row = { stockId, copy: stockCopy, x, width, height };
    x += width + gap;
    return { row, ring };
  });
  expect(projected.map(({ row }) => row)).toEqual(sheets);
  expect(projected.some(({ ring }) => polygonContains(ring, candidateWorld as Point))).toBe(true);
  expect(nextPreview[0]!.stockCopy).not.toBe(projected.at(-1)!.row.copy);
  const [left, bottom, right, top] = box(projected.flatMap(({ ring }) => ring));
  const center: Point = [(left + right) / 2, (bottom + top) / 2];
  const scale = canvasExtent / Math.max(right - left, top - bottom);
  const canvas: Point = [(dropWorld[0]! - center[0]) * scale, (center[1] - dropWorld[1]!) * scale];
  const world: Point = [canvas[0] / scale + center[0], center[1] - canvas[1] / scale];
  const target = [...projected].reverse().find(({ ring, row }) => {
    const current: Point[] = row.stockId === "b"
      ? [[row.x, 0], [row.x + peerWidth, 0], [row.x + peerWidth, row.height], [row.x, row.height]]
      : ring;
    return polygonContains(current, world);
  })!;
  const afterRemoval = projected.find(({ ring, row }) => row.stockId !== "b" && polygonContains(ring, world));
  expect(afterRemoval?.row).toEqual(target.row);
  expect(target.row.copy).toBe(preview[0]!.stockCopy);
  expect(world[0] - target.row.x).toBeCloseTo(dropLocal[0]!, 9);
  expect(world[1]).toBeCloseTo(dropLocal[1]!, 9);
});


it("preserves outline and cutout geometry when displaying another copy of a stock kind", () => {
  const shift = stockHit.copyOffset as Point;
  for (const ring of [stockHit.outline, stockHit.hole] as Point[][]) {
    const moved = ring.map(([x, y]): Point => [x + shift[0], y + shift[1]]);
    expect(polygonArea(moved)).toEqual(polygonArea(ring));
    for (const test of stockHit.cases) {
      const [x, y] = test.point as Point;
      expect(polygonContains(moved, [x + shift[0], y + shift[1]])).toBe(polygonContains(ring, [x, y]));
    }
  }
});


it("picks posed material while rejecting the transformed cutout", () => {
  const { x, y, angle, mirrored } = stockHit.copyPose;
  const place = (ring: Point[]): Point[] => transform(ring.map(([px, py]) => [mirrored ? -px : px, py]), { x, y, angle });
  const outline = place(stockHit.outline as Point[]);
  const hole = place(stockHit.hole as Point[]);
  for (const test of stockHit.cases) {
    const [point] = place([test.point as Point]);
    expect(polygonContains(outline, point!) && !polygonContains(hole, point!)).toBe(test.hit);
  }
});
