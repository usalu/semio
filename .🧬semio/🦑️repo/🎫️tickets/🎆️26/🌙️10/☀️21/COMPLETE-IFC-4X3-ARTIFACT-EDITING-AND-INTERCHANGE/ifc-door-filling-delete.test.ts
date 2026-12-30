/** 🚪 Exercises deletion of an IFC door while retaining its hosted opening. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import Ajv from "ajv";
import schema from "./ifc-door-filling-delete.schema.json";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
import plan from "./ifc-door-filling-delete-cases.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { deleteIfc4x3OccurrenceDiff } = await import(pathToFileURL(resolve(root, "🧪️prototype/delete-occurrence.ts")).href);
const { applyIfcDiff, inverseIfcDiff } = await import(pathToFileURL(resolve(root, "🧬️schema/🔺️diff/🟦️.ts")).href);
const { parseIfc4x3Step, writeIfc4x3Step } = await import(pathToFileURL(resolve(root, "🚪️io/step.ts")).href);
const base = await readFile(new URL("./" + plan.source, import.meta.url), "utf8");
const fill = base.replace("(#21),#14);", "(#21,#35),#14);")
  .replace("ENDSEC;\nEND-ISO", plan.doorRecord + "\n" + plan.fillRecord + "\nENDSEC;\nEND-ISO");

test("deleting an exclusive door filling removes its relation and preserves the exact hosted opening", async () => {
  expect(new Ajv().compile(schema)(plan)).toBe(true);
  const snapshot = await parseIfc4x3Step(fill);
  const diff = await deleteIfc4x3OccurrenceDiff(snapshot, BigInt(plan.door));
  expect(diff.entities?.removed?.map(row => String(row.id))).toEqual([plan.door, plan.fillRelation]);
  expect(diff.entities?.modified?.map(row => String(row.id))).toEqual([plan.containment]);
  const after = applyIfcDiff(snapshot, diff);
  for (const id of plan.retained) expect(after.entities.some(row => String(row.id) === id)).toBe(true);
  expect(after.entities.find(row => String(row.id) === plan.opening)).toEqual(snapshot.entities.find(row => String(row.id) === plan.opening));
  expect(after.entities.find(row => String(row.id) === plan.voidRelation)).toEqual(snapshot.entities.find(row => String(row.id) === plan.voidRelation));
  expect(applyIfcDiff(after, inverseIfcDiff(snapshot, diff))).toEqual(snapshot);
  if (process.env.IFC_CAPTURE_DOOR_DELETE === "1") {
    await writeFile(new URL("./🗑️generated/ifc-door-filling-deleted-neutral.ifc", import.meta.url), await writeIfc4x3Step(after));
  }
});

test("ambiguous fill ownership is refused for the existing door", async () => {
  const second = plan.doorRecord.replace("#35", "#37").replace("'0LLLLLLLLLLLLLLLLLLLLL'", "'0NNNNNNNNNNNNNNNNNNNNN'");
  const shared = fill.replace("ENDSEC;\nEND-ISO", second + "\n#38=IFCRELFILLSELEMENT('0OOOOOOOOOOOOOOOOOOOOO',$,$,$,#33,#37);\nENDSEC;\nEND-ISO");
  await expect(deleteIfc4x3OccurrenceDiff(await parseIfc4x3Step(shared), BigInt(plan.door))).rejects.toThrow("delete.fill");
});

test("does not leave an incoming reference to a deleted filling relation", async () => {
  const snapshot = await parseIfc4x3Step(fill);
  snapshot.entities.push({ id: 37n, name: "IFCPROPERTYSINGLEVALUE", args: [{ kind: "reference", value: BigInt(plan.fillRelation) }] });
  await expect(deleteIfc4x3OccurrenceDiff(snapshot, BigInt(plan.door))).rejects.toThrow("delete.relation-inbound");
});

if (process.env.IFC_TEST_OPENING_FILLING === "window") {
  test("deleting an exclusive window filling preserves the existing void relation", async () => {
    const source = fill.replace("=IFCDOOR(", "=IFCWINDOW(").replace(".DOOR.,", ".WINDOW.,");
    const snapshot = await parseIfc4x3Step(source);
    const diff = await deleteIfc4x3OccurrenceDiff(snapshot, BigInt(plan.door));
    const after = applyIfcDiff(snapshot, diff);
    expect(diff.entities?.removed?.map(row => String(row.id))).toEqual([plan.door, plan.fillRelation]);
    expect(after.entities.find(row => String(row.id) === plan.voidRelation)).toEqual(snapshot.entities.find(row => String(row.id) === plan.voidRelation));
    expect(applyIfcDiff(after, inverseIfcDiff(snapshot, diff))).toEqual(snapshot);
  });
}
