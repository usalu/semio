import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {STAGED_CONTRACTS_V1,validateStageDescriptorV1,checkStageSourceRowsV1,checkStageSourceOnlyV1,withReviewedStageSourceV1,withOwnedReviewedStageSourceV1} from "./bim-stage-binding.mjs";


const sha256=value=>createHash("sha256").update(value).digest("hex");

test("reviewed stage descriptor binds exact bytes, patch bytes, and source classes",()=>{
 const patch=Buffer.from("reviewed patch"),patchSha256=sha256(patch);
 const stage={version:1,lane:"ifc",patch:"input.patch",patchSha256,files:[{path:"prod.rs",post:"a".repeat(64)}],inputs:[{path:"input.json",sha256:"b".repeat(64)}]};
 const descriptor=Buffer.from(JSON.stringify(stage));
 const contract={descriptorSha256:sha256(descriptor),patchSha256,classes:{"prod.rs":"runtime"}};
 expect(validateStageDescriptorV1(descriptor,patch,contract)).toEqual(stage);
 expect(()=>validateStageDescriptorV1(Buffer.concat([descriptor,Buffer.from(" ")]),patch,contract)).toThrow();
 expect(()=>validateStageDescriptorV1(descriptor,Buffer.concat([patch,Buffer.from(" ")]),contract)).toThrow();
 expect(()=>validateStageDescriptorV1(descriptor,patch,{...contract,classes:{}})).toThrow();
});
test("reviewed stage contracts retain their classifications",()=>{
 for(const [name,count,runtime] of [["pw",25,16],["q0",27,17],["qb",28,18],["qe",28,18],["qi",28,18],["ql",28,18],["qq",28,18],["qt",28,18],["qv",28,18],["qw",28,18],["qy",28,18],["qz",28,18],["rb",28,18],["rd",32,20],["rf",33,21],["ri",36,24],["rk",36,24],["rn",36,24],["rp",36,24],["rr",36,24],["ry",36,24],["rz",36,24],["sd",40,26]]){
  const {classes,descriptorSha256,patchSha256}=STAGED_CONTRACTS_V1[name];
  expect(Object.keys(classes)).toHaveLength(count);
  expect(Object.values(classes).filter(kind=>kind==="runtime")).toHaveLength(runtime);
  expect(descriptorSha256).toMatch(/^[a-f0-9]{64}$/u);
  expect(patchSha256).toMatch(/^[a-f0-9]{64}$/u);
 }
 expect(STAGED_CONTRACTS_V1.qe.classes).toEqual(STAGED_CONTRACTS_V1.qb.classes);
 expect(STAGED_CONTRACTS_V1.qe.externalInputs).toEqual(STAGED_CONTRACTS_V1.qb.externalInputs);
 expect(STAGED_CONTRACTS_V1.qi.classes).toEqual(STAGED_CONTRACTS_V1.qe.classes);
 expect(STAGED_CONTRACTS_V1.qi.externalInputs).toEqual(STAGED_CONTRACTS_V1.qe.externalInputs);
 expect(STAGED_CONTRACTS_V1.ql.classes).toEqual(STAGED_CONTRACTS_V1.qi.classes);
 expect(STAGED_CONTRACTS_V1.ql.externalInputs).toEqual(STAGED_CONTRACTS_V1.qi.externalInputs);
 expect(STAGED_CONTRACTS_V1.qq.classes).toEqual(STAGED_CONTRACTS_V1.ql.classes);
 expect(STAGED_CONTRACTS_V1.qq.externalInputs).toEqual(STAGED_CONTRACTS_V1.ql.externalInputs);
 expect(STAGED_CONTRACTS_V1.qt.classes).toEqual(STAGED_CONTRACTS_V1.qq.classes);
 expect(STAGED_CONTRACTS_V1.qt.externalInputs).toEqual(STAGED_CONTRACTS_V1.qq.externalInputs);
 expect(STAGED_CONTRACTS_V1.qv.classes).toEqual(STAGED_CONTRACTS_V1.qt.classes);
 expect(STAGED_CONTRACTS_V1.qv.externalInputs.map(x=>x.sha256)).toEqual(["cfdc8c8dc5ce3d692fff5042e649861ce226924bf4005f83a5ed6399cf272904","be5f8f38fda14983a0d25571aa31cb3dade742786dc3666b4b79f9292c01a4f2"]);
 expect(STAGED_CONTRACTS_V1.qt.externalInputs.map(x=>x.sha256)).toEqual(["b0149fbdb230671e7350685fee431c48ee1121b74cca9b2f63d4dd15e49eb1c5","3f0dc64f45fa089ee9fe634292f662283147c9ab339fbdf05d77237178b1992d"]);
 expect(STAGED_CONTRACTS_V1.qw.classes).toEqual(STAGED_CONTRACTS_V1.qv.classes);
 expect(STAGED_CONTRACTS_V1.qw.externalInputs.slice(0,2)).toEqual(STAGED_CONTRACTS_V1.qv.externalInputs);
 expect(STAGED_CONTRACTS_V1.qw.externalInputs[2]).toEqual({path:"🧰️framework/🔨️modules/📐️geometry/🔺️triangulation/🦀️.rs",sha256:"3d82c94b276e5cb59d8fd57bb3eb3b11d923b1a82aed95adb8de43de310b92df",kind:"runtime"});
 expect(STAGED_CONTRACTS_V1.qy.classes).toEqual(STAGED_CONTRACTS_V1.qw.classes);
 expect(STAGED_CONTRACTS_V1.qz.classes).toEqual(STAGED_CONTRACTS_V1.qy.classes);
 expect(STAGED_CONTRACTS_V1.qz.externalInputs).toEqual(STAGED_CONTRACTS_V1.qy.externalInputs);
 expect(STAGED_CONTRACTS_V1.rb.classes).toEqual(STAGED_CONTRACTS_V1.qz.classes);
 expect(STAGED_CONTRACTS_V1.rb.externalInputs).toEqual(STAGED_CONTRACTS_V1.qz.externalInputs);
 expect(STAGED_CONTRACTS_V1.rd.externalInputs).toEqual(STAGED_CONTRACTS_V1.rb.externalInputs);
 expect(STAGED_CONTRACTS_V1.rf.externalInputs).toEqual(STAGED_CONTRACTS_V1.rd.externalInputs);
 expect(STAGED_CONTRACTS_V1.ri.externalInputs.slice(0,5)).toEqual(STAGED_CONTRACTS_V1.rf.externalInputs);
 expect(STAGED_CONTRACTS_V1.rk.classes).toEqual(STAGED_CONTRACTS_V1.ri.classes);
 expect(STAGED_CONTRACTS_V1.rk.externalInputs).toEqual(STAGED_CONTRACTS_V1.ri.externalInputs);
 expect(STAGED_CONTRACTS_V1.rn.classes).toEqual(STAGED_CONTRACTS_V1.rk.classes);
 expect(STAGED_CONTRACTS_V1.rn.externalInputs).toEqual(STAGED_CONTRACTS_V1.rk.externalInputs);
 expect(STAGED_CONTRACTS_V1.rp.classes).toEqual(STAGED_CONTRACTS_V1.rn.classes);
 expect(STAGED_CONTRACTS_V1.rp.externalInputs).toEqual(STAGED_CONTRACTS_V1.rn.externalInputs);
 expect(STAGED_CONTRACTS_V1.rr.classes).toEqual(STAGED_CONTRACTS_V1.rp.classes);
 expect(STAGED_CONTRACTS_V1.rr.externalInputs).toEqual(STAGED_CONTRACTS_V1.rp.externalInputs);
 expect(STAGED_CONTRACTS_V1.ry.classes).toEqual(STAGED_CONTRACTS_V1.rr.classes);
 expect(STAGED_CONTRACTS_V1.ry.externalInputs).toEqual(STAGED_CONTRACTS_V1.rr.externalInputs);
 expect(STAGED_CONTRACTS_V1.rz.classes).toEqual(STAGED_CONTRACTS_V1.ry.classes);
 expect(STAGED_CONTRACTS_V1.rz.externalInputs).toEqual(STAGED_CONTRACTS_V1.ry.externalInputs);
 expect(STAGED_CONTRACTS_V1.sd.externalInputs).toEqual(STAGED_CONTRACTS_V1.rz.externalInputs);
 expect(Object.keys(STAGED_CONTRACTS_V1.sd.classes).filter(x=>!(x in STAGED_CONTRACTS_V1.rz.classes))).toHaveLength(4);
 expect(STAGED_CONTRACTS_V1.ri.externalInputs.slice(5).map(x=>x.kind)).toEqual(["runtime","runtime","test","test"]);
 expect(Object.keys(STAGED_CONTRACTS_V1.ri.classes).filter(x=>!(x in STAGED_CONTRACTS_V1.rf.classes))).toHaveLength(3);
 expect(Object.keys(STAGED_CONTRACTS_V1.rf.classes).filter(x=>!(x in STAGED_CONTRACTS_V1.rd.classes))).toHaveLength(1);
 expect(Object.keys(STAGED_CONTRACTS_V1.rd.classes).filter(x=>!(x in STAGED_CONTRACTS_V1.rb.classes))).toHaveLength(4);
 expect(STAGED_CONTRACTS_V1.qy.externalInputs.slice(0,3)).toEqual(STAGED_CONTRACTS_V1.qw.externalInputs);
 expect(STAGED_CONTRACTS_V1.qy.externalInputs[3]).toEqual({path:"🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧺️values/🦀️.rs",sha256:"a9cba569d777c8a0f4629f7223feab12034e8f8a57804ef8490d6f1a4d8b8c9c",kind:"runtime"});
 expect(STAGED_CONTRACTS_V1.qy.externalInputs[4]).toEqual({path:"🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧺️values/🧪️tests/🦀️.rs",sha256:"453f9dd5b6883d5de21617cfa5cf5a8480431e1345da5d6c2c43425711540785",kind:"test"});
});

