/** 🏗️ Builds wall-storey fixtures for rectangular beam and column section workflows. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import beamCases from "./ifc-beam-section-cases.json";
import columnCases from "./ifc-column-section.json";
import materialCases from "./ifc-column-material.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step,writeIfc4x3Step } = await import(root+"/🚪️io/step.ts");
const { runIfcIoSteps } = await import(root+"/🚪️io/control.ts");
const { insertIfc4x3WallSteps } = await import(root+"/🧬️schema/🏗️authoring/wall.ts");
const { IfcEditHistory } = await import(root+"/🧬️schema/🧬️mutations/🟦️.ts");

export async function makeIfcSectionFixture(kind: "beam" | "column", variant: "plain" | "yaw" | "material" = "plain") {
  let text = await readFile(resolve(import.meta.dirname,"ifc-prism-rotated-storey.ifc"),"utf8");
  if (variant !== "plain") {
    const axis = "#27=IFCDIRECTION((0.,1.,0.));";
    assert.equal(text.split(axis).length,2);
    text = text.replace(axis,"#27=IFCDIRECTION((0.8660254037844386,0.5,0.));");
  }
  const history = await IfcEditHistory.create(await parseIfc4x3Step(text));
  const beam = beamCases.before, column = columnCases.before;
  const dimensions = kind === "beam" ? {length:beam.length,thickness:beam.width,height:beam.height} :
    {length:column.width,thickness:column.depth,height:column.height};
  const identities = kind === "beam" ? beamCases.guids.map(row=>({guid:row.beam,containmentGuid:row.containment})) :
    columnCases.guids.map((guid,index)=>({guid,containmentGuid:columnCases.containments[index]!}));
  for (const [index,identity] of identities.entries()) {
    const diff = await runIfcIoSteps(insertIfc4x3WallSteps(history.snapshot,{
      ...dimensions,...identity,kind,name:"Beam "+(index+1),position:{x:index===0?1:7,y:2},
    }),{},"section-fixture");
    await history.executeAsync({mutation:"applyDiff",diff},index);
  }
  if (variant === "material") {
    const {createMaterialAssignmentDiff} = await import(root+"/🧪️prototype/material-authoring.ts");
    const product = history.snapshot.entities.find(entity=>entity.name==="IFCCOLUMN"&&entity.args[0]?.kind==="string"&&entity.args[0].value===columnCases.guids[0]);
    assert.ok(product);
    const diff = await createMaterialAssignmentDiff(history.snapshot,{
      product:product.id,guid:materialCases.relationGuid,material:{kind:"new",name:materialCases.materialName},
    },{});
    await history.executeAsync({mutation:"applyDiff",diff},history.revision);
  }
  return history.snapshot;
}

export async function makeIfcSectionFixtureBytes(kind: "beam" | "column", variant: "plain" | "yaw" | "material" = "plain") {
  return Buffer.from(await writeIfc4x3Step(await makeIfcSectionFixture(kind,variant)));
}
