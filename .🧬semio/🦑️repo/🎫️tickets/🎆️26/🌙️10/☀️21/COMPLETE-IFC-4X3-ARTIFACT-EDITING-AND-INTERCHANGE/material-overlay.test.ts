import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { inspectMaterials } from "./material-inspector-overlay.ts";
import { createMaterialAssignmentDiff, reassignMaterialDiff } from "./material-authoring-overlay.ts";
const base = `${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const { parseIfc4x3Step } = await import(`${base}/🚪️io/step.ts`);
const { applyIfcDiff, inverseIfcDiff } = await import(`${base}/🧬️schema/🔺️diff/🟦️.ts`);
test("projection and mutation agree on exclusive direct assignment", async () => {
  const source = await parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-material-authoring-browser.ifc", import.meta.url), "utf8"));
  const view = await inspectMaterials(source, 16n, {});
  expect(view.reassignable).toEqual({ relation: 18n, expectedMaterial: 17n });
  expect(view.materialChoices?.some(choice => choice.id === 17n)).toBe(false);
  const diff = await reassignMaterialDiff(source, { product: 16n, relation: 18n, expectedMaterial: 17n, material: { kind: "new", name: "Stone" } });
  const next = applyIfcDiff(source, diff);
  expect(applyIfcDiff(next, inverseIfcDiff(source, diff))).toEqual(source);
  await expect(reassignMaterialDiff(source, { product: 16n, relation: 18n, expectedMaterial: 17n, material: { kind: "existing", id: 17n } })).rejects.toThrow();
});
test("shared relations, invalid names and stale selections are refused", async () => {
  const source = await parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-material-existing-browser.ifc", import.meta.url), "utf8"));
  const shared = structuredClone(source), relation = shared.entities.find((e: { id: bigint }) => e.id === 22n)!;
  relation.args[4].value.push({ kind: "reference", value: 20n });
  expect((await inspectMaterials(shared, 16n, {})).reassignable).toBeUndefined();
  await expect(reassignMaterialDiff(shared, { product: 16n, relation: 22n, expectedMaterial: 21n, material: { kind: "new", name: "Stone" } })).rejects.toThrow();
  await expect(reassignMaterialDiff(source, { product: 16n, relation: 22n, expectedMaterial: 99n, material: { kind: "new", name: "Stone" } })).rejects.toThrow();
  await expect(reassignMaterialDiff(source, { product: 16n, relation: 22n, expectedMaterial: 21n, material: { kind: "new", name: "\ud800" } })).rejects.toThrow();
  const unassigned = { ...source, entities: source.entities.filter((e: { id: bigint }) => e.id !== 22n) };
  const diff = await createMaterialAssignmentDiff(unassigned, { product: 16n, guid: "0ZZZZZZZZZZZZZZZZZZZZZ", material: { kind: "existing", id: 21n } });
  expect(diff.entities?.added).toHaveLength(1);
});
