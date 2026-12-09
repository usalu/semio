import {TEST_WARDEN_POLICY_V1} from "../🎛️policy/🟦️.ts";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import fixture from "./churn-footprint.json";

test("swap churn bounds only the growing pause preference",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select case when ?1 or (?2 and ?3 <= ?4) or ?5 then 1 else 0 end as pauses");
  for(const entry of fixture.cases){
   const subject={...fixture.subject,...entry,id:"browser",pid:69682} as HostWardenSubjectV1;
   const result=decideHostMemorySafetyV1(TEST_WARDEN_POLICY_V1,fixture.host as HostWardenHostV1,[subject],{swapSustained:true});
   const action=result.suspend.includes(subject.id)?"suspend":result.terminate.some(item=>item.id===subject.id)?"cancel":null;
   expect(result.trigger,entry.name).toBe("swap-churn");
   expect(action,entry.name).toBe(entry.action);
   expect(oracle.get(Number("capCritical" in entry&&entry.capCritical),1,entry.megabytes,TEST_WARDEN_POLICY_V1.suspendFootprintMaximumMegabytes,Number(entry.megabytes<=entry.grantMegabytes)),entry.name).toEqual({pauses:Number(entry.action==="suspend")});
  }
 }finally{db.close();}
});

test("large growing browser is selected before unrelated over-grant Vite",()=>{
 const browser={...fixture.subject,id:"browser",pid:69682,kind:"browser",lastResort:false,megabytes:7420,grantMegabytes:3072} as HostWardenSubjectV1;
 const root={...fixture.subject,id:"root",pid:37638,megabytes:8102,grantMegabytes:3072} as HostWardenSubjectV1;
 const vite={...fixture.subject,id:"vite",pid:60308,megabytes:1316,grantMegabytes:768,growing:false} as HostWardenSubjectV1;
 const result=decideHostMemorySafetyV1(TEST_WARDEN_POLICY_V1,fixture.host as HostWardenHostV1,[vite,root,browser],{swapSustained:true});
 expect(result.trigger).toBe("swap-churn");
 expect(result.terminate.map(item=>item.id)).toEqual(["browser"]);
 expect(result.suspend).toEqual([]);
});
