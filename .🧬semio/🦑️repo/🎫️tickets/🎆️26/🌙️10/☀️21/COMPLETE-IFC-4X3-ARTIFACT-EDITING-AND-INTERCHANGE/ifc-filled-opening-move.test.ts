import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFile,writeFile} from "node:fs/promises";
import vectors from "./ifc-filled-opening-move-cases.json";
import schema from "./ifc-filled-opening-move.schema.json";
const root=`${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const {parseIfc4x3Step,writeIfc4x3Step}=await import(`${root}/🚪️io/step.ts`), {drainIfcIoSteps}=await import(`${root}/🚪️io/control.ts`), {applyIfcDiff,inverseIfcDiff}=await import(`${root}/🧬️schema/🔺️diff/🟦️.ts`), author=await import(`${root}/🧬️schema/🏗️authoring/wall.ts`);
const {extractIfc4x3Triangles}=await import(`${root}/🚪️io/geometry.ts`);
test("one inspection and reversible movement preserve the filling",async()=>{
 expect(new Ajv().compile(schema)(vectors)).toBe(true);
 const empty=await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc",import.meta.url),"utf8"));
 expect(drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(empty,{openingId:33n})).filling).toBeUndefined();
 expect(drainIfcIoSteps(author.inspectIfc4x3WallOpeningSteps(empty,{openingId:33n}))).toBeDefined();
 for(const [kind,id,relation] of [["door",45n,46n],["window",49n,50n]] as const){
  const before=await parseIfc4x3Step(await readFile(new URL(`./🗑️generated/ifc-${kind}-filled.ifc`,import.meta.url),"utf8"));
  const inspect=drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(before,{hostId:21n,openingId:33n}));
  expect(inspect.filling).toEqual({id,relationId:relation,kind});
  const diff=drainIfcIoSteps(author.moveIfc4x3FilledWallOpeningSteps(before,{hostId:21n,openingId:33n,fillingId:id,relationId:relation,position:vectors.to}));
  expect(diff.entities.modified.map((x:{id:bigint})=>x.id)).toEqual([26n]);
  const after=applyIfcDiff(before,diff); expect(await writeIfc4x3Step(applyIfcDiff(after,inverseIfcDiff(before,diff)))).toBe(await writeIfc4x3Step(before));
  expect(await writeIfc4x3Step(after)).toBe((await writeIfc4x3Step(before)).replace("#26=IFCCARTESIANPOINT((0.,0.,1.));","#26=IFCCARTESIANPOINT((0.5,0.,1.));"));
  const first=(await extractIfc4x3Triangles(before)).artifact.find((x:{productId:bigint})=>x.productId===id), moved=(await extractIfc4x3Triangles(after)).artifact.find((x:{productId:bigint})=>x.productId===id);
  expect(moved.positions[0][0]-first.positions[0][0]).toBeCloseTo(0.5,10);
  await writeFile(new URL(`./🗑️generated/ifc-${kind}-moved.ifc`,import.meta.url),await writeIfc4x3Step(after));
 }
});
test("unsafe identities, shared placement, dimensions and overlapping moves refuse",async()=>{
 const before=await parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-door-filled.ifc",import.meta.url),"utf8"));
 const input={hostId:21n,openingId:33n,fillingId:45n,relationId:46n,position:vectors.to};
 expect(()=>drainIfcIoSteps(author.moveIfc4x3FilledWallOpeningSteps(before,{...input,relationId:999n}))).toThrow();
 expect(()=>drainIfcIoSteps(author.moveIfc4x3FilledWallOpeningSteps(before,{...input,position:{x:10,y:0,z:1}}))).toThrow();
 const shared=structuredClone(before);shared.entities.push({id:999n,name:"IFCLOCALPLACEMENT",complex:[],args:[{kind:"unset"},{kind:"reference",value:36n}]});
 expect(drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(shared,{openingId:33n}))).toBeUndefined();
 const invalid=structuredClone(before);invalid.entities.find((e:{id:bigint})=>e.id===40n).args[3]={kind:"unset"};
 expect(drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(invalid,{openingId:33n}))).toBeUndefined();
 const duplicate=structuredClone(before), extra=structuredClone(duplicate.entities.find((e:{id:bigint})=>e.id===46n));extra.id=999n;duplicate.entities.push(extra);
 expect(drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(duplicate,{openingId:33n}))).toBeUndefined();
 const oversized=structuredClone(before);oversized.entities.find((e:{id:bigint})=>e.id===45n).args[9]=oversized.entities.find((e:{id:bigint})=>e.id===17n).args[3];
 expect(drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(oversized,{openingId:33n}))).toBeUndefined();
 const window=await parseIfc4x3Step(await readFile(new URL("./🗑️generated/ifc-window-filled.ifc",import.meta.url),"utf8"));
 const foreignStyle=structuredClone(window.entities.find((e:{id:bigint})=>e.id===46n));foreignStyle.id=999n;foreignStyle.args[0]={kind:"reference",value:30n};window.entities.push(foreignStyle);
 expect(drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(window,{openingId:33n}))).toBeUndefined();
});
test("millimetre project and rotated elevated storey move the window physically",async()=>{
 let source=await readFile(new URL("./🗑️generated/ifc-window-filled.ifc",import.meta.url),"utf8");
 for(const [a,b] of [
  [".LENGTHUNIT.,$,.METRE.",".LENGTHUNIT.,.MILLI.,.METRE."],
  ["#10=IFCLOCALPLACEMENT(#9,#2);","#10=IFCLOCALPLACEMENT(#9,#53);"],
  ["#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4.,0.2);","#17=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,4000.,200.);"],
  ["#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3.);","#18=IFCEXTRUDEDAREASOLID(#17,#2,#3,3000.);"],
  ["#26=IFCCARTESIANPOINT((0.,0.,1.));","#26=IFCCARTESIANPOINT((0.,0.,1000.));"],
  ["#29=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,1.,0.4);","#29=IFCRECTANGLEPROFILEDEF(.AREA.,$,#16,1000.,400.);"],
  ["#30=IFCEXTRUDEDAREASOLID(#29,#2,#3,1.);","#30=IFCEXTRUDEDAREASOLID(#29,#2,#3,1000.);"],
  ["#40=IFCRECTANGLEPROFILEDEF(.AREA.,$,#39,1.,0.03);","#40=IFCRECTANGLEPROFILEDEF(.AREA.,$,#39,1000.,30.);"],
  ["#42=IFCEXTRUDEDAREASOLID(#40,$,#41,1.);","#42=IFCEXTRUDEDAREASOLID(#40,$,#41,1000.);"],
  ["#49=IFCWINDOW('0WWWWWWWWWWWWWWWWWWWWW',$,'Glazed panel',$,$,#37,#48,$,1.,1.,.WINDOW.,.NOTDEFINED.,$);","#49=IFCWINDOW('0WWWWWWWWWWWWWWWWWWWWW',$,'Glazed panel',$,$,#37,#48,$,1000.,1000.,.WINDOW.,.NOTDEFINED.,$);"],
  ["ENDSEC;\nEND-ISO", "#51=IFCCARTESIANPOINT((10000.,20000.,5000.));\n#52=IFCDIRECTION((0.,1.,0.));\n#53=IFCAXIS2PLACEMENT3D(#51,#3,#52);\nENDSEC;\nEND-ISO"]
 ]) {expect(source).toContain(a);source=source.replace(a,b);}
 const before=await parseIfc4x3Step(source), old=await writeIfc4x3Step(before), inspection=drainIfcIoSteps(author.inspectIfc4x3MovableOpeningSteps(before,{hostId:21n,openingId:33n}));
 expect(inspection.position).toEqual(vectors.from);expect(inspection.filling).toEqual({id:49n,relationId:50n,kind:"window"});
 const input={hostId:21n,openingId:33n,fillingId:49n,relationId:50n,position:vectors.to},diff=drainIfcIoSteps(author.moveIfc4x3FilledWallOpeningSteps(before,input));
 expect(diff.entities.modified.map((x:{id:bigint})=>x.id)).toEqual([26n]);
 const after=applyIfcDiff(before,diff),output=await writeIfc4x3Step(after);
 expect(output).toBe(old.replace("#26=IFCCARTESIANPOINT((0.,0.,1000.));","#26=IFCCARTESIANPOINT((500.,0.,1000.));"));
 expect(await writeIfc4x3Step(applyIfcDiff(after,inverseIfcDiff(before,diff)))).toBe(old);
 const a=(await extractIfc4x3Triangles(before)).artifact.find((x:{productId:bigint})=>x.productId===49n),b=(await extractIfc4x3Triangles(after)).artifact.find((x:{productId:bigint})=>x.productId===49n);
 expect(b.positions[0][0]-a.positions[0][0]).toBeCloseTo(0,10);expect(b.positions[0][1]-a.positions[0][1]).toBeCloseTo(0.5,10);expect(b.positions[0][2]-a.positions[0][2]).toBeCloseTo(0,10);
 await writeFile(new URL("./🗑️generated/ifc-window-mm-before.ifc",import.meta.url),old);await writeFile(new URL("./🗑️generated/ifc-window-mm-after.ifc",import.meta.url),output);
});
