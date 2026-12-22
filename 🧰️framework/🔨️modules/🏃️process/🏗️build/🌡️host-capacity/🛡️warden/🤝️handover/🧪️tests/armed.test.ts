import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import cases from "./armed.json";
import {awaitWardenSuccessorV1,createWardenOfferV1} from "../🟦️.ts";
import linuxBirthCases from "./linux-birth.json" with {type:"json"};
import {linuxBirthHandoverResult} from "./linux-birth.ts";

for(const row of linuxBirthCases)test(row.name,async()=>{
 expect(await linuxBirthHandoverResult(row)).toBe(row.claim);
});


const code="0123456789abcdef",owner={pid:10,start:"birth"},claim={parent:owner.pid,start:owner.start,code,deadline:500},child=20;
const ajv=new Ajv(),validClaim=ajv.compile(schema.$defs.OwnerClaim),validReady=ajv.compile(schema.$defs.Ready),validArm=ajv.compile(schema.$defs.Arm),validArmed=ajv.compile(schema.$defs.Armed);
const db=new Database(":memory:");
const oracle=db.query("SELECT ?1=1 AND ?2=1 AND ?3=1 AS armed, ?1=1 AND ?2=1 AND ?3=1 AND ?4=1 AND ?5=1 AS claims");
for(const row of cases)test(`owned automatic Warden handover: ${row.name}`,async()=>{
 let time=10,phase="ready",observed=0,ack=false,waited=0;
 const stop=new AbortController();
 const ownerIsValid=row.initial==="exact",armIsValid=row.arm==="exact",sourceAndBirthValid=row.armFence==="exact",lockGone=row.settlement==="gone";
 const unchanged=row.settlement!=="source";
 const result=await awaitWardenSuccessorV1(JSON.stringify(claim),500,{
  pid:child,now:()=>time,parent:()=>row.initial==="wrong parent"?99:owner.pid,startOf:()=>row.initial==="wrong birth"?"reused":owner.start,
  birth:()=>phase==="settled"&&(lockGone||row.settlement==="source")?"gone":phase==="arm"&&row.armFence==="reused"?54321:12345,
  source:()=>phase==="arm"&&row.armFence==="source"||phase==="settled"&&!unchanged?"fedcba9876543210":code,
  lock:()=>phase!=="settled"?owner:row.settlement==="competitor"?{pid:45,start:"other"}:undefined,
  waitArm:async(ready)=>{
   expect(validReady(ready)).toBe(true);observed++;phase="arm";
   if(row.arm==="cancel"){stop.abort();return;}
   if(row.arm==="missing")return;
   if(row.arm==="late")time=500;
   const arm={...ready,kind:"warden-release-v1",pid:row.arm==="wrong child"?21:child};
   expect(validArm(arm)).toBe(true);return arm;
  },
  sendArmed:armed=>{
   expect(validArmed(armed)).toBe(true);ack=true;return true;
  },
  sleep:async()=>{
   waited++;phase="settled";
   if(row.settlement==="not exited"&&waited>1)time=500;
  },
 },stop.signal);
 expect(validClaim(claim)).toBe(true);
 const verdict=oracle.get(+ownerIsValid,+armIsValid,+sourceAndBirthValid,+lockGone,+unchanged) as {armed:number;claims:number};
 expect(observed).toBe(+ownerIsValid);
 expect(ack).toBe(Boolean(verdict.armed));
 expect(result===code).toBe(Boolean(verdict.claims));
 expect(result===code).toBe(row.claims);
});

test("arming the successor never releases the predecessor on a transport callback alone",()=>{
 let callback:((error:Error|null)=>void)|undefined;
 const offer=createWardenOfferV1({pid:child,live:()=>true,send:(message,done)=>{expect(validArm(message)).toBe(true);callback=done;},disconnect:()=>{}},owner,code,100);
 const fields={pid:child,parent:owner.pid,start:owner.start,code};
 expect(offer.receive({kind:"warden-ready-v1",...fields},1)).toBe(true);
 offer.release();callback?.(null);expect(offer.state()).toBe("sending");
 expect(offer.receive({kind:"warden-armed-v1",...fields,pid:21},2)).toBe(false);expect(offer.state()).toBe("failed");
});

test("handover wire schemas reject malformed and extra identity fields",()=>{
 const fields={pid:child,parent:owner.pid,start:owner.start,code};
 for(const [validate,kind] of [[validReady,"warden-ready-v1"],[validArm,"warden-release-v1"],[validArmed,"warden-armed-v1"]] as const){
  const value={kind,...fields};
  expect(validate(value)).toBe(true);
  expect(validate({...value,extra:true})).toBe(false);
  expect(validate({...value,pid:0})).toBe(false);
  expect(validate({...value,start:""})).toBe(false);
  expect(validate({...value,code:"invalid"})).toBe(false);
 }
 expect(validClaim({...claim,extra:true})).toBe(false);
 expect(validClaim({...claim,deadline:0})).toBe(false);
});
