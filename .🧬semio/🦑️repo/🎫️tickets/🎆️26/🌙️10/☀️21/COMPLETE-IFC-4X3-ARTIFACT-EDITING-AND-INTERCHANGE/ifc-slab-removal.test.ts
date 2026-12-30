import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFile, writeFile, mkdir } from "node:fs/promises";
import { resolve, dirname } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import cases from "./ifc-slab-removal-cases.json";
import schema from "./ifc-slab-removal-contract.schema.json";
import { applySlabMulticut } from "./ifc-slab-multicut-overlay.ts";
import { applySlabRemoval } from "./ifc-slab-removal-overlay.ts";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = resolve(ticket, "🗑️generated/ifc-slab-removal");
await mkdir(generated, { recursive: true });
let code = applySlabRemoval(applySlabMulticut(await readFile(resolve(ticket, "ifc-slab-rectangular-cut.ts"), "utf8"), await readFile(resolve(ticket, "ifc-slab-multicut-admission.txt"), "utf8")));
code = code.replace(/from "(\.{1,2}\/[^"]+)"/g, (_, path) => `from "${pathToFileURL(resolve(ticket, path)).href}"`);
const modulePath = resolve(generated, "candidate.ts");
await writeFile(modulePath, code);
const { insertIfc4x3RectangularSlabCut: insert, removeIfc4x3RectangularSlabCut: remove } = await import(pathToFileURL(modulePath).href);
const { parseIfc4x3Step, writeIfc4x3Step } = await import(root + "/🚪️io/step.ts");
const { IfcEditHistory } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts");
const { validateIfc4x3Express } = await import(root + "/🧬️schema/⚖️validation/population.ts");
const first = {hostId:21n, position:{x:-1,y:0}, length:1, width:1, openingGuid:"0JJJJJJJJJJJJJJJJJJJJJ", relationGuid:"0KKKKKKKKKKKKKKKKKKKKK"};
async function source() {
  let text = await readFile(resolve(ticket, "ifc-wall-opening-authored.ifc"), "utf8");
  text = text.replace("#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);", "#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,3.);").replace("#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);", "#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,0.2);").replace("#21=IFCWALL(", "#21=IFCSLAB(");
  const snapshot = await parseIfc4x3Step(text);
  snapshot.entities = snapshot.entities.filter((row: {id: bigint}) => row.id <= 25n);
  const history = await IfcEditHistory.create(snapshot);
  await history.executeAsync({mutation:"applyDiff", diff:await insert(snapshot, first)}, 0);
  await history.executeAsync({mutation:"applyDiff", diff:await insert(history.snapshot, {...first, position:{x:1,y:0}, openingGuid:"0LLLLLLLLLLLLLLLLLLLLL", relationGuid:"0MMMMMMMMMMMMMMMMMMMMM"})}, 1);
  return history.snapshot;
}
test("neutral removal vectors, exact independent rows and undo", async () => {
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  for (const row of cases) {
    const s = await source(), before = structuredClone(s), input = {hostId:21n, openingId:BigInt(row.remove)};
    if (!row.accepted) { await expect(remove(s, input), row.name).rejects.toThrow(); expect(s).toEqual(before); continue; }
    const old = await writeIfc4x3Step(s), diff = await remove(s, input), history = await IfcEditHistory.create(s);
    expect(s).toEqual(before); expect(diff.entities.removed).toHaveLength(12);
    await history.executeAsync({mutation:"applyDiff", diff}, 0);
    const deleted = new Set(diff.entities.removed.map((x: {id:bigint}) => x.id));
    expect(history.snapshot.entities).toEqual(before.entities.filter((x: {id:bigint}) => !deleted.has(x.id)));
    const result = await validateIfc4x3Express(history.snapshot);
    expect([result.complete, result.valid, result.diagnostics.length]).toEqual([true,true,0]);
    const after = await writeIfc4x3Step(history.snapshot);
    await writeFile(resolve(generated, `removed-${row.remove}.ifc`), after);
    await history.undoAsync(1); expect(await writeIfc4x3Step(history.snapshot)).toBe(old);
    await history.redoAsync(2); expect(await writeIfc4x3Step(history.snapshot)).toBe(after);
  }
});
test("foreign references, unsupported and shared chains, and cancellation fail closed", async () => {
  for (const kind of ["foreign", "header", "relation", "shared", "metadata", "recess", "partial", "wrong-host", "abort"]) {
    const s = await source(), find = (id:bigint) => s.entities.find((e:{id:bigint}) => e.id === id);
    if (kind === "foreign") s.entities.push({id:60n,name:"IFCGROUP",complex:[],args:[{kind:"reference",value:36n}]});
    if (kind === "header") s.header.fileName.push({kind:"reference",value:37n});
    if (kind === "relation") s.entities.push({id:60n,name:"IFCGROUP",complex:[],args:[{kind:"reference",value:37n}]});
    if (kind === "shared") s.entities.push({id:60n,name:"IFCDIRECTION",complex:[],args:[{kind:"reference",value:31n}]});
    if (kind === "metadata") find(36n).args[2] = {kind:"string",value:"foreign name"};
    if (kind === "recess") find(36n).args[8] = {kind:"enum",value:"RECESS"};
    if (kind === "partial") find(33n).args[3] = {kind:"integer",value:0n};
    const before = structuredClone(s), controller = new AbortController(); if (kind === "abort") controller.abort();
    await expect(remove(s, {hostId:kind === "wrong-host" ? 20n : 21n, openingId:36n}, {signal:controller.signal}),kind).rejects.toThrow();
    expect(s).toEqual(before);
  }
});

test("progress cannot retarget removal after admission", async () => {
  const s = await source(), other = s.entities.find((e:{id:bigint}) => e.id === 48n);
  other.args[2] = {kind:"string",value:"foreign name"};
  const input = {hostId:21n,openingId:36n};
  let called = false;
  const diff = await remove(s,input,{batchSize:1,progress:()=>{ called = true; input.openingId = 48n; }});
  expect(called).toBe(true);
  expect(diff.entities.removed.some((x:{id:bigint})=>x.id === 36n)).toBe(true);
  expect(diff.entities.removed.some((x:{id:bigint})=>x.id === 48n)).toBe(false);
  await expect(remove(s,{hostId:21n,openingId:48n})).rejects.toThrow("foreign");
});
