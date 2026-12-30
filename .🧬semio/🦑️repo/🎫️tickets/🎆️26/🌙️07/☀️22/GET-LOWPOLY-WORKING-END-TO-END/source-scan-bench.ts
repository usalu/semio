import {referenceFactsV1,referenceSourceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔗️references/🟦️.ts";
import {moduleMountsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🧭️module-paths/🟦️.ts";
const source=Array.from({length:1000},(_,i)=>`#[path="file${i}.rs"] mod m${i};\npub fn f${i}(x:usize)->usize{x+${i}}\n`).join("");
const old=()=>{referenceFactsV1(source,undefined,true);moduleMountsV1(source);};
const shared=()=>referenceSourceV1(source,true);
for(let i=0;i<3;i++){old();shared();}
const measure=(f:()=>unknown)=>{const start=performance.now();for(let i=0;i<25;i++)f();return performance.now()-start;};
console.log(JSON.stringify({bytes:source.length,iterations:25,oldMs:measure(old),sharedMs:measure(shared)}));
