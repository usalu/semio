import { expect, test } from "bun:test";
import { SphereGeometry, Vector3 } from "three";
import { recognizeSphere } from "../🟦️.ts";
import sphere from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import cube from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json";
import type { SolidTopology } from "../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology.mjs";

test("certifies the canonical complete sphere against independent Three geometry", () => {
  const result = recognizeSphere(sphere as unknown as SolidTopology)!;
  expect(result).toEqual({ center: [0, 0, 0], radius: 1 });
  const geometry = new SphereGeometry(result.radius, 24, 12);
  const positions = geometry.getAttribute("position"), centre = new Vector3(...result.center);
  for (let i=0;i<positions.count;i++) expect(Math.abs(new Vector3().fromBufferAttribute(positions,i).distanceTo(centre)-result.radius)).toBeLessThan(1e-6);
  geometry.dispose();
});

test("certifies a translated rotated frame without changing the sphere centre or radius", () => {
  const moved = structuredClone(sphere);
  const rotate = (p: number[]) => new Vector3(p[0],p[1],p[2]).applyAxisAngle(new Vector3(1,0,0),Math.PI/2).toArray();
  const translate = (p: number[]) => new Vector3().fromArray(rotate(p)).add(new Vector3(3,-4,5)).toArray();
  for (const vertex of moved.vertices) vertex.position=translate(vertex.position);
  for (const curve of moved.curves3) {
    if (curve.frame) { curve.frame.origin=translate(curve.frame.origin); curve.frame.x=rotate(curve.frame.x); curve.frame.y=rotate(curve.frame.y); curve.frame.z=rotate(curve.frame.z); }
    if (curve.origin) curve.origin=translate(curve.origin);
    if (curve.direction) curve.direction=rotate(curve.direction);
  }
  for (const surface of moved.surfaces) { const frame=surface.frame; frame.origin=translate(frame.origin); frame.x=rotate(frame.x); frame.y=rotate(frame.y); frame.z=rotate(frame.z); }
  expect(recognizeSphere(moved as unknown as SolidTopology)).toEqual({ center: [3,-4,5], radius: 1 });
});

test("rejects non-spheres, partial or contradictory boundaries and reversed faces", () => {
  expect(recognizeSphere(cube as unknown as SolidTopology)).toBeUndefined();
  const mutations: ((value: typeof sphere) => void)[] = [
    value => { value.edges[0]!.range[1] = 0.1; },
    value => { value.vertices[0]!.position[0] = 0.5; },
    value => { value.curves2[0]!.direction = [0.5, 0]; },
    value => { value.faces[0]!.flipped = true; },
    value => { value.surfaces[0]!.radius = -1; },
  ];
  for (const mutate of mutations) { const value=structuredClone(sphere); mutate(value); expect(recognizeSphere(value as unknown as SolidTopology)).toBeUndefined(); }
});
