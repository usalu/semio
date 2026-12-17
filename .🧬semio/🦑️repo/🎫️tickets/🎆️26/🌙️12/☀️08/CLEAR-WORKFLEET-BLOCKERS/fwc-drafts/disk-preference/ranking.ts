import schema from "./🔣️.json" with {type:"json"};
import {observeProcessLinesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../../../⏱️profile/🟨️.mjs";
import {CHECKOUT_TEST_POLICY_V1} from "../../../🔬️checkout-test/📐️policy/🟦️.ts";
import type {RemoteCandidateV1} from "../../🔌️client/🟦️.ts";
import type {RemoteTargetV1} from "../../📐️policy/🟦️.ts";

const protocol=schema.definitions.Protocol.const;

/** 🎯️ Ranks the caller's observed workers using the trusted placement reader. */
export async function nativeRemoteRankingV1(executable:string,target:Extract<RemoteTargetV1,{kind:"any"}>,
 ready:readonly RemoteCandidateV1[],claims:ReadonlySet<string>|undefined,signal:AbortSignal,diskHeavy:boolean=false):Promise<readonly string[]|undefined>{
 signal.throwIfAborted();
 if(ready.length>schema.definitions.Request.properties.ready.maxItems)return undefined;
 const candidates=ready.map(({origin,capabilities,headroomMegabytes,loadPreferred,freeDiskMegabytes})=>({
  origin,capabilities,headroomMegabytes,loadPreferred,freeDiskMegabytes,claimed:claims?.has(origin)??false,
 }));
 const encoded=JSON.stringify({version:protocol.version,capability:target.capability,headroomMegabytes:target.headroomMegabytes,...diskHeavy?{diskHeavy}:{},ready:candidates});
 if(Buffer.byteLength(encoded)>protocol.maximumBytes)return undefined;
 let value:unknown,received=false;
 const stopped=new AbortController(),control=AbortSignal.any([signal,stopped.signal,AbortSignal.timeout(protocol.timeoutMilliseconds)]);
 const code=await profilePhaseV1("tool.fleet.ranking.native",()=>observeProcessLinesV1(executable,[protocol.argument],control,line=>{
  if(received||Buffer.byteLength(line)>protocol.maximumBytes){stopped.abort();return;}
  received=true;
  try{value=JSON.parse(line);}catch{stopped.abort();}
 },encoded,{maximumLineBytes:protocol.maximumBytes,maximumLines:1})).catch(()=>null);
 signal.throwIfAborted();
 if(code!==0||stopped.signal.aborted||typeof value!=="object"||value===null||Array.isArray(value))return undefined;
 const result=value as Record<string,unknown>,scope=new Set(candidates.filter(row=>!row.claimed).map(row=>row.origin));
 if(result.version!==protocol.version||Object.keys(result).length!==2||!Array.isArray(result.workers)
     ||result.workers.length>CHECKOUT_TEST_POLICY_V1.limits.maximumCandidates
     ||!result.workers.every(worker=>typeof worker==="string"&&scope.has(worker)))return undefined;
 profileMarkV1("tool.fleet.ranking.native.served");
 return result.workers;
}
