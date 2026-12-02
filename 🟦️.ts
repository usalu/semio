import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join,resolve} from "node:path";
import {wasmCompileOutputIndexV1,sourceOwnerAbsentV1} from "../../🟦️.ts";
import {vanishedOwnerRootsV1} from "../../../../../📥️load/🧭️registry-follow/🟦️.ts";
import {registryFaultReasonV1} from "../../../../../📥️load/🛟️owner-isolation/🟦️.ts";
import graphSchema from "../../../../../🧬️schema/🔣️.json";
import fixture from "../🔣️.json";
import cases from "./🔣️.json";

/** 🕳️ Contract: a Wasm compile producer whose source owner holds no `Cargo.toml` is refused as an absent owner manifest (typed code, English and German text, the root named): the registry follow reconciles that root and reads again, so a manifest that is only late (replica, overlay) heals without a person; equal to an independent Python implementation of the follow's root and fault rules.
 * @see ../../🟦️.ts */
const root=resolve("/fixture");
const refusal=(sourceOwner:string)=>{
 const project=structuredClone(fixture.project);project.targets.wasm.metadata.semio.wasmPackageSourceV1.sourceOwner=sourceOwner;
 const files=new Map([[join(root,"engine/📋️project.json"),JSON.stringify(project)]]);
 try{wasmCompileOutputIndexV1(root,[fixture.owner],path=>files.get(path));}catch(error){return error as Error&{code?:string};}
 throw Error("a producer without a source manifest must be refused");
};
test("an absent source manifest is the typed, bilingual fault of an absent owner manifest that the registry follow names and reconciles, equal to Python",()=>{
 const faults=refusal(cases.cases[0]!.sourceOwner),rows=cases.cases.map(row=>refusal(row.sourceOwner));
 expect(faults.code).toBe("BUILD_OWNER_MANIFEST_ABSENT");
 const prefixes=graphSchema.definitions.OwnerRegistryWorkerFailures.const.filter(fault=>fault.code==="BUILD_OWNER_MANIFEST_ABSENT").map(fault=>fault.prefix);
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),JSON.stringify({messages:rows.map(row=>row.message),prefixes})],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout);
 rows.forEach((error,at)=>{
  const row=cases.cases[at]!;
  expect(error.code,row.name).toBe("BUILD_OWNER_MANIFEST_ABSENT");
  expect(error.message.startsWith("Build owner manifest absent: "+row.sourceOwner+"/Cargo.toml (required by "+fixture.owner.name),row.name).toBe(true);
  expect(error.message,row.name).toContain("Build-Eigentümer-Manifest fehlt: "+row.sourceOwner+"/Cargo.toml");
  expect(vanishedOwnerRootsV1(error.message),row.name).toEqual([row.root]);
  expect(expected[at].roots,row.name).toEqual([row.root]);
  expect(registryFaultReasonV1(error.code,error.message)!==undefined,row.name).toBe(true);
  expect(expected[at].fault,row.name).toBe(true);
 });
});
test("the typed fault names the owner and the manifest in both languages",()=>{
 const error=sourceOwnerAbsentV1("@x/y","a/b/Cargo.toml") as Error&{code?:string};
 expect(error.code).toBe("BUILD_OWNER_MANIFEST_ABSENT");
 expect(error.message).toBe("Build owner manifest absent: a/b/Cargo.toml (required by @x/y; the source owner of its Wasm compile producer holds no Cargo.toml yet) / Build-Eigentümer-Manifest fehlt: a/b/Cargo.toml (benötigt von @x/y; der Quelleigentümer seines Wasm-Compile-Erzeugers enthält noch keine Cargo.toml)");
});
