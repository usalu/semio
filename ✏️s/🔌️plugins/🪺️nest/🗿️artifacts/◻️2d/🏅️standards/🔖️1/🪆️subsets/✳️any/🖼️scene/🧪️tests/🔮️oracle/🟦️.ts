// 🔮️ The scene fixture recomputed with the third-party `polygon-clipping` and `d3-polygon` libraries: areas,
// overlaps, picking, the rotate handle, a turned copy and a dropped part.

import { describe, expect, it } from "bun:test";
import { polygonArea, polygonContains } from "d3-polygon";
import polygonClipping from "polygon-clipping";

import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };

type Point = [number, number];
type Placement = { partId: string; copy: number; pose: { x: number; y: number; angle: number } };

const key = (placement: Placement) => `${placement.partId}#${placement.copy}`;
const placements = fixture.document.placements as Placement[];
const sheet = fixture.document.stock[0]!.outline.Rectangle;

const local = (partId: string): Point[] => {
  const outline = fixture.document.parts.find((part) => part.id === partId)!.outline;
  return [outline.start as Point, ...outline.segments.map((segment) => segment.Line.to as Point)];
};

const posed = (partId: string, pose: Placement["pose"]): Point[] => {
  const turn = (pose.angle * Math.PI) / 180;
  return local(partId).map(([x, y]) => [x * Math.cos(turn) - y * Math.sin(turn) + pose.x, x * Math.sin(turn) + y * Math.cos(turn) + pose.y]);
};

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
    const before = placements.find((placement) => key(placement) === rotate.keys[0])!;
    const [x, y, angle] = (rotate.poses as unknown as Record<string, number[]>)[rotate.keys[0]!]!;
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
