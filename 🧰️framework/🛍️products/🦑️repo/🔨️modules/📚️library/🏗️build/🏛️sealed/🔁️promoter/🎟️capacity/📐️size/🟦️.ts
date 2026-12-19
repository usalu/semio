import{sealedPolicyV1}from"../../../🟦️.ts";

/** 📐️ The declared rules of the size of a tooling publication (`promotion.verify.publication` of the sealed schema). */
export type PublicationRulesV1=typeof sealedPolicyV1.promotion.verify.publication;
/** 🔎️ What the size is computed from: the physical memory of the machine, the flat first size, the ceiling of the host policy and the peaks the machine stored, newest first, of its completed publications, of the runs the memory guard had to stop and of its segmented publications. */
export type PublicationFactsV1=Readonly<{totalMegabytes:number;flatMegabytes:number;ceilingMegabytes:number;completed:readonly number[];stopped:readonly number[];segmented?:readonly number[]}>;
/** 📏️ The reservation of a publication (`megabytes`), the smaller one it degrades to (`segmentMegabytes`), the cap of the machine and what decided the size. */
export type PublicationSizeV1=Readonly<{megabytes:number;segmentMegabytes:number;capMegabytes:number;basis:"flat"|"learned"|"stopped"|"capped"}>;
/** 🪜️ How a publication stands after waiting: it still asks for its size (`full`), asks for the smaller segmented size (`segmented`) or gives the start up (`deferred`). */
export type PublicationRungV1="full"|"segmented"|"deferred";

/** 📐️ Sizes a tooling publication as the learned peak plus a bounded margin instead of a lower bound compounded by a margin: the largest of the newest `windowSamples` completed peaks plus `marginBasisPoints` of it (at most `marginMaximumMegabytes`), or the flat first size when the machine completed none; a run the memory guard stopped teaches the largest of its newest footprints as it is (they already stand above the reservation that stopped them), so repeated stops never multiply the reservation. The result never exceeds `capBasisPoints` of the physical memory (so it fits beside the floor of a 16 GB mini), the host ceiling nor `boundMegabytes`, the declared footprint bound of the streaming publication (one entry at a time; peaks learned from the whole-tree design above it are ignored), and the segmented size is the largest of the newest `windowSamples` segmented peaks plus the same bounded margin, between `segmentFloorMegabytes` and `segmentMegabytes` (the latter before the machine measured one), and never exceeds the size. Integers only. Pure.
 * @see ./🧪️tests/size.py */
export function publicationSizeV1(facts:PublicationFactsV1,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):PublicationSizeV1{
 const completed=facts.completed.slice(0,rules.windowSamples),stopped=facts.stopped.slice(0,rules.windowSamples),peak=completed.length===0?undefined:Math.max(...completed);
 const learned=peak===undefined?undefined:peak+Math.min(Math.ceil(peak*rules.marginBasisPoints/10000),rules.marginMaximumMegabytes),bound=stopped.length===0?undefined:Math.max(...stopped);
 const base=learned??facts.flatMegabytes,wanted=Math.max(base,bound??0),capMegabytes=Math.min(Math.floor(facts.totalMegabytes*rules.capBasisPoints/10000),facts.ceilingMegabytes,rules.boundMegabytes),megabytes=Math.max(1,Math.min(wanted,capMegabytes));
 const slices=(facts.segmented??[]).slice(0,rules.windowSamples),slice=slices.length===0?undefined:Math.max(...slices),segment=slice===undefined?rules.segmentMegabytes:Math.min(rules.segmentMegabytes,Math.max(rules.segmentFloorMegabytes,slice+Math.min(Math.ceil(slice*rules.marginBasisPoints/10000),rules.marginMaximumMegabytes)));
 return Object.freeze({megabytes,segmentMegabytes:Math.min(segment,megabytes),capMegabytes,basis:wanted>capMegabytes?"capped":bound!==undefined&&bound>base?"stopped":learned===undefined?"flat":"learned"});
}

/** 🪜️ The rung of a publication that waited `waitedMilliseconds` for the memory of its size: full until `degradeAfterMilliseconds`, segmented until `deferAfterMilliseconds`, deferred from then on. Pure.
 * @see ./🧪️tests/size.py */
export function publicationRungV1(waitedMilliseconds:number,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):PublicationRungV1{
 return waitedMilliseconds<rules.degradeAfterMilliseconds?"full":waitedMilliseconds<rules.deferAfterMilliseconds?"segmented":"deferred";
}

/** 📈️ What a waiting publication sees of the queue in one poll: the requests waiting, the grants running and the memory spare above the floor. */
export type PublicationWaitV1=Readonly<{queued:number;active:number;spareMegabytes:number}>;

/** 📈️ Whether the queue progressed between two polls of one waiting publication: a request ahead of it left the queue (`queued` fell), a grant ended (`active` fell) or the spare memory grew by `progressSpareMegabytes`. A wait that progresses is moving toward its memory, whatever it still lacks. Pure.
 * @see ./🧪️tests/size.py */
export function publicationProgressedV1(previous:PublicationWaitV1,current:PublicationWaitV1,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):boolean{
 return current.queued<previous.queued||current.active<previous.active||current.spareMegabytes-previous.spareMegabytes>=rules.progressSpareMegabytes;
}

/** ⏳️ Whether a publication that waited `waitedMilliseconds` keeps waiting or is deferred: it waits until `deferAfterMilliseconds` and beyond that only while its queue progressed within `progressWindowMilliseconds` (`sinceProgressMilliseconds`, undefined when the queue never moved) and never past `deferMaximumMilliseconds`, so the attempt and its place in the queue are not discarded while the queue moves and a wait that moves never ends in no bound. Pure.
 * @see ./🧪️tests/size.py */
export function publicationDeferralV1(facts:Readonly<{waitedMilliseconds:number;sinceProgressMilliseconds?:number}>,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):"wait"|"defer"{
 if(facts.waitedMilliseconds<rules.deferAfterMilliseconds)return"wait";
 if(facts.waitedMilliseconds>=rules.deferMaximumMilliseconds)return"defer";
 return facts.sinceProgressMilliseconds!==undefined&&facts.sinceProgressMilliseconds<rules.progressWindowMilliseconds?"wait":"defer";
}

/** 📈️ Watches the polls of one waiting publication: `observe` takes what the queue shows, `since` answers the milliseconds since the queue last progressed (the first poll counts, so a wait just begun is not stale; undefined before any poll), `reset` forgets the baseline when the publication asks again (its new request starts a new queue position). */
export function publicationWatchV1(rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication,now:()=>number=Date.now):Readonly<{observe:(facts:PublicationWaitV1)=>void;since:()=>number|undefined;reset:()=>void}>{
 let last:PublicationWaitV1|undefined,moved:number|undefined;
 return Object.freeze({observe:(facts:PublicationWaitV1)=>{if(last===undefined||publicationProgressedV1(last,facts,rules))moved=now();last=facts;},since:()=>moved===undefined?undefined:now()-moved,reset:()=>{last=undefined;}});
}
