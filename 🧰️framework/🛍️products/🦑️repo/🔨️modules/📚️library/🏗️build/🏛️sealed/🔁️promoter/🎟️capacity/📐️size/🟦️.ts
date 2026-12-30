import{sealedPolicyV1}from"../../../🟦️.ts";

/** 📐️ The declared rules of the size of a tooling publication (`promotion.verify.publication` of the sealed schema). */
export type PublicationRulesV1=typeof sealedPolicyV1.promotion.verify.publication;
/** 🔎️ What the size is computed from: the physical memory of the machine, the flat first size, the ceiling of the host policy and the peaks the machine stored, newest first, of its completed publications, of the runs the memory guard had to stop and of its segmented publications. */
export type PublicationFactsV1=Readonly<{totalMegabytes:number;flatMegabytes:number;ceilingMegabytes:number;completed:readonly number[];stopped:readonly number[];segmented?:readonly number[]}>;
/** 📏️ The reservation of a publication (`megabytes`), the smaller one it degrades to (`segmentMegabytes`), the cap of the machine, what decided the size and whether it works in sections even at `megabytes` (`sections`: the machine never completed a full publication). */
export type PublicationSizeV1=Readonly<{megabytes:number;segmentMegabytes:number;capMegabytes:number;basis:"flat"|"learned"|"stopped"|"capped";sections?:boolean}>;
/** 🕰️ One stored peak of a publication class and the time its run ended. */
export type PublicationPeakV1=Readonly<{atMs:number;peakMegabytes?:number}>;
/** 🪜️ How a publication stands after waiting: it still asks for its size (`full`), asks for the smaller segmented size (`segmented`) or gives the start up (`deferred`). */
export type PublicationRungV1="full"|"segmented"|"deferred";

/** 🕰️ The stored stops that still say something about the next run: newer than the newest successful run (`succeededAtMs`) and younger than `forgetMilliseconds` of the own limit, so the peaks of an implementation that was repaired since do not size the reservation for ever. Newest first, as stored. Pure.
 * @see ./🧪️tests/size.py */
export function publicationCurrentStopsV1(samples:readonly PublicationPeakV1[],facts:Readonly<{nowMs:number;succeededAtMs?:number}>,forgetMilliseconds:number=sealedPolicyV1.promotion.ownLimit.forgetMilliseconds):readonly number[]{
 return samples.flatMap(sample=>sample.peakMegabytes!==undefined&&facts.nowMs-sample.atMs<forgetMilliseconds&&(facts.succeededAtMs===undefined||sample.atMs>facts.succeededAtMs)?[sample.peakMegabytes]:[]);
}

/** 📐️ Sizes a tooling publication by what the machine measured. Without a completed publication it is one section (`segmented` peaks plus margin, else the flat first size, never above `segmentMegabytes`) and works in sections; with completed ones it is the largest of the newest `windowSamples` peaks plus `marginBasisPoints` of it (at most `marginMaximumMegabytes`), at least `segmentFloorMegabytes`. A stopped run teaches its footprint as it is, as a lower bound, so repeated stops never multiply the reservation. The size is never below the section, never above `capBasisPoints` of the physical memory, the host ceiling nor `boundMegabytes`. A section is the largest sectional peak plus the same margin, at least `segmentFloorMegabytes` (`segmentMegabytes` before the machine measured one), and never exceeds the size; a section that outgrew its reservation is stored with the sectional peaks and so asks for more. Integers only. Pure.
 * @see ./🧪️tests/size.py */
export function publicationSizeV1(facts:PublicationFactsV1,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):PublicationSizeV1{
 const margined=(peak:number)=>peak+Math.min(Math.ceil(peak*rules.marginBasisPoints/10000),rules.marginMaximumMegabytes),highest=(peaks:readonly number[])=>peaks.length===0?undefined:Math.max(...peaks.slice(0,rules.windowSamples));
 const peak=highest(facts.completed),bound=highest(facts.stopped),slice=highest(facts.segmented??[]),section=slice===undefined?undefined:Math.max(rules.segmentFloorMegabytes,margined(slice));
 const learned=peak===undefined?undefined:Math.max(rules.segmentFloorMegabytes,margined(peak)),base=learned??section??Math.min(facts.flatMegabytes,rules.segmentMegabytes),wanted=Math.max(base,bound??0,section??0);
 const capMegabytes=Math.min(Math.floor(facts.totalMegabytes*rules.capBasisPoints/10000),facts.ceilingMegabytes,rules.boundMegabytes),megabytes=Math.max(1,Math.min(wanted,capMegabytes));
 return Object.freeze({megabytes,segmentMegabytes:Math.min(section??rules.segmentMegabytes,megabytes),capMegabytes,basis:wanted>capMegabytes?"capped":bound!==undefined&&bound>Math.max(base,section??0)?"stopped":learned===undefined&&section===undefined?"flat":"learned",sections:learned===undefined});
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
