import { expect, test } from "bun:test";
import Ajv from "ajv";
import { toolEnvironmentV1 } from "../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️environment/🟦️.ts";
import { TOOL_REGISTRY_V1 } from "../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/📖️registry/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};
import { cargoToolInstallEnvironmentV1 } from "../🟦️.ts";

test("Cargo tool installation respects its grant and detaches foreign jobservers",()=>{
 const schema={type:"array",items:{type:"object",required:["id","cpu","jobs","requested","expected"],properties:{id:{type:"string"},cpu:{type:["number","null"]},jobs:{type:["number","null"]},requested:{type:["string","null"]},expected:{type:"string"}},additionalProperties:false}};
 expect(new Ajv({strict:false}).validate(schema,corpus.cases)).toBe(true);
 for(const row of corpus.cases){
  const environment={CARGO_BUILD_JOBS:row.requested??undefined,CARGO_MAKEFLAGS:"--jobserver-auth=3,4",MAKEFLAGS:"-j99",MFLAGS:"-j99",KEEP:"yes"};
  const grant=row.cpu===null?undefined:{cpu:row.cpu,jobs:row.jobs!};
  const actual=cargoToolInstallEnvironmentV1(environment,grant);
  expect(actual.CARGO_BUILD_JOBS,row.id).toBe(row.expected);
  expect([actual.CARGO_MAKEFLAGS,actual.MAKEFLAGS,actual.MFLAGS],row.id).toEqual([undefined,undefined,undefined]);
  expect(actual.KEEP,row.id).toBe("yes");
  const cargo=TOOL_REGISTRY_V1.tools.find(tool=>tool.id==="cargo")!;
  const child=toolEnvironmentV1(cargo,actual,{}, {root:process.cwd()});
  expect(child.CARGO_BUILD_JOBS,row.id).toBe(row.expected);
  expect([child.CARGO_MAKEFLAGS,child.MAKEFLAGS,child.MFLAGS],row.id).toEqual([undefined,undefined,undefined]);
 }
});
