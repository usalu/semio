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

test("late mesh content arrives, stays stable, and is withdrawn or replaced", () => {
  const source = JSON.stringify([fixture.arrival.record]);
  const empty = new Map<string, unknown>();
  const first = advanceWorldMeshResidency(null, source, empty);
  expect(first.records[0]!.data).toBeUndefined();
  const arrived = advanceWorldMeshResidency(first, source, new Map([[fixture.arrival.record.content, fixture.arrival.bodyA]]));
  expect(arrived.records[0]!.data!.positions).toEqual(fixture.arrival.bodyA.positions);
  const visual = buildMeshVisuals(arrived.records[0]!);
  expect(Array.from(visual.geometry!.getAttribute("position").array)).toEqual(fixture.arrival.bodyA.positions);
  expect(advanceWorldMeshResidency(arrived, source, new Map([[fixture.arrival.record.content, fixture.arrival.bodyA]]))).toBe(arrived);
  const replacement = advanceWorldMeshResidency(arrived, source, new Map([[fixture.arrival.record.content, fixture.arrival.bodyB]]));
  const changed = buildMeshVisuals(replacement.records[0]!, undefined, visual);
  expect(Array.from(changed.geometry!.getAttribute("position").array)).toEqual(fixture.arrival.bodyB.positions);
  expect(changed.geometry).not.toBe(visual.geometry);
  const removed = advanceWorldMeshResidency(replacement, source, empty);
  expect(removed.records[0]!.data).toBeUndefined();
  const withdrawn = buildMeshVisuals(removed.records[0]!, undefined, changed);
  expect(withdrawn.geometry).toBeNull();
  disposeMeshVisuals(withdrawn);
  disposeMeshVisuals(visual);
  disposeMeshVisuals(changed);
});
