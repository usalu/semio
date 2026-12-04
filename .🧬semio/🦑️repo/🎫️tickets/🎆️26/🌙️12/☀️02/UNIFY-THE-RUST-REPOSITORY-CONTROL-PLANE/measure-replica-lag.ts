import {readBacklogV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts";
import {readAttestationsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
import {readFlatHeadsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";

const store=process.argv[2]!;
const observe=async<T>(operation:()=>Promise<T>)=>{
 const start=performance.now(),data=await operation();
 return {data,milliseconds:Math.round(performance.now()-start)};
};
const combined=await observe(()=>readBacklogV1(store,AbortSignal.timeout(15000)));
const attestations=await observe(()=>readAttestationsV1(store,AbortSignal.timeout(15000)));
const heads=await observe(()=>readFlatHeadsV1(store));
console.log(JSON.stringify({combined:{milliseconds:combined.milliseconds,behind:combined.data.behind.length,tail:combined.data.tail.length},attestations:{milliseconds:attestations.milliseconds,origins:Object.keys(attestations.data).length},heads:{milliseconds:heads.milliseconds,origins:heads.data.size}}));
