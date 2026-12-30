import { describe, expect, test } from "bun:test";
import Ajv from "ajv/dist/2020";
import { resolve } from "node:path";
import vectors from "./ifc-earlier-private-label-cases.json";
import schema from "./ifc-earlier-private-label.schema.json";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
import { provePrivateLabel, validateLabelPayload } from "./ifc-earlier-private-label-core.ts";

const standards = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards");
const specs = {
 IFC4: { dir: "4️⃣4/🪆️subsets/✳️any", prefix: "ifc4", reader: "Ifc4GeometryGraph" },
 IFC2X3: { dir: "🔖️2x3/🪆️subsets/🧱️base", prefix: "ifc2x3", reader: "Ifc2x3GeometryGraph" },
} as const;
test("neutral contract is closed", () => expect(new Ajv({ strict: true }).compile(schema)(vectors)).toBe(true));
test("Ajv independently checks the typed command envelope", () => {
 const validator = new Ajv({ strict: true }).compile(schema.$defs.transaction);
 const command = { kind: "setPrivateLabel", edition: "IFC4", revision: "owner:1", product: "30", set: "9002", relation: "9003", property: "9001", value: "Täg 42" };
 expect(validator(command)).toBe(true); expect(validator({ ...command, extra: true })).toBe(false); expect(validator({ ...command, value: null })).toBe(false); expect(validator({ ...command, property: "0" })).toBe(false);
 expect(validator({ ...command, value: "x".repeat(256) })).toBe(false); expect(validator({ ...command, edition: "IFC2X3", value: "x".repeat(256) })).toBe(true);
});
test("payload refuses invalid unicode, excess and unknown keys", () => {
 for (const payload of [null, { value: "a\ud800" }, { value: "x".repeat(32768) }, { value: "ok", extra: true }, { get value() { throw Error("getter"); } }]) expect(() => validateLabelPayload(payload)).toThrow();
 expect(() => validateLabelPayload({ value: "x".repeat(256) }, "IFC4")).toThrow(); expect(validateLabelPayload({ value: "x".repeat(256) }, "IFC2X3")).toHaveLength(256);
 expect(validateLabelPayload({ value: "" })).toBe("");
 expect(validateLabelPayload({ value: "Täg 42" })).toBe("Täg 42");
});
for (const fixture of vectors.fixtures) describe(fixture.edition, () => {
 test("catalog, private ownership and all conservative refusals", async () => {
  const spec = specs[fixture.edition as keyof typeof specs];
  const io = await import(resolve(standards, spec.dir, "🚪️io/🟦️.ts"));
  const reader = await import(resolve(standards, spec.dir, "🧬️schema/📐️geometry/📖️reader/🟦️.ts"));
  const catalog = await import(resolve(standards, spec.dir, "🧬️schema/📚️catalog/🟦️.ts"));
  for (const row of vectors.cases) {
   const source = await makeFixture(fixture.edition as "IFC4" | "IFC2X3", row.id);
   const snapshot = fixture.edition === "IFC4" ? io.decodeIfc4(source) : io.decodeIfc2x3(source);
   const before = structuredClone(snapshot);
   let graph: any = Object.assign(new reader[spec.reader](fixture.edition === "IFC4" ? snapshot : snapshot.document), { header: () => fixture.edition === "IFC4" ? snapshot.header : snapshot.document.header });
   if (row.id === "duplicate-id") { const original = graph; graph = new Proxy(original, { get(target, key) { if (key === "length") return target.length + 1; if (key === "entity") return (i: number) => i === target.length ? target.entity(0) : target.entity(i); return Reflect.get(target, key, target); } }); }
   if (row.id === "complex") { const original = graph; graph = new Proxy(original, { get(target, key) { if (key === "entity") return (i: number) => { const entity = target.entity(i); return entity?.id === 9001n ? { ...entity, constituentCount: 2 } : entity; }; return Reflect.get(target, key, target); } }); }
   const control = new AbortController(); if (row.id === "cancelled") control.abort();
   const request = { product: BigInt(fixture.product), set: 9002n, relation: 9003n, property: 9001n, revision: "r1" };
   const run = () => provePrivateLabel(graph, { attributes: catalog[spec.prefix + "AttributeDeclarations"], subtype: catalog[spec.prefix + "IsSubtype"], selectAccepts: catalog[spec.prefix + "SelectAccepts"], resolveType: catalog[spec.prefix + "ResolveType"] }, request, () => row.id === "stale" ? "r2" : "r1", control.signal, async () => {});
   if (row.expected === "accept") expect((await run()).value).toBe("Reference A"); else await expect(run()).rejects.toThrow();
   if (row.id === "private") {
    const schema = { attributes: catalog[spec.prefix + "AttributeDeclarations"], subtype: catalog[spec.prefix + "IsSubtype"], selectAccepts: catalog[spec.prefix + "SelectAccepts"], resolveType: catalog[spec.prefix + "ResolveType"] };
    await expect(provePrivateLabel(graph, { ...schema, selectAccepts: () => false }, request, () => "r1", control.signal, async () => {})).rejects.toThrow();
    await expect(provePrivateLabel(graph, { ...schema, resolveType: () => ({ kind: "named", name: "STRING", width: -1 }) }, request, () => "r1", control.signal, async () => {})).rejects.toThrow();
    const header = fixture.edition === "IFC4" ? snapshot.header : snapshot.document.header, old = header.fileName[0];
    header.fileName[0] = fixture.edition === "IFC4" ? { kind: "reference", value: 9001n } : { kind: "ref", value: 9001n };
    await expect(run()).rejects.toThrow(); header.fileName[0] = old;
   }
   expect(snapshot).toEqual(before);
  }
 });
 test("yield checkpoints refuse changed revision, source and cancellation without writes", async () => {
  const spec = specs[fixture.edition as keyof typeof specs];
  const io = await import(resolve(standards, spec.dir, "🚪️io/🟦️.ts"));
  const reader = await import(resolve(standards, spec.dir, "🧬️schema/📐️geometry/📖️reader/🟦️.ts"));
  const catalog = await import(resolve(standards, spec.dir, "🧬️schema/📚️catalog/🟦️.ts"));
  for (const change of ["revision", "source", "cancel"]) {
   let source = await makeFixture(fixture.edition as "IFC4" | "IFC2X3");
   const end = source.lastIndexOf("ENDSEC;"); source = source.slice(0, end) + Array.from({ length: 100 }, (_, i) => `#${10000 + i}=IFCPROPERTYSINGLEVALUE('f',$,IFCLABEL('v'),$);\n`).join("") + source.slice(end);
   const snapshot = fixture.edition === "IFC4" ? io.decodeIfc4(source) : io.decodeIfc2x3(source), before = structuredClone(snapshot);
   const actual = Object.assign(new reader[spec.reader](fixture.edition === "IFC4" ? snapshot : snapshot.document), { header: () => fixture.edition === "IFC4" ? snapshot.header : snapshot.document.header }), other = {}, controller = new AbortController();
   let changed = false, yields = 0;
   const graph = new Proxy(actual, { get(target, key) { if (key === "sourceIdentity") return () => changed && change === "source" ? other : target.sourceIdentity(); return Reflect.get(target, key, target); } });
   await expect(provePrivateLabel(graph, { attributes: catalog[spec.prefix + "AttributeDeclarations"], subtype: catalog[spec.prefix + "IsSubtype"], selectAccepts: catalog[spec.prefix + "SelectAccepts"], resolveType: catalog[spec.prefix + "ResolveType"] }, { product: BigInt(fixture.product), set: 9002n, relation: 9003n, property: 9001n, revision: "r1" }, () => changed && change === "revision" ? "r2" : "r1", controller.signal, async () => { yields++; changed = true; if (change === "cancel") controller.abort(); })).rejects.toThrow();
   expect(yields).toBe(1); expect(snapshot).toEqual(before);
  }
 });
});
