import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {statfsSync} from "node:fs";
import {allocatedCargoBytesV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/📏️tree/🟦️.ts";
import {lanePathsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import {measureLaneUnitsV1,planLaneUnitsV1,pruneLaneUnitsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🟦️.ts";

const root=process.argv[2]!,id=process.argv[3]!,paths=lanePathsV1(root,id),gap=Number(process.argv[4]??20)*60_000;
const stamps=readFileSync(join(root,"x",id+".jsonl"),"utf8").split("\n").filter(Boolean).map(line=>{try{return JSON.parse(line).atMs as number;}catch{return 0;}}).filter(Boolean).sort((a,b)=>a-b);
const starts:number[]=[];let last=-Infinity;for(const at of stamps){if(at-last>gap)starts.push(at);last=at;}
const builds=starts.slice(-8).reverse(),row=statfsSync(paths.base),size=Number(row.bsize),volume={capacityBytes:Number(row.blocks)*size,usedBytes:(Number(row.blocks)-Number(row.bfree))*size};
const units=measureLaneUnitsV1(dirname(root),paths.base),now=Date.now();
for(const fillPercent of[60,0]){
 const plan=planLaneUnitsV1({nowMs:now,...volume,builds,units},{fillPercent});let bytes=0;for(const path of plan.superseded)bytes+=await allocatedCargoBytesV1(path,262144,{});
 console.log(JSON.stringify({what:"what-if with builds derived from the x ledger (gap clusters)",fillThreshold:fillPercent,fillPercent:plan.fillPercent,buildStarts:builds.map(at=>new Date(at).toISOString()),units:units.length,plan:plan.kind,superseded:plan.superseded.length,supersededGiB:+(bytes/2**30).toFixed(2)}));
}
console.log(JSON.stringify({dryRunOfTheRealPath:await pruneLaneUnitsV1(root,id,{dryRun:true})}));
