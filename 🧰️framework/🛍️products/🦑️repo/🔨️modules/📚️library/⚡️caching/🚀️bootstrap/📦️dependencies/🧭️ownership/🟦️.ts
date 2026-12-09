import {isAbsolute} from "node:path";
import {compileJsonSchemaSubset,type CompiledJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {profilePhaseV1} from "../../../../🏗️build/⏱️profile/🟨️.mjs";
import {javascriptInstallSchemaV1} from "../💾️storage/🧱️schemas/🟦️.ts";
import type {JavascriptDependencySourceOwnersV1} from "../💾️storage/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

const port=schema.definitions.Port.const;
const replyPolicy=schema.definitions.Reply;
let validate:CompiledJsonSchemaSubset|undefined;
type Projection=Readonly<{owners:JavascriptDependencySourceOwnersV1;requirements:readonly (readonly string[])[]}>;

/** 🧭 Projects the dependency owner closure through the frontend selected for this Original. */
export function nativeDependencyWorkerV1(workspace:string):string|undefined{
 const executable=process.env[port.environment];
 return executable&&isAbsolute(executable)&&executable===process.env.SEMIO_TOOL_REPO&&registeredToolExecutableV1("repo",workspace)===executable?executable:undefined;
}

/** 🧮 Computes the complete native dependency scope projection through the bound worker. */
export async function nativeDependencyOwnershipV1(workspace:string,control:ResourceLeaseControl,input:()=>unknown):Promise<Projection|undefined>{
 const executable=nativeDependencyWorkerV1(workspace);
 if(!executable)return undefined;
 return profilePhaseV1("dependencies.ownership.native",async()=>{
  checkResourceLeaseControl(control);
  const bytes=Buffer.from(JSON.stringify(input()));
  if(bytes.length>port.maximumInputBytes)throw refuseCachingV1("invalid","bootstrap.source-owner-request-byte-capacity-exceeded");
  const child=await captureOwnedCommandResultV1(executable,[port.argument],workspace,{
   control,input:{version:1,base64:bytes.toString("base64")},output:{maximumBytes:port.maximumOutputBytes,maximumLines:8},
  });
  checkResourceLeaseControl(control);
  if(child.status!==0||child.signal!==null)throw Error(child.stderr.trim()||"Native dependency ownership planning did not complete");
  const result:unknown=JSON.parse(child.stdout);
  const contract=validate??=compileJsonSchemaSubset({...replyPolicy,properties:{...replyPolicy.properties,owners:javascriptInstallSchemaV1.$defs.SourceOwnerPlan}});
  if(contract.validate(result).length)throw refuseCachingV1("invalid","bootstrap.closed-native-dependency-ownership-required");
  const {owners,requirements}=result as Projection,names=new Set(owners.scopes.map(row=>row.scope));
  if(requirements.length!==owners.scopes.length||requirements.some((scope,index)=>!scope.includes(owners.scopes[index]!.scope)||scope.some(owner=>!names.has(owner))))throw refuseCachingV1("invalid","bootstrap.complete-native-dependency-ownership-closure-required");
  for(const scope of owners.scopes){scope.members.forEach(Object.freeze);Object.freeze(scope.members);Object.freeze(scope.owners);Object.freeze(scope);}
  for(const source of owners.sources){source.memberships.forEach(Object.freeze);Object.freeze(source.memberships);Object.freeze(source);}
  Object.freeze(owners.scopes);Object.freeze(owners.sources);
  requirements.forEach(Object.freeze);
  return Object.freeze({owners:Object.freeze(owners),requirements:Object.freeze(requirements)});
 });
}
