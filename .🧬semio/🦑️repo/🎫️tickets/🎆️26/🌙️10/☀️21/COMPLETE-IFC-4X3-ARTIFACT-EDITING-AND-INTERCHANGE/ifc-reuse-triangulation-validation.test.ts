/** 🔬 Verifies reuse of authored closure without weakening per-placement admission. */
import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { makeIfcLargePreviewFixture } from "./ifc-large-preview-fixture.ts";
import fixture from "./ifc-large-preview.json";
import { registerIfcTriangulationVariant } from "./ifc-triangulation-test-sources.ts";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any", "🚪️io");
registerIfcTriangulationVariant(root, process.env.IFC_REFERENCE_TRIANGULATION !== "1");
const { extractIfc4x3Triangles } = await import(resolve(root, "geometry.ts"));
const { parseIfc4x3Step } = await import(resolve(root, "step.ts"));
const text = (await makeIfcLargePreviewFixture()).toString().replace(/^#(\d+)=[^\n]*\n/gmu, (line, id: string) => Number(id) >= 112 ? "" : line);
const beamIds = [40n, 104n, 108n];

test("shared solid has identical topology with substantially less repeat validation", async () => {
  const validation: number[] = [];
  const snapshot = await parseIfc4x3Step(text);
  const outcome = await extractIfc4x3Triangles(snapshot, {
    batchSize: 1024,
    progress: ({ phase, completed, total }: { phase: string; completed: number; total: number }) => {
      if (phase === "triangulation-validation" && total > 0 && completed === total) validation.push(total);
    },
  });
  expect(outcome.diagnostics).toEqual([]);
  const meshes = outcome.artifact!;
  expect(meshes.map(mesh => mesh.productId)).toEqual(beamIds);
  expect(meshes.every(mesh => mesh.indices.length === 3 * fixture.trianglesPerOccurrence)).toBe(true);
  for (const [index, mesh] of meshes.entries()) {
    expect(mesh.indices).toEqual(meshes[0]!.indices);
    expect(mesh.positions.every((point, at) => point.every((coordinate, axis) =>
      Math.abs(coordinate - meshes[0]!.positions[at]![axis]! - (axis === 0 ? index * fixture.spacingMetres : 0)) < 1e-8,
    ))).toBe(true);
  }
  expect(validation).toHaveLength(3);
  expect(validation[1]!).toBeLessThan(validation[0]! / 2);
  expect(validation[2]).toBe(validation[1]);
}, 60000);

test("shared topology cannot authorize an occurrence whose world projection collapses", async () => {
  const anchor = /^#111= IFCCARTESIANPOINT\([^\n]*\);$/mu;
  expect(text).toMatch(anchor);
  const snapshot = await parseIfc4x3Step(text.replace(anchor, "#111= IFCCARTESIANPOINT((1.E20,1.E20,1.E20));"));
  const outcome = await extractIfc4x3Triangles(snapshot);
  expect(outcome.artifact!.map(mesh => mesh.productId)).toEqual(beamIds.slice(0, -1));
  expect(outcome.diagnostics).toEqual([expect.objectContaining({ code: "geometry.unsupported-product", message: expect.stringContaining("projected triangle"), entityIds: [108n] })]);
}, 60000);

test("a later load with the same ids must revalidate changed authored topology", async () => {
  const anchor = "((57,6,59),(62,5,6),";
  const changed = text.replace(anchor, "((57,6,59),(57,6,59),");
  expect(changed).not.toBe(text);
  const updated = await parseIfc4x3Step(changed);
  const outcome = await extractIfc4x3Triangles(updated);
  expect(outcome.artifact ?? []).toEqual([]);
  expect(outcome.diagnostics).toEqual(beamIds.map(id => expect.objectContaining({
    code: "geometry.unsupported-product", entityIds: [id],
  })));
}, 60000);
