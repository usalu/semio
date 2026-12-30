/** ⚖️ Prove private IFC4 mass owner, units and exact transaction history. */
import { expect, test } from "bun:test";
import { resolve } from "node:path";
import cases from "./ifc4-mass-cases.json";
import schema from "./ifc4-mass-cases.schema.json";
import Ajv from "ajv";
import { massFixture } from "./ifc4-mass-fixture.ts";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"), dir = resolve(root, "🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io");
const { Ifc4NameOwner } = await import(resolve(dir, "name-owner.ts"));
const { exportEarlierIfcSource } = await import(resolve(root, "🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts"));
const target = { product: 512n, relation: 1201n, set: 1200n, property: 1197n };
const control = { signal: new AbortController().signal, yieldControl: async () => {}, progress: () => {} };
test("synthetic private mass validates units and preserves source through atomic history", async () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const c of cases) {
    const source = await massFixture(c.id), { owner } = Ifc4NameOwner.openSource(source), revision = owner.revision;
    const request = { ...target, value: { kind: "mass", value: "4.5" } };
    if (!c.accept) { await expect(owner.setPrivateScalar(revision, request, control), c.id).rejects.toThrow(); expect(owner.revision).toBe(revision); continue; }
    const row = (await owner.readProperties(revision, 512n, "q", () => {})).rows.find((x: any) => x.property === 1197n);
    expect(row.value.unit).toEqual({ kind: "resolved", id: 999994n, via: "project", dimension: "mass", scale10: c.scale10 });
    const save = async (change: any) => await (await exportEarlierIfcSource(new Blob([source]), source, new Map(), undefined, {}, new Map(), new Map([[change.id, { slot: change.slot, value: change.value }]]))).text();
    const change = await owner.setPrivateScalar(revision, request, control), edited = await save(change);
    expect(edited).toBe(source.replace("IFCMASSMEASURE(3.)", "IFCMASSMEASURE(45.E-1)"));
    expect(await save(await owner.undoControlled(owner.revision, control))).toBe(source);
    expect(await save(await owner.redoControlled(owner.revision, control))).toBe(edited);
  }
});
test("mass proof cancels, fences stale revisions and preserves exact decimal history", async () => {
  const source = await massFixture("kilogram"), { owner } = Ifc4NameOwner.openSource(source), initial = owner.revision;
  const edit = (value: string) => ({ ...target, value: { kind: "mass", value } });
  const unchanged = await owner.setPrivateScalar(initial, edit("3.00"), control);
  expect(unchanged.unchanged).toBe(true); expect(owner.revision).toBe(initial);
  const signal = new AbortController(); signal.abort();
  await expect(owner.setPrivateScalar(initial, edit("4.5"), { ...control, signal: signal.signal })).rejects.toThrow();
  expect(owner.revision).toBe(initial);
  const active = new AbortController(); let yields = 0;
  await expect(owner.setPrivateScalar(initial, edit("4.5"), { ...control, signal: active.signal, yieldControl: async () => { yields++; active.abort(); } })).rejects.toThrow();
  expect(yields).toBeGreaterThan(0); expect(owner.revision).toBe(initial);
  for (const invalid of ["1.E-400", "NaN", "1"]) { await expect(owner.setPrivateScalar(initial, edit(invalid), control)).rejects.toThrow(); expect(owner.revision).toBe(initial); }
  await owner.setPrivateScalar(initial, edit("3.0000000000000001"), control);
  expect(owner.revision).not.toBe(initial);
  await expect(owner.setPrivateScalar(initial, edit("4.5"), control)).rejects.toThrow();
  await owner.undoControlled(owner.revision, control); expect(owner.canRedo).toBe(true);
  await owner.setPrivateScalar(owner.revision, edit("-0."), control);
  const value = owner.snapshot().entities.find((e: any) => e.id === 1197n).args[2].value.items[0].value;
  expect(value.bits).toBe(0x8000000000000000n);
});
