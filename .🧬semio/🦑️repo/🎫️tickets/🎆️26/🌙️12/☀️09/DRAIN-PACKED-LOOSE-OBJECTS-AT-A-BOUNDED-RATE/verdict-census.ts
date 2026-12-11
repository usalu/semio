/** 🧮️ Read-only census: classifies every loose object of a worktree by the drain verdict against the given kept pack stems (queued taken as false). Usage: bun verdict-census.ts <worktree> <stem>... */
import {lstat,readdir} from "node:fs/promises";
import {join} from "node:path";
import {createLooseWitnessCacheV1,loadLooseWitnessV1,looseVerdictV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️packgate/🪨️loose/🟦️.ts";
const [worktree,...stems]=process.argv.slice(2) as [string,...string[]],witness=await loadLooseWitnessV1(worktree,stems,createLooseWitnessCacheV1()),now=Date.now(),counts:Record<string,number>={},young:number[]=[];
for(let index=0;index<256;index++){
 const fan=index.toString(16).padStart(2,"0"),dir=join(worktree,".git","objects",fan);
 for(const name of await readdir(dir).catch(()=>[] as string[])){
  const info=await lstat(join(dir,name)).catch(()=>undefined);if(!info)continue;
  const age=now-Math.max(info.mtimeMs,info.ctimeMs),verdict=looseVerdictV1({path:`.git/objects/${fan}/${name}`,witnessed:witness.holds(fan+name),ageMilliseconds:age,queued:false});
  counts[verdict]=(counts[verdict]??0)+1;if(verdict==="young")young.push(Math.round(age/1000));
 }
}
console.log(JSON.stringify({witnessObjects:witness.objects,counts,youngAgeSeconds:{min:Math.min(...young),max:Math.max(...young)}}));
