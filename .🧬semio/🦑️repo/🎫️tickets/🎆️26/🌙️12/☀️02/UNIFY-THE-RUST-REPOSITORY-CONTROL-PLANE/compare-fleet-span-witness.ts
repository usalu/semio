import {readBacklogPlanV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🌊️backlog/🟦️.ts";
import {readNativeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {mkdtempSync,mkdirSync,readdirSync,rmSync,statSync} from "node:fs";
import {join,resolve} from "node:path";
import {deepEqual,ok} from "node:assert/strict";

const [store,baseline,replay,scratch,scope]=process.argv.slice(2) as [string,string,string,string,string?];
const {ranges,behind}=await readBacklogPlanV1(store,AbortSignal.timeout(20000));
const plan=ranges.slice(0,scope===undefined?ranges.length:Number(scope)).map(({origin,start,head})=>({origin,start,head:{segment:head.segment,bytes:head.bytes}}));
const measure=async(executable:string,workspace?:string)=>{
 const paths:string[]=[],started=performance.now();
 const complete=await readNativeFleetV1<{type:"paths";paths:string[]}|{type:"error";message:string}>(
  {executable:resolve(executable),section:"replica-tail",store,nowMs:Date.now(),input:JSON.stringify({ranges:plan,...workspace===undefined?{}:{workspace}}),signal:AbortSignal.timeout(10000)},row=>{
   if(row.type==="paths")paths.push(...row.paths);else throw new Error(row.message);
  });
 ok(complete,`native journal range was incomplete after ${Math.round(performance.now()-started)}ms (${paths.length} paths, ${plan.length} ranges, witness ${workspace===undefined?"off":"on"})`);
 return {ms:Number((performance.now()-started).toFixed(1)),paths};
};
const receipts=(directory:string)=>new Map(readdirSync(directory).filter(name=>name.endsWith(".data")).map(name=>[name,statSync(join(directory,name),{bigint:true}).mtimeNs]));
for(let run=0;run<3;run++){
 const workspace=mkdtempSync(join(resolve(scratch),"span-timing-")),directory=join(workspace,".cache","f","lw");
 mkdirSync(join(workspace,".cache","f"),{recursive:true});
 try{
  const old=run%2===0?await measure(baseline):undefined;
  const cold=await measure(replay,workspace),saved=receipts(directory);
  const warm=await measure(replay,workspace),current=receipts(directory);
  const before=old??await measure(baseline);
  deepEqual(cold.paths,before.paths);
  deepEqual(warm.paths,before.paths);
  console.log(JSON.stringify({origins:behind.length,scopedOrigins:plan.length,paths:before.paths.length,beforeMs:before.ms,coldMs:cold.ms,warmMs:warm.ms,
   receipts:saved.size,unchangedReceipts:[...saved].filter(([name,mtime])=>current.get(name)===mtime).length}));
 }finally{rmSync(workspace,{force:true,recursive:true});}
}
