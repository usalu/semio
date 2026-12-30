import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import unitSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧬️schema/🔣️.json" with { type: "json" };
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { readRustUnitSourceClosureV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/📥️inputs/🟦️.ts";
import { readCargoCompilationGraphV1 } from "@semio-tech/process/artifacts/native-build/units";
import graphFixture from "@semio-tech/process/artifacts/native-build/units/testing/fixtures.json";
import unitFixture from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { readRustUnitV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/🧬️definition/🟦️.ts";
import { materializeCargoRustUnitsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/📦️units/📥️descriptor/🕸️graph/🟦️.ts";
import cases from "./rust-unit-boundary-cases.json" with { type: "json" };
const virtualRoot=resolve(import.meta.dir,"🗑️generated","unit-boundary-graph"), raw=structuredClone(graphFixture.cases[0]!), metadata=structuredClone(graphFixture.metadata);
metadata.workspace_root=virtualRoot;
for(const owner of metadata.packages) owner.manifest_path=join(virtualRoot,owner.manifest_path.slice("/repo/".length));
for(const unit of raw.units) unit.target.src_path=join(virtualRoot,unit.target.src_path.slice("/repo/".length));
const graph=readCargoCompilationGraphV1({version:1,roots:raw.roots,units:raw.units},metadata,virtualRoot), compiler=unitFixture.units[0]!.compiler;
for(const unit of graph.units){unit.compiler={program:compiler.program,digest:compiler.digest,hostTriple:"x86_64-unknown-linux-gnu"};unit.compilerCfg=[];unit.compilerEnvironment={};unit.sourceInputs=[{path:unit.entry,digest:"a".repeat(64),bytes:64}];}
const selected=graph.units.find(unit=>unit.packageName==="base")!;
const control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},port={compiler:async()=>({identity:compiler,programDigest:compiler.digest,hostTriple:"x86_64-unknown-linux-gnu"}),configuration:async()=>[],environment:async()=>({})};
const validate = new Ajv({ strict: true }).compile(unitSchema);
for (const unit of unitFixture.units) { assert.ok(validate(unit),JSON.stringify(validate.errors)); readRustUnitV1(unit); }
const missing=structuredClone(unitFixture.units[0]!) as any; delete missing.limits.maximumSourceLines; assert.equal(validate(missing),false); assert.throws(()=>readRustUnitV1(missing));
const db=new Database(":memory:");
for(const row of cases){
 selected.boundary=row.own===null?null:{maxSourceBytes:row.own,maxSourceFiles:8,maxActiveLines:row.lines};
 const policy={version:1 as const,maxSourceBytes:200,maxSourceFiles:8,maxActiveLines:50,unitLimits:[{manifest:relative(virtualRoot,selected.manifest).replaceAll("\\","/"),packageName:selected.packageName,target:row.target,kind:"library",maxSourceBytes:400,maxSourceFiles:12,maxActiveLines:80}]};
 const oracle=db.query("select min(?1,coalesce(?2,?1)) as bytes").get(row.target===selected.name?400:200,row.own) as {bytes:number};
 assert.equal(oracle.bytes,row.expected,row.id);
 const output=await materializeCargoRustUnitsV1(graph,{root:virtualRoot,mode:"prototype",sourceBoundary:policy,maximumArtifactBytes:1048576},control,port);
 const unit=output.units.find(unit=>unit.id===selected.id)!;
 assert.ok(validate(unit),JSON.stringify(validate.errors));
 assert.equal(unit.limits.maximumSourceBytes,row.expected,row.id);
 assert.equal(unit.limits.maximumSourceLines,row.lines,row.id);
}
db.close();
const generated=join(import.meta.dir,"🗑️generated");await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"unit-boundary-"));
try {
 const path=join(root,"lib.rs");await writeFile(path,"//"+"a".repeat(218));
 const unit=structuredClone(unitFixture.units[0]!);unit.package="base";unit.manifest="base/Cargo.toml";unit.target.name="base";unit.target.entry="lib.rs";unit.limits={...unit.limits,maximumSourceBytes:400,maximumSourceFiles:12,maximumSourceLines:80};
 const policy={version:1 as const,maxSourceBytes:200,maxSourceFiles:8,maxActiveLines:50,unitLimits:[{manifest:"base/Cargo.toml",packageName:"base",target:"base",kind:"library",maxSourceBytes:400,maxSourceFiles:12,maxActiveLines:80}]};
 assert.equal((await readRustUnitSourceClosureV1(root,unit,policy,control)).length,1);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,target:{...unit.target,name:"other"}},policy,control),/boundary|bytes/i);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,package:"other"},policy,control),/boundary|bytes/i);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,manifest:"other/Cargo.toml"},policy,control),/boundary|bytes/i);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,limits:{...unit.limits,maximumSourceBytes:210}},policy,control),/boundary|bytes/i);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,manifest:""},policy,control),/identity/i);
 const filePolicy={...policy,maxSourceFiles:1,unitLimits:policy.unitLimits.map(row=>({...row,maxSourceFiles:2}))};
 await writeFile(path,"mod child;"); await writeFile(join(root,"child.rs"),"pub fn value(){}\n");
 assert.equal((await readRustUnitSourceClosureV1(root,unit,filePolicy,control)).length,2);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,target:{...unit.target,name:"other"}},filePolicy,control),/files/i);
 await writeFile(path,"//x\n".repeat(60));
 assert.equal((await readRustUnitSourceClosureV1(root,unit,policy,control)).length,1);
 await assert.rejects(readRustUnitSourceClosureV1(root,{...unit,limits:{...unit.limits,maximumSourceLines:50}},policy,control),/boundary/i);
} finally { await rm(root,{recursive:true,force:true}); }
console.log(JSON.stringify({cases:cases.length,revalidation:true,oracle:"sqlite",result:"passed"}));
