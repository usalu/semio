/** 🪦️ Counts live, deleted and forgotten rows of a replica checkpoint (`files.flags`) against the interned paths of its book, and the oldest delete. */
import {readCheckpointV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts";
const file=process.argv[2]!,held=new Map<string,Uint8Array>();
const header=await readCheckpointV1(file,(name,length)=>{if(name!=="files.flags"&&name!=="files.ms")return undefined;const bytes=new Uint8Array(length);held.set(name,bytes);return bytes;});
const flags=held.get("files.flags")!,ms=new Float64Array(held.get("files.ms")!.buffer),count={none:0,put:0,delete:0,link:0},now=Date.now(),ages=[0,0,0,0,0];
for(let id=0;id<flags.length;id++){const flag=flags[id]!;if((flag&1)===0){count.none++;continue;}const code=(flag>>1)&3;if(code===1)count.put++;else if(code===2){count.delete++;const days=(now-ms[id]!)/86_400_000;ages[days<1?0:days<7?1:days<14?2:days<30?3:4]!++;}else count.link++;}
console.log(JSON.stringify({paths:header?.paths,rows:flags.length,count,deleteAgeDays:{"<1":ages[0],"1-7":ages[1],"7-14":ages[2],"14-30":ages[3],">30":ages[4]}}));
