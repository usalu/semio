import type {SchedulerEventV1,SchedulerStateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";

/** 🧾️ Proposed bounded evidence for one heartbeat blocked at the writer queue. */
export type WaitingHeartbeatV1=Readonly<{ticket:string;jobId:string;generation:number;pid:number;start:string;observedAt:number}>;

/** 🛂️ Only an exact live running owner with fresh independently verified wait custody may renew. */
export function verifiedWaitingHeartbeatV1(state:SchedulerStateV1,value:unknown,at:number,maximumAgeMs:number,verify:(witness:WaitingHeartbeatV1)=>boolean):SchedulerEventV1|undefined{
 if(!value||typeof value!=="object"||Array.isArray(value)||!Number.isSafeInteger(at)||!Number.isSafeInteger(maximumAgeMs)||maximumAgeMs<=0)return;
 const row=value as Record<string,unknown>,keys=["ticket","jobId","generation","pid","start","observedAt"];
 const text=(value:unknown)=>typeof value==="string"&&value.length>0&&value.length<=256&&Array.from(value).length<=128;
 if(Object.keys(row).length!==keys.length||keys.some(key=>!Object.hasOwn(row,key))||!text(row.ticket)||!text(row.jobId)||!text(row.start)||!Number.isSafeInteger(row.pid)||Number(row.pid)<=0||Number(row.pid)>4294967295||!Number.isSafeInteger(row.generation)||Number(row.generation)<=0||!Number.isSafeInteger(row.observedAt)||Number(row.observedAt)<0)return;
 const witness=Object.freeze({...row}) as WaitingHeartbeatV1,job=state.jobs[witness.jobId],ticket=job?.tickets[witness.ticket];
 if(witness.observedAt>at||at-witness.observedAt>=maximumAgeMs||!job||job.status!=="running"||job.runner!==witness.ticket||job.seq!==witness.generation||state.ticketJob[witness.ticket]!==job.id||!ticket||ticket.state!=="live"||ticket.lastSeen>witness.observedAt||ticket.process?.pid!==witness.pid||ticket.process.start!==witness.start)return;
 try{if(!verify(witness))return;}catch{return;}
 return Object.freeze({type:"heartbeat",at:witness.observedAt,ticket:witness.ticket});
}
