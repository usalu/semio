import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { parseIfc4x3Step } from "../🚪️io/step.ts";
import { inspectMaterials } from "./material-inspector.ts";
import cases from "./material-inspector-cases.json";

const fixture = async (name: string) => parseIfc4x3Step(await readFile(new URL(`../🧪️fixtures/official/${name}`, import.meta.url), "utf8"));
test("wall source scopes retain the shared ordered layers and project unit", async () => {
  const c = cases.wall, result = await inspectMaterials(await fixture(c.fixture), BigInt(c.product), {});
  expect(result.assignments.map(a => String(a.relationId))).toEqual(c.relations);
  expect(result.assignments.map(a => a.scope)).toEqual(["occurrence", "type"]);
  const sets = [result.assignments[0]!.material.children[0]!, result.assignments[1]!.material];
  expect(sets.map(s => String(s.id))).toEqual(c.sets);
  expect(sets[0]!.children.map(n => String(n.id))).toEqual(c.members);
  expect(sets[0]!.children.map(n => n.attributes.find(a => a.name === "LAYERTHICKNESS")?.value)).toEqual(c.thicknesses);
  expect(sets[0]!.children.map(n => n.attributes.find(a => a.name === "LAYERTHICKNESS")?.unit)).toEqual([c.unit, c.unit, c.unit]);
  expect(sets[0]!.children[1]!.children[0]!.className).toBe("UNSET");
});
test("column profile usage retains its profile and material", async () => {
  const c = cases.column, result = await inspectMaterials(await fixture(c.fixture), BigInt(c.product), {});
  expect(result.assignments.map(a => String(a.relationId))).toEqual(c.relations);
  const usage = result.assignments[0]!.material, set = usage.children[0]!, member = set.children[0]!;
  expect(usage.attributes.find(a => a.name === "CARDINALPOINT")?.value).toBe(c.cardinalPoint);
  expect([set.id, member.id, ...member.children.map(n => n.id)].map(String)).toEqual([c.set, c.member, c.material, c.profile]);
});
test("cancelled inspection stops before scanning", async () => {
  const snapshot = await fixture(cases.wall.fixture), controller = new AbortController(); controller.abort();
  await expect(inspectMaterials(snapshot, 303n, { signal: controller.signal })).rejects.toThrow();
});
test("type-only constituents retain order, optional fraction and source identity", async () => {
  const source = await readFile(new URL("./material-constituents.ifc", import.meta.url), "utf8");
  const snapshot = await parseIfc4x3Step(source), result = await inspectMaterials(snapshot, 7n, {});
  expect(result.diagnostics).toEqual([]);
  expect(result.assignments.map(a => [a.scope, a.relationId, a.typeId, a.typeRelationId])).toEqual([["type", 9n, 6n, 8n]]);
  const children = result.assignments[0]!.material.children;
  expect(children.map(child => child.id)).toEqual([3n, 4n]);
  expect(children.map(child => child.attributes.find(a => a.name === "FRACTION")?.value)).toEqual(["0.25", undefined]);
  expect(children.map(child => child.children[0]?.id)).toEqual([1n, 2n]);
  const missing = { ...snapshot, entities: snapshot.entities.filter(entity => entity.id !== 2n) };
  expect((await inspectMaterials(missing, 7n, {})).diagnostics.some(d => d.includes("#2"))).toBe(true);
  const duplicate = await parseIfc4x3Step(source.replace("ENDSEC;\nEND-ISO", "#10=IFCRELASSOCIATESMATERIAL('1BYoVhjtLADPUZYzipA826',$,$,$,(#6),#5);\nENDSEC;\nEND-ISO"));
  expect((await inspectMaterials(duplicate, 7n, {})).diagnostics.some(d => d.includes("multiple material"))).toBe(true);
});
