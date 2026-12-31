import { expect, test } from "bun:test";
import { Vector2, Vector3 } from "three";
import cube from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import cases from "./cases.json";
import { readTopology } from "../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";
import { certifyBox, certifyValidatedBox } from "./🟦️.ts";

test("shared exchange cases and independent vector oracle", () => {
  for (const row of cases) {
    const model: any = structuredClone(cube);
    if (row.edit) {
      const path = row.edit.slice(0, -1), value = row.edit.at(-1);
      let target = model;
      for (const key of path.slice(0, -1)) target = target[key as keyof typeof target];
      target[path.at(-1) as keyof typeof target] = value;
    }
    expect(certifyBox(model)).toEqual(row.size);
  }
  for (const face of cube.faces) {
    const frame = cube.surfaces[face.surface].frame;
    const x = new Vector3(...frame.x as [number, number, number]);
    const y = new Vector3(...frame.y as [number, number, number]);
    const z = new Vector3(...frame.z as [number, number, number]);
    expect(x.clone().cross(y).equals(z)).toBe(true);
    for (const coedge of cube.loops[face.outer].coedges) {
      const edge = cube.edges[coedge.edge], curve = cube.curves3[edge.curve], pcurve = cube.curves2[coedge.pcurve];
      for (const t of [0, 1]) {
        const uv = new Vector2(...pcurve.origin as [number, number]).addScaledVector(new Vector2(...pcurve.direction as [number, number]), t);
        const surface = new Vector3(...frame.origin as [number, number, number]).addScaledVector(x, uv.x).addScaledVector(y, uv.y);
        const line = new Vector3(...curve.origin as [number, number, number]).addScaledVector(new Vector3(...curve.direction as [number, number, number]), t);
        expect(surface.equals(line)).toBe(true);
        expect(line.equals(new Vector3(...cube.vertices[t ? edge.end : edge.start].position as [number, number, number]))).toBe(true);
      }
    }
  }
});


test("scaled box and hostile topology remain bounded", () => {
  const box = structuredClone(cube);
  for (const vertex of box.vertices) vertex.position = vertex.position.map(n => n * 3);
  for (const curve of box.curves3) { curve.origin = curve.origin.map(n => n * 3); curve.direction = curve.direction.map(n => n * 3); }
  for (const curve of box.curves2) { curve.origin = curve.origin.map(n => n * 3); curve.direction = curve.direction.map(n => n * 3); }
  for (const surface of box.surfaces) surface.frame.origin = surface.frame.origin.map(n => n * 3);
  expect(certifyBox(box)).toEqual([3, 3, 3]);
  expect(certifyValidatedBox(readTopology(box))).toEqual([3, 3, 3]);
  const attacks: ((b: any) => void)[] = [
    b => { b.loops[0].coedges[0].forward = !b.loops[0].coedges[0].forward; },
    b => { b.faces[1].outer = b.faces[0].outer; },
    b => { b.shells[0].faces.pop(); },
    b => { b.faces[0].inners.push(b.faces[0].outer); },
    b => { b.edges[0].range = [0, 2]; },
    b => { b.loops[0].coedges[0].range = [0, 2]; },
    b => { b.vertices[0].label = "18446744073709551615"; },
    b => { b.vertices[0].position[0] = -1; },
    b => { b.vertices[1].position[0] = 1025; },
    b => { b.curves3.push(structuredClone(b.curves3[0])); },
    b => { b.vertices[0].tolerance = -1; },
  ];
  for (const attack of attacks) { const bad = structuredClone(cube); attack(bad); expect(certifyBox(bad)).toBeNull(); }
  expect(certifyBox(null)).toBeNull();
});


test("Three.js independently detects endpoint disagreement", () => {
  for (const kind of ["curve", "pcurve"] as const) {
    const bad = structuredClone(cube);
    if (kind === "curve") bad.curves3[0].direction[0] += 0.25;
    else bad.curves2[0].direction[0] += 1;
    const face = bad.faces.find(f => bad.loops[f.outer].coedges.some(c => c.edge === 0 && c.pcurve === 0))!;
    const coedge = bad.loops[face.outer].coedges.find(c => c.edge === 0 && c.pcurve === 0)!;
    const edge = bad.edges[coedge.edge], curve = bad.curves3[edge.curve], pc = bad.curves2[coedge.pcurve], frame = bad.surfaces[face.surface].frame;
    const line = new Vector3(...curve.origin as [number, number, number]).add(new Vector3(...curve.direction as [number, number, number]));
    const uv = new Vector2(...pc.origin as [number, number]).add(new Vector2(...pc.direction as [number, number]));
    const surface = new Vector3(...frame.origin as [number, number, number]).addScaledVector(new Vector3(...frame.x as [number, number, number]), uv.x).addScaledVector(new Vector3(...frame.y as [number, number, number]), uv.y);
    expect(line.equals(surface)).toBe(false);
    expect(certifyBox(bad)).toBeNull();
  }
});
