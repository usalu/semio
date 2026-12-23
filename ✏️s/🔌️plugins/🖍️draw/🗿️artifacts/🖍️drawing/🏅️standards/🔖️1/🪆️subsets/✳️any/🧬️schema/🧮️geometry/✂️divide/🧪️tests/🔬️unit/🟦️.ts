/** 🧪️ Divide, trim, merge and crop against the shared cases, answered by `polygon-clipping`; the faces of divide are checked to cover its union. */
import { describe, expect, test } from "bun:test";
import { sortBy, sumBy } from "lodash";
import polygonClipping, { type MultiPolygon } from "polygon-clipping";
import fixture from "../🧫️fixtures/🔣️.json";
import { Plan, type Face, type Mode } from "../../🟦️.ts";
import type { Rings } from "../../../🧩️face-picking/🟦️.ts";

const multi = (rings: Rings): MultiPolygon => {
  const [first, ...others] = rings.map((ring) => [ring.map(([x, y]) => [x, y] as [number, number])]);
  return first ? polygonClipping.xor(first, ...others) : [];
};
const ringsOf = (region: MultiPolygon): Rings => region.flat();
const operations = { intersect: polygonClipping.intersection, subtract: polygonClipping.difference, unite: polygonClipping.union };
const rect = ([l, t, r, b]: number[]): Rings => [[[l!, t!], [r!, t!], [r!, b!], [l!, b!]]];
const ringArea = (ring: [number, number][]): number => Math.abs(ring.slice(1).reduce((sum, point, at) => sum + ring[at]![0] * point[1] - point[0] * ring[at]![1], 0)) / 2;
const area = (region: MultiPolygon): number => sumBy(region, (polygon) => ringArea(polygon[0]!) - sumBy(polygon.slice(1), ringArea));
const summary = (faces: readonly Face[]) => sortBy(faces.map((face) => ({ members: [...face.members], area: area(multi(face.region)) })), (face) => face.members.join());

function run(plan: Plan): Plan {
  let before = plan.progress();
  for (let request = plan.request(); request; request = plan.request()) {
    plan.accept(ringsOf(operations[request.operation](multi(request.first), multi(request.second))));
    const now = plan.progress();
    expect(now.done >= before.done && now.done <= now.total && now.total === before.total).toBe(true);
    before = now;
  }
  return plan;
}

describe("pathfinder plan", () => {
  test("shared cases", () => {
    for (const row of fixture.cases) {
      const shapes = row.rects.map(rect);
      for (const mode of ["divide", "trim", "merge", "crop"] as Mode[]) expect<unknown>(summary(run(new Plan(mode, shapes, row.keys)).faces()!)).toEqual(sortBy(row[mode], (face) => face.members.join()));
      const [first, ...others] = shapes.map(multi);
      expect(sumBy(run(new Plan("divide", shapes)).faces()!, (face) => area(multi(face.region)))).toBeCloseTo(area(polygonClipping.union(first!, ...others)), 9);
    }
  });
  test("non-finite points are dropped", () => {
    for (const row of fixture.nonFinite) {
      const shapes: Rings[] = row.shapes.map((shape) => shape.map((ring) => ring.map((point) => [Number(point[0]), Number(point[1])] as [number, number])));
      expect<unknown>(summary(run(new Plan("divide", shapes)).faces()!)).toEqual(sortBy(row.divide, (face) => face.members.join()));
    }
  });
  test("refuses more faces than the capacity", () => {
    const plan = run(new Plan("divide", fixture.cases[0]!.rects.map(rect), [], 2));
    expect([plan.full(), plan.faces()]).toEqual([true, null]);
  });
  test("empty and non-finite input needs no boolean", () => {
    for (const shapes of [[], [[]], [rect([0, 0, Number.NaN, 1])]] as Rings[][]) {
      const plan = new Plan("merge", shapes);
      expect([plan.request(), plan.faces()]).toEqual([null, []]);
    }
  });
});
