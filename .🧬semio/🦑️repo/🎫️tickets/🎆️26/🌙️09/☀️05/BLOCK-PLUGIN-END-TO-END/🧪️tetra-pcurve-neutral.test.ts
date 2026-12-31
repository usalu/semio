import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Vector3 } from "three";
const root = new URL("../../../../../../../", import.meta.url);
const fixture = JSON.parse(readFileSync(new URL("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️tetra-pcurve.json", root), "utf8"));
const solid = JSON.parse(readFileSync(new URL("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid/🔣️.json", root), "utf8"));
test("authored linear pcurve maps the spatial edge in the independent Three frame", () => {
  const points = solid.topology.vertices.map((row: number[]) => new Vector3(...row as [number,number,number]));
  const floor = solid.topology.faces.find((face: { id: string }) => face.id === "floor");
  const [a,b,c] = floor.vertices.map((index: number) => points[index]);
  const z = b.clone().sub(a).cross(c.clone().sub(a)).normalize();
  const seed = new Vector3(1,0,0), x = z.clone().cross(seed).normalize(), y = z.clone().cross(x);
  expect(fixture.coedgeId).toBe("floor-loop-0-coedge-0");
  const [u,v] = fixture.pcurve.origin, [du,dv] = fixture.pcurve.direction;
  for (const t of [0,0.25,0.5,0.75,1]) {
    const fromUv = a.clone().addScaledVector(x,u+t*du).addScaledVector(y,v+t*dv);
    const fromEdge = a.clone().lerp(b,t);
    expect(fromUv.distanceTo(fromEdge)).toBeLessThan(1e-12);
  }
  const invalid = a.clone().addScaledVector(x,u+fixture.invalidOffset).addScaledVector(y,v);
  expect(invalid.distanceTo(a)).toBeGreaterThan(0.9);
  expect(solid.topology.faces.length).toBe(fixture.expectedFaces);
});
