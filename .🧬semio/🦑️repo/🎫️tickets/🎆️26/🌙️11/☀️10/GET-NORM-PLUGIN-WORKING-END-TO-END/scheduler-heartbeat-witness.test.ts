import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {SCHEDULER_POLICY_V1,applySchedulerEventV1,decideTickV1,replaySchedulerV1,schedulerTicketStateV1,type JobRequestV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";
import {verifiedWaitingHeartbeatV1} from "./scheduler-heartbeat-witness.ts";
import schema from "./scheduler-contention.schema.json" with {type:"json"};
import fixture from "./scheduler-contention.fixture.json" with {type:"json"};
import witnessSchema from "./scheduler-heartbeat-witness.schema.json" with {type:"json"};

const at=1000000+fixture.waitMs,base=1000000,request:JobRequestV1={id:"ticket",agent:"fixture",workspace:"fixture",class:"compile",priority:"agent",depth:0,key:"held-source",estimate:{class:"compile",floorMegabytes:1,limitMegabytes:64},process:{pid:12345,start:"original"}};
function state(){return replaySchedulerV1(SCHEDULER_POLICY_V1,[{type:"submitted",at:base,jobId:"job",request},{type:"started",at:base,jobId:"job",runner:"ticket",reserveMegabytes:64}]);}
const host={budgetMegabytes:4096};

test("ticket witness prototype renews only exact live queued ownership before production expiry",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);const db=new Database(":memory:"),oracle=db.query("SELECT ?1 AND ?2 AND ?3 AND ?4 AND ?5 AS renew");
 for(const row of fixture.cases){
  const original=state(),generation=original.jobs.job!.seq,witness={ticket:row.ticketMatches?"ticket":"other",jobId:"job",generation:generation+Number(!row.generationMatches),pid:12345,start:row.startMatches?"original":"reused",observedAt:row.fresh?at-1000:at-fixture.timeoutMs};
  expect(new Ajv().validate(witnessSchema,witness)).toBe(true);
  const expected=oracle.get(Number(row.alive),Number(row.startMatches),Number(row.ticketMatches),Number(row.generationMatches),Number(row.fresh)) as {renew:number};
  const event=verifiedWaitingHeartbeatV1(original,witness,at,fixture.timeoutMs,()=>row.alive);
  expect(Boolean(event)).toBe(Boolean(expected.renew));expect(Boolean(event)).toBe(row.renew);
  if(event)applySchedulerEventV1(SCHEDULER_POLICY_V1,original,event);
  for(const entry of decideTickV1(SCHEDULER_POLICY_V1,original,at,host))applySchedulerEventV1(SCHEDULER_POLICY_V1,original,entry);
  expect(schedulerTicketStateV1(SCHEDULER_POLICY_V1,original,"ticket",at).status).toBe(row.renew?"running":"finished");
 }
 db.close();
});

test("ticket witness prototype refuses malformed, future, missing, cancelled and replaced evidence",()=>{
 const original=state(),witness={ticket:"ticket",jobId:"job",generation:original.jobs.job!.seq,pid:12345,start:"original",observedAt:at-1},verify=()=>true;
 for(const bad of [null,{}, {...witness,extra:true}, {...witness,observedAt:at+1}, {...witness,pid:0}, {...witness,start:""}])expect(verifiedWaitingHeartbeatV1(original,bad,at,fixture.timeoutMs,verify)).toBeUndefined();
 expect(verifiedWaitingHeartbeatV1(original,witness,at,fixture.timeoutMs,()=>false)).toBeUndefined();
 expect(verifiedWaitingHeartbeatV1(original,witness,at,fixture.timeoutMs,()=>{throw Error("unreadable witness");})).toBeUndefined();
 const cancelled=state();applySchedulerEventV1(SCHEDULER_POLICY_V1,cancelled,{type:"cancelled",at:base+1,ticket:"ticket"});expect(verifiedWaitingHeartbeatV1(cancelled,witness,at,fixture.timeoutMs,verify)).toBeUndefined();
 const replaced=state();applySchedulerEventV1(SCHEDULER_POLICY_V1,replaced,{type:"lost",at,ticket:"ticket"});expect(verifiedWaitingHeartbeatV1(replaced,witness,at,fixture.timeoutMs,verify)).toBeUndefined();
});
