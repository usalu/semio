import {remoteCacheFetchV1,resolveRemoteCacheV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {readRemoteExecutionFleetLoadV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts";
import {readNativeKeyComparisonV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📝️worker-report/🔑️keys/🟦️.ts";
import {readKeyComparisonV1,readKeySampleBodyV1,type KeySamplesRefV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/🔑️key-samples/🟦️.ts";
import {mapBoundedV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {writeFileSync} from "node:fs";
import {join} from "node:path";

const root=process.cwd(),environment={...process.env,SEMIO_WORKSPACE_ROOT:root};
const endpoint=resolveRemoteCacheV1(environment,{root})?.contract;
const table=await readRemoteExecutionFleetLoadV1({root,environment});
if(endpoint===undefined||table===undefined)throw Error("Signed fleet authority unavailable");
const refs:Record<string,KeySamplesRefV1>=Object.fromEntries(table.table.machines.flatMap(machine=>machine.counters.keySamples===undefined?[]:[[machine.origin,machine.counters.keySamples]]));
const cache=remoteCacheFetchV1(environment,{root}),start=performance.now(),signal=AbortSignal.timeout(3000),scope=endpoint.endpoint.replace(/\/+$/u,"")+"/"+endpoint.instance+"/cas/";
const observed=await mapBoundedV1([...new Set(Object.values(refs).map(ref=>ref.blob))],8,async blob=>{
 try{return [blob,await readKeySampleBodyV1(await cache(scope+blob,{signal}),signal)] as const;}
 catch{return [blob,undefined] as const;}
});
const bodies=new Map(observed),get=async(blob:string)=>bodies.get(blob);
console.log(JSON.stringify({requested:bodies.size,bodies:observed.flatMap(([,body])=>body===undefined?[]:[body.length]),networkMs:Math.round(performance.now()-start)}));
const target=process.env.SEMIO_KEY_REPLAY_OUTPUT;
if(target!==undefined&&observed.some(([,body])=>body!==undefined)){
 const records=observed.flatMap(([blob,body])=>{
  if(body===undefined)return [];
  writeFileSync(join(target,blob),body);
  return [blob];
 });
 writeFileSync(join(target,"index.json"),JSON.stringify({refs,records}));
}
for(const [variant,executable] of [["retained",undefined],["debug",process.argv[2]],["optimized",process.argv[3]]] as const){
 if(variant!=="retained"&&executable===undefined)continue;
 for(let repeat=0;repeat<3;repeat++){
  const start=performance.now();
  const result=executable===undefined?await readKeyComparisonV1(refs,get):await readNativeKeyComparisonV1({executable,root,nowMs:Date.now(),signal:AbortSignal.timeout(4900)},refs,get);
  console.log(JSON.stringify({variant,ms:Math.round(performance.now()-start),origins:result?.origins,units:result?.units,diffs:result?.diffs.length}));
 }
}
