import {pruneLaneUnitsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🪦️lane-units/🟦️.ts";
const root="/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u";
const dry=process.argv[2]!=="live";
console.log(JSON.stringify(await pruneLaneUnitsV1(root,process.argv[3],{dryRun:dry,force:true,progress:async(d,t)=>{if(d%100===0)console.log(d,t)},report:(k,p)=>console.log(k,JSON.stringify(p))})));
