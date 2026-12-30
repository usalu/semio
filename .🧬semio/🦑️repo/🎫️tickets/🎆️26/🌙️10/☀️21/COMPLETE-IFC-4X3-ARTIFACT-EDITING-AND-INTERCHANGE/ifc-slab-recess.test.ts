import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import cases from "./ifc-slab-recess-cases.json";
import metric from "./ifc-slab-recess-mm-case.json";
import schema from "./ifc-slab-recess.schema.json";
import { applySlabRecess } from "./ifc-slab-recess-overlay.ts";
const ticket = dirname(fileURLToPath(import.meta.url)), generated = resolve(process.env.IFC_CAPTURE_DIR ?? resolve(ticket, "🗑️generated"), "ifc-slab-recess");
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
await mkdir(generated, { recursive: true });
let code = applySlabRecess(await readFile(resolve(ticket, "🗑️generated/ifc-slab-removal-draft-conflict-source/7.proposed"), "utf8"));
code = code.replace(/from "(\.{1,2}\/[^\"]+)"/g, (_, path) => `from "${pathToFileURL(resolve(root, "🧪️prototype", path)).href}"`);
await writeFile(resolve(generated, "candidate.ts"), code);
const { insertIfc4x3RectangularSlabCut: insert, insertIfc4x3RectangularSlabRecess: recess } = await import(pathToFileURL(resolve(generated, "candidate.ts")).href);
const { parseIfc4x3Step, writeIfc4x3Step, ifcNumber, ifcReal } = await import(root + "/🚪️io/step.ts");
const { IfcEditHistory } = await import(root + "/🧬️schema/🧬️mutations/🟦️.ts");
const { validateIfc4x3Express } = await import(root + "/🧬️schema/⚖️validation/population.ts");
const first = {hostId:21n, position:{x:-1,y:0}, length:1, width:1, openingGuid:"0JJJJJJJJJJJJJJJJJJJJJ", relationGuid:"0KKKKKKKKKKKKKKKKKKKKK"};
const command = { ...first, position:{x:1,y:0}, depth:0.1, openingGuid:"0LLLLLLLLLLLLLLLLLLLLL", relationGuid:"0MMMMMMMMMMMMMMMMMMMMM" };
async function slabSource() {
  let text = await readFile(resolve(ticket, "ifc-wall-opening-authored.ifc"), "utf8");
  text = text.replace("#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);", "#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,3.);").replace("#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);", "#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,0.2);").replace("#21=IFCWALL(", "#21=IFCSLAB(");
  const snapshot = await parseIfc4x3Step(text); snapshot.entities = snapshot.entities.filter((row:{id:bigint})=>row.id<=25n);
  return snapshot;
}
async function source() {
  const snapshot = await slabSource();
  const history = await IfcEditHistory.create(snapshot);
  await history.executeAsync({ mutation: "applyDiff", diff: await insert(snapshot, first) }, 0);
  return history.snapshot;
}
test("neutral recess vectors, native preservation and history", async()=>{
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  for (const row of cases) {
    const snapshot=await source(), before=structuredClone(snapshot), input={...command,position:{x:row.x,y:row.y},length:row.length,width:row.width,depth:row.depth};
    if (!row.accepted) { await expect(recess(snapshot,input),row.name).rejects.toThrow(); expect(snapshot).toEqual(before); continue; }
    const old=await writeIfc4x3Step(snapshot),diff=await recess(snapshot,input),history=await IfcEditHistory.create(snapshot);
    expect(snapshot).toEqual(before); expect(diff.entities.added).toHaveLength(12);
    await history.executeAsync({mutation:"applyDiff",diff},0); expect(history.snapshot.entities.slice(0,before.entities.length)).toEqual(before.entities);
    const validation=await validateIfc4x3Express(history.snapshot); expect([validation.complete,validation.valid,validation.diagnostics.length]).toEqual([true,true,0]);
    const after=await writeIfc4x3Step(history.snapshot); await writeFile(resolve(generated,"recess.ifc"),after);
    await history.undoAsync(1); expect(await writeIfc4x3Step(history.snapshot)).toBe(old); await history.redoAsync(2); expect(await writeIfc4x3Step(history.snapshot)).toBe(after);
    await expect(recess(history.snapshot,{...input,position:{x:0,y:1},length:0.2,width:0.2})).rejects.toThrow();
  }
});
test("cancellation and immutable command",async()=>{
  const snapshot=await source();
  const controller=new AbortController(); controller.abort(); await expect(recess(snapshot,command,{signal:controller.signal})).rejects.toThrow();
  const input={...command,position:{...command.position}},before=structuredClone(snapshot); let called=false;
  const diff=await recess(snapshot,input,{batchSize:1,progress:()=>{called=true; input.position.x=-1; input.depth=0.2;}});
  expect(called).toBe(true); expect(snapshot).toEqual(before); const point=diff.entities.added[0].entity; expect(ifcNumber(point.args[0].value[0])).toBe(1); expect(ifcNumber(point.args[0].value[2])).toBe(0.1);
});
test("foreign, shared and partial existing voids fail closed",async()=>{
  for(const kind of ["recess","partial","shared","duplicate","unsupported-kind","metadata"]){
    const snapshot=await source(), find=(id:bigint)=>snapshot.entities.find((e:{id:bigint})=>e.id===id);
    if(kind==="recess") find(36n).args[8]={kind:"enum",value:"RECESS"};
    if(kind==="partial") find(33n).args[3]={kind:"integer",value:0n};
    if(kind==="shared") snapshot.entities.push({id:50n,name:"IFCDIRECTION",complex:[],args:[{kind:"reference",value:31n}]});
    if(kind==="duplicate"){const relation=structuredClone(find(37n));relation.id=50n;snapshot.entities.push(relation);}
    if(kind==="unsupported-kind") find(36n).args[8]={kind:"enum",value:"USERDEFINED"};
    if(kind==="metadata") find(36n).args[2]={kind:"string",value:"foreign name"};
    const before=structuredClone(snapshot); await expect(recess(snapshot,command),kind).rejects.toThrow(); expect(snapshot).toEqual(before);
  }
});

