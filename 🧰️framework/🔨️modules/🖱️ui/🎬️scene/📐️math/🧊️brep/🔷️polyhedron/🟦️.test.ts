import { expect, test } from "bun:test";
import { Triangle, Vector3 } from "three";
import tetrahedron from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-tetrahedron.json";
import cube from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import { readTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";
import cases from "./cases.json";
import { recognizeConvexPolyhedron } from "./🟦️.ts";

test("shared exchange cases", () => {
  for (const row of cases) {
    const model: any = structuredClone(tetrahedron);
    if (row.edit) {
      let object = model;
      for (const key of row.edit.slice(0, -2)) object = object[key];
      object[row.edit.at(-2)!] = row.edit.at(-1);
    }
    expect(!!recognizeConvexPolyhedron(readTopology(model))).toBe(row.accepted);
  }
  expect(recognizeConvexPolyhedron(readTopology(cube))?.faces).toHaveLength(6);
});

test("Three.js independently confirms face orientation and supports", () => {
  const result = recognizeConvexPolyhedron(readTopology(tetrahedron))!;
  expect(result.faces).toHaveLength(4);
  expect(result.min).toEqual([0, 0, 0]);
  expect(result.max).toEqual([3, 2, 2]);
  for (const face of result.faces) {
    const points = face.ring.map(p => new Vector3(...p));
    const normal = new Triangle(points[0]!, points[1]!, points[2]!).getNormal(new Vector3());
    expect(normal.distanceTo(new Vector3(...face.normal))).toBeLessThan(1e-8);
    for (const vertex of tetrahedron.vertices) {
      const p = new Vector3(...vertex.position as [number, number, number]);
      if (!points.some(q => q.distanceTo(p) < 1e-8)) expect(normal.dot(p.sub(points[0]!))).toBeLessThan(-result.tolerance);
    }
  }
});


test("translated and rotated frames with independent parameter ranges", () => {
  const model = structuredClone(tetrahedron);
  const rotate = (p: number[]) => [0.6*p[0]! - 0.8*p[1]!, 0.8*p[0]! + 0.6*p[1]!, p[2]!];
  const move = (p: number[]) => rotate(p).map((v, i) => v + [12, -9, 4][i]!);
  for (const vertex of model.vertices) vertex.position = move(vertex.position);
  for (const curve of model.curves3) { curve.origin = move(curve.origin); curve.direction = rotate(curve.direction); }
  for (const surface of model.surfaces) {
    surface.frame.origin = move(surface.frame.origin);
    surface.frame.x = rotate(surface.frame.x); surface.frame.y = rotate(surface.frame.y); surface.frame.z = rotate(surface.frame.z);
  }
  for (const edge of model.edges) {
    const curve = model.curves3[edge.curve]!;
    curve.direction = curve.direction.map(x => x / 5);
    curve.origin = curve.origin.map((x, i) => x + 2 * curve.direction[i]!);
    edge.range = [-2, 3];
  }
  for (const loop of model.loops) for (const coedge of loop.coedges) {
    const curve = model.curves2[coedge.pcurve]!;
    curve.direction = curve.direction.map(x => x / 5);
    curve.origin = curve.origin.map((x, i) => x - 4 * curve.direction[i]!);
    coedge.range = [4, 9];
  }
  const result = recognizeConvexPolyhedron(readTopology(model))!;
  expect(result.faces).toHaveLength(4);
  expect(Object.isFrozen(result)).toBe(true);
  expect(Object.isFrozen(result.faces[0]!.ring[0])).toBe(true);
});

test("refuses a curve or plane inconsistent with the topology", () => {
  const model = structuredClone(tetrahedron);
  model.surfaces[0]!.frame.origin[2] += 0.01;
  expect(recognizeConvexPolyhedron(readTopology(model))).toBeUndefined();
  const bad = structuredClone(tetrahedron);
  bad.vertices[3]!.position = [0.5, 0.5, 0];
  expect(recognizeConvexPolyhedron(readTopology(bad))).toBeUndefined();
});
