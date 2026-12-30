/** 🧪 Validate disk ownership, bounds and one reversible radius mutation. */
import { expect, test } from "bun:test";
import { resolve } from "node:path";
import Ajv from "ajv";
import { Box3, Vector3 } from "three";
import cases from "./ifc-disk-radius-cases.json";
import schema from "./ifc-disk-radius.schema.json";
import { diskRadiusFixture } from "./ifc-disk-radius-fixture.ts";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step } = await import(resolve(root, "🚪️io/step.ts")), { IfcEditHistory } = await import(resolve(root, "🧬️schema/🧬️mutations/🟦️.ts")), { extractIfc4x3Triangles } = await import(resolve(root, "🚪️io/geometry.ts")), { inspectDiskRadius, diskRadiusDiff } = await import(resolve(root, "🧪️prototype/disk-radius-edit.ts"));
test("private solid and hollow radius alter one slot and refresh native bounds", async () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  for (const c of cases) {
    const snapshot = await parseIfc4x3Step(diskRadiusFixture(c.hollow)), proof = await inspectDiskRadius(snapshot, 1000n, 1021n);
    expect(proof).toMatchObject({ radius: c.radius, inner: c.inner, index: 1 });
    const history = await IfcEditHistory.create(snapshot, "persistedLocal"), before = await extractIfc4x3Triangles(snapshot);
    const box = (positions: number[][]) => new Box3().setFromPoints(positions.map(v => new Vector3(...v as [number, number, number])));
    const old = box(before.artifact[0].positions), diff = diskRadiusDiff(proof, c.next);
    expect(diff.entities.modified).toHaveLength(1); await history.executeAsync({ mutation: "applyDiff", diff }, history.revision);
    const next = await extractIfc4x3Triangles(await history.readSnapshot()), grown = box(next.artifact[0].positions);
    expect(grown.min.x).toBeLessThan(old.min.x); expect(grown.max.x).toBeGreaterThan(old.max.x);
    await history.undoAsync(history.revision); expect(box((await extractIfc4x3Triangles(await history.readSnapshot())).artifact[0].positions).equals(old)).toBe(true);
    await history.redoAsync(history.revision); expect(box((await extractIfc4x3Triangles(await history.readSnapshot())).artifact[0].positions).equals(grown)).toBe(true);
    for (const v of [0, -1, NaN, Infinity, ...(c.hollow ? [250] : [])]) expect(() => diskRadiusDiff(proof, v)).toThrow();
    expect(diskRadiusDiff(proof, c.radius).entities.modified).toEqual([]);
  }
});
test("trimmed, mapped, shared, bent and invalid hollow sources are refused", async () => {
  const source = diskRadiusFixture(true), end = "ENDSEC;\nEND-ISO-10303-21;";
  const variations = [source.replace("250.,$,$)", "250.,0.,$)"), source.replace("250.,$,$)", "500.,$,$)"), source.replace("#4012=IFCPOLYLINE((#4010,#4011));", "#4012=IFCPOLYLINE((#4010,#4011,#4010));"), source.replace(end, "#999999=IFCREPRESENTATIONMAP(#1010,#1020);\n" + end)];
  for (const text of variations) expect(await inspectDiskRadius(await parseIfc4x3Step(text), 1000n, 1021n)).toBeUndefined();
  const signal = new AbortController(); signal.abort(); await expect(inspectDiskRadius(await parseIfc4x3Step(source), 1000n, 1021n, { signal: signal.signal })).rejects.toThrow();
});
test("integer radius token remains a separate refused owner case", async () => {
  const text=diskRadiusFixture(false).replace("IFCSWEPTDISKSOLID(#4012,500.,$,$,$)","IFCSWEPTDISKSOLID(#4012,500,$,$,$)"),snapshot=await parseIfc4x3Step(text);
  expect(snapshot.entities.find((e:any)=>e.id===1021n).args[1].kind).toBe("integer");
  const result=await extractIfc4x3Triangles(snapshot);
  expect(result.artifact?.length??0).toBe(0);
  expect(result.diagnostics.length).toBeGreaterThan(0);
  expect(await inspectDiskRadius(snapshot,1000n,1021n)).toBeUndefined();
});
