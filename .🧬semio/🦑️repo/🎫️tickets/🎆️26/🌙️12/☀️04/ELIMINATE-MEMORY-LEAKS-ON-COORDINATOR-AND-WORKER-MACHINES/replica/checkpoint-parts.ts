/** 📏️ Lists the parts of a replica checkpoint with their byte sizes (header only, payload skipped). */
import {readCheckpointV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💾️state/🟦️.ts";
const file=process.argv[2]!,parts:[string,number][]=[];
const header=await readCheckpointV1(file,(name,length)=>{parts.push([name,length]);return undefined;});
const memo=parts.filter(([n])=>n.startsWith("memo:"));
console.log(JSON.stringify({header,parts:parts.filter(([n])=>!n.startsWith("memo:")).sort((a,b)=>b[1]-a[1]),memoCount:memo.length,memoBytes:memo.reduce((s,[,l])=>s+l,0),memoTop:memo.sort((a,b)=>b[1]-a[1]).slice(0,15)},null,1));
