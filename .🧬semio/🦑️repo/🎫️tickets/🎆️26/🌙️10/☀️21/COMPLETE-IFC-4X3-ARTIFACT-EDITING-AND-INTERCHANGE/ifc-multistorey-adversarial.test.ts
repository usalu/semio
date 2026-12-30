import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import cases from "./ifc-multistorey-adversarial.json";

const ifc = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc");
const root = ifc + "/🏅️standards/🔖️4x3/🪆️subsets/✳️any";
const { parseIfc4x3Step } = await import(root + "/🚪️io/step.ts");
const { insertIfc4x3WallSteps, listIfc4x3PrismStoreysSteps } = await import(root + "/🧬️schema/🏗️authoring/wall.ts");
const { Ifc4GeometryGraph } = await import(ifc + "/🏅️standards/4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts");
const { LengthUnitWork } = await import(ifc + "/📐️geometry/📏️units/🟦️.ts");
const input = { kind: "wall", name: "Test", length: 4, thickness: 2, height: 3, position: { x: 2, y: 3 }, guid: "0BBBBBBBBBBBBBBBBBBBBB", storeyId: 14n };
function run(generator: Generator<unknown, any, unknown>) {
  let next = generator.next();
  while (!next.done) next = generator.next();
  return next.value;
}
async function source() {
  const text = await readFile(new URL("./ifc-prism-rotated-storey.ifc", import.meta.url), "utf8");
  return parseIfc4x3Step(text);
}
function mutate(snapshot: any, kind: string) {
  const placement = snapshot.entities.find((e: any) => e.id === 10n);
  const relation = snapshot.entities.find((e: any) => e.id === 25n);
  const ref = (value: bigint) => ({ kind: "reference", value });
  if (kind === "placement-cycle") placement.args[0] = ref(10n);
  if (kind === "placement-parent-missing") placement.args[0] = ref(999n);
  if (kind === "placement-axis-missing") placement.args[1] = ref(999n);
  if (kind === "containment-missing") relation.args[4].value = [ref(999n)];
  if (kind === "containment-project") relation.args[4].value = [ref(7n)];
  if (kind === "containment-duplicate") relation.args[4].value = [ref(21n), ref(21n)];
  if (kind === "containment-string") relation.args[4].value = [{ kind: "string", value: "invalid" }];
  if (kind === "containment-empty") relation.args[4].value = [];
}
for (const vector of cases.cases) {
  test(vector.name + ": listing rejects malformed destination", async () => {
    const snapshot = await source(); mutate(snapshot, vector.mutation);
    const before = structuredClone(snapshot);
    expect(run(listIfc4x3PrismStoreysSteps(snapshot)).some((row: any) => row.id === 14n)).toBe(vector.list);
    expect(snapshot).toEqual(before);
  });
  test(vector.name + ": insertion rejects malformed destination", async () => {
    const snapshot = await source(); mutate(snapshot, vector.mutation);
    const before = structuredClone(snapshot);
    expect(() => run(insertIfc4x3WallSteps(snapshot, input))).toThrow();
    expect(snapshot).toEqual(before);
  });
}
for (const vector of cases.overflow) test(vector.name + " refuses without mutation", async () => {
  const snapshot = await source(), unit = snapshot.entities.find((e: any) => e.id === 5n);
  unit.args[2] = { kind: "enum", value: vector.prefix };
  const before = structuredClone(snapshot);
  const length = vector.value === "MAX_VALUE" ? Number.MAX_VALUE : Number.MIN_VALUE;
  expect(() => run(insertIfc4x3WallSteps(snapshot, { ...input, length }))).toThrow("wall.unit-conversion");
  expect(snapshot).toEqual(before);
});
test("length unit cursor rejects a different source identity even with equal version and length", async () => {
  const snapshot = await source(), clone = structuredClone(snapshot), work = new LengthUnitWork(7n, 0n);
  expect(work.advance(new Ifc4GeometryGraph(snapshot), 0n, 1).status).toBe("pending");
  const result = work.advance(new Ifc4GeometryGraph(clone), 0n, 1);
  expect(result).toMatchObject({ status: "invalid", reason: "source-version-changed" });
  while (!work.close(1)) {}
});
