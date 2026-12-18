import{sealedPolicyV1}from"../../../🟦️.ts";

/** 📐️ The declared rules of the size of a tooling publication (`promotion.verify.publication` of the sealed schema). */
export type PublicationRulesV1=typeof sealedPolicyV1.promotion.verify.publication;
/** 🔎️ What the size is computed from: the physical memory of the machine, the flat first size, the ceiling of the host policy and the peaks the machine stored, newest first, of its completed publications and of the runs the memory guard had to stop. */
export type PublicationFactsV1=Readonly<{totalMegabytes:number;flatMegabytes:number;ceilingMegabytes:number;completed:readonly number[];stopped:readonly number[]}>;
/** 📏️ The reservation of a publication (`megabytes`), the smaller one it degrades to (`segmentMegabytes`), the cap of the machine and what decided the size. */
export type PublicationSizeV1=Readonly<{megabytes:number;segmentMegabytes:number;capMegabytes:number;basis:"flat"|"learned"|"stopped"|"capped"}>;
/** 🪜️ How a publication stands after waiting: it still asks for its size (`full`), asks for the smaller segmented size (`segmented`) or gives the start up (`deferred`). */
export type PublicationRungV1="full"|"segmented"|"deferred";

/** 📐️ Sizes a tooling publication as the learned peak plus a bounded margin instead of a lower bound compounded by a margin: the largest of the newest `windowSamples` completed peaks plus `marginBasisPoints` of it (at most `marginMaximumMegabytes`), or the flat first size when the machine completed none; a run the memory guard stopped teaches the largest of its newest footprints as it is (they already stand above the reservation that stopped them), so repeated stops never multiply the reservation. The result never exceeds `capBasisPoints` of the physical memory (so it fits beside the floor of a 16 GB mini) nor the host ceiling, and the segmented size never exceeds it. Integers only. Pure.
 * @see ./🧪️tests/size.py */
export function publicationSizeV1(facts:PublicationFactsV1,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):PublicationSizeV1{
 const completed=facts.completed.slice(0,rules.windowSamples),stopped=facts.stopped.slice(0,rules.windowSamples),peak=completed.length===0?undefined:Math.max(...completed);
 const learned=peak===undefined?undefined:peak+Math.min(Math.ceil(peak*rules.marginBasisPoints/10000),rules.marginMaximumMegabytes),bound=stopped.length===0?undefined:Math.max(...stopped);
 const base=learned??facts.flatMegabytes,wanted=Math.max(base,bound??0),capMegabytes=Math.min(Math.floor(facts.totalMegabytes*rules.capBasisPoints/10000),facts.ceilingMegabytes),megabytes=Math.max(1,Math.min(wanted,capMegabytes));
 return Object.freeze({megabytes,segmentMegabytes:Math.min(rules.segmentMegabytes,megabytes),capMegabytes,basis:wanted>capMegabytes?"capped":bound!==undefined&&bound>base?"stopped":learned===undefined?"flat":"learned"});
}

/** 🪜️ The rung of a publication that waited `waitedMilliseconds` for the memory of its size: full until `degradeAfterMilliseconds`, segmented until `deferAfterMilliseconds`, deferred from then on. Pure.
 * @see ./🧪️tests/size.py */
export function publicationRungV1(waitedMilliseconds:number,rules:PublicationRulesV1=sealedPolicyV1.promotion.verify.publication):PublicationRungV1{
 return waitedMilliseconds<rules.degradeAfterMilliseconds?"full":waitedMilliseconds<rules.deferAfterMilliseconds?"segmented":"deferred";
}
