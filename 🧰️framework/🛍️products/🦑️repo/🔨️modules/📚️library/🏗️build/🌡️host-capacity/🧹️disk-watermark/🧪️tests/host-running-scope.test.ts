import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./host-running-scope.json" with {type:"json"};
import {createDiskWatermarkV1} from "../🎛️controller/🟦️.ts";
import {DISK_WATERMARK_POLICY_V1} from "../🟦️.ts";

const G=1024**3,policy=DISK_WATERMARK_POLICY_V1,marks={source:"machine-file" as const,value:{soft:{bytes:30*G,percent:100},hard:{bytes:10*G,percent:100},hysteresis:{bytes:G,percent:100}}};

test("a running hard host reclaim never escalates itself, while a soft reclaim can escalate",async()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){
  let at=1000,free=row.initialFreeGiB*G,starts=0;
  const controller=createDiskWatermarkV1({policy:{...policy,reclaimMode:"enforce"},platform:"darwin",pid:1,facts:()=>({partition:"/",totalBytes:1000*G,freeBytes:free,...row.inodeEmergency?{totalFiles:100000000,freeFiles:0}:{}}),now:()=>at,override:()=>marks,lease:()=>()=>{},write:()=>{},publish:()=>{},run:request=>new Promise(resolve=>{starts++;request.signal.addEventListener("abort",()=>resolve({exitCode:null}),{once:true});})});
  try{
   controller.tick("enforce");expect(starts,row.name).toBe(1);
   const initial=controller.state().gc.level;free=row.afterFreeGiB*G;at+=policy.escalateStallMilliseconds+1;controller.tick("enforce");
   const oracle=db.query("select case when ? = 'soft' then 1 else 0 end as escalated").get(initial) as {escalated:number};
   expect(oracle.escalated,row.name).toBe(row.expectedEscalations);
   expect(controller.state().counters.escalated,row.name).toBe(oracle.escalated);
   expect(starts,row.name).toBe(1);
  }finally{await controller.stop();}
 }}finally{db.close();}
});