test("all staged source bytes and runtime compiler inputs match",async()=>{
 const base=new URL("./",import.meta.url),cases=JSON.parse(await readFile(new URL("bim-stage-binding.vectors.json",base),"utf8")),schema=JSON.parse(await readFile(new URL("bim-stage-binding.schema.json",base),"utf8"));expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");
 try{for(const row of cases){const stage={files:[{path:"prod.rs",post:"a".repeat(64)},{path:"tests/test.rs",post:"b".repeat(64)}],inputs:[{path:"input.json",sha256:"c".repeat(64)}]},classes={"prod.rs":"runtime","tests/test.rs":"test"},source=new Map([["prod.rs","a".repeat(64)],["tests/test.rs","b".repeat(64)],["input.json","c".repeat(64)]]),compiler=new Map([["prod.rs",new Set(["a".repeat(64)])]]);
  if(row.mode==="source-mismatch")source.set("tests/test.rs","d".repeat(64));if(row.mode==="compiler-missing")compiler.delete("prod.rs");if(row.mode==="compiler-mismatch")compiler.set("prod.rs",new Set(["d".repeat(64)]));if(row.mode==="unknown-class")delete classes["prod.rs"];
  let ok=true;try{checkStageSourceRowsV1(stage,classes,source,compiler);}catch{ok=false;}expect(ok).toBe(row.ok);expect(ok).toBe(Boolean(db.query("select ?1 = 'match'").values(row.mode)[0][0]));
 }}finally{db.close();}
});

