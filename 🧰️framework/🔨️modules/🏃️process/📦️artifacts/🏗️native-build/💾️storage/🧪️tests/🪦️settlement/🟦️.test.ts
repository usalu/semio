import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { loadProductFunctionsV1 } from "../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./🔣️.json";
import observation from "./👁️.json";
import names from "./📂️.json";

test("finishing a funded child retirement requires its own synced parent settlement",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of cases){
   const expected=db.query("select ?1 and ?2 and ?3='retired' and ?4 and ?5 as accepted").get(+row.acceptedPhase,+row.used,row.sourcePhase,+row.boundRequest,+row.boundEnrollment) as {accepted:number};
   expect(Boolean(expected.accepted)).toBe(row.accepted);
   const request={},enrollment={},owner={};
   const actual=(await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["requireNativeStorageSettledChildRetirementV1"],{
    allocationCleanups:new WeakMap([[owner,{childRequest:request,enrollment,used:row.used,source:{phase:()=>row.sourcePhase}}]]),
    checkAcceptedPhysicalCleanupV1:()=>{if(!row.acceptedPhase)throw Error("cleanup inactive");},
   })).requireNativeStorageSettledChildRetirementV1;
   const check=()=>actual(owner,row.boundEnrollment?enrollment:{},row.boundRequest?request:{});
   if(row.accepted)expect(check).not.toThrow();
   else expect(check).toThrow();
  }
 }finally{db.close();}
});

test("ordinary retirement can observe only its exact acquired allocation phase",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of observation){
   const expected=db.query("select ?1=?2 and ?3 and ?4 as accepted").get(row.recorded,row.requested,+row.hasControl,+row.hasRequest) as {accepted:number};
   expect(Boolean(expected.accepted)).toBe(row.accepted);
   const request={},enrollment={},owner={},control={},allocation=Object.freeze({phase:row.recorded});
   const actual=(await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["readNativeStorageChildRetirementAllocationV1"],{
    allocationCleanups:new WeakMap([[owner,{source:{allocation}}]]),
    requireAcceptedPhysicalCleanupDescendantV1:(scope:object,issued:object)=>{if(scope!==enrollment||issued!==control)throw Error("foreign control");},
    checkResourceLeaseControl:()=>{},
    requireNativeStorageChildCleanupV1:(_owner:object,_enrollment:object,asked:object,_parent:object,phase:string)=>{if(asked!==request||row.recorded!==phase)throw Error("foreign claim");},
   })).readNativeStorageChildRetirementAllocationV1;
   const check=()=>actual(owner,enrollment,row.hasRequest?request:{},{},row.hasControl?control:{},row.requested);
   if(row.accepted)expect(check()).toBe(allocation);
   else expect(check).toThrow();
  }
 }finally{db.close();}
});

test("absent-child settlement refuses a reappearing original path and dangling entries",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of names){
   const oracle=db.query("select ?1='absent' and ?2='absent' as settled").get(row.initial,row.atSettlement) as {settled:number};
   expect(Boolean(oracle.settled)).toBe(row.settled);
   const request={directory:"/memory/child",allocation:"child"},owner={},enrollment={};
   let settled=false,writing=false;
   const actual=(await loadProductFunctionsV1(new URL("../../🟦️.ts",import.meta.url),["settleAbsentNativeStorageChildV1"],{
    allocationCleanups:new WeakMap([[owner,{source:{allocation:{phase:"committed"}}}]]),
    requireNativeStorageChildCleanupV1:()=>request,checkAcceptedPhysicalCleanupV1:()=>{},requireArtifactDescriptorClosureV1:()=>{},
    lstatSync:()=> (writing?row.atSettlement:row.initial)==="absent"?undefined:{},existsSync:()=>false,join:()=>"/memory/claim",dirname:()=>"/memory",
    mountedChildClaimProtocol:{filename:"claim-",suffix:".jsonl"},
    retireNativeStorageChildChargeV1:async(_owner:unknown,_source:unknown,_enrollment:unknown,authorize:()=>void)=>{writing=true;authorize();settled=true;},
   })).settleAbsentNativeStorageChildV1;
   const settle=async()=>await actual(owner,enrollment);
   if(row.settled)await expect(settle()).resolves.toBeUndefined();
   else await expect(settle()).rejects.toThrow("Actual absent original Native child required");
   expect(settled).toBe(row.settled);
  }
 }finally{db.close();}
});
