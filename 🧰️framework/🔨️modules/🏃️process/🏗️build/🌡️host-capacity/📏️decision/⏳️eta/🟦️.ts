import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {committedHostMegabytesV1,describeHostBlockersV1,describeHostReasonV1,formatHostCapacityV1,hostBackfillStretchedEndV1,hostBlockersV1,hostIdleAtGateV1,hostRampSlotsV1,type HostBlockerV1,type HostCapacityPolicyV1,type HostEvaluationV1,type HostGrantV1,type HostSampleV1,type HostReasonV1,type HostWaiterV1} from "../🟦️.ts";

/** ⏳️ Whom a waiting request waits for: the live grant whose end frees what it needs, its pid and when that is expected. */
export type HostReleaseV1=Readonly<{label:string;pid:number;endsInMilliseconds:number}>;

/** 📜️ What one waiting request reports about itself: the reason, what it needs and is short of, when it can start at the earliest (`etaMilliseconds`, `null` when no estimate carries it) and on what that rests (`basis`), whom it waits for (`releasedBy`) and the grants and requests that hold it back (`blockers`, largest first). */
export type HostWaitReportV1=Readonly<{id:string;pid:number;operation:string;label?:string;waitedMilliseconds:number;reason:string;needMegabytes:number;shortMegabytes:number;etaMilliseconds:number|null;basis:"fits"|"grant-ends"|"ramp-ends"|"queue"|"host"|"unknown";releasedBy?:HostReleaseV1;blockers:readonly HostBlockerV1[]}>;

const hostReasons=new Set(["pressure-warn","pressure-critical","swap","swap-activity","files","attaches","warden-held"]);

/** ⏲️ When each live grant of ours is expected to end and what its end frees: its learned duration stretched by `wait.backfillMarginBasisPoints`, else `wait.backfillAssumedMilliseconds`; a grant past its expected end is assumed to end one assumed duration from now. The one schedule every ETA reads.
 * @see ./🧪️tests/🐍️.py */
function releaseScheduleV1(policy:HostCapacityPolicyV1,ledger:readonly HostGrantV1[],id:string,nowMs:number):readonly Readonly<{grant:HostGrantV1;endMs:number;megabytes:number}>[]{
 const assumed=policy.wait.backfillAssumedMilliseconds,rows:{grant:HostGrantV1;endMs:number;megabytes:number}[]=[];
 for(const grant of ledger){
  if(grant.id===id||grant.lentSinceMs!==undefined||grant.nestedIn!==undefined)continue;
  const expected=grant.expectedMilliseconds??assumed;
  if(expected===undefined)continue;
  const end=hostBackfillStretchedEndV1(policy,grant.resumedAtMs??grant.admittedAtMs,expected);
  const endMs=end>nowMs?end:assumed===undefined?undefined:hostBackfillStretchedEndV1(policy,nowMs,assumed);
  if(endMs!==undefined)rows.push({grant,endMs,megabytes:committedHostMegabytesV1(policy,grant,nowMs)});
 }
 return rows.sort((left,right)=>left.endMs-right.endMs||(left.grant.id<right.grant.id?-1:left.grant.id>right.grant.id?1:0));
}

/** ⏳️ Reports, for every request that waits in `evaluation`, when it can start at the earliest and who it waits for: a request that is admitted fits now (0); a request held by the host itself (pressure, swap, files, images, the warden) has no estimate; `memory` waits until the grants that end first have freed what it is short of (`needMegabytes` less the spare memory), `ramp` until enough ramping grants reached their peak for a slot to be free, `load` until the first grant that books cores ends, `queue-order` as long as the head of the line ahead of it (its estimate and the grant that frees it). Every estimate is the end the grants themselves declared (their learned duration), never a guess of the reader; without such an end there is no estimate. A pure function that every language ports as written.
 * @see ./🧪️tests/🟦️.ts
 * @see ./🦀️.rs (`wait_reports`) */
