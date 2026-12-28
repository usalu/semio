import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { ifcReal, parseIfc4x3Step } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import { IfcEditHistory } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts";
import { inspectLocalPlacement, localPlacementMutation } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/local-placement.ts";
import vector from "./ifc-local-placement.json";

const root = process.env.IFC_POC_TEST_DIR;
if (!root) throw new Error("Set IFC_POC_TEST_DIR to the built IFC editor.");
const sample = await readFile(join(root, "wall.ifc"), "utf8");
const source = sample.replace("#9=IFCLOCALPLACEMENT($,#4);", vector.replacement.join("\n"));
const product = BigInt(vector.product);

test("the released IFC declaration locates the exclusive Cartesian point", async () => {
  const document = await parseIfc4x3Step(source);
  const placement = await inspectLocalPlacement(document, product, {});
  expect(placement?.point).toBe(BigInt(vector.point));
  expect(placement?.coordinates).toEqual(vector.original);
  expect(await inspectLocalPlacement(document, 999n, {})).toBeUndefined();
  await expect(inspectLocalPlacement(document, product, { signal: AbortSignal.abort() })).rejects.toThrow();
});

for (const [label, entity] of vector.refusals) {
  test("the placement is unavailable with " + label, async () => {
    const text = source.replace(/ENDSEC;\nEND-ISO/u, entity + "\nENDSEC;\nEND-ISO");
    const document = await parseIfc4x3Step(text);
    expect(await inspectLocalPlacement(document, product, {})).toBeUndefined();
  });
}

for (const [label, entity, count, owner] of vector.copies) {
  test("a private coordinate copy preserves the " + label, async () => {
    const text = source.replace(/ENDSEC;\nEND-ISO/u, entity + "\nENDSEC;\nEND-ISO");
    const document = await parseIfc4x3Step(text);
    const placement = await inspectLocalPlacement(document, product, {});
    expect(placement?.copy?.owner).toBe(BigInt(owner!));
    const history = await IfcEditHistory.create(document);
    const mutation = localPlacementMutation(placement!, { kind: "aggregate", value: vector.changed.map(ifcReal) });
    const event = await history.executeAsync(mutation, history.revision, {});
    expect(event?.diff.entities?.added?.length).toBe(count);
    expect(event?.diff.entities?.modified?.map(change => change.id)).toEqual([BigInt(owner!)]);
    const edited = await history.readSnapshot({});
    const moved = await inspectLocalPlacement(edited, product, {});
    expect(moved?.coordinates).toEqual(vector.changed);
    expect(moved?.copy).toBeUndefined();
    expect(edited.entities.find(row => row.id === BigInt(vector.point))).toEqual(document.entities.find(row => row.id === BigInt(vector.point)));
    await history.undoAsync(history.revision, {});
    expect(await history.readSnapshot({})).toEqual(document);
  });
}
