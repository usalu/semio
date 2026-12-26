import {OwnedCommandFailure} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {matchesCargoPreparationWardenCancelV1,recoverCargoPreparationPairV1} from "./🔬️script-commands/🟦️.ts";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {cargoPreparationControlV1,cargoSynchronizationWriteOperationV1,repositoryCargoPreparationDeclarationV1,repositoryCargoPreparationDirectoryInV1,repositoryCargoPreparationProgramAdmittedV1,repositoryCargoPreparationStorageV1} from "../🟦️.ts";
import type {NativeCallerPhaseV1} from "../../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
const policy=schema.definitions.Policy.const;
test("preparation checks and yields every step while Original progress follows finite cadence",async()=>{
 expect(new Ajv({strict:true}).validate(schema,policy)).toBe(true);let time=0,published=0,yielded=0,checked=0,failed=false;const controller=new AbortController(),phase={authority:{} as NativeCallerPhaseV1["authority"],leaseControl:{signal:controller.signal,remainingMilliseconds:()=>10000,publish:async()=>{},yieldContinuation:async()=>{yielded++;}},budget:()=>{checked++;if(failed)throw Error("Original refusal");return 10000;},advance:async()=>{published++;yielded++;},options:()=>({signal:controller.signal,output:{maximumBytes:1024,maximumLines:16}})} satisfies NativeCallerPhaseV1,control=cargoPreparationControlV1(phase,()=>time),database=new Database(":memory:");
 try{for(let index=0;index<fixture.steps;index++){time=index*fixture.stepMilliseconds;await control.advance({operation:fixture.selectedOperation as "list",path:"owner",completedOperations:index+1});}const expected=database.query("WITH RECURSIVE steps(n) AS (SELECT 0 UNION ALL SELECT n+1 FROM steps WHERE n+1<?) SELECT count(DISTINCT CAST(n*?/ ? AS INTEGER)) AS total FROM steps").get(fixture.steps,fixture.stepMilliseconds,policy.progressMilliseconds) as {total:number};expect(published).toBe(fixture.publications);expect(published).toBe(expected.total);expect(yielded).toBe(fixture.steps);expect(checked).toBeGreaterThanOrEqual(fixture.steps*2);failed=true;await expect(control.advance({operation:"list",path:"owner",completedOperations:fixture.refusalOperation})).rejects.toThrow("Original refusal");expect(control.signal).toBe(controller.signal);}finally{database.close();}
});

test("warden recovery binds the exact failed child and current attempt",()=>{
 const database=new Database(":memory:"),failure=Error("original");
 try{for(const row of fixture.wardenCases){const other=row.sameFailure?failure:Error("source changed"),record={pid:row.recordPid,atMs:row.at};const actual=matchesCargoPreparationWardenCancelV1(other,failure,row.pid,row.started,row.now,record);const oracle=database.query("SELECT ? = ? AND ? >= ? AND ? <= ? AND ? AS value").get(row.pid,row.recordPid,row.at,row.started,row.at,row.now,Number(row.sameFailure)) as {value:number};expect(actual).toBe(row.retry);expect(actual).toBe(Boolean(oracle.value));}}finally{database.close();}
});

test("warden recovery replays the whole pair and preserves refusals",async()=>{
 for(const row of fixture.replayCases){
  const abort=new AbortController(),failure=new OwnedCommandFailure("cargo:selected-dependencies",row.mode==="exit"?{version:1,status:1,signal:null}:{version:1,status:null,signal:"SIGTERM"}),drift=Error("source drift"),cancel=Error("cancelled");let attempts=0,reads=0,thrown:unknown;
  try{await recoverCargoPreparationPairV1(async capture=>{attempts++;if(row.mode==="warden"&&attempts>1)return;capture(failure,42);if(row.mode==="drift")throw drift;if(row.mode==="cancel"){abort.abort(cancel);throw failure;}throw failure;},{signal:abort.signal,report:()=>{},directory:".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/warden-test-absent",read:(pid,now)=>{reads++;return row.mode==="generic"?null:{version:1,pid,start:"test",kind:"cargo",owner:"",command:"cargo",megabytes:1,atMs:now,reason:row.mode==="cap"?"cap":"danger",ancestors:[]};}});}catch(error){thrown=error;}
  expect(attempts).toBe(row.attempts);expect(reads).toBe(row.reads);if(row.mode==="cap"){expect((thrown as Error).cause).toBe(failure);expect((thrown as Error).message).toContain(failure.message);}else expect(thrown).toBe(row.mode==="warden"?undefined:row.mode==="drift"?drift:row.mode==="cancel"?cancel:failure);
 }
});

test("the preparation declaration of one admission derives from its original root, so a snapshot workspace cannot disagree with the declaring process",()=>{
 const original="/repository/original",code="/repository/code",declared=repositoryCargoPreparationDeclarationV1({originalRoot:original,codeRoot:code});
 expect(declared).toEqual(repositoryCargoPreparationStorageV1(original,code));
 expect(declared.program.startsWith(code+"/")).toBe(true);
 expect(declared.leaseDirectory).not.toBe(repositoryCargoPreparationStorageV1("/repository/snapshot",code).leaseDirectory);
});

test("the preparation executable of one admission is admitted from its original root and from its code root, and from nowhere else",()=>{
 const authority={originalRoot:"/repository/original",codeRoot:"/repository/snapshot"},program=(root:string)=>repositoryCargoPreparationStorageV1("/repository/original",root).program;
 expect(repositoryCargoPreparationProgramAdmittedV1(authority,program("/repository/original"))).toBe(true);
 expect(repositoryCargoPreparationProgramAdmittedV1(authority,program("/repository/snapshot"))).toBe(true);
 expect(repositoryCargoPreparationProgramAdmittedV1(authority,program("/repository/other"))).toBe(false);
});

test("the preparation queue directory is bound to the root that encloses the store, so an adopted child image never reaches into its parent partition",()=>{
 for(const row of fixture.directoryCases)expect(repositoryCargoPreparationDirectoryInV1(row.storeRoot,row.declared,row.platform as "posix"|"win32")).toBe(row.expected);
 expect(()=>repositoryCargoPreparationDirectoryInV1("relative","/repository/original/.cache/rust/cargo/preparation","posix")).toThrow();
});

test("offline synchronization uses the metadata writer reserve",()=>{
 const database=new Database(":memory:");
 try{
  const oracle=database.query("select case when ? then 'offline-workspace-lock' else 'compiler' end as operation");
  for(const row of fixture.synchronizationStorage){
   expect(oracle.get(Number(row.offline))).toEqual({operation:row.operation});
   expect(cargoSynchronizationWriteOperationV1(row.offline)).toBe(row.operation);
  }
 }finally{database.close();}
});
