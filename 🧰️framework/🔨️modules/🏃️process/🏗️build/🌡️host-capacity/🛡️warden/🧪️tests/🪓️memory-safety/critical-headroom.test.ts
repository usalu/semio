import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {HOST_WARDEN_POLICY_V1,type HostWardenHostV1} from "../../🟦️.ts";
import {decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import fixture from "./critical-headroom.json";

test("critical paging below the host guard line reclaims managed work even if it cannot clear the whole deficit",()=>{
 const policy=HOST_WARDEN_POLICY_V1,db=new Database(":memory:");
 const subjects=fixture.subjects.map(subject=>({...subject,rank:50,elapsedSeconds:60,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true}));
 try{
  const oracle=db.query(`SELECT (?1='critical' AND ?2>=?3 AND ?4 < min(?5,max(?6,?7 * ?8 / 10000))) AS cancel`);
  for(const entry of fixture.cases){
   const {availableMegabytes,pressure,swapOutMegabytesPerSecond}=entry;
   const host={...fixture.host,availableMegabytes,pressure,swapOutMegabytesPerSecond} as HostWardenHostV1;
   const result=decideHostMemorySafetyV1(policy,host,subjects,{swapSustained:false});
   expect(oracle.get(pressure,swapOutMegabytesPerSecond,policy.memoryChurnMegabytesPerSecond,availableMegabytes,policy.guardMaximumMegabytes,policy.guardMinimumMegabytes,host.totalMegabytes,policy.guardBasisPoints),entry.name).toEqual({cancel:Number(entry.cancel)});
   expect(result.terminate.map(victim=>victim.id),entry.name).toEqual(entry.cancel?["build"]:[]);
   expect(result.suspend,entry.name).toEqual([]);
  }
 }finally{db.close();}
});
