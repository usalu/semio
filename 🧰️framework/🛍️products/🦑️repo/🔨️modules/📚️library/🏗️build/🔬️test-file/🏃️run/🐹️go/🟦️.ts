import {realpathSync} from "node:fs";
import {isAbsolute,resolve} from "node:path";
import {isOwnedCommandFailureV1} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📪️outcome/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {readTestShardV1,testReportPathV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🚦️protocol/🟦️.ts";
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runRepositoryCommand} from "../../../../🏃️process/🎛️owned-execution/🟦️.ts";
import type {TestFileRouteV1} from "../../🟦️.ts";
import wire from "./🔣️.json" with {type:"json"};

const port=wire.definitions.Port.const;

/** 🐹️ Keeps the admitted Go runner under the original test process scope and output policy. */
export async function runNativeGoTestFileV1(original:ScriptInvocation,root:string,route:TestFileRouteV1,environment:NodeJS.ProcessEnv,budgetMs:number):Promise<boolean>{
 const executable=environment[port.environment],selection=route.selection;
 if(!executable||!isAbsolute(executable)||selection?.program!=="go"||environment.SEMIO_TOOL_GUARD==="off")return false;
 if(readTestShardV1(environment)||testReportPathV1(environment))return false;
 const file=resolve(root,route.file),manifest=resolve(root,selection.manifest);
 if(file.length>256||manifest.length>256||realpathSync(file)!==file||realpathSync(manifest)!==manifest)return false;
 try{if(registeredToolExecutableV1("repo",root)!==executable)return false;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return false;throw error;}
 const request=JSON.stringify({version:1,file:route.file,selection});
 if(Buffer.byteLength(request)>port.maximumRequestBytes)return false;
 checkScriptInvocation(original);
 try{
  await runRepositoryCommand(original,executable,[port.argument],root,"test-file-"+route.runner,
   {version:1,maximumElapsedMilliseconds:budgetMs,output:{maximumBytes:134217728,maximumLines:65536}},
   {stdout:"stderr",env:{...environment,[port.request]:request}});
  return true;
 }catch(error){
  if(isOwnedCommandFailureV1(error)&&error.outcome.status===port.unavailable&&error.outcome.signal===null){checkScriptInvocation(original);return false;}
  throw error;
 }
}
