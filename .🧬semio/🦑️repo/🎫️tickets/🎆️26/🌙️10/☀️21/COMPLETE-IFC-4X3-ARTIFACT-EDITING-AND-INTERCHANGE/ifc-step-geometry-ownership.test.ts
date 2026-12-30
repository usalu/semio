/** 🛂 Compares owning raw STEP import to the existing external-snapshot boundary. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv/dist/2020.js";
import schema from "./ifc-step-geometry-ownership.schema.json";
import witness from "./ifc-step-geometry-ownership.json";

const validate = new Ajv().compile(schema);
test("private STEP geometry contract vectors match the neutral schema",()=>expect(validate(witness)).toBe(true));

const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const library=async(file:string)=>import(pathToFileURL(resolve(root,"🚪️io",file)).href);
const step=await library("step.ts"),geometry=await library("geometry.ts");
const input=async(row:(typeof witness.fixtures)[number])=>{
  const bytes=await readFile(resolve(root,"🧪️fixtures",row.path));
  expect(createHash("sha256").update(bytes).digest("hex")).toBe(row.sha256);
  return bytes.toString("utf8");
};

test.each(witness.fixtures)("private STEP mesh import preserves snapshot and geometry for $name",async row=>{
  const source=await input(row);
  expect(typeof geometry.readIfc4x3StepGeometry).toBe("function");
  const baseline=await step.parseIfc4x3Step(source);
  const oldPhases=new Set<string>(),newPhases=new Set<string>();
  const geometryBaseline=await geometry.extractIfc4x3Triangles(baseline,{progress:({phase}:{phase:string})=>oldPhases.add(phase)});
  const entered=await geometry.readIfc4x3StepGeometry(source,{progress:({phase}:{phase:string})=>newPhases.add(phase)});
  expect(entered.snapshot).toEqual(baseline);
  expect(entered.geometry).toEqual(geometryBaseline);
  expect([...newPhases]).toEqual(expect.arrayContaining(witness.sourceMustRetain));
  for(const phase of witness.sourceMustSkip){expect(oldPhases.has(phase)).toBe(true);expect(newPhases.has(phase)).toBe(false)}
},45000);

test.each(witness.cancelPhases)("private STEP mesh import cancels at %s before publishing",async phase=>{
  expect(typeof geometry.readIfc4x3StepGeometry).toBe("function");
  const source=await input(witness.fixtures[0]!);
  const controller=new AbortController();
  const outcome=geometry.readIfc4x3StepGeometry(source,{signal:controller.signal,progress:(entry:{phase:string})=>{if(entry.phase===phase)controller.abort()}});
  await expect(outcome).rejects.toMatchObject({code:"io.cancelled"});
});

test("private STEP mesh import preserves exact observer failure, limits and independent calls",async()=>{
  expect(typeof geometry.readIfc4x3StepGeometry).toBe("function");
  const source=await input(witness.fixtures[0]!);
  await expect(geometry.readIfc4x3StepGeometry(new String(source))).rejects.toMatchObject({code:"step.input"});
  const original=new step.IfcStepError("io.cancelled","observer identity");
  const abort=geometry.readIfc4x3StepGeometry(source,{progress:({phase}:{phase:string})=>{if(phase==="native-shape")throw original}});
  await expect(abort).rejects.toBe(original);
  const thrown=await geometry.readIfc4x3StepGeometry(source,{progress:({phase}:{phase:string})=>{if(phase==="index-entities")throw undefined}}).then(()=>false,(error:unknown)=>error===undefined);
  expect(thrown).toBe(true);
  await expect(geometry.readIfc4x3StepGeometry(source,{maxEntities:1})).rejects.toMatchObject({code:"step.entityLimit"});
  const first=await geometry.readIfc4x3StepGeometry(source),second=await geometry.readIfc4x3StepGeometry(source);
  first.snapshot.entities[0].name="IFCUNRELATED";
  expect(second.snapshot.entities[0].name).not.toBe("IFCUNRELATED");
},10000);
