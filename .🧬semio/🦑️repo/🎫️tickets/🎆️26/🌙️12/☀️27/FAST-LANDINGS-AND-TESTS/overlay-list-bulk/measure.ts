/** ⏱️ Both listings over one real pool overlay, read only, under its writer lock: same entries, and the seconds of each, three rounds in turn. Exit 0 when the bulk listing is at least twice as fast (median), 1 when not or when the sets differ. Usage: bun measure.ts <overlay, e.g. ~/.l/3f08/pool-0> */
import {stageOverlayLockV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";
import {landBulkFolderV1,landStatFolderV1,type LandFolderListV1} from "./list.ts";
const root=process.argv[2]!,release=stageOverlayLockV1(root);
const walk=(list:LandFolderListV1)=>{const stack=[root],found:string[]=[];let missed=0;while(stack.length){const folder=stack.pop()!,entries=list(folder);if(entries===undefined){missed++;continue;}for(const entry of entries){const path=folder+"/"+entry.name;found.push(path+" "+(entry.folder?1:0)+" "+Math.round((entry.changed??-1)*10));if(entry.folder)stack.push(path);}}return {found,missed};};
const seconds={stat:[] as number[],bulk:[] as number[]};let same=true;
try{
 for(let round=0;round<3;round++){
  const sets:string[][]=[];
  for(const [name,list] of [["stat",landStatFolderV1],["bulk",landBulkFolderV1]] as const){const begin=performance.now(),cpu=process.cpuUsage(),{found,missed}=walk(list),used=process.cpuUsage(cpu),spent=(performance.now()-begin)/1000;seconds[name].push(spent);sets.push(found.sort());console.log(name,"round",round+1,"entries",found.length,"unreadable",missed,"seconds",spent.toFixed(1),"cpu",((used.user+used.system)/1e6).toFixed(1));}
  same&&=sets[0]!.length===sets[1]!.length&&sets[0]!.every((row,index)=>row===sets[1]![index]);
 }
}finally{release();}
const median=(values:number[])=>[...values].sort((a,b)=>a-b)[1]!,factor=median(seconds.stat)/median(seconds.bulk);
console.log("same set",same,"median stat",median(seconds.stat).toFixed(1),"s bulk",median(seconds.bulk).toFixed(1),"s factor",factor.toFixed(2));
process.exit(same&&factor>=2?0:1);
