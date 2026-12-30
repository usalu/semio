import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import cases from "./ifc-multistorey-units-cases.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step, ifcNumber } = await import(root + "/🚪️io/step.ts");
const { insertIfc4x3WallSteps, listIfc4x3PrismStoreysSteps } = await import(root + "/🧬️schema/🏗️authoring/wall.ts");
const { IfcEditHistory } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts");

async function source() {
  const original = await readFile(new URL("./ifc-prism-rotated-storey.ifc", import.meta.url), "utf8");
  const text = original.replace("#10=IFCLOCALPLACEMENT(#9,#28);", "#10=IFCLOCALPLACEMENT(#9,#2);")
    .replace("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)", "IFCSIUNIT(*,.LENGTHUNIT.,.MILLI.,.METRE.)")
    .replace("(#14));", "(#14,#30));")
    .replace("ENDSEC;\nEND-ISO", "#29=IFCLOCALPLACEMENT(#9,#2);\n#30=IFCBUILDINGSTOREY('0AAAAAAAAAAAAAAAAAAAAA',$,'Second',$,$,#29,$,$,.ELEMENT.,$);\nENDSEC;\nEND-ISO");
  return parseIfc4x3Step(text);
}
function run(generator: Generator<unknown, any, unknown>) {
  let result = generator.next();
  while (!result.done) result = generator.next();
  return result.value;
}
function input(kind: string) {
  const { name, length, thickness, height, x, y } = cases.inputMetres;
  return { kind, name, length, thickness, height, position: { x, y }, guid: "0BBBBBBBBBBBBBBBBBBBBB", containmentGuid: "0CCCCCCCCCCCCCCCCCCCCC" };
}
test("a missing or invalid destination cannot mutate a multiple-storey source", async () => {
  const snapshot = await source(), before = structuredClone(snapshot);
  expect(() => run(insertIfc4x3WallSteps(snapshot, input("wall")))).toThrow();
  expect(() => run(insertIfc4x3WallSteps(snapshot, { ...input("wall"), storeyId: 999n }))).toThrow();
  expect(snapshot).toEqual(before);
});
for (const shape of cases.kinds) test("explicit " + shape.kind + " destination uses native project units", async () => {
  const snapshot = await source(), before = structuredClone(snapshot);
  const diff = run(insertIfc4x3WallSteps(snapshot, { ...input(shape.kind), storeyId: BigInt(cases.destinationStorey) }));
  expect(snapshot).toEqual(before);
  const history = await IfcEditHistory.create(snapshot);
  await history.executeAsync({ mutation: "applyDiff", diff }, 0);
  const after = history.snapshot;
  for (const original of before.entities) {
    expect(after.entities.find((e: any) => e.id === original.id)).toEqual(original);
  }
  const added = diff.entities.added.map((entry: any) => entry.entity);
  const entity = added.find((e: any) => e.name === shape.entity);
  const placement = added.find((e: any) => e.id === entity.args[5].value);
  expect(placement.args[0].value).toBe(BigInt(cases.destinationPlacement));
  const axis = added.find((e: any) => e.id === placement.args[1].value);
  const point = added.find((e: any) => e.id === axis.args[0].value);
  expect(point.args[0].value.map((v: any) => ifcNumber(v))).toEqual([cases.expectedSourceUnits.x, cases.expectedSourceUnits.y, 0]);
  const profile = added.find((e: any) => e.name === "IFCRECTANGLEPROFILEDEF");
  expect(profile.args.slice(-2).map((v: any) => ifcNumber(v))).toEqual([cases.expectedSourceUnits.length, cases.expectedSourceUnits.thickness]);
  const solid = added.find((e: any) => e.name === "IFCEXTRUDEDAREASOLID");
  expect(ifcNumber(solid.args[3])).toBe(cases.expectedSourceUnits.height);
  const relation = added.find((e: any) => e.name === "IFCRELCONTAINEDINSPATIALSTRUCTURE");
  expect(relation.args[5].value).toBe(BigInt(cases.destinationStorey));
  expect(relation.args[4].value.map((v: any) => v.value)).toEqual([entity.id]);
  await history.undoAsync(1);
  expect(history.snapshot).toEqual(before);
});

test("destination roster names both eligible storeys and excludes disconnected ones", async () => {
  const snapshot = await source();
  expect(run(listIfc4x3PrismStoreysSteps(snapshot))).toEqual([{ id: 14n, name: "Storey" }, { id: 30n, name: "Second" }]);
  const relation = snapshot.entities.find((e: any) => e.id === 24n);
  relation.args[5].value.pop();
  expect(run(listIfc4x3PrismStoreysSteps(snapshot))).toEqual([{ id: 14n, name: "Storey" }]);
  expect(() => run(insertIfc4x3WallSteps(snapshot, { ...input("wall"), storeyId: 30n }))).toThrow();
});

test("an ambiguous or invalid project unit refuses every destination", async () => {
  const snapshot = await source();
  const unit = snapshot.entities.find((e: any) => e.id === 5n);
  unit.args[2] = { kind: "enum", value: "UNSUPPORTED" };
  const before = structuredClone(snapshot);
  expect(run(listIfc4x3PrismStoreysSteps(snapshot))).toEqual([]);
  expect(() => run(insertIfc4x3WallSteps(snapshot, { ...input("wall"), storeyId: 30n }))).toThrow();
  expect(snapshot).toEqual(before);
});
