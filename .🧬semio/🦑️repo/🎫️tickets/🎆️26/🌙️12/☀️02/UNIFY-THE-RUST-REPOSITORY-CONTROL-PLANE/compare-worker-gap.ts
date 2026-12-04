import {fleetViewStatusV1,type GapWindowV1,type ReplicaGapReaderV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
import {readEventSpansV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🟦️.ts";
import {readNativeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {remoteExecutionOriginV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts";
import {mapBoundedV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {deepEqual,ok} from "node:assert/strict";
import {mkdtempSync,mkdirSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";

const [store,executable,scratch,scope]=process.argv.slice(2) as [string,string,string?,string?],root=process.cwd(),reference=remoteExecutionOriginV1(root,process.env);
const before=(a:{segment:number;bytes:number},b:{segment:number;bytes:number}):boolean=>a.segment<b.segment||a.segment===b.segment&&a.bytes<b.bytes;
for(let run=0;run<2;run++){
 const clock=Date.now(),signal=AbortSignal.timeout(20000);
 const check:ReplicaGapReaderV1=async requested=>{
  const ranges=scope===undefined?requested:requested.slice(0,Number(scope));
  const oracle=async()=>{
   const start=performance.now();
   const rows=await mapBoundedV1(ranges,4,async({origin,start:from,to,head})=>{
    try{
     const found=await readEventSpansV1(store,origin,from,to.segment-from.segment+1,{...head,version:1,events:0,hlc:""},50_000,signal);
     if(before(found.cursor,to))return undefined;
     return [origin,{from,to,events:found.events.flatMap((event,index)=>before(to,found.ends[index]!)?[]:[{path:event.path,end:found.ends[index]!,ms:Number(event.hlc.slice(0,13))}])}] as const;
    }catch(error){if(signal.aborted)throw error;return undefined;}
   });
   return {ms:Math.round(performance.now()-start),data:Object.fromEntries(rows.filter(row=>row!==undefined))};
  };
  const native=async(workspace?:string)=>{
   const start=performance.now(),events=new Map<string,GapWindowV1["events"][number][]>(),confirmed=new Set<string>();
   const complete=await readNativeFleetV1<{type:"events";origin:string;events:GapWindowV1["events"]}|{type:"window";origin:string;available:boolean}>(
    {executable,section:"replica-gaps",store,nowMs:clock,signal,input:JSON.stringify({ranges,...workspace===undefined?{}:{workspace}})},row=>{
     if(row.type==="events"){const group=events.get(row.origin)??[];group.push(...row.events);events.set(row.origin,group);}
     else if(row.available)confirmed.add(row.origin);
    });
   ok(complete,"native checkpoint window read was incomplete");
   return {ms:Math.round(performance.now()-start),data:Object.fromEntries(ranges.filter(({origin})=>confirmed.has(origin)).map(({origin,start,to})=>[origin,{from:start,to,events:events.get(origin)??[]}]))};
  };
  const workspace=scratch===undefined?undefined:mkdtempSync(join(resolve(scratch),"gap-timing-"));
  try{
   if(workspace!==undefined)mkdirSync(join(workspace,".cache","f"),{recursive:true});
   const pair=run%2===0?{expected:await oracle(),observed:await native(workspace)}:{observed:await native(workspace),expected:await oracle()};
   deepEqual(pair.observed.data,pair.expected.data);
   const warm=workspace===undefined?undefined:await native(workspace);
   if(warm!==undefined)deepEqual(warm.data,pair.expected.data);
   console.log(JSON.stringify({requestedOrigins:requested.length,scopedOrigins:ranges.length,windows:Object.keys(pair.observed.data).length,events:Object.values(pair.observed.data).reduce((sum,window)=>sum+window.events.length,0),nativeMs:pair.observed.ms,oracleMs:pair.expected.ms,warmMs:warm?.ms}));
   return pair.observed.data;
  }finally{if(workspace!==undefined)rmSync(workspace,{force:true,recursive:true});}
 };
 await fleetViewStatusV1(store,reference,clock,undefined,signal,async()=>new Map(),undefined,check);
}
