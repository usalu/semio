import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { createRequire } from "node:module";
import { runsDirectoryV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import { DISK_WRITERS_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🟦️.ts";
import { realDiskWritersV1, runRecordReliefEligibleV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts";
const fixture=JSON.parse(readFileSync(new URL("./run-path-cases.json",import.meta.url),"utf8"));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv"), validate=new Ajv().compile(JSON.parse(readFileSync(new URL("./run-path.schema.json",import.meta.url),"utf8")));
assert.ok(validate(fixture),JSON.stringify(validate.errors));
const base=resolve(import.meta.dir,"🗑️generated/run-path-test"),workspace=join(base,"workspace"),state=resolve("semio-path-test-no-create");
mkdirSync(workspace,{recursive:true});
const row=DISK_WRITERS_V1.find(x=>x.id==="run-records")!;
for(const c of fixture.cases){
 const env=c.placement==="default"?{}:c.placement==="checkout"?{SEMIO_CACHE_PLACEMENT:"checkout"}:{SEMIO_MACHINE_STATE_DIRECTORY:state};
 const expected=c.placement!=="explicit"?join(workspace,".cache","f","runs"):join(state,"f","runs");
 assert.equal((runsDirectoryV1 as any)(workspace,env),expected,c.id+" writer");
 const writer=realDiskWritersV1({workspace,home:base,tmp:base,uid:0,environment:env},[row])[0]!;
 assert.equal(writer.root,expected,c.id+" collector");
}
const recordedEnv:Record<string,string|undefined>={};
const recordedWriter=realDiskWritersV1({workspace:process.cwd(),home:base,tmp:base,uid:0,environment:recordedEnv},[row])[0]!;
assert.equal(recordedWriter.root,(runsDirectoryV1 as any)(process.cwd(),recordedEnv),"recorded workspace collector");
const stat=(dev:number,dir=true,link=false)=>({dev,isDirectory:()=>dir,isSymbolicLink:()=>link});
assert.equal(runRecordReliefEligibleV1(stat(1),{dev:1}),true);
assert.equal(runRecordReliefEligibleV1(stat(1),{dev:2}),false);
assert.equal(runRecordReliefEligibleV1(stat(1,false),{dev:1}),false);
assert.equal(runRecordReliefEligibleV1(stat(1,true,true),{dev:1}),false);
console.log("recorder and collector path: "+fixture.cases.length+" cases; four volume/custody controls passed");
