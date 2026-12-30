import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { parseIfc4x3Step } from "../🚪️io/step.ts";
import { applyIfcDiff, inverseIfcDiff } from "../🧬️schema/🔺️diff/🟦️.ts";
import { createMaterialAssignmentDiff } from "./material-authoring.ts";
import { inspectMaterials } from "./material-inspector.ts";
import c from "./material-authoring-cases.json";

const text = () => readFile(new URL(`../🧪️fixtures/official/${c.fixture}`, import.meta.url), "utf8");
const unassigned = async () => parseIfc4x3Step((await text()).replace(/^#(?:211|305)=.*\r?\n/gm, ""));
const base = { product: BigInt(c.product), guid: c.guid };
test("existing and new material additions are sparse and reversible", async () => {
  const original = await unassigned();
  for (const material of [{ kind: "existing" as const, id: BigInt(c.existingMaterial) }, { kind: "new" as const, name: c.newName }]) {
    const diff = await createMaterialAssignmentDiff(original, { ...base, material }), next = applyIfcDiff(original, diff);
    expect(diff.entities?.added?.length).toBe(material.kind === "new" ? 2 : 1);
    expect(applyIfcDiff(next, inverseIfcDiff(original, diff))).toEqual(original);
    const result = await inspectMaterials(next, base.product, {});
    expect(result.assignments).toHaveLength(1);
    expect(result.assignments[0]!.scope).toBe("occurrence");
    expect(result.assignments[0]!.material.name).toBe(material.kind === "new" ? c.newName : "Masonry - Brick - Brown");
  }
});
test("existing direct or inherited assignments and invalid input are refused", async () => {
  const assigned = await parseIfc4x3Step(await text()), bare = await unassigned();
  await expect(createMaterialAssignmentDiff(assigned, { ...base, material: { kind: "existing", id: 200n } })).rejects.toThrow("material.assigned-or-ambiguous");
  for (const id of [211n, 305n]) {
    const partial = { ...assigned, entities: assigned.entities.filter(entity => entity.id !== id) };
    await expect(createMaterialAssignmentDiff(partial, { ...base, material: { kind: "existing", id: 200n } })).rejects.toThrow("material.assigned-or-ambiguous");
  }
  await expect(createMaterialAssignmentDiff(bare, { ...base, material: { kind: "new", name: " " } })).rejects.toThrow("material.input");
  await expect(createMaterialAssignmentDiff(bare, { ...base, material: { kind: "existing", id: 999999n } })).rejects.toThrow("material.selection");
  await expect(createMaterialAssignmentDiff(bare, { ...base, guid: "bad", material: { kind: "new", name: "A" } })).rejects.toThrow("material.input");
});
