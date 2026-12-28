import schema from"../🧬️schema/🔣️.json"with{type:"json"};

/** ⏱️ The backoff of a failed background refresh per reason (`refreshBackoff` of `Server` in `../🧬️schema/🔣️.json`): the first failure waits `initialMilliseconds`, every further failure for the same reason multiplies the wait by `factorBasisPoints` / 10000, never beyond `maximumMilliseconds`. */
export const refreshBackoffPolicyV1=Object.freeze({...schema.definitions.Server.const.refreshBackoff});
/** 📐️ How the capacity request of a read is sized from the peak its predecessor measured (`readSizing` of `Server`): peak plus margin, rounded up to `roundMegabytes`, within a minimum and a maximum. */
export const readSizingPolicyV1=Object.freeze({...schema.definitions.Server.const.readSizing});

/** 🧭️ Why a graph read failed: the host warden cancelled it for memory, it died with status 137 without a warden record, the server stopped it over its grant, for lack of progress or for its length, or it failed otherwise. */
export type ReadFailureCauseV1=keyof typeof refreshBackoffPolicyV1;
export type RefreshBackoffV1=Readonly<{reason:ReadFailureCauseV1;failures:number;untilMs:number;inputs?:string;reached?:number}>;
export type RefreshBackoffPolicyV1=Readonly<Record<ReadFailureCauseV1,Readonly<{initialMilliseconds:number;factorBasisPoints:number;maximumMilliseconds:number}>>>;
export type ReadSizingPolicyV1=Readonly<{marginBasisPoints:number;minimumMegabytes:number;maximumMegabytes:number;roundMegabytes:number}>;
const KILLED_STATUS=137;

/** 🔬️ The cause of a failed read: a warden record of its process tree wins over everything, then the stop the server itself ordered, then the status 137 of a SIGKILL. */
export function classifyReadFailureV1(input:Readonly<{status:number;stopped?:"stalled"|"too-long"|"memory-overrun";wardenKilled:boolean}>):ReadFailureCauseV1{
 if(input.wardenKilled)return"memory-kill";
 if(input.stopped!==undefined)return input.stopped==="memory-overrun"?"overrun":input.stopped;
 return input.status===KILLED_STATUS?"killed":"failed";
}

/** ⏳️ The wait after the `failures`-th failure in a row for `reason`: `initial * (factor/10000)^(failures-1)` as exact integer arithmetic, capped at the maximum. */
export function backoffDelayMillisecondsV1(reason:ReadFailureCauseV1,failures:number,policy:RefreshBackoffPolicyV1=refreshBackoffPolicyV1):number{
 const row=policy[reason],steps=BigInt(Math.max(0,failures-1)),grown=BigInt(row.initialMilliseconds)*BigInt(row.factorBasisPoints)**steps/10000n**steps;
 return grown>BigInt(row.maximumMilliseconds)?row.maximumMilliseconds:Number(grown);
}

/** 🧱️ Whether a failure repeats the one before without getting anywhere: the same cause, the same inputs and no owner more done than the failed read before. */
export function refreshStuckV1(previous:RefreshBackoffV1|undefined,input:Readonly<{cause:ReadFailureCauseV1;inputs?:string;reached?:number}>):boolean{
 return previous!==undefined&&previous.reason===input.cause&&input.inputs!==undefined&&previous.inputs===input.inputs&&(input.reached??0)<=(previous.reached??0);
}

/** 🔁️ The backoff after one more failed refresh: the count goes on while the reason stays the same and starts again at one when it changes; a failure that is stuck (`refreshStuckV1`) waits at least `holdMilliseconds`. */
export function nextRefreshBackoffV1(previous:RefreshBackoffV1|undefined,input:Readonly<{cause:ReadFailureCauseV1;atMs:number;inputs?:string;reached?:number}>,policy:RefreshBackoffPolicyV1=refreshBackoffPolicyV1,holdMilliseconds:number=schema.definitions.Server.const.refreshUnchangedHoldMilliseconds):RefreshBackoffV1{
 const failures=previous?.reason===input.cause?previous.failures+1:1,delay=backoffDelayMillisecondsV1(input.cause,failures,policy);
 return Object.freeze({reason:input.cause,failures,untilMs:input.atMs+(refreshStuckV1(previous,input)?Math.max(delay,holdMilliseconds):delay),...input.inputs===undefined?{}:{inputs:input.inputs},...input.reached===undefined?{}:{reached:input.reached}});
}

/** ⏳️ Whether the backoff still holds a refresh back: until its time, and only while the inputs are the ones that failed. */
export function refreshHeldBackV1(backoff:RefreshBackoffV1|undefined,input:Readonly<{atMs:number;inputs?:string}>):boolean{
 return backoff!==undefined&&input.atMs<backoff.untilMs&&(backoff.inputs===undefined||input.inputs===undefined||backoff.inputs===input.inputs);
}

/** 📏️ The memory the next read asks the capacity gate for: the measured `peakMegabytes` plus the margin, rounded up, within the declared bounds and never above what the host can ever grant (`reachMegabytes`, rounded down to the step, but not below the declared minimum): an ask above the reach can never be admitted, so the read asks for what it can get and its farm runs narrower inside that grant instead of the gate refusing it; `undefined` while no peak is known (the read then books what it books today). */
export function readSizeMegabytesV1(peakMegabytes:number,policy:ReadSizingPolicyV1=readSizingPolicyV1,reachMegabytes?:number):number|undefined{
 if(!Number.isFinite(peakMegabytes)||peakMegabytes<=0)return undefined;
 const raised=Math.floor((Math.ceil(peakMegabytes)*policy.marginBasisPoints+9999)/10000),rounded=Math.floor((raised+policy.roundMegabytes-1)/policy.roundMegabytes)*policy.roundMegabytes,sized=Math.min(policy.maximumMegabytes,Math.max(policy.minimumMegabytes,rounded));
 if(reachMegabytes===undefined||!Number.isFinite(reachMegabytes))return sized;
 return Math.min(sized,Math.max(policy.minimumMegabytes,Math.floor(Math.max(0,reachMegabytes)/policy.roundMegabytes)*policy.roundMegabytes));
}
