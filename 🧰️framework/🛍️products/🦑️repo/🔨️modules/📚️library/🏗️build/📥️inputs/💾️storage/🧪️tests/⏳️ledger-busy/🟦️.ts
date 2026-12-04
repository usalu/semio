import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{ArtifactWindowsRelativeFactsChangedErrorV1,type ArtifactWindowsRelativeFactsDifferenceV1}from"@semio-tech/framework-filesystem/observation/descriptor";
import{loadProductFunctionsV1}from"../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import schema from"./🧬️schema.json";
import fixture from"./🔣️.json";
test("optional ledger opening retries SQLite contention and exact root timestamp changes within custody bounds",async()=>{
 const source=new URL("../../🟨️.mjs",import.meta.url);
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 const oracle=new Database(":memory:");
 try{
 for(const row of fixture.cases){
  let held=false,opens=0,busy=row.busyAttempts;const real={observe:()=>({usedBytes:0}),close:()=>{}},waits:boolean[]=[];
  const differences:ArtifactWindowsRelativeFactsDifferenceV1[]=[{field:"mtimeNs",expected:"100",actual:"200"},{field:"ctimeNs",expected:"100",actual:"200"}];
  if(row.error==="root-identity")differences.push({field:"fileId",expected:"one",actual:"two"});
  const kind=row.error==="path-times"?"pathDescriptor":"directory",directory=row.error==="foreign-times"?"/foreign":"/root";
  const fault=row.error==="none"?undefined:row.error==="boom"?Error("boom"):new ArtifactWindowsRelativeFactsChangedErrorV1(kind,directory,differences);
  const retry=oracle.query(`
   SELECT ?1='none' OR (?1<>'boom' AND ?2='directory' AND ?3='/root' AND NOT EXISTS
     (SELECT 1 FROM json_each(?4) WHERE value NOT IN ('mtimeNs','ctimeNs'))) AS allowed
  `).get(row.error,kind,directory,JSON.stringify(differences.map(change=>change.field))) as {allowed:number};
  expect(Boolean(retry.allowed),row.id).toBe(row.outcome!=="throws");
  const binding={
   quotaSchema:{definitions:{DefaultPolicy:{const:{maximumBytes:100,minimumAvailableBytes:1,lowWaterBytes:50}}}},
   ledgerBusyLimitMsV1:row.limitMs,
   ArtifactWindowsRelativeFactsChangedErrorV1,
   repositoryLeaseDirectoryV1:()=>"/lease",resolve:(p:string)=>p,randomBytes:()=>({toString:()=>"owner"}),
   checkResourceLeaseControl:()=>{},
   acquireQueuedResourceLease:async(options:{resource:string;timeoutMs:number})=>{expect(options.timeoutMs).toBeGreaterThan(0);expect(held).toBe(false);if(row.leaseTimeout)throw Error("Resource lease timed out: "+options.resource);held=true;return{release:()=>{held=false;}};},
   openBuildGraphOptionalLedgerV1:async()=>{opens++;expect(held).toBe(true);if(row.error==="boom")throw fault;if(busy-->0)throw fault??Object.assign(Error("database is locked"),{code:"SQLITE_BUSY"});return real;}
  },run=(await loadProductFunctionsV1(source,["openOriginalGraphLedgerV1"],binding)).openOriginalGraphLedgerV1;
  const control={publish:async()=>{waits.push(held);}},started=Date.now();let result:any,failure:unknown;
  try{result=await run("/workspace",{root:"/root",image:{}},control);}catch(error){failure=error;}
  expect(waits.every(h=>!h),row.id).toBe(true);expect(held,row.id).toBe(false);expect(Date.now()-started,row.id).toBeLessThan(row.limitMs+1500);
  if(row.outcome==="throws"){expect(failure,row.id).toBe(fault);}
  else if(row.outcome==="ledger"){expect(failure,row.id).toBeUndefined();expect(result,row.id).toBe(real);}
  else{expect(failure,row.id).toBeUndefined();expect(result.unavailable,row.id).toBe(true);expect(result.observe().usedBytes,row.id).toBe(100);const reasons:string[]=[];expect(result.publish({},()=>{},(r:string)=>reasons.push(r))).toBe(false);expect(reasons).toEqual(["ledger-contention"]);expect(()=>result.retire(()=>{})).toThrow("Optional graph ledger busy");expect(()=>result.close()).not.toThrow();}
  if(row.opens!==null)expect(opens,row.id).toBe(row.opens);
 }
 }finally{oracle.close();}
});
