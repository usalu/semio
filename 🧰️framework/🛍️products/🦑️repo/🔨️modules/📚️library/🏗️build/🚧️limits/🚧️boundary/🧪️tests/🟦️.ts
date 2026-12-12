import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {cargoBoundaryEnforcementV1,cargoBoundaryKindsV1,cargoBoundaryVerbsV1,cargoSelectedPackageNamesV1} from "../../../../🏃️process/🦀️cargo/🚧️boundary/🟦️.ts";
import {cargoSourceBoundaryPressureV1,cargoSourceBoundaryWarningRatioV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import {rustEmbeddedCeilingV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {limitsExcessV1,limitsMeasureCrateV1,limitsReadCrateV1} from "../../🦀️crates/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

type Shape=(typeof fixture)["shapes"][number];
const scratch=async<T>(run:(directory:string)=>T|Promise<T>):Promise<T>=>{const directory=mkdtempSync(join(tmpdir(),"semio-boundary-twin-"));try{return await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const materialize=(directory:string,shape:Shape):void=>{for(const [path,text] of Object.entries(shape.files)){mkdirSync(dirname(join(directory,path)),{recursive:true});writeFileSync(join(directory,path),text);}};

test("the policy is valid against its schema, ships with the report enforcement until the coordinator flips it, and the TypeScript constants agree with it",()=>{
 const definition=schema.definitions.Policy,keys=Object.keys(policy).sort();
 expect(keys).toEqual([...definition.required].sort());
 expect(Object.keys(definition.properties).sort()).toEqual(keys);
 expect(schema.definitions.Enforcement.enum).toContain(policy.enforcement);
 expect(policy.enforcement).toBe("report");
 expect(cargoBoundaryEnforcementV1).toBe(policy.enforcement);
 expect(cargoBoundaryVerbsV1).toEqual(policy.verbs);
 expect(policy.embedded).toEqual(rustEmbeddedCeilingV1);
 expect(policy.warnBasisPoints).toBe(cargoSourceBoundaryWarningRatioV1*10000);
 expect(policy.verbs).toEqual(expect.arrayContaining([...policy.testVerbs,...policy.allTargetsVerbs,...policy.benchVerbs]));
});

test("the words of the shared vector select the same packages and entries as the native twin",()=>{
 for(const row of fixture.words){
  expect(cargoSelectedPackageNamesV1(row.args),row.name).toEqual(row.packages);
  expect(cargoBoundaryVerbsV1.includes(row.args[0]??"")?cargoBoundaryKindsV1(row.args):null,row.name).toEqual(row.kinds);
 }
});

test("the crate shapes of the shared vector count and judge as the native twin does, test entries included",async()=>{
 for(const shape of fixture.shapes)await scratch(async directory=>{
  materialize(directory,shape);
  const found=limitsReadCrateV1(directory,"c/Cargo.toml")!,kinds=cargoBoundaryKindsV1(shape.args);
  const crate={...found,boundary:{version:1 as const,maxSourceFiles:Math.min(found.boundary.maxSourceFiles,shape.limits.maxSourceFiles),maxSourceBytes:Math.min(found.boundary.maxSourceBytes,shape.limits.maxSourceBytes),maxActiveLines:Math.min(found.boundary.maxActiveLines,shape.limits.maxActiveLines)}};
  const closure=await limitsMeasureCrateV1(directory,crate,{kinds});
  if(shape.counts===null){expect(closure,shape.name).toBeUndefined();return;}
  expect(closure,shape.name).toBeDefined();
  const counts={files:closure!.physical.files.value,bytes:closure!.physical.bytes.value,lines:closure!.lines,embeddedFiles:closure!.embedded.files,embeddedBytes:closure!.embedded.bytes};
  expect(counts,shape.name).toEqual(shape.counts);
  const ceiling=(shape as {embeddedCeiling?:{files:number;bytes:number}}).embeddedCeiling??policy.embedded;
  const over=[...limitsExcessV1(crate,closure!),...closure!.embedded.files>ceiling.files||closure!.embedded.bytes>ceiling.bytes?["embedded"]:[]];
  expect(over,shape.name).toEqual(shape.over);
  expect(cargoSourceBoundaryPressureV1(crate.boundary,{files:counts.files,bytes:counts.bytes,lines:counts.lines}).map(row=>row.count),shape.name).toEqual(shape.warnings);
 });
});

test("an independent Python walk of the same shapes reproduces the expected counts, verdicts and word selections (oracle: 🐍️oracle.py)",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py"),join(import.meta.dir,"🧫️fixtures/🔣️.json"),join(import.meta.dir,"../🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const found=JSON.parse(run.stdout) as {words:{name:string;packages:string[];kinds:string[]|null}[];shapes:{name:string;counts:unknown;over:string[];warnings:string[]}[]};
 expect(found.words).toEqual(fixture.words.map(row=>({name:row.name,packages:row.packages,kinds:row.kinds})));
 expect(found.shapes).toEqual(fixture.shapes.map(shape=>({name:shape.name,counts:shape.counts,over:shape.over,warnings:shape.warnings})));
});
