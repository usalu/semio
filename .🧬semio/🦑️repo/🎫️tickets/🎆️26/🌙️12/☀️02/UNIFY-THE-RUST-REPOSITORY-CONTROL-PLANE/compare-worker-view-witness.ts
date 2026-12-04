import {readAttestationsV1,readViewLinesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
import {remoteExecutionOriginV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🌡️load/🟦️.ts";
import {readNativeFleetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🟦️.ts";
import {treeDifferenceV1,type ReplicaViewDifferenceV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🌳️views/🟦️.ts";
import {mapBoundedV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {deepEqual,ok} from "node:assert/strict";

const [store,executable]=process.argv.slice(2) as [string,string],root=process.cwd(),origin=remoteExecutionOriginV1(root,process.env);
const subtract=(values:readonly string[],other:readonly string[])=>{
 const counts=new Map<string,number>();
 for(const value of other)counts.set(value,(counts.get(value)??0)+1);
 return values.filter(value=>{const count=counts.get(value)??0;if(count===0)return true;counts.set(value,count-1);return false;});
};
for(let run=0;run<3;run++){
 const records=await readAttestationsV1(store,AbortSignal.timeout(12000)),own=records[origin]?.view;
 ok(own,"reference view absent");
 const targets=Object.keys(records).sort().flatMap(origin=>records[origin]?.view==null?[]:[{origin,digest:records[origin]!.view!.digest}]);
 const reference={origin,digest:own.digest},input=JSON.stringify({workspace:root,reference,targets});
 const native=async()=>{
  const start=performance.now(),rows=new Map<string,ReplicaViewDifferenceV1|null>();let reused=0;
  const complete=await readNativeFleetV1<{type:"reference";found:boolean}|{type:"view";origin:string;difference:ReplicaViewDifferenceV1|null;reused:boolean}>(
   {executable,section:"replica-views",store,nowMs:Date.now(),input,signal:AbortSignal.timeout(8000)},row=>{
    if(row.type==="view"){rows.set(row.origin,row.difference);reused+=Number(row.reused);}
   });
  return {ms:Math.round(performance.now()-start),complete,rows,reused};
 };
 const oracle=async()=>{
  const start=performance.now(),signal=AbortSignal.timeout(12000),here=await readViewLinesV1(store,reference.origin,reference.digest,signal);
  if(here===undefined)return {ms:Math.round(performance.now()-start),found:false,rows:new Map<string,ReplicaViewDifferenceV1|null>()};
  const entries=await mapBoundedV1(targets,4,async ({origin,digest})=>{
   const there=await readViewLinesV1(store,origin,digest,signal);
   return [origin,there===undefined?null:treeDifferenceV1(subtract(there,here),subtract(here,there))] as const;
  });
  return {ms:Math.round(performance.now()-start),found:true,rows:new Map(entries)};
 };
 const pair=run%2===0?{original:await oracle(),observed:await native()}:{observed:await native(),original:await oracle()};
 const same=[...pair.observed.rows].filter(([key,value])=>{
  const expected=pair.original.rows.get(key);
  return value===null?expected===null:expected!==null&&expected!==undefined&&value.files===expected.files&&value.onlyHere===expected.onlyHere&&value.onlyThere===expected.onlyThere;
 }).length;
 if(pair.observed.complete&&pair.original.found&&same===targets.length)deepEqual(pair.observed.rows,pair.original.rows);
 console.log(JSON.stringify({run,targets:targets.length,compared:same,nativeMs:pair.observed.ms,oracleMs:pair.original.ms,complete:pair.observed.complete,reused:pair.observed.reused}));
}
