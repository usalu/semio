import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {rmSync} from "node:fs";
import {join} from "node:path";
import {preparePersistentPhysicalLockV1} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {makeFixtureWorkspaceV1} from "../../🧪️tests/🧫️fixtures/🟦️.ts";
import {deferCapacityRunDriftV1,startImplementationV1} from "../🟦️.ts";
import {backgroundRefreshCommandV1,backgroundRefreshEligibleV1,withBackgroundRefreshClaimV1} from "../📟️refresh.ts";
import cases from "./refresh-idle.json" with {type:"json"};

test("optional refresh only starts for idle guarded status work",()=>{
 const db=new Database(":memory:");
 try{
  const query=db.query("SELECT ?1='clear' AND ?2=0 AND NOT EXISTS(SELECT 1 FROM json_each(?3) WHERE json_extract(value,'$.operation') <> 'interactive-service' OR json_extract(value,'$.reservedMegabytes') > 320 OR json_extract(value,'$.observedMegabytes') IS NULL OR json_extract(value,'$.observedMegabytes') > json_extract(value,'$.reservedMegabytes')) AS allowed");
  for(const row of cases.activity){expect(Boolean((query.get(row.warden,row.waiters,JSON.stringify(row.grants)) as {allowed:number}).allowed),row.name).toBe(row.eligible);expect(backgroundRefreshEligibleV1(row as never),row.name).toBe(row.eligible);}
  for(const row of cases.commands)expect(backgroundRefreshCommandV1(row.argv)).toBe(row.eligible);
  const drift=db.query("SELECT ?1='sealed' AND NOT ?2 AND NOT ?3 AND ?4 AND ?5='capacity' AND ?6='run' AS allowed");
  for(const row of cases.drift){const args=row.argv.filter(word=>!word.startsWith("--")),tokens=args[0]==="repo"?args.slice(1):args;expect(Boolean((drift.get(row.mode,Number(row.current),Number(row.restarted),Number(row.pointer),tokens[0],tokens[1]) as {allowed:number}).allowed),row.name).toBe(row.defer);expect(deferCapacityRunDriftV1(row.argv,row.mode as never,row.current,row.restarted,row.pointer),row.name).toBe(row.defer);}
 }finally{db.close();}
});

test("refused promotion admission never enters source capture",async()=>{
 const root=makeFixtureWorkspaceV1(),prior=process.exitCode;let captured=0;
 try{await startImplementationV1(root,["repo","capacity","status"],{SEMIO_REPO_SEAL:"promote"},{entry:"door",promotionCapacity:async()=>{throw Error("admission refused");},promote:async()=>{captured++;return{status:"fresh",pointer:{digest:"unused"}};}});expect(captured).toBe(0);expect(process.exitCode).toBe(1);}
 finally{process.exitCode=prior;rmSync(root,{recursive:true,force:true});}
});

test("an existing physical refresh claimant prevents a second start",()=>{
 const root=makeFixtureWorkspaceV1(),held=preparePersistentPhysicalLockV1(join(root,"background.guard"));let starts=0;
 try{expect(held.tryLock()).toBe(true);expect(withBackgroundRefreshClaimV1(root,()=>++starts)).toBeUndefined();expect(starts).toBe(0);held.close();expect(withBackgroundRefreshClaimV1(root,()=>++starts)).toBe(1);}
 finally{try{held.close();}catch{}rmSync(root,{recursive:true,force:true});}
});
