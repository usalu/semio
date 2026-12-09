import {compileJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/🟦️.ts";
import {captureOwnedCommandResultV1} from "../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📥️capture/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../../../../../🏗️build/⏱️profile/🟨️.mjs";
import {nativeDependencyWorkerV1} from "../🟦️.ts";
import type {GenerationEvidenceV1} from "../../🧾️generation/🟦️.ts";
import {checkJavascriptDependencyReadContextV1,type JavascriptDependencyReadContextV1} from "../../💾️storage/📥️read-context/🟦️.ts";
import owners from "../🔣️.json" with {type:"json"};
import schema from "./🔣️.json" with {type:"json"};
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

const port=schema.definitions.Port.const,contract=compileJsonSchemaSubset(schema.definitions.Reply);
export type DependencyFrontierV1=Readonly<{rows:readonly (readonly unknown[])[];flags:readonly (readonly [string,number])[]}>;

/** 🧾️ Filters sealed frontier rows under the same dependency Store read lease. */
export async function nativeDependencyFrontierV1(workspace:string,context:JavascriptDependencyReadContextV1,control:ResourceLeaseControl,evidence:GenerationEvidenceV1,manifestTexts:readonly string[]):Promise<DependencyFrontierV1|undefined>{
 if(evidence.rows<port.minimumRows||process.platform==="win32")return undefined;
 const executable=nativeDependencyWorkerV1(workspace);
 if(!executable||process.env[port.environment]!==executable)return undefined;
 return profilePhaseV1("dependencies.frontier.native",async()=>{
  checkJavascriptDependencyReadContextV1(context,control);
  const body=Buffer.from(JSON.stringify({version:1,workspace,store:context.root,evidence,manifestTexts}));
  if(body.length>owners.definitions.Port.const.maximumInputBytes)return undefined;
  const activity=(count:number)=>control.publish({resource:`dependencies:frontier:${count}/${evidence.rows}`,mode:"shared",elapsedMs:0});
  await activity(0);
  const child=await captureOwnedCommandResultV1(executable,[port.argument],workspace,{
   control,input:{version:1,base64:body.toString("base64")},output:{maximumBytes:port.maximumReplyBytes,maximumLines:8},
  });
  checkJavascriptDependencyReadContextV1(context,control);
  if(child.status===port.unavailable&&child.signal===null)return undefined;
  if(child.status!==0||child.signal!==null)throw refuseCachingV1("failed","bootstrap.native-dependency-membership-verification-failed");
  const result=JSON.parse(child.stdout) as DependencyFrontierV1&{sha256:string};
  if(contract.validate(result).length||result.sha256!==evidence.sha256||result.rows.length>evidence.rows)throw refuseCachingV1("invalid","bootstrap.exact-sealed-generation-frontier-response-required");
  profileMarkV1("dependencies.frontier.filtered",`${result.rows.length}/${evidence.rows}`);
  await activity(evidence.rows);
  return result;
 });
}