test("pre-spawn source gate rejects wrong stage bytes before invoking the producer",async()=>{
 const stage={files:[{path:"prod.rs",post:"a".repeat(64)}],inputs:[{path:"house.json",sha256:"b".repeat(64)}]},classes={"prod.rs":"runtime"},source=new Map([["prod.rs","a".repeat(64)],["house.json","b".repeat(64)]]);
 expect(()=>checkStageSourceOnlyV1(stage,classes,source)).not.toThrow();
 source.set("house.json","c".repeat(64));expect(()=>checkStageSourceOnlyV1(stage,classes,source)).toThrow("Staged input differs");
 let called=false;await expect(withReviewedStageSourceV1("unknown",process.cwd(),"/untrusted","a".repeat(64),new AbortController().signal,async()=>{throw Error("hold invoked")},async()=>{called=true;})).rejects.toThrow("Unknown reviewed stage");expect(called).toBe(false);
 await expect(withOwnedReviewedStageSourceV1("unknown",process.cwd(),"/untrusted","a".repeat(64),new AbortController().signal,async()=>{called=true;})).rejects.toThrow("Unknown reviewed stage");expect(called).toBe(false);
});

test("qb requires exact geometry source and its unique compiler input",()=>{
 const external=[{path:"framework/geometry.rs",sha256:"d".repeat(64),kind:"runtime"},{path:"framework/test.rs",sha256:"e".repeat(64),kind:"test"}];
 const stage={files:[],inputs:[]},source=new Map(external.map(row=>[row.path,row.sha256])),compiler=new Map([[external[0].path,new Set([external[0].sha256])]]);
 expect(()=>checkStageSourceOnlyV1(stage,{},source,external)).not.toThrow();
 expect(()=>checkStageSourceRowsV1(stage,{},source,compiler,external)).not.toThrow();
 source.set(external[0].path,"f".repeat(64));expect(()=>checkStageSourceOnlyV1(stage,{},source,external)).toThrow("External source differs");source.set(external[0].path,external[0].sha256);
 compiler.delete(external[0].path);expect(()=>checkStageSourceRowsV1(stage,{},source,compiler,external)).toThrow("External compiler input differs");
 compiler.set(external[0].path,new Set([external[0].sha256,"f".repeat(64)]));expect(()=>checkStageSourceRowsV1(stage,{},source,compiler,external)).toThrow("External compiler input differs");
});
