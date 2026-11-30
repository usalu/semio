import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪫️ The declared retention budget of the graph worker: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const RETENTION_POLICY_V1=Object.freeze(structuredClone(schema.definitions.Policy.const));

/** 🪫️ The megabytes an idle resident process may keep: its share of the physical memory of the host, within the declared minimum and maximum.
 * @see ./🧪️tests/🟦️.ts */
export function idleBudgetMegabytesV1(hostMegabytes,policy=RETENTION_POLICY_V1){
 const share=Number.isFinite(hostMegabytes)&&hostMegabytes>0?Math.floor(hostMegabytes*policy.idleShareBasisPoints/10000):policy.idleMaximumMegabytes;
 return Math.min(policy.idleMaximumMegabytes,Math.max(policy.idleMinimumMegabytes,share));
}

/** 🎯️ Whether the charged peak of a cold load meets the declared target; a peak that is not a finite number never does.
 * @see ./🧬️schema/🔣️.json */
export function coldLoadWithinTargetV1(peakMegabytes,policy=RETENTION_POLICY_V1){
 return Number.isFinite(peakMegabytes)&&peakMegabytes<=policy.coldLoadPeakTargetMegabytes;
}

/** 🪫️ One look at a held reservation: `previous` is what the last look answered (nothing at the first), the observation is the megabytes the worker tree holds now. A tree under `belowBasisPoints` of the granted megabytes for `afterMilliseconds` gives back what the reservation holds above the highest observation of that time plus the margin (never below the floor, only when that is at least `minimumGivenMegabytes` and fewer than `maximumShrinks` cuts were made); any observation at or above the line starts the time again. Answers the state for the next look and, when the reservation is to be cut, the megabytes it keeps.
 * @see ./🧪️tests/🟦️.ts */
export function reservationWatchV1(previous,{grantedMegabytes,observedMegabytes,nowMs,shrinks=0},policy=RETENTION_POLICY_V1){
 if(!(grantedMegabytes>0)||!Number.isFinite(observedMegabytes)||observedMegabytes<0||shrinks>=policy.maximumShrinks)return Object.freeze({state:undefined});
 if(observedMegabytes*10000>=grantedMegabytes*policy.belowBasisPoints)return Object.freeze({state:undefined});
 const state=previous===undefined?{sinceMs:nowMs,peakMegabytes:observedMegabytes}:{sinceMs:previous.sinceMs,peakMegabytes:Math.max(previous.peakMegabytes,observedMegabytes)};
 if(nowMs-state.sinceMs<policy.afterMilliseconds)return Object.freeze({state:Object.freeze(state)});
 const keepMegabytes=Math.max(policy.floorMegabytes,Math.ceil(state.peakMegabytes*policy.marginBasisPoints/10000));
 return grantedMegabytes-keepMegabytes>=policy.minimumGivenMegabytes?Object.freeze({state:undefined,keepMegabytes}):Object.freeze({state:Object.freeze(state)});
}
