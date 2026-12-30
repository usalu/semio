import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {requireJackCanonicalTranscriptV1} from "./jack-canonical-cut";
import {once} from "node:events";
import {readFile,realpath} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {readLiveHostCapacityReservationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";
import {readCompletedRepoRunV1} from "./repo-recorded-child";
import {awaitHeldChildV1,proveHeldLockRecordV1} from "./held-lock-proof";
import {releaseRunId} from "./release-run-cut";

assert.equal(process.argv.length,2,"This relay accepts no arguments");
const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname);
assert.equal(await realpath(resolve(ticket,"../../../../../../..")),root);
const stage=join(ticket,"🗑️generated","lz");
assert.equal(await realpath(stage),stage,"The exact lz stage is required");
assert(stage.length<=256);
const args=["stage","lock",relative(root,stage)];
const held=()=>{
 const reservation=readLiveHostCapacityReservationV1(process.env,BUILD_HOST_CAPACITY_POLICY_V1);
 assert(reservation&&reservation.id===process.env.SEMIO_HOST_CAPACITY_GRANT,"A live inherited Repo capacity grant is required");
 assert(reservation.reservedMegabytes>=2048&&reservation.cpu>=1&&reservation.jobs===1,"The outer reservation must hold at least 2048 MiB, one CPU and exactly one job");
 return reservation;
};
const grant=held(),owner=preparePersistentPhysicalLockV1(join(ticket,"🗑️generated","jack-lz-auto.l")),custody=preparePersistentPhysicalLockV1(join(ticket,"🗑️generated","jack-lz-registry-recovery.l"));
let interrupted=false;let child:ReturnType<typeof Bun.spawn<"ignore","pipe","pipe">>|undefined;
const interrupt=()=>{interrupted=true;try{child?.kill("SIGINT")}catch{}};
process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
const starts=new Map<string,number>(),ends=new Map<string,number[]>();
const collect=async(stream:ReadableStream<Uint8Array>,out:NodeJS.WriteStream)=>{
 const decoder=new TextDecoder();let head="";
 const line=(value:string)=>{
  const start=/^Run (\S+): output and log are kept on this machine in /u.exec(value);
  if(start&&releaseRunId.test(start[1]!))starts.set(start[1]!,1+(starts.get(start[1]!)??0));
  const end=/^Run (\S+) ended with exit code (\d+):/u.exec(value);
  if(end&&releaseRunId.test(end[1]!)){const rows=ends.get(end[1]!)??[];rows.push(Number(end[2]));ends.set(end[1]!,rows)}
 };
 for await(const bytes of stream){
  if(!out.write(bytes))await once(out,"drain");
  const parts=decoder.decode(bytes,{stream:true}).split("\n");
  for(const part of parts.slice(0,-1)){line((head+part).slice(0,512));head=""}
  head=(head+parts.at(-1)).slice(0,512);
 }
 line(head+decoder.decode());
};
try{
 assert(owner.tryLock("exclusive"),"Jack canonical observer already has an owner");assert(custody.tryLock("exclusive"),"Jack registry recovery already has an owner");owner.verify();custody.verify();
 assert.equal(process.env.SEMIO_LANGUAGE,"en","English canonical transcript is required");
 const manifest=await readFile(join(stage,"stage.json"));assert.equal(createHash("sha256").update(manifest).digest("hex"),"415ad0b87ed832259f5fabee7e8760968be9901b74138fbe34689aa5a0676127","The lz pre-publication stage differs");
 assert(!interrupted,"Relay was cancelled before launch");held();owner.verify();custody.verify();
 const env={...process.env};delete env.SEMIO_RUN_ID;delete env.SEMIO_RUN_DIRECTORY;
 child=Bun.spawn(["repo",...args],{cwd:root,env,stdin:"ignore",stdout:"pipe",stderr:"pipe"});
 const pumps=[collect(child.stdout,process.stdout),collect(child.stderr,process.stderr)],exit=await awaitHeldChildV1(child,pumps);
 owner.verify();custody.verify();
 const candidates=[] as {id:string;record:any;recordBytes:Buffer;logBytes:Buffer}[];
 for(const [id,count] of starts){
  if(count!==1||ends.get(id)?.length!==1||ends.get(id)![0]!==exit)continue;
  const dir=join(root,".cache","f","runs",id),recordBytes=await readFile(join(dir,"run.json")),record=JSON.parse(recordBytes.toString("utf8"));
  if(record.id===id&&record.pid===child.pid)candidates.push({id,record,recordBytes,logBytes:await readFile(join(dir,"output.log"))});
 }
 assert.equal(candidates.length,1,"Expected one exact terminal stage-lock child");
 const candidate=candidates[0]!,proof=proveHeldLockRecordV1({id:candidate.id,pid:child.pid,exit,record:candidate.record,args,log:candidate.logBytes.toString("utf8")});
 if(exit===0){const completed=await readCompletedRepoRunV1(root,candidate.id,args);assert.deepEqual(completed.record,candidate.record);assert.equal(completed.log,candidate.logBytes.toString("utf8"));requireJackCanonicalTranscriptV1(completed.log)}
 const dir=join(root,".cache","f","runs",candidate.id);
 assert((await readFile(join(dir,"run.json"))).equals(candidate.recordBytes));assert((await readFile(join(dir,"output.log"))).equals(candidate.logBytes));
 assert.equal(held().id,grant.id,"Outer capacity grant changed");
 console.log("[jack-held-lock] "+JSON.stringify({...proof,args,stage,grantId:grant.id,interrupted}));
 process.exitCode=exit;
}finally{try{if(child&&child.exitCode===null){try{child.kill("SIGINT")}catch{}await child.exited}}finally{try{custody.close()}finally{owner.close();process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt)}}}
