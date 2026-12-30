import { expect, test } from "bun:test";
import Ajv from "ajv";
import { readFile, writeFile } from "node:fs/promises";
import cases from "./ifc-window-fill-cases.json";
import schema from "./ifc-window-fill.schema.json";
const root = `${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const { parseIfc4x3Step, writeIfc4x3Step } = await import(`${root}/🚪️io/step.ts`);
const { extractIfc4x3Triangles } = await import(`${root}/🚪️io/geometry.ts`);
const { applyIfcDiff, inverseIfcDiff } = await import(`${root}/🧬️schema/🔺️diff/🟦️.ts`);
const { drainIfcIoSteps } = await import(`${root}/🚪️io/control.ts`);
const { validateIfc4x3Express } = await import(`${root}/🧬️schema/⚖️validation/population.ts`);
const author = await import(`${root}/🧬️schema/🏗️authoring/wall.ts`);
const input = { hostId: BigInt(cases.hostId), openingId: BigInt(cases.openingId), windowGuid: cases.windowGuid, relationGuid: cases.relationGuid, name: cases.name, thickness: cases.thickness };
test("window is a reversible, transparent panel in the existing opening", async () => {
  expect(new Ajv().compile(schema)(cases)).toBe(true);
  const before = await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8"));
  const diff = drainIfcIoSteps(author.insertIfc4x3WindowFillingSteps(before, input)), after = applyIfcDiff(before, diff);
  expect(after.entities.filter((e: {name:string}) => e.name === "IFCWINDOW")).toHaveLength(1);
  expect(await writeIfc4x3Step(applyIfcDiff(after, inverseIfcDiff(before, diff)))).toBe(await writeIfc4x3Step(before));
  const mesh = await extractIfc4x3Triangles(after);
  expect(mesh.artifact?.some((part: {productId?:bigint;rgba?:number[]}) => part.productId === 49n && !!part.rgba && part.rgba.every((value, index) => Math.abs(value - cases.rgba[index]!) < 1e-12))).toBe(true);
  expect((await validateIfc4x3Express(after)).valid).toBe(true);
  await writeFile(new URL("./🗑️generated/ifc-window-filled.ifc", import.meta.url), await writeIfc4x3Step(after));
});
test("window thickness uses the declared millimetre unit", async () => {
  let text = await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8");
  for (const [a,b] of [[".LENGTHUNIT.,$,.METRE.",".LENGTHUNIT.,.MILLI.,.METRE."],["#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);","#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4000.,200.);"],["#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);","#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3000.);"],["#26=IFCCARTESIANPOINT((0.,0.,1.));","#26=IFCCARTESIANPOINT((0.,0.,1000.));"],["#29=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,1.,0.4);","#29=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,1000.,400.);"],["#30=IFCEXTRUDEDAREASOLID(#29,#2,#3,1.);","#30=IFCEXTRUDEDAREASOLID(#29,#2,#3,1000.);"]]) { expect(text).toContain(a); text = text.replace(a,b); }
  const before = await parseIfc4x3Step(text), result = await writeIfc4x3Step(applyIfcDiff(before, drainIfcIoSteps(author.insertIfc4x3WindowFillingSteps(before, input))));
  expect(result).toContain("#40=IFCRECTANGLEPROFILEDEF(.AREA.,$,#39,1000.,30.);");
});
test("unsafe window requests and filled or uncontained openings refuse", async () => {
  const before = await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8"));
  for (const bad of [{...input, thickness:0}, {...input, thickness:1}, {...input, name:" "}, {...input, openingId:999n}, {...input, windowGuid:"invalid"}]) expect(() => drainIfcIoSteps(author.insertIfc4x3WindowFillingSteps(before, bad))).toThrow();
  const without = { ...before, entities: before.entities.filter((e: {id:bigint}) => e.id !== 25n) };
  expect(() => drainIfcIoSteps(author.insertIfc4x3WindowFillingSteps(without, input))).toThrow();
  const after = applyIfcDiff(before, drainIfcIoSteps(author.insertIfc4x3WindowFillingSteps(before, input)));
  expect(() => drainIfcIoSteps(author.insertIfc4x3WindowFillingSteps(after, { ...input, windowGuid:"0YYYYYYYYYYYYYYYYYYYYY", relationGuid:"0ZZZZZZZZZZZZZZZZZZZZZ" }))).toThrow();
  const iterator = author.insertIfc4x3WindowFillingSteps(before, input); expect(iterator.next().done).toBe(false); iterator.return(undefined);
});
