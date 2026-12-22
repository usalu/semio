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

test("funded reboot identity keeps both physical identities",async()=>{
 const rows=await Bun.file(new URL("./boot-cases.json",import.meta.url)).json() as {name:string;facts:Record<string,string>;ok:boolean}[],api=await import("./🟦️.ts"),db=new Database(":memory:");
 try{for(const row of rows){const f=row.facts,sql=db.query("SELECT (?1=?2 OR ?3<>?4) AND ?5=(?1||substr(?6,instr(?6,':'))) AND ?7=(?1||substr(?8,instr(?8,':'))) AND ?9=(?2||substr(?6,instr(?6,':'))) AND ?10=(?2||substr(?8,instr(?8,':'))) AS ok").get(f.publishedDevice,f.currentDevice,f.publishedBoot,f.currentBoot,f.publishedStamp,f.publishedStamp,f.publishedBacking,f.publishedBacking,f.currentStamp,f.currentBacking) as {ok:number};expect(Boolean(sql.ok),row.name).toBe(row.ok);expect(api.fundedStageDeviceBindingV1(f as never),row.name).toBe(row.ok);}}finally{db.close();}
});

test("funded backing permits bounded concurrent allocation changes only on the same identity",async()=>{
 const rows=await Bun.file(new URL("./backing-cases.json",import.meta.url)).json(),api=await import("./🟦️.ts"),db=new Database(":memory:");
 try{for(const row of rows){const sql=db.query("SELECT ?1=?2 AND ?3>=0 AND ?3<=?5 AND ?4>=0 AND ?4<=?5 AS ok").get(row.first.backingIdentity,row.second.backingIdentity,row.first.allocatedBytes,row.second.allocatedBytes,row.maximum) as {ok:number};expect(Boolean(sql.ok),row.name).toBe(row.ok);expect(api.fundedStageBackingUnchangedV1(row.first,row.second,row.maximum),row.name).toBe(row.ok);}}finally{db.close();}
});
