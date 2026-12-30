import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFile, writeFile } from "node:fs/promises";
import cases from "./ifc-door-fill-cases.json";
import schema from "./ifc-door-fill.schema.json";
import { insertIfc4x3DoorFillingSteps } from "./ifc-door-fill.ts";
const root = `${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const { parseIfc4x3Step, writeIfc4x3Step } = await import(`${root}/🚪️io/step.ts`);
const { applyIfcDiff, inverseIfcDiff } = await import(`${root}/🧬️schema/🔺️diff/🟦️.ts`);
const { drainIfcIoSteps } = await import(`${root}/🚪️io/control.ts`);
const { IfcEditHistory } = await import(`${root}/🧬️schema/🧬️mutations/🟦️.ts`);
const { validateIfc4x3Express } = await import(`${root}/🧬️schema/⚖️validation/population.ts`);
const source = async () => parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8"));
const input = { hostId: BigInt(cases.hostId), openingId: BigInt(cases.openingId), doorGuid: cases.doorGuid, relationGuid: cases.relationGuid, name: cases.name, thickness: cases.thickness };
test("schema and reversible native door filling", async () => {
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  const before = await source(), original = await writeIfc4x3Step(before), diff = drainIfcIoSteps(insertIfc4x3DoorFillingSteps(before, input)), after = applyIfcDiff(before, diff);
  expect(after.entities.filter((e: {name:string}) => e.name === "IFCDOOR")).toHaveLength(1);
  expect(after.entities.filter((e: {name:string}) => e.name === "IFCRELFILLSELEMENT")).toHaveLength(1);
  expect(await writeIfc4x3Step(applyIfcDiff(after, inverseIfcDiff(before, diff)))).toBe(original);
  expect((await validateIfc4x3Express(after)).valid).toBe(true);
  const history = await IfcEditHistory.create(before); await history.executeAsync({ mutation: "applyDiff", diff }, 0);
  const changed = await writeIfc4x3Step(history.snapshot); await history.undoAsync(1); expect(await writeIfc4x3Step(history.snapshot)).toBe(original);
  await history.redoAsync(2); expect(await writeIfc4x3Step(history.snapshot)).toBe(changed);
  await writeFile(new URL("./🗑️generated/ifc-door-filled.ifc", import.meta.url), await writeIfc4x3Step(after));
});
test("stale opening and invalid thickness refuse", async () => {
  const snapshot = await source();
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(snapshot, { ...input, openingId: 999n }))).toThrow();
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(snapshot, { ...input, thickness: 1 }))).toThrow();
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(snapshot, { ...input, doorGuid: "0AAAAAAAAAAAAAAAAAAAAA" }))).toThrow();
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps({ ...snapshot, entities: snapshot.entities.filter((e: {id:bigint}) => e.id !== 25n) }, input))).toThrow();
  const filled = applyIfcDiff(snapshot, drainIfcIoSteps(insertIfc4x3DoorFillingSteps(snapshot, input)));
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(filled, { ...input, doorGuid: "0RRRRRRRRRRRRRRRRRRRRR", relationGuid: "0SSSSSSSSSSSSSSSSSSSSS" }))).toThrow();
  const iterator = insertIfc4x3DoorFillingSteps(snapshot, input); expect(iterator.next().done).toBe(false); iterator.return(undefined as never);
});
test("millimetre opening produces the same physical panel", async () => {
  let text = await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8");
  for (const [a,b] of [[".LENGTHUNIT.,$,.METRE.",".LENGTHUNIT.,.MILLI.,.METRE."],["#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);","#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4000.,200.);"],["#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);","#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3000.);"],["#26=IFCCARTESIANPOINT((0.,0.,1.));","#26=IFCCARTESIANPOINT((0.,0.,1000.));"],["#29=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,1.,0.4);","#29=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,1000.,400.);"],["#30=IFCEXTRUDEDAREASOLID(#29,#2,#3,1.);","#30=IFCEXTRUDEDAREASOLID(#29,#2,#3,1000.);"]]) { expect(text).toContain(a); text = text.replace(a,b); }
  const snapshot = await parseIfc4x3Step(text), result = await writeIfc4x3Step(applyIfcDiff(snapshot, drainIfcIoSteps(insertIfc4x3DoorFillingSteps(snapshot, input))));
  expect(result).toContain("#40=IFCRECTANGLEPROFILEDEF(.AREA.,$,#39,1000.,50.);");
  expect(result).toContain("#42=IFCEXTRUDEDAREASOLID(#40,$,#41,1000.);");
});
test("shared geometry, duplicate containment and malformed opening refuse", async () => {
  const original = await source();
  const shared = structuredClone(original), opening = shared.entities.find((e: {id:bigint}) => e.id === 33n), placement = shared.entities.find((e: {id:bigint}) => e.id === opening.args[5].value);
  shared.entities.push({ id: 999n, name: "IFCLOCALPLACEMENT", complex: [], args: [{ kind: "unset" }, placement.args[1]] });
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(shared, input))).toThrow();
  const duplicate = structuredClone(original), containment = structuredClone(duplicate.entities.find((e: {id:bigint}) => e.id === 25n)); containment.id = 999n; duplicate.entities.push(containment);
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(duplicate, input))).toThrow();
  const malformed = structuredClone(original); malformed.entities.find((e: {id:bigint}) => e.id === 29n).args[3] = { kind: "unset" };
  expect(() => drainIfcIoSteps(insertIfc4x3DoorFillingSteps(malformed, input))).toThrow();
});
test("large unrelated aggregates remain interruptible", async () => {
  const snapshot = await source(); snapshot.entities.push({ id: 999n, name: "IFCCARTESIANPOINT", complex: [], args: [{ kind: "aggregate", value: Array.from({ length: 3000 }, () => ({ kind: "unset" })) }] });
  const iterator = insertIfc4x3DoorFillingSteps(snapshot, input); let count = 0, step = iterator.next();
  while (!step.done) { count++; step = iterator.next(); }
  expect(count).toBeGreaterThan(3000);
  const interrupted = insertIfc4x3DoorFillingSteps(snapshot, input); for (let i = 0; i < 100; i++) interrupted.next(); interrupted.return(undefined as never);
  expect(snapshot.entities.some((e: {name:string}) => e.name === "IFCDOOR")).toBe(false);
});
