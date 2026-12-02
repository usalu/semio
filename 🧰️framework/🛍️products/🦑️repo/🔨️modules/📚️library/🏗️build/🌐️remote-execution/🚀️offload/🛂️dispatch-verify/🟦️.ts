import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📜️ The authored numbers of the verified dispatch. */
export const DISPATCH_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 📦️ The unit to place: its action key (never changed by a fallback), what it requires, its exact toolchain and predicted need. */
export type DispatchUnitV1=Readonly<{actionKey:string;requires:readonly string[];toolchain:string;needMegabytes:number}>;
/** 👷️ What a worker reports about itself. */
export type DispatchWorkerV1=Readonly<{id:string;capabilities:readonly string[];toolchain:string|null}>;
/** 🔁️ The outcome of the small portable round-trip task (upload, run, download, compare) against the worker's content store. */
export type DispatchProbeV1=Readonly<{casRoundTrip:"ok"|"failed"|"not-run";milliseconds:number;detail:string}>;
/** 🎯️ The verdict: offload, or local with the same action key, the fallback queue and the exact rejection reason. */
export type DispatchVerdictV1=Readonly<{actionKey:string;verdict:"offload"|"local";reason:"verified"|"cheap-unit"|"capability-missing"|"toolchain-mismatch"|"cas-failed"|"cas-not-run"|"probe-timeout";detail:string;fallback:"none"|"local-queue";probeMilliseconds:number}>;

/** 🛂️ Verifies a worker before an expensive unit is assigned: capabilities first (every required one), then the exact toolchain, then the content-store round-trip within the bound. The first failing check rejects; the rejection keeps the action key and falls back to the measured local queue. A cheap unit offloads without a probe. A pure function every language ports as written.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function verifyDispatchV1(unit:DispatchUnitV1,worker:DispatchWorkerV1,probe:DispatchProbeV1,policy:typeof DISPATCH_POLICY_V1=DISPATCH_POLICY_V1):DispatchVerdictV1{
 const answer=(verdict:"offload"|"local",reason:DispatchVerdictV1["reason"],detail:string):DispatchVerdictV1=>Object.freeze({actionKey:unit.actionKey,verdict,reason,detail,fallback:verdict==="local"?"local-queue":"none",probeMilliseconds:probe.milliseconds});
 if(unit.needMegabytes<policy.expensiveMegabytes)return answer("offload","cheap-unit","");
 const missing=unit.requires.filter(need=>!worker.capabilities.includes(need));
 if(missing.length>0)return answer("local","capability-missing",[...missing].sort().join(","));
 if(worker.toolchain!==unit.toolchain)return answer("local","toolchain-mismatch",`${worker.toolchain??"none"} (wanted ${unit.toolchain})`);
 if(probe.casRoundTrip==="not-run")return answer("local","cas-not-run","");
 if(probe.casRoundTrip==="failed")return answer("local","cas-failed",probe.detail);
 if(probe.milliseconds>policy.probeBoundMilliseconds)return answer("local","probe-timeout","");
 return answer("offload","verified","");
}

/** 🗣️ Renders a verdict in the given language (English first, German second). */
export function describeDispatchV1(language:"en"|"de",worker:string,verdict:DispatchVerdictV1):string{
 const values:Readonly<Record<string,string|number>>={key:verdict.actionKey,worker,detail:verdict.detail,millis:verdict.probeMilliseconds};
 return schema.definitions.Messages.const[language][verdict.reason].replace(/\{([a-z]+)\}/gu,(match,key:string)=>key in values?String(values[key]):match);
}

/** ⏱️ One state change of a unit: queued, running (the tool is active), suspended or done. */
export type DispatchEventV1=Readonly<{atMs:number;state:"queued"|"running"|"suspended"|"done"}>;
/** 📊️ What the operator reads: queue delay, active tool time, suspension, cache hits and the exact offload rejection. */
export type DispatchReportV1=Readonly<{actionKey:string;queueMilliseconds:number;activeMilliseconds:number;suspendedMilliseconds:number;cacheHits:number;offload:Pick<DispatchVerdictV1,"verdict"|"reason"|"detail">}>;

/** 📊️ Measures a unit from its state changes (each state lasts until the next event; `done` ends the measurement) and names the offload verdict with its exact reason. Events are taken in time order.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function reportDispatchV1(verdict:DispatchVerdictV1,events:readonly DispatchEventV1[],cacheHits:number):DispatchReportV1{
 const totals={queued:0,running:0,suspended:0,done:0},ordered=[...events].sort((a,b)=>a.atMs-b.atMs);
 for(let index=0;index+1<ordered.length;index++)totals[ordered[index]!.state]+=ordered[index+1]!.atMs-ordered[index]!.atMs;
 return Object.freeze({actionKey:verdict.actionKey,queueMilliseconds:totals.queued,activeMilliseconds:totals.running,suspendedMilliseconds:totals.suspended,cacheHits,offload:{verdict:verdict.verdict,reason:verdict.reason,detail:verdict.detail}});
}

/** 🗣️ Renders a report in the given language, naming where the unit ran and the exact reason when it stayed local. */
export function describeDispatchReportV1(language:"en"|"de",report:DispatchReportV1):string{
 const route=report.offload.verdict==="offload"?(language==="en"?"offloaded":"ausgelagert"):`${language==="en"?"local, offload rejected":"lokal, Auslagerung abgelehnt"}: ${report.offload.reason}${report.offload.detail===""?"":` (${report.offload.detail})`}`;
 const values:Readonly<Record<string,string|number>>={key:report.actionKey,queue:report.queueMilliseconds,active:report.activeMilliseconds,suspended:report.suspendedMilliseconds,hits:report.cacheHits,route};
 return schema.definitions.ReportTexts.const[language].replace(/\{([a-z]+)\}/gu,(match,key:string)=>key in values?String(values[key]):match);
}
