/** 🧮️ Third-party `manifold-3d` oracle of `🧫️fixtures/stepped-imprint`: the edges of the united mesh shared by triangles of
 *  both operands have the fixture's analytic length. The Rust laws of the stepped imprint read the same file. */
import { expect, test } from "bun:test";
import loadManifold from "manifold-3d";
import fixture from "../🧫️fixtures/stepped-imprint/🔣️.json";

const wasm = await loadManifold();
wasm.setup();
const { Manifold } = wasm;

const build = (shape: any) => {
  const at = shape.at as [number, number, number];
  if (shape.kind === "box") return Manifold.cube(shape.size).translate(at).asOriginal();
  if (shape.kind === "sphere") return Manifold.sphere(shape.radius, fixture.circularSegments).translate(at).asOriginal();
  const along = Manifold.cylinder(shape.height, shape.radius, shape.radius, fixture.circularSegments);
  return (shape.axis === "x" ? along.rotate([0, 90, 0]) : along).translate(at).asOriginal();
};

const meetingLength = (a: any, b: any) => {
  const mesh = a.add(b).getMesh();
  const stride = mesh.numProp;
  const merged = new Map<number, number>(Array.from(mesh.mergeFromVert as Uint32Array, (from, i) => [from, mesh.mergeToVert[i]!]));
  const owners = new Map<string, { ends: [number, number]; runs: Set<number> }>();
  for (let run = 0; run + 1 < mesh.runIndex.length; run++) {
    for (let t = mesh.runIndex[run]!; t < mesh.runIndex[run + 1]!; t += 3) {
      const corners = [0, 1, 2].map((k) => merged.get(mesh.triVerts[t + k]!) ?? mesh.triVerts[t + k]!);
      for (let k = 0; k < 3; k++) {
        const ends = [corners[k]!, corners[(k + 1) % 3]!].sort((x, y) => x - y) as [number, number];
        const edge = owners.get(ends.join()) ?? { ends, runs: new Set<number>() };
        edge.runs.add(mesh.runOriginalID[run]!);
        owners.set(ends.join(), edge);
      }
    }
  }
  let length = 0;
  for (const { ends, runs } of owners.values()) {
    if (runs.size < 2) continue;
    const [p, q] = ends.map((v) => [0, 1, 2].map((axis) => mesh.vertProperties[v * stride + axis]!));
    length += Math.hypot(q![0]! - p![0]!, q![1]! - p![1]!, q![2]! - p![2]!);
  }
  return length;
};

for (const row of fixture.cases) {
  test(`manifold-3d reproduces the meeting curve: ${row.id}`, () => {
    const got = meetingLength(build(row.a), build(row.b));
    expect([row.id, Math.abs(got / row.length - 1) <= fixture.tolerance, got]).toEqual([row.id, true, got]);
  }, 600000);
}
