import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rmSync} from "node:fs";
import {fixtureEntryV1,makeFixtureWorkspaceV1,testPolicyV1} from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import {deferCapacityRunDriftV1,diagnosticStoredOnlyV1,startImplementationV1} from "../🟦️.ts";
import {backgroundRefreshCommandV1,backgroundRefreshEligibleV1} from "../📟️refresh.ts";
import {claimBackgroundPromotionV1,nameBackgroundPromotionV1} from "../../📤️promotion/🟦️.ts";
import {sealedEntryOfV1,sealedHashV1,writeSealedFileV1,type SealedEntryV1} from "../../🟦️.ts";
import cases from "./refresh-idle.json" with {type:"json"};
import stamps from "../../../🧷️format-stamps/🧬️schema/🔣️.json" with {type:"json"};

const writeFixturePointerV1=(store:SealedEntryV1,root:string,promotedAtMs:number)=>{const snapshot=JSON.stringify({version:1,root,entry:fixtureEntryV1,files:[]}),digest=sealedHashV1(snapshot);writeSealedFileV1(store.snapshot(digest),snapshot);writeSealedFileV1(store.pointer,JSON.stringify({version:1,entry:fixtureEntryV1,digest,loader:"b".repeat(64),bytes:Buffer.byteLength(snapshot),files:1,promotedAtMs,previous:[]}));};

test("optional refresh only starts for idle guarded status work",()=>{
 const db=new Database(":memory:");
 try{
  const query=db.query("SELECT ?1='clear' AND ?2=0 AND NOT EXISTS(SELECT 1 FROM json_each(?3) WHERE json_extract(value,'$.operation') <> 'interactive-service' OR json_extract(value,'$.reservedMegabytes') > 320 OR json_extract(value,'$.observedMegabytes') IS NULL OR json_extract(value,'$.observedMegabytes') > json_extract(value,'$.reservedMegabytes')) AS allowed");
  for(const row of cases.activity){expect(Boolean((query.get(row.warden,row.waiters,JSON.stringify(row.grants)) as {allowed:number}).allowed),row.name).toBe(row.eligible);expect(backgroundRefreshEligibleV1(row as never),row.name).toBe(row.eligible);}
  const command=db.query("SELECT json_array_length(?1)=2 AND json_extract(?1,'$[0]') IN ('capacity','leases','scheduler','limits') AND json_extract(?1,'$[1]')='status' AS allowed");
  for(const row of cases.commands){
   const args=row.argv.filter(word=>!word.startsWith("--")),tokens=args[0]==="repo"?args.slice(1):args;
   expect(Boolean((command.get(JSON.stringify(tokens)) as {allowed:number}).allowed),row.argv.join(" ")).toBe(row.eligible);
   expect(backgroundRefreshCommandV1(row.argv),row.argv.join(" ")).toBe(row.eligible);
  }
  const diagnostic=db.query("SELECT ?1='sealed' AND ((?2='tools' AND ?3='exec' AND ?4) OR (?2='fleet' AND ?3 IN ('status','why-not-ready')) OR (?2='tools' AND ?3 IN ('setup','verify')) OR ?2='doctor') AS stored");
  for(const row of cases.diagnostics){
   expect(Boolean((diagnostic.get(row.mode,row.verb,row.operation,Number(row.light)) as {stored:number}).stored)).toBe(row.stored);
   expect(diagnosticStoredOnlyV1(row.argv,row.mode as never),row.argv.join(" ")).toBe(row.stored);
  }
  const drift=db.query("SELECT ?1='sealed' AND NOT ?2 AND NOT ?3 AND ?4 AND ?5='capacity' AND ?6='run' AS allowed");
  for(const row of cases.drift){const args=row.argv.filter(word=>!word.startsWith("--")),tokens=args[0]==="repo"?args.slice(1):args;expect(Boolean((drift.get(row.mode,Number(row.current),Number(row.restarted),Number(row.pointer),tokens[0],tokens[1]) as {allowed:number}).allowed),row.name).toBe(row.defer);expect(deferCapacityRunDriftV1(row.argv,row.mode as never,row.current,row.restarted,row.pointer),row.name).toBe(row.defer);}
 }finally{db.close();}
});

