import {readFileSync} from "node:fs";
const D="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️bun/";
const mod=require(process.env.MOD!);
const ownershipPath=require("node:path").resolve(D,"../🔣️policy.json");
const physical=mod.createBunWorkspaceOwnershipV1({ownershipPath,ownershipSource:readFileSync(ownershipPath,"utf8")});
const root="/Users/ueli/Documents/semio";
const counts:Record<string,number>={};
const control={signal:new AbortController().signal,frontierBatchPaths:64,advance:async(p:any)=>{counts[p.operation]=(counts[p.operation]??0)+1;}};
for(let round=0;round<2;round++){
 const t0=performance.now();let rechecks:number[]=[];
 await physical.withCurrentBunWorkspaceOwnershipV1(root,{kind:"all"},control,async c=>{
  console.log("round",round,"initial ms",Math.round(performance.now()-t0));
  for(let i=0;i<2;i++){const t=performance.now();await c.recheck();rechecks.push(Math.round(performance.now()-t));}
 });
 console.log("round",round,"rechecks",rechecks.join(","),"total ms",Math.round(performance.now()-t0));
}