export function hostWaitReportsV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes">,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[],evaluation:HostEvaluationV1,nowMs:number):readonly HostWaitReportV1[]{
 const reports=new Map<string,HostWaitReportV1>(),rows:HostWaitReportV1[]=[];
 for(const decision of evaluation.decisions){
  const waiter=waiters.find(row=>row.request.id===decision.id);
  if(waiter===undefined||decision.verdict!=="wait")continue;
  const request=waiter.request,reason=decision.reason,need=Math.min(request.minimumMegabytes??Infinity,request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes),taken=evaluation.decisions.slice(0,evaluation.decisions.findIndex(row=>row.id===decision.id)).reduce((sum,row)=>sum+row.reservedMegabytes,0),short=Math.max(0,need-(evaluation.headroomMegabytes-taken));
  const schedule=releaseScheduleV1(policy,ledger,request.id,nowMs),blockers=hostBlockersV1(policy,ledger,waiters,evaluation,request.id,nowMs);
  const base={id:request.id,pid:waiter.pid,operation:request.operation,...request.label===undefined?{}:{label:request.label},waitedMilliseconds:Math.max(0,nowMs-waiter.arrivedAtMs),reason,needMegabytes:need,shortMegabytes:short,blockers};
  const by=(row:Readonly<{grant:HostGrantV1;endMs:number}>):HostReleaseV1=>({label:row.grant.label??`${row.grant.operation} ${row.grant.id.slice(0,6)}`,pid:row.grant.pid,endsInMilliseconds:row.endMs-nowMs});
  const done=(basis:HostWaitReportV1["basis"],row?:Readonly<{grant:HostGrantV1;endMs:number}>):HostWaitReportV1=>Object.freeze({...base,etaMilliseconds:row===undefined?null:row.endMs-nowMs,basis,...row===undefined?{}:{releasedBy:by(row)}});
  let report:HostWaitReportV1;
  if(hostReasons.has(reason))report=done("host");
  else if(reason==="memory"||reason==="starved"){
   let freed=0,found:typeof schedule[number]|undefined;
   for(const row of schedule){freed+=row.megabytes;if(freed>=short){found=row;break;}}
   report=found===undefined?done("unknown"):done("grant-ends",found);
  }else if(reason==="ramp"){
   const rampers=ledger.filter(grant=>grant.id!==request.id&&grant.lentSinceMs===undefined&&grant.nestedIn===undefined&&grant.rampSlot===true&&grant.quiet!==true&&nowMs-(grant.resumedAtMs??grant.admittedAtMs)<(grant.rampMilliseconds??policy.memory.rampMilliseconds)&&!hostIdleAtGateV1(policy,grant,nowMs)).map(grant=>({grant,endMs:(grant.resumedAtMs??grant.admittedAtMs)+(grant.rampMilliseconds??policy.memory.rampMilliseconds)})).sort((left,right)=>left.endMs-right.endMs);
   const index=rampers.length-hostRampSlotsV1(policy,host),found=rampers[Math.max(0,index)];
   report=found===undefined?done("unknown"):done("ramp-ends",found);
  }else if(reason==="load"){
   const found=schedule.find(row=>row.grant.cpu>0);
   report=found===undefined?done("unknown"):done("grant-ends",found);
  }else if(reason==="queue-order"){
   const head=rows[0];
   report=head===undefined||head.etaMilliseconds===null?done("unknown"):Object.freeze({...base,etaMilliseconds:head.etaMilliseconds,basis:"queue" as const,...head.releasedBy===undefined?{}:{releasedBy:head.releasedBy}});
  }else report=done("unknown");
  reports.set(request.id,report);rows.push(report);
 }
 return Object.freeze([...evaluation.decisions.flatMap(decision=>reports.has(decision.id)?[reports.get(decision.id)!]:[])]);
}

/** 🗣️ One report as a line of the chosen language: the reason, the wait so far, what is short, when it starts and whom it is held back by.
 * @see ./🦀️.rs (`wait_line`) */
export function describeHostWaitReportV1(language:"en"|"de",report:HostWaitReportV1):string{
 const messages=schema.definitions.Messages.const[language],eta=report.etaMilliseconds===null?formatHostCapacityV1(language,"etaUnknown",{basis:messages.etaBases[report.basis]}):report.etaMilliseconds===0?formatHostCapacityV1(language,"etaNow",{}):formatHostCapacityV1(language,"etaIn",{seconds:Math.ceil(report.etaMilliseconds/1000),label:report.releasedBy?.label??"?",pid:report.releasedBy?.pid??0});
 return formatHostCapacityV1(language,"waitReport",{id:report.id,operation:report.operation,reason:describeHostReasonV1(language,report.reason as Exclude<HostReasonV1,"fits"|"reduced"|"override"|"shrunk"|"lent"|"backfilled">),seconds:Math.round(report.waitedMilliseconds/1000),need:report.needMegabytes,short:report.shortMegabytes,eta,behind:describeHostBlockersV1(language,report.blockers)});
}
