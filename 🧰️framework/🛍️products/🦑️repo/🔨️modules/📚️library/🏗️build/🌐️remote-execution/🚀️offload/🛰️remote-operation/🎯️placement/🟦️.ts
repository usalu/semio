import schema from "./🔣️.json" with {type:"json"};
import type {RemoteExecutionPropertyV1} from "../../../🟦️.ts";
import {checkoutExecutionPlatformIsV1,type CheckoutExecutionPlatformV1} from "../../🔬️checkout-test/📐️policy/🟦️.ts";
import {observeProcessLinesV1} from "../../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import {profilePhaseV1} from "../../../../⏱️profile/🟨️.mjs";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";

const protocol=schema.definitions.Protocol.const,faults=schema.definitions.Fault.enum;
export type PlacementObservationV1=Readonly<{state:"timeout"|"missing"}>|Readonly<{state:"observed";registrations:readonly Readonly<{os:readonly string[];arch:readonly string[]}>[]}>;
export type PlacementRequestV1=Readonly<{kind:"platform";observation:PlacementObservationV1}>|Readonly<{kind:"placement";ready:boolean;claimed:boolean}>;
export type PlacementDecisionV1=Readonly<{fault:string}>|Readonly<{platform:CheckoutExecutionPlatformV1}>|Readonly<{selected:true}>;

/** 🪪️ Keeps the selected scheduler registrations and their two exact platform properties within the authored frame. */
export function placementRegistrationsV1(worker:string,records:readonly Readonly<{origin:string;properties:readonly RemoteExecutionPropertyV1[]}>[]):PlacementObservationV1{
 const registration=(properties:readonly RemoteExecutionPropertyV1[],key:string)=>{
  const values:string[]=[];
  for(const property of properties){
   if(property.name!==key)continue;
   values.push(property.value.length<=protocol.maximumPropertyLength?property.value:"");
   if(values.length===protocol.maximumProperties)break;
  }
  return values;
 };
 const registrations:Readonly<{os:readonly string[];arch:readonly string[]}>[]=[];
 for(const row of records){
  if(row.origin!==worker)continue;
  registrations.push({os:registration(row.properties,protocol.property.os),arch:registration(row.properties,protocol.property.arch)});
  if(registrations.length===protocol.maximumProperties)break;
 }
 return {state:"observed",registrations};
}

/** 🔬️ The retained pure decision for injected observation ports and cross-language checks. */
export function retainedPlacementV1(request:PlacementRequestV1):PlacementDecisionV1{
 if(request.kind==="placement"){
  if(!request.ready)return {fault:"worker-checkout-unavailable"};
  if(request.claimed)return {fault:"worker-claimed"};
  return {selected:true};
 }
 const observation=request.observation;
 if(observation.state!=="observed")return {fault:observation.state==="timeout"?"worker-observation-timeout":"worker-observation-missing"};
 const {registrations}=observation;
 if(registrations.length===0)return {fault:"worker-registration-missing"};
 if(registrations.length>1)return {fault:"worker-registration-ambiguous"};
 const {os,arch}=registrations[0]!,host=schema.definitions.Host.const;
 if(os.length!==1||arch.length!==1)return {fault:"worker-platform-invalid"};
 const get=(entries:Readonly<Record<string,string>>,key:string)=>Object.hasOwn(entries,key)?entries[key]:undefined;
 const family=get(host.os,os[0]!),cpu=get(host.arch,arch[0]!),platform=family&&cpu?`${family}-${cpu}`:"";
 return checkoutExecutionPlatformIsV1(platform)?{platform}:{fault:"worker-platform-invalid"};
}

/** 🔌️ Gets the decision from the launcher-bound Rust worker under the original operation's signal. */
export async function nativePlacementV1(executable:string,request:PlacementRequestV1,signal:AbortSignal):Promise<PlacementDecisionV1>{
 const encoded=JSON.stringify({version:protocol.version,...request});
 if(Buffer.byteLength(encoded)>protocol.maximumBytes)throw refuseBuildV1("invalid","remote-execution.named-placement-observation-exceeds-its-frame");
 const stopped=new AbortController(),control=AbortSignal.any([signal,stopped.signal,AbortSignal.timeout(protocol.timeoutMilliseconds)]);
 let result:unknown,received=false;
 const code=await profilePhaseV1("tool.fleet.placement.native",()=>observeProcessLinesV1(executable,[protocol.argument],control,line=>{
  if(received||Buffer.byteLength(line)>protocol.maximumBytes){stopped.abort();return;}
  received=true;
  try{result=JSON.parse(line);}catch{stopped.abort();}
 },encoded));
 signal.throwIfAborted();
 if(code===0&&typeof result==="object"&&result!==null&&!Array.isArray(result)){
  const row=result as Record<string,unknown>;
  if(row.version===protocol.version&&Object.keys(row).length===2){
   if(typeof row.fault==="string"&&(faults as readonly string[]).includes(row.fault))return {fault:row.fault};
   if(request.kind==="platform"&&typeof row.platform==="string"&&checkoutExecutionPlatformIsV1(row.platform))return {platform:row.platform};
   if(request.kind==="placement"&&row.selected===true)return {selected:true};
  }
 }
 throw refuseBuildV1("failed","remote-execution.launcher-bound-named-placement-decision-unavailable");
}

/** 🏷️ The origin a requested worker name stands for: the name itself when it is a known origin, else the one known origin whose last dash segment is the name (`m03` for `g1-m03`, any letter case); `null` when none or more than one matches.
 * @see ./🐍️names.py the independent reading
 * @see ./🧪️names.json the shared vectors */
export function resolveWorkerNameV1(requested:string,known:readonly string[]):string|null{
 if(known.includes(requested))return requested;
 const found=known.filter(name=>name.toLowerCase().endsWith("-"+requested.toLowerCase()));
 return found.length===1?found[0]!:null;
}

/** 📋️ The sentence that tells which worker names are valid, in the language asked; empty when no name is known. */
export function workerNamesTextV1(known:readonly string[],language:"en"|"de"):string{
 if(known.length===0)return "";
 const names=[...known].sort().join(", ");
 return language==="en"?`valid names: ${names} (a short name such as m03 is accepted when it is unique)`:`gültige Namen: ${names} (ein Kurzname wie m03 wird angenommen, wenn er eindeutig ist)`;
}
