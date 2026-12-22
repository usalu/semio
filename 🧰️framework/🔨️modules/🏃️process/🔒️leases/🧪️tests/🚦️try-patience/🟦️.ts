import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import policy from "../../🧭️order/🔣️policy.json";
import corpus from "./🔣️.json";

/** 🚦️ Contract: a try-acquisition (timeout 0) is immediate for its resource and patient at the directory admission gate. A gate busy for a moment is waited out, a conflicting holder of the resource is refused without waiting, and a gate busy for longer than the patience ends in the typed refusal. SQLite holds the gate here.
 * @see ../../🧭️order/🧬️schema/🔣️.json the gate policy */
const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"try-patience-")),file=join(root,"policy.json"),patience=corpus.gatePatienceMilliseconds;
writeFileSync(file,JSON.stringify({...policy,gate:{...policy.gate,admissionPatienceMilliseconds:patience}}));
process.env.SEMIO_LEASE_ORDER_POLICY=file;process.env.SEMIO_LEASE_ORDER="off";
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test("a try-acquisition waits for the shared gate and never for the holder of its resource",async()=>{
 const {acquireResourceLease,resourceLeasePathV1,ResourceLeaseTimeoutErrorV1}=await import("../../🟦️.ts");
 const signal=new AbortController().signal;
 for(const [index,row] of corpus.cases.entries()){
  const directory=join(root,String(index)),request={directory,resource:corpus.resource,signal,timeoutMs:0};
  (await acquireResourceLease({...request,mode:"exclusive"})).release();
  const held=row.held===null?undefined:await acquireResourceLease({...request,mode:row.held as "shared"|"exclusive"});
  const gate=new Database(resourceLeasePathV1(directory,"resource-directory-admission:v1"),{readwrite:true,create:false});
  let locked=false;const unlock=()=>{if(locked){gate.exec("ROLLBACK");locked=false;}};
  if(row.gateBusyMilliseconds!==0){gate.exec("PRAGMA busy_timeout=0;BEGIN EXCLUSIVE");locked=true;}
  const timer=row.gateBusyMilliseconds?setTimeout(unlock,row.gateBusyMilliseconds):undefined,started=Date.now();
  try{
   const outcome=await acquireResourceLease({...request,mode:row.requested as "shared"|"exclusive"}).then(lease=>{lease.release();return "acquired";},error=>{if(!(error instanceof ResourceLeaseTimeoutErrorV1))throw error;return "refused";});
   const elapsed=Date.now()-started;
   expect(outcome,row.name).toBe(row.outcome==="acquired"?"acquired":"refused");
   if(row.outcome==="held")expect(elapsed,row.name).toBeLessThan((row.gateBusyMilliseconds??0)+patience/2);
   if(row.outcome==="gate")expect(elapsed,row.name).toBeGreaterThanOrEqual(patience-60);
  }finally{clearTimeout(timer);unlock();gate.close(true);held?.release();}
 }
});
