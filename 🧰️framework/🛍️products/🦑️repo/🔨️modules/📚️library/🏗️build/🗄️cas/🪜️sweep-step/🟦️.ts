import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪜️ How the step of the unreferenced sweep follows the garbage that waits (single source: the sibling schema document, definition `SweepStep`). */
export type CasSweepStepPolicyV1=Readonly<{version:1;growthFactor:number;shrinkBelowShare:number;fullShare:number;ceilingBytes:number}>;
/** 🪜️ The declared sweep step policy of the schema. */
export const CAS_SWEEP_STEP_V1:CasSweepStepPolicyV1=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.SweepStep.const)) as CasSweepStepPolicyV1);

/** 🪜️ What one finished sweep tells: the step it was given, the bytes it freed and whether it ran to its end (`undefined` outcome: it failed or was refused, so nothing is learnt). */
export type CasSweepOutcomeV1=Readonly<{freedBytes:number;complete:boolean}>|undefined;

/** 🪜️ The step of the next sweep: unchanged when the last one learnt nothing; grown by `growthFactor` (never above `ceilingBytes`) when it freed `fullShare` of its step, so garbage that arrives faster than a bounded step per walk is caught within a few walks; returned towards `baseBytes` when it freed less than `shrinkBelowShare` of its step. */
export function casNextSweepStepV1(stepBytes:number,outcome:CasSweepOutcomeV1,baseBytes:number,policy:CasSweepStepPolicyV1=CAS_SWEEP_STEP_V1):number{
 if(outcome===undefined||!outcome.complete)return stepBytes;
 if(outcome.freedBytes>=stepBytes*policy.fullShare)return Math.min(Math.max(policy.ceilingBytes,baseBytes),Math.ceil(stepBytes*policy.growthFactor));
 if(outcome.freedBytes<stepBytes*policy.shrinkBelowShare)return Math.max(baseBytes,Math.floor(stepBytes/policy.growthFactor));
 return stepBytes;
}
