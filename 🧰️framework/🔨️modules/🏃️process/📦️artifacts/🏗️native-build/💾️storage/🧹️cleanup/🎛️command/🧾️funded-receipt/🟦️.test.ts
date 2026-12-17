import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {requirePublishedNativeFundedStageAllocationV1} from "./🟦️.ts";
import cases from "./🔣️cases.json" with {type:"json"};

test("published funded stage matches its exact committed parent allocation",()=>{
 const db=new Database(":memory:"),oracle=db.query("SELECT ?1='committed' AND ?2='repository:darwin-rust-substrate' AND ?3 AND ?4 AND ?5 AND ?6 AND ?7 AS accepted");
 try{for(const row of cases){
  const request={allocation:"a",parentIdentity:"p",policySha256:"hash",maximumPhysicalBytes:100};
  const publication={allocation:row.allocation?"a":"b",parentIdentity:row.parent?"p":"other",policySha256:"hash",totalChargeBytes:row.charge?110:111,allocatedBytes:row.allocatedWithin?100:101};
  const allocation={id:"a",owner:row.owner,kind:"compiler-state",phase:row.phase,bytes:110,child:row.sameRequest?request:{...request}};
  let accepted=true;
  try{requirePublishedNativeFundedStageAllocationV1(publication as never,request as never,allocation as never);}catch{accepted=false;}
  const expected=oracle.get(row.phase,row.owner,row.sameRequest,row.allocation,row.parent,row.charge,row.allocatedWithin) as {accepted:number};
  expect(accepted,row.id).toBe(Boolean(expected.accepted));expect(accepted,row.id).toBe(row.accepted);
 }}finally{db.close();}
});
