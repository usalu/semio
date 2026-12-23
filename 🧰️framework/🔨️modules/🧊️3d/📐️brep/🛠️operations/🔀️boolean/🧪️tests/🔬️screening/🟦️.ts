import { expect, test } from "bun:test";
import ManifoldModule from "manifold-3d";
import { Box3, Sphere, Vector3 } from "three";
import fixture from "../🧫️fixtures/screening/🔣️.json";

type Vec = [number, number, number];
type Spec = { box?: number[]; sphere?: number; at: number[] };

const vector = (values: number[]) => new Vector3(...(values as Vec));

test("three.js places every fixture point where the point probe must", () => {
  for (const row of fixture.points) {
    const spec = row.solid as Spec;
    const point = vector(row.point);
    let inside: boolean;
    let distance: number;
    if (spec.sphere === undefined) {
      const box = new Box3(vector(spec.at), vector(spec.at).add(vector(spec.box!)));
      inside = box.containsPoint(point);
      distance = inside ? Math.min(...[0, 1, 2].flatMap((axis) => [point.getComponent(axis) - box.min.getComponent(axis), box.max.getComponent(axis) - point.getComponent(axis)])) : box.distanceToPoint(point);
    } else {
      const sphere = new Sphere(vector(spec.at), spec.sphere);
      inside = sphere.containsPoint(point);
      distance = Math.abs(sphere.distanceToPoint(point));
    }
    expect([row.point, distance <= fixture.tolerance ? "boundary" : inside ? "inside" : "outside"]).toEqual([row.point, row.expected]);
  }
});

test("manifold-3d reproduces every answered screening volume", async () => {
  const wasm = await ManifoldModule();
  wasm.setup();
  const build = (spec: Spec) => (spec.sphere === undefined ? wasm.Manifold.cube(spec.box as Vec) : wasm.Manifold.sphere(spec.sphere, fixture.circularSegments)).translate(spec.at as Vec);
  for (const row of fixture.screens) {
    const a = build(row.a as Spec);
    const b = build(row.b as Spec);
    const results = { union: a.add(b), difference: a.subtract(b), intersection: a.intersect(b) };
    try {
      for (const operation of ["union", "difference", "intersection"] as const) {
        const want = row[operation];
        if (want === "engine") continue;
        const expected = want === "empty" ? 0 : (want as number);
        expect([row.id, operation, Math.abs(results[operation].volume() - expected) <= fixture.volumeTolerance * Math.max(expected, 1)]).toEqual([row.id, operation, true]);
      }
    } finally {
      for (const solid of [a, b, ...Object.values(results)]) solid.delete();
    }
  }
}, 120000);
