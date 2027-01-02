/** 📏️ Mesh lanes contribute together to selection and automatic fit. */
import { expect, test } from "bun:test";
import { Box3, Matrix4, Quaternion, Vector3 } from "three";
import { worldFitBoundsV1, WORLD_FIT_VERTEX_BUDGET } from "../../🔍️view-fit/🟦️.ts";
import { worldAutoFitBoundsV1 } from "../../⏳️fit-arrival/🟦️.ts";
import cases from "./mesh-lanes.json";

for (const row of cases) test(row.name, () => {
  const instance = { id: "part", meshId: "mesh", position: [3, -2, 1], rotation: [0, 0, Math.SQRT1_2, Math.SQRT1_2], scale: [2, 1, 1] };
  const positions: number[] | Float32Array = row.boxed ? new Float32Array((WORLD_FIT_VERTEX_BUDGET + 1) * 3) : row.positions;
  if (positions instanceof Float32Array) positions.set(row.positions);
  const mesh = { id: "mesh", data: { positions, edgePositions: row.edges, normals: [], indices: [] } };
  const matrix = new Matrix4().compose(new Vector3().fromArray(instance.position), new Quaternion().fromArray(instance.rotation), new Vector3().fromArray(instance.scale));
  const box = new Box3();
  for (const vertices of [row.positions, row.edges]) for (let at = 0; at < vertices.length; at += 3) box.expandByPoint(new Vector3(vertices[at], vertices[at + 1], vertices[at + 2]).applyMatrix4(matrix));
  const expected = [...box.min.toArray(), ...box.max.toArray()];
  for (const bounds of [worldFitBoundsV1([instance] as never, [mesh] as never, new Set(["part"])), worldAutoFitBoundsV1([instance] as never, [mesh] as never)]) {
    expect(bounds).not.toBeNull();
    bounds!.flat().forEach((value, at) => expect(value).toBeCloseTo(expected[at]!, 8));
  }
});
