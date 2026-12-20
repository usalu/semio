import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧊️ What is known of the process that holds the collector lock (single source: the sibling schema document, definition `HolderFacts`). */
export type CasLockHolderFactsV1=Readonly<{known:boolean;alive:boolean;beatAgeMilliseconds:number;staleMilliseconds:number;progressAgeMilliseconds?:number;progressStaleMilliseconds?:number}>;
/** 🧊️ The state of a lock holder: `live` runs and beats, `dead` is gone, `stalled` runs but has not beaten for the stale bound (its event loop is starved) or, when the lease carries a progress age, has beaten without progress for the progress bound (a collector that spins is not working), `unnamed-*` is a lock file that names no process and is judged by its age alone. */
export type CasLockHolderStateV1=(typeof schema.definitions.HolderState.enum)[number];

/** 🧊️ Judges the holder of the collector lock. A dead or stalled holder is reclaimed (its next beat finds its custody lost and it stops), a live or fresh unnamed one is respected. Pure and deterministic; the independent Python oracle in the tests judges the same cases. @see ../🧬️schema/🔣️.json */
export function casLockHolderStateV1(facts:CasLockHolderFactsV1):Readonly<{state:CasLockHolderStateV1;reclaim:boolean}>{
 const row=(state:CasLockHolderStateV1,reclaim:boolean)=>Object.freeze({state,reclaim});
 if(!facts.known)return facts.beatAgeMilliseconds<facts.staleMilliseconds?row("unnamed-fresh",false):row("unnamed-stale",true);
 if(!facts.alive)return row("dead",true);
 const idle=facts.progressAgeMilliseconds!==undefined&&facts.progressStaleMilliseconds!==undefined&&facts.progressAgeMilliseconds>=facts.progressStaleMilliseconds;
 return facts.beatAgeMilliseconds>=facts.staleMilliseconds||idle?row("stalled",true):row("live",false);
}

/** 💓️ Whether a collector beats its lock now: when its progress counter moved, or when `everyMilliseconds` passed since the last beat (a collector that scans a slow volume without finishing a step still proves that it runs; a clock that went back beats at once). */
export const casBeatDueV1=(facts:Readonly<{progress:number;last:number;atMilliseconds:number;lastAtMilliseconds:number;everyMilliseconds:number}>):boolean=>facts.progress!==facts.last||facts.atMilliseconds<facts.lastAtMilliseconds||facts.atMilliseconds-facts.lastAtMilliseconds>=facts.everyMilliseconds;

/** 💓️ How often a collector beats at least: a quarter of the stale bound, so a live holder is never judged stalled between two beats. */
export const casBeatEveryMillisecondsV1=(staleMilliseconds:number):number=>Math.max(1,Math.floor(staleMilliseconds/4));
