import { expect, test } from "bun:test";
import { Box3, Matrix4, Mesh, MeshBasicMaterial, SphereGeometry, TorusGeometry } from "three";
import { certifiedEdgeBounds } from "../../../🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/🔭️view/🎞️fit/🟦️.ts";
import { Slices } from "../../../🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/⏱️slices/🟦️.ts";
import cylinder from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json";
import cone from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cone.json";
import sphere from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json";
import torus from "../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-torus.json";
import cases from "./periodic.cases.json";
import { decodePayload } from "./🟦️.ts";

const decode = (value: unknown) => decodePayload(new TextEncoder().encode(JSON.stringify(value)));

test("certified periodic seams are marked without removing authored edges", () => {
  const fixtures = { cylinder, cone, torus, sphere };
  for (const row of cases) {
    const payload = decode(fixtures[row.shape as keyof typeof fixtures]);
    expect(payload.edges.filter(edge => edge.periodicSeam).map(edge => edge.id).sort()).toEqual(row.seams.sort());
    expect(payload.edges.length).toBe(row.edges);
  }
  const incomplete = structuredClone(torus);
  incomplete.curves2[0]!.direction[0] = 0.5;
  const unrecognized = decode(incomplete);
  expect(unrecognized.torus).toBeUndefined();
  expect(unrecognized.edges.every(edge => !edge.periodicSeam)).toBe(true);
  const authored = decode({ version: 1, edges: [{ id: "wire", curve: { kind: "line", origin: [0,0,0], direction: [1,0,0], range: [0,1] } }] });
  expect(authored.edges[0]!.periodicSeam).toBeUndefined();
});

test("affine analytic bounds contain and agree with independent Three.js surfaces", async () => {
  const matrix = new Matrix4().set(1, 0.4, -0.3, 5, 0.2, 1.4, 0.1, -3, 0.3, -0.2, 0.8, 2, 0, 0, 0, 1);
  const slices = new Slices();
  for (const [fixture, geometry] of [[sphere, new SphereGeometry(1, 256, 128)], [torus, new TorusGeometry(2, 0.5, 128, 256)]] as const) {
    const material = new MeshBasicMaterial();
    const source = new Mesh(geometry, material);
    source.matrixAutoUpdate = false;
    source.matrix.copy(matrix);
    source.updateMatrixWorld(true);
    const actual = await certifiedEdgeBounds([{ source, payload: decode(fixture), matrixWorld: () => source.matrixWorld.toArray() }], new Set(), slices);
    const oracle = new Box3().setFromObject(source, true);
    geometry.dispose();
    material.dispose();
    for (const axis of ["x", "y", "z"] as const) {
      expect(actual.min[axis]).toBeLessThanOrEqual(oracle.min[axis] + 1e-6);
      expect(actual.max[axis]).toBeGreaterThanOrEqual(oracle.max[axis] - 1e-6);
      expect(Math.abs(actual.min[axis] - oracle.min[axis])).toBeLessThan(0.001);
      expect(Math.abs(actual.max[axis] - oracle.max[axis])).toBeLessThan(0.001);
    }
  }
});
