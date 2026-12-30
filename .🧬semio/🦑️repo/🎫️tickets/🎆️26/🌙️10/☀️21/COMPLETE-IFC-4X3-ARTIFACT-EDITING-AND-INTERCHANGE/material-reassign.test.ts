import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import cases from "./material-reassign-cases.json";
import schema from "./material-reassign.schema.json";
import { reassignMaterialDiff } from "./material-reassign.ts";
const base = `${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const { parseIfc4x3Step, writeIfc4x3Step } = await import(`${base}/🚪️io/step.ts`);
const { applyIfcDiff, inverseIfcDiff } = await import(`${base}/🧬️schema/🔺️diff/🟦️.ts`);
const source = async () => parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-material-authoring-browser.ifc", import.meta.url), "utf8"));
const input = { product: BigInt(cases.product), relation: BigInt(cases.relation), expectedMaterial: BigInt(cases.expectedMaterial) };
test("new material replaces one direct relation reversibly", async () => {
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  const before = await source(), diff = await reassignMaterialDiff(before, { ...input, material: { kind: "new", name: cases.newName } });
  const after = applyIfcDiff(before, diff);
  expect(diff.entities?.modified?.map((row: any) => row.id)).toEqual([input.relation]);
  expect(diff.entities?.added).toHaveLength(1);
  expect(applyIfcDiff(after, inverseIfcDiff(before, diff))).toEqual(before);
  await writeFile(new URL("./🗑️generated/material-reassigned.ifc", import.meta.url), await writeIfc4x3Step(after));
});
test("stale and unchanged selections refuse", async () => {
  const before = await source();
  await expect(reassignMaterialDiff(before, { ...input, expectedMaterial: 2n, material: { kind: "new", name: "Stone" } })).rejects.toThrow();
  await expect(reassignMaterialDiff(before, { ...input, material: { kind: "existing", id: 17n } })).rejects.toThrow();
});
test("existing replacement is reused and a shared relationship is refused", async () => {
  const before = await source(), existing = structuredClone(before.entities.find((e: any) => e.id === 17n));
  existing.id = 19n; existing.args[0].value = "Existing stone";
  const withMaterial = { ...before, entities: [...before.entities, existing] };
  const diff = await reassignMaterialDiff(withMaterial, { ...input, material: { kind: "existing", id: 19n } });
  expect(diff.entities.added).toBeUndefined();
  const next = applyIfcDiff(withMaterial, diff);
  expect(applyIfcDiff(next, inverseIfcDiff(withMaterial, diff))).toEqual(withMaterial);
  const shared = structuredClone(withMaterial), relation = shared.entities.find((e: any) => e.id === 18n);
  relation.args[4].value.push({ kind: "reference", value: 8n });
  await expect(reassignMaterialDiff(shared, { ...input, material: { kind: "existing", id: 19n } })).rejects.toThrow();
});
test("layer usage and inherited material cannot be reassigned as a bare occurrence", async () => {
  const wall = await parseIfc4x3Step(await readFile(`${base}/🧪️fixtures/official/wall-extruded-solid.ifc`, "utf8"));
  await expect(reassignMaterialDiff(wall, { product: 303n, relation: 305n, expectedMaterial: 304n, material: { kind: "existing", id: 200n } })).rejects.toThrow();
  const controller = new AbortController(); controller.abort();
  await expect(reassignMaterialDiff(await source(), { ...input, material: { kind: "new", name: "Stone" } }, { signal: controller.signal })).rejects.toThrow();
});