test("recess dimensions use physical metres beneath a rotated millimetre storey", async () => {
  const snapshot = await slabSource();
  const entity = (id: bigint) => snapshot.entities.find((row: { id: bigint }) => row.id === id);
  entity(5n).args[2] = { kind: "enum", value: metric.units };
  entity(17n).args[3] = ifcReal(metric.dimensionsMm[0]);
  entity(17n).args[4] = ifcReal(metric.dimensionsMm[1]);
  entity(18n).args[3] = ifcReal(metric.dimensionsMm[2]);
  const ref = (id: bigint) => ({ kind: "reference", value: id });
  snapshot.entities.push(
    { id: 40n, name: "IFCCARTESIANPOINT", complex: [], args: [{ kind: "aggregate", value: metric.storeyPosition.map(ifcReal) }] },
    { id: 41n, name: "IFCDIRECTION", complex: [], args: [{ kind: "aggregate", value: metric.storeyXAxis.map(ifcReal) }] },
    { id: 42n, name: "IFCAXIS2PLACEMENT3D", complex: [], args: [ref(40n), ref(3n), ref(41n)] },
  );
  entity(10n).args[1] = ref(42n);
  const original = structuredClone(snapshot);
  const diff = await recess(snapshot, { ...command, hostId: BigInt(metric.host), position: metric.recessPositionM, depth: metric.recessDepthM });
  const point = diff.entities.added[0].entity.args[0].value;
  expect(point.map(ifcNumber)).toEqual([1000, 500, metric.nativeBottomMm]);
  const solid = diff.entities.added.find(({ entity }) => entity.name === "IFCEXTRUDEDAREASOLID").entity;
  expect(ifcNumber(solid.args[3])).toBe(metric.nativeCutterDepthMm);
  const history = await IfcEditHistory.create(snapshot);
  await history.executeAsync({ mutation: "applyDiff", diff }, 0);
  expect(history.snapshot.entities.slice(0, original.entities.length)).toEqual(original.entities);
  const validation = await validateIfc4x3Express(history.snapshot);
  expect([validation.complete, validation.valid, validation.diagnostics.length]).toEqual([true, true, 0]);
  await writeFile(resolve(generated, "recess-mm.ifc"), await writeIfc4x3Step(history.snapshot));
});
