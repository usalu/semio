import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🪂️ The authored policy of the backfill horizon (`Policy` of the schema, `wait.backfill` of the host capacity policy). */
export type HostBackfillPolicyV1=Readonly<{horizonMarginBasisPoints:number;overdueBasisPoints:number;maximumBasisPoints:number;durationQuantileBasisPoints:number;minimumSamples:number}>;
/** 🏃️ One running grant as the horizon sees it (`Running` of the schema): what it is charged, how long it runs and, when its class measured one, how long it is expected to run. */
export type HostBackfillRunningV1=Readonly<{megabytes:number;ageMilliseconds:number;durationMilliseconds?:number}>;
/** 📋️ Everything the delay test reads (`Facts` of the schema). */
export type HostBackfillFactsV1=Readonly<{needMegabytes:number;spareMegabytes:number;drainedMegabytes:number;backfilledMegabytes:number;candidateMegabytes:number;candidateDurationMilliseconds?:number;running:readonly HostBackfillRunningV1[]}>;
/** ⚖️ The answer of the delay test (`Verdict` of the schema). */
export type HostBackfillVerdictV1=Readonly<{admit:boolean;reason:typeof schema.definitions.Verdict.properties.reason.enum[number];headStartMilliseconds:number|null}>;

/** ⏳️ How long a running grant is expected to run on: the rest of its learned duration, and a share of that duration more once it outlived it; undefined for a grant whose class measured none. A pure function every language ports as written.
 * @see ../🧪️tests/🪁️backfill-horizon/🐍️.py */
export function hostBackfillRemainingMillisecondsV1(policy:HostBackfillPolicyV1,grant:HostBackfillRunningV1):number|undefined{
 if(grant.durationMilliseconds===undefined)return undefined;
 return grant.ageMilliseconds<grant.durationMilliseconds?grant.durationMilliseconds-grant.ageMilliseconds:Math.floor(grant.durationMilliseconds*policy.overdueBasisPoints/10000);
}

/** 🕰️ The time until the running grants that carry a learned duration have freed what the head lacks (`need` less the `spare`), in the order they end; 0 when nothing is lacking, null when those grants never free it. A pure function.
 * @see ../🧪️tests/🪁️backfill-horizon/🐍️.py */
export function hostBackfillHeadStartMillisecondsV1(policy:HostBackfillPolicyV1,facts:Pick<HostBackfillFactsV1,"needMegabytes"|"spareMegabytes"|"running">):number|null{
 let lacking=facts.needMegabytes-facts.spareMegabytes;
 if(lacking<=0)return 0;
 const ending=facts.running.flatMap(grant=>{const remaining=hostBackfillRemainingMillisecondsV1(policy,grant);return remaining===undefined?[]:[{remaining,megabytes:grant.megabytes}];}).sort((left,right)=>left.remaining-right.remaining);
 for(const grant of ending){lacking-=grant.megabytes;if(lacking<=0)return grant.remaining;}
 return null;
}

/** 🪂️ Whether a request that fits the spare memory may run ahead of a head of the line that does not fit yet: only when it cannot delay the head. The head starts when the running grants of known duration have freed what it lacks; a request whose expected duration, with the margin, ends before that runs and returns its memory first, so the head starts exactly when it would have anyway; a request of unknown duration, or one that would outlast the head's start, waits, and so does every request once the memory admitted ahead of the head since it arrived, with the request, would exceed the share of the memory the host could give out once everything ended (so the head is admitted as soon as the grants that ran when it arrived end, however many small requests ran ahead). A pure function every language ports as written.
 * @see ../🧪️tests/🪁️backfill-horizon/🐍️.py
 * @see ../🧪️tests/🪁️backfill-horizon/🧫️fixtures/🔣️.json */
export function hostBackfillV1(policy:HostBackfillPolicyV1,facts:HostBackfillFactsV1):HostBackfillVerdictV1{
 const start=hostBackfillHeadStartMillisecondsV1(policy,facts),refuse=(reason:HostBackfillVerdictV1["reason"]):HostBackfillVerdictV1=>Object.freeze({admit:false,reason,headStartMilliseconds:start});
 if(facts.needMegabytes-facts.spareMegabytes<=0)return refuse("head-fits");
 if(facts.backfilledMegabytes+facts.candidateMegabytes>Math.floor(facts.drainedMegabytes*policy.maximumBasisPoints/10000))return refuse("bound");
 if(facts.candidateDurationMilliseconds===undefined)return refuse("unknown-duration");
 if(start===null)return refuse("unknown-head");
 if(facts.candidateDurationMilliseconds*(10000+policy.horizonMarginBasisPoints)>start*10000)return refuse("overlap");
 return Object.freeze({admit:true,reason:"horizon",headStartMilliseconds:start});
}