test("refused promotion admission never enters source capture",async()=>{
 const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0;let captured=0;
 try{await startImplementationV1(root,["repo","capacity","status"],{SEMIO_REPO_SEAL:"promote"},{entry:"door",promotionCapacity:async()=>{throw Error("admission refused");},promote:async()=>{captured++;return{status:"fresh",pointer:{digest:"unused"}};}});expect(captured).toBe(0);expect(process.exitCode).toBe(1);}
 finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
});

test("an existing per-entry refresh claimant prevents a second start",()=>{
 const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),now=Date.now();
 try{expect(claimBackgroundPromotionV1(entry,now,testPolicyV1)).toBeUndefined();expect(nameBackgroundPromotionV1(entry,process.pid,now)).toBe(true);expect(claimBackgroundPromotionV1(entry,now,testPolicyV1)).toBe(process.pid);}
 finally{rmSync(root,{recursive:true,force:true});}
});

test("the trampoline checks the command and host before starting a detached refresh",async()=>{
 const rows=[
  {argv:["repo","tools","exec","--light","python3"],idle:true,expected:0},
  {argv:["repo","capacity","status"],idle:false,expected:0},
  {argv:["repo","capacity","status"],idle:true,expected:1},
 ];
 for(const {argv,idle,expected} of rows){
  const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0;
  const policy={...testPolicyV1,promotion:{...testPolicyV1.promotion,rule:"explicit" as const,settleMilliseconds:0}};
  const store=sealedEntryOfV1(root,fixtureEntryV1,policy);
  let refreshes=0,captures=0;
  try{
   writeFixturePointerV1(store,root,Date.now());
   await startImplementationV1(root,argv,{SEMIO_LANGUAGE:"en"},{entry:fixtureEntryV1,policy,refreshIdle:()=>idle,refresh:()=>{refreshes++;return undefined;},promotionCapacity:async()=>{captures++;return 75;},promote:async()=>{captures++;throw Error("Unexpected foreground promotion");}});
   expect(refreshes,argv.join(" ")).toBe(expected);
   expect(captures,argv.join(" ")).toBe(0);
  }finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
 }
});

test("diagnostics stay stored-only when cold or aged, including after a worker restart",async()=>{
 const commands=[
  ["repo","tools","exec","--light","python3","--","-I"],
  ["repo","fleet","status","--section=hosts","--state=free"],
  ["repo","fleet","why-not-ready","g1-m21"],
  ["repo","service","host","stop"],
 ];
 for(const argv of commands)for(const age of [undefined,3_600_000]){
  const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0;
  const policy={...testPolicyV1,promotion:{...testPolicyV1.promotion,rule:"explicit" as const,agedMilliseconds:1,settleMilliseconds:0}};
  const store=sealedEntryOfV1(root,fixtureEntryV1,policy);
  let reservations=0,refreshes=0;
  try{
   if(age!==undefined)writeFixturePointerV1(store,root,Date.now()-age);
   await startImplementationV1(root,argv,{SEMIO_LANGUAGE:"en",SEMIO_REPO_SELF_REINSTALL:"off",[stamps.$defs.Protocol.const.reexecutionEnvironment]:"1"},{
    entry:fixtureEntryV1,policy,refreshIdle:()=>true,refresh:()=>{refreshes++;return undefined;},
    promotionCapacity:async()=>{reservations++;return 75;},
   });
   expect([reservations,refreshes,process.exitCode],argv.join(" ")).toEqual([0,0,75]);
  }finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
 }
});

test("one store joins an existing detached refresh without requesting a second worker",async()=>{
 const root=makeFixtureWorkspaceV1(),prior=process.exitCode??0,argv=["repo","capacity","status"];
 const policy={...testPolicyV1,promotion:{...testPolicyV1.promotion,rule:"explicit" as const,settleMilliseconds:0}};
 const store=sealedEntryOfV1(root,fixtureEntryV1,policy);let starts=0,capacity=0;
 try{
  writeFixturePointerV1(store,root,Date.now());
  const options={entry:fixtureEntryV1,policy,refreshIdle:()=>true,refresh:()=>{starts++;return process.pid;},promotionCapacity:async()=>{capacity++;return 75;}};
  for(let n=0;n<2;n++)await startImplementationV1(root,argv,{SEMIO_LANGUAGE:"en"},options);
  expect([starts,capacity]).toEqual([1,0]);
 }finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
});
