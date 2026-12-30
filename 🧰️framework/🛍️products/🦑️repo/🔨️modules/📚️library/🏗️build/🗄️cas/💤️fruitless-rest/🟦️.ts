/** 💤️ The rest of a store after a pass over a short volume that freed nothing: each such pass waits longer, a volume that gets shorter or a pass that frees something ends the rest at once.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py the independent model */
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.Policy.const;

/** 💤️ One rest (`Rest` of the schema): how many fruitless passes came before this one, when it ended and what was free then. */
export type CasRestV1=Readonly<{step:number;sinceMs:number;freeBytes:number}>;
/** 🌡️ What the volume says now: the time, its free bytes and the reserve the store keeps on it. */
export type CasRestFactsV1=Readonly<{nowMs:number;freeBytes:number;reserveBytes:number}>;

/** ⏳️ How long a rest lasts at most: the step of the ladder, shortened the nearer the volume is to full. Pure. */
export function casRestMillisecondsV1(step:number,freeBytes:number,reserveBytes:number):number{
 const ladder=policy.waitMilliseconds,bound=policy.shortest.find(row=>freeBytes*10000<reserveBytes*row.belowReserveBasisPoints);
 return Math.min(ladder[Math.min(step,ladder.length-1)]!,bound?.maximumMilliseconds??Number.POSITIVE_INFINITY);
}

/** 🧮️ The rest after a pass that freed `freedBytes`: none (`undefined`) when it freed enough to matter or the volume has its reserve again, else the next step. Pure.
 * @see ./🧪️tests/🟦️.ts */
export function casRestAfterPassV1(previous:CasRestV1|undefined,freedBytes:number,facts:CasRestFactsV1):CasRestV1|undefined{
 if(freedBytes>=policy.fruitfulBytes||facts.freeBytes>=facts.reserveBytes)return undefined;
 return Object.freeze({step:previous===undefined?0:previous.step+1,sinceMs:facts.nowMs,freeBytes:facts.freeBytes});
}

/** 🛌️ Whether the store still rests: not when the time is over, the clock went back, or the volume lost a step of its free space since the pass (`fallBytes`, on a nearly full volume the share `fallBasisPoints` of what was free). Pure. */
export function casRestsV1(rest:CasRestV1|undefined,facts:CasRestFactsV1):boolean{
 if(rest===undefined||facts.freeBytes>=facts.reserveBytes||facts.nowMs<rest.sinceMs)return false;
 if(rest.freeBytes-facts.freeBytes>=Math.min(policy.fallBytes,Math.ceil(rest.freeBytes*policy.fallBasisPoints/10000)))return false;
 return facts.nowMs-rest.sinceMs<casRestMillisecondsV1(rest.step,facts.freeBytes,facts.reserveBytes);
}
