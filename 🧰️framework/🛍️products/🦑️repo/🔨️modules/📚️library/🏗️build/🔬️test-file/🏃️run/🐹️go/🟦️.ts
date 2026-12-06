import {realpathSync} from "node:fs";
import {isAbsolute,resolve} from "node:path";
import {isOwnedCommandFailureV1} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📪️outcome/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {readTestShardV1,testReportPathV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🚦️protocol/🟦️.ts";
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runRepositoryCommand} from "../../../../🏃️process/🎛️owned-execution/🟦️.ts";
import {recordUsedV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {observeProcessLinesV1} from "../../../../../../../../🔨️modules/🏃️process/📥️capture/📄️lines/🟦️.ts";
import {validateTestFileDocumentV1,type TestFilePlanV1,type TestFileRouteV1} from "../../🟦️.ts";
import type {TestFileLanguageV1} from "../../📖️texts/🟦️.ts";
import wire from "./🔣️.json" with {type:"json"};

const port=wire.definitions.Port.const;

/** 🧭️ Reads a complete pure Go plan from the launcher-bound observer before run admission. */
export async function planNativeGoTestFilesV1(root:string,cwd:string,files:readonly string[],language:TestFileLanguageV1,environment:NodeJS.ProcessEnv,abort?:AbortSignal):Promise<TestFilePlanV1|undefined>{
 abort?.throwIfAborted();
 const planner=wire.definitions.PlanPort.const,executable=environment[planner.environment];
 if(!executable||!isAbsolute(executable)||environment.SEMIO_TOOL_GUARD==="off")return undefined;
 if(!files.length||files.length>wire.definitions.PlanRequest.properties.files.maxItems||files.some(file=>!file.endsWith("_test.go")))return undefined;
 const input=JSON.stringify({version:1,cwd,files,language});
 if(Buffer.byteLength(input)>planner.maximumRequestBytes)return undefined;
 try{
  if(registeredToolExecutableV1("repo",root)!==executable)return undefined;
  const deadline=AbortSignal.timeout(planner.maximumElapsedMilliseconds);
  const signal=abort===undefined?deadline:AbortSignal.any([abort,deadline]);
  let answer:unknown;
  const status=await observeProcessLinesV1(executable,[planner.argument,root],signal,line=>{answer=JSON.parse(line);},input,{
   maximumLineBytes:planner.maximumOutputBytes,maximumLines:1,environment,
  });
  abort?.throwIfAborted();
  if(status!==0||validateJsonSchemaSubset(wire.definitions.PlanReply,answer,wire).length)return undefined;
  const {plan,used}=answer as {plan:TestFilePlanV1;used:readonly string[]};
  if(validateTestFileDocumentV1("Plan",plan).length||!plan.files.length
   ||plan.files.some(row=>row.mode!=="go"||row.table!==null||row.selection?.program!=="go"))return undefined;
  if(used.some(path=>/[\\:\0]/u.test(path)||path.split("/").some(part=>part===""||part==="."||part==="..")))return undefined;
  if(plan.files.some(row=>row.selection?.program==="go"&&(!used.includes(row.file)||!used.includes(row.selection.manifest))))return undefined;
  recordUsedV1(environment,used);
  return plan;
 }catch(error){abort?.throwIfAborted();return undefined;}
}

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
