/** 🧾️ `material` and `mode` on a mesh record: they draw, and a material edit keeps the decoded buffers and the geometry. */
import { expect, test } from "bun:test";
import { MeshStandardMaterial } from "three";
import { advanceWorldMeshResidency } from "../../🎨️mesh-render/🧱️mesh-parsing-and-residency/🟦️.ts";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import fixture from "../../🧫️fixtures/🧾️mesh-record.json";

const contents = new Map<string, unknown>([["body", fixture.body]]);
const residency = (at: number) => advanceWorldMeshResidency(null, JSON.stringify([fixture.records[at]]), contents).records[0]!;

test("a material edit keeps data and geometry and changes the colour", () => {
  const first = buildMeshVisuals(residency(0));
  const second = buildMeshVisuals(residency(1), undefined, first);
  expect(second.record.data).toBe(first.record.data!);
  expect(second.geometry).toBe(first.geometry);
  const [before, after] = [first, second].map((visuals) => visuals.appearance!.materials[0] as InstanceType<typeof MeshStandardMaterial>);
  expect([before.color.toArray(), after.color.toArray(), after.metalness]).toEqual([[1, 0, 0], [0, 1, 0], 1]);
  disposeMeshVisuals(first);
  disposeMeshVisuals(second);
});

test("the record's mode wins and the same buffers serve it", () => {
  const triangles = residency(0);
  const lines = residency(2);
  expect([triangles.data!.mode, lines.data!.mode]).toEqual([undefined, "lines"]);
  expect(lines.data!.positions).toBe(triangles.data!.positions);
  expect(residency(2).data).toBe(lines.data!);
});
