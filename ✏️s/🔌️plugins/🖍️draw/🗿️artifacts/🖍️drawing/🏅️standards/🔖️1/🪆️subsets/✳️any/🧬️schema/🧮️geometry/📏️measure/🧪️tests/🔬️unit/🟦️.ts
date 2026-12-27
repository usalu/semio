/** 🧪️ Alt distances against the shared cases; gaps and outline distances are cross-checked with Three.js. */
import { describe, expect, test } from "bun:test";
import { Box2, Line3, Vector2, Vector3 } from "three";
import fixture from "../🧫️fixtures/🔣️.json";
import { boxDistances, outlineDistance, type Box, type Point, span } from "../../🟦️";

describe("measuring", () => {
  test("between boxes", () => {
    for (const row of fixture.boxes) {
      const lines = boxDistances(row.selection as unknown as Box, row.target as unknown as Box);
      expect<unknown>(lines).toEqual(row.lines);
      const [selection, target] = [row.selection, row.target].map((box) => new Box2(new Vector2(box[0], box[1]), new Vector2(box[2], box[3])));
      if (selection!.intersectsBox(target!)) continue;
      for (const line of lines) {
        const axis = line.from[1] === line.to[1] ? 0 : 1;
        const gap = Math.max(target!.min.getComponent(axis) - selection!.max.getComponent(axis), selection!.min.getComponent(axis) - target!.max.getComponent(axis));
        expect(line.length).toBeCloseTo(gap, 9);
      }
    }
  });
  test("to an outline", () => {
    for (const row of fixture.outlines) {
      const line = outlineDistance(row.point as unknown as Point, row.outline as unknown as Point[]);
      expect<unknown>(line?.to ?? null).toEqual(row.to);
      expect<unknown>(line?.length ?? null).toBe(row.length);
      const segments = row.outline.slice(1).map((to, at) => new Line3(new Vector3(row.outline[at]![0], row.outline[at]![1]), new Vector3(to[0], to[1])));
      const point = new Vector3(row.point[0], row.point[1]);
      if (segments.length) expect(line!.length).toBeCloseTo(Math.min(...segments.map((segment) => segment.closestPointToPoint(point, true, new Vector3()).distanceTo(point))), 9);
    }
  });
});

test("spans match the shared cases", () => {
  for (const row of fixture.spans) {
    const measured = span(row.from as [number, number], row.to as [number, number]);
    const rounded = [measured.length, measured.angle, measured.width, measured.height].map((value) => Math.round(value * 100) / 100);
    expect(rounded).toEqual([row.length, row.angle, row.width, row.height]);
  }
});
