import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🔣️.json" with {type:"json"};
import {TEST_RUST_POLICY_V1,testRustArgumentsV1,testRustGroupV1,testRustPackagesV1,testRustPartsV1,testRustSelectionV1,testRustTargetV1,testRustTextV1,testRustVerdictsV1,type TestRustPackageV1,type TestRustPartV1,type TestRustTargetV1} from "../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const ajv=new Ajv({strict:false,allowUnionTypes:true}),validator=(name:string)=>ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:`#/definitions/${name}`});
const packages:TestRustPackageV1[]=Object.entries(vectors.packages).map(([name,tests])=>({package:name,lib:name.replaceAll("-","_"),tests}));
const answer=(path:string):unknown=>{try{return{expected:testRustSelectionV1(path,packages)};}catch(error){return{error:(error as {code?:string}).code};}};

test("the policy and the vectors satisfy the closed schema (Ajv)",()=>{
 expect(validator("Policy")(TEST_RUST_POLICY_V1)).toBe(true);
 expect(validator("Vectors")(vectors)).toBe(true);
});

test("every vector: selection, merged command line and per-part verdict",()=>{
 for(const row of vectors.selections)expect(answer(row.path),row.path).toEqual("expected" in row?{expected:row.expected}:{error:row.error});
 for(const row of vectors.arguments)expect(testRustArgumentsV1(row.target as TestRustTargetV1,row.parts),row.id).toEqual(row.expected);
 for(const row of vectors.verdicts)expect(testRustVerdictsV1(row.output,row.parts).map(part=>part.verdict),row.id).toEqual(row.expected as never);
});

test("the independent Python oracle answers every vector the same way",()=>{
 const result=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const oracle=JSON.parse(result.stdout) as {selections:unknown[];arguments:unknown[];verdicts:unknown[]};
 expect(oracle.selections).toEqual(vectors.selections.map(row=>answer(row.path)));
 expect(oracle.arguments).toEqual(vectors.arguments.map(row=>[...testRustArgumentsV1(row.target as TestRustTargetV1,row.parts)]));
 expect(oracle.verdicts).toEqual(vectors.verdicts.map(row=>testRustVerdictsV1(row.output,row.parts).map(part=>part.verdict)));
});

test("each part keeps the lines of its own binary only",()=>{
 const row=vectors.verdicts.find(entry=>entry.id==="merged-pass-fail-missing")!,[kernel,scene]=testRustVerdictsV1(row.output,row.parts);
 expect(kernel!.lines.some(line=>line.includes("pump::budget ... ok"))).toBe(true);
 expect(kernel!.lines.some(line=>line.includes("splits_at_limit"))).toBe(false);
 expect(scene!.lines.some(line=>line.includes("panicked at src/batch.rs"))).toBe(true);
 expect([...kernel!.lines,...scene!.lines].some(line=>line.includes("Compiling"))).toBe(false);
});

test("selections of one call fold into one part per package and binary; mixed target kinds are refused",()=>{
 const selections=["semio_kernel::a","semio_kernel::b","semio_kernel::a","semio_draw_scene::c"].map(path=>testRustSelectionV1(path,packages));
 expect(testRustPartsV1(selections)).toEqual([{package:"semio-kernel",binary:"semio_kernel",filters:["a","b"]},{package:"semio-draw-scene",binary:"semio_draw_scene",filters:["c"]}] as TestRustPartV1[]);
 expect(testRustTargetV1(selections)).toEqual({kind:"lib"});
 expect(()=>testRustTargetV1([...selections,testRustSelectionV1("semio_draw_scene::scene_laws::x",packages)])).toThrow("--test scene_laws");
 for(const part of testRustPartsV1(selections))expect(validator("Part")(part)).toBe(true);
});

test("the merge group separates target kinds, workspaces and Cargo environments and is stable otherwise",()=>{
 const lib=testRustGroupV1({kind:"lib"},"/w","a");
 expect(testRustGroupV1({kind:"lib"},"/w","a")).toBe(lib);
 expect(new Set([lib,testRustGroupV1({kind:"test",name:"x"},"/w","a"),testRustGroupV1({kind:"lib"},"/v","a"),testRustGroupV1({kind:"lib"},"/w","b")]).size).toBe(4);
});

test("packages are read from their manifests: library name, declared and automatic integration tests, autotests off",()=>{
 const root=mkdtempSync(join(tmpdir(),"test-rust-"));
 try{
  const crate=(directory:string,manifest:string,tests:readonly string[]=[])=>{mkdirSync(join(root,directory,"tests"),{recursive:true});writeFileSync(join(root,directory,"Cargo.toml"),manifest);for(const name of tests)writeFileSync(join(root,directory,"tests",name),"");};
  crate("a","[package]\nname = \"semio-a\"\n[lib]\nname = \"a_core\"\n[[test]]\nname = \"laws\"\npath = \"tests/📜️laws.rs\"\n",["smoke.rs","README.md"]);
  crate("b","[package]\nname = \"semio-b\"\nautotests = false\n",["ignored.rs"]);
  const read=testRustPackagesV1(root,new Map([["semio-b","b"],["semio-a","a"]]));
  expect(read).toEqual([{package:"semio-a",lib:"a_core",tests:["laws","smoke"]},{package:"semio-b",lib:"semio_b",tests:[]}]);
  expect(testRustSelectionV1("a_core::laws::x",read)).toMatchObject({package:"semio-a",binary:"laws",target:{kind:"test",name:"laws"},filter:"x"});
  expect(testRustSelectionV1("semio-a::m::t",read)).toMatchObject({package:"semio-a",binary:"a_core",target:{kind:"lib"},filter:"m::t"});
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("every text exists in English and German with identical placeholders",()=>{
 for(const[key,row]of Object.entries(TEST_RUST_POLICY_V1.texts)){
  const names=(text:string)=>[...text.matchAll(/\{([A-Za-z]+)\}/gu)].map(match=>match[1]).sort();
  expect(names(row.de),key).toEqual(names(row.en));
 }
 expect(testRustTextV1("de","verdict",{path:"x",verdict:"ok"})).toBe("test-rust: x ok");
});
