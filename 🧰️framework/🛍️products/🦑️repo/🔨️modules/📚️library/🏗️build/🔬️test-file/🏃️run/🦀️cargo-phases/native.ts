import {lstat,mkdtemp,open,rm} from "node:fs/promises";
import {isAbsolute,join} from "node:path";
import {isOwnedCommandFailureV1} from "../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/📪️outcome/🟦️.ts";
import {registeredToolExecutableV1} from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import {readTestShardV1,testReportPathV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🚦️protocol/🟦️.ts";
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {runRepositoryCommand} from "../../../../🏃️process/🎛️owned-execution/🟦️.ts";
import {observeCargoTestStartV1} from "./🟦️.ts";
import wire from "./🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";

const port=wire.definitions.Port.const,verdictPort=wire.definitions.VerdictPort.const;
export const CARGO_PHASE_REQUEST_ENVIRONMENT_V1=port.request;

/** 📬 Carries Cargo harness counts observed by the native worker after compilation. */
export type NativeCargoVerdictV1=Readonly<{version:1;counts:Readonly<{pass:number;fail:number}>|null}>;

async function readVerdict(file:string):Promise<NativeCargoVerdictV1>{
 const handle=await open(file,"r");
 try{
  const maximum=verdictPort.maximumBytes,buffer=Buffer.alloc(maximum+1),facts=await handle.stat();
  if(!facts.isFile()||facts.size===0||facts.size>maximum)throw refuseBuildV1("invalid","test-file.invalid-native-cargo-test-verdict");
  const {bytesRead}=await handle.read(buffer,0,buffer.length,0);
  if(bytesRead!==facts.size)throw refuseBuildV1("invalid","test-file.invalid-native-cargo-test-verdict");
  const document=JSON.parse(buffer.toString("utf8",0,bytesRead)) as Partial<NativeCargoVerdictV1>|null;
  const counts=document?.counts,validCount=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0;
  if(document?.version!==1||Object.keys(document).length!==2
    ||counts!==null&&(!counts||Object.keys(counts).length!==2||!validCount(counts.pass)||!validCount(counts.fail)))throw refuseBuildV1("invalid","test-file.invalid-native-cargo-test-verdict");
  return {version:1,counts};
 }finally{await handle.close();}
}

/** 🦀 Runs the admitted Cargo command with the native worker owning phase time and settlement. */
export async function runNativeCargoTestFileV1(invocation:ScriptInvocation,root:string,arguments_:readonly string[],label:string,
 environment:NodeJS.ProcessEnv,preparationMs:number,executionMs:number,onTestStart:()=>void,
 onVerdict:(verdict:NativeCargoVerdictV1|undefined)=>void):Promise<boolean>{
 const executable=environment[port.environment];
 if(!executable||environment[verdictPort.environment]!==executable||!isAbsolute(executable)||environment.SEMIO_TOOL_GUARD==="off"
   ||readTestShardV1(environment)||testReportPathV1(environment))return false;
 try{if(registeredToolExecutableV1("repo",root)!==executable)return false;}
 catch(error){if((error as {code?:string}).code==="tool-missing")return false;throw error;}
 const artifacts=environment.SEMIO_TEST_ARTIFACT_DIR;
 if(!artifacts||!isAbsolute(artifacts))return false;
 const prefix=join(artifacts,verdictPort.directoryPrefix);
 if(join(prefix+"FFFFFF",verdictPort.filename).length>256)return false;
 checkScriptInvocation(invocation);
 const scratch=await mkdtemp(prefix).catch(()=>undefined);
 if(scratch===undefined){checkScriptInvocation(invocation);return false;}
 try{
  checkScriptInvocation(invocation);
  const file=join(scratch,verdictPort.filename);
  const request=JSON.stringify({version:1,arguments:arguments_,preparationMs,executionMs,verdict:file});
  if(file.length>256||Buffer.byteLength(request)>port.maximumRequestBytes)return false;
  const observe=observeCargoTestStartV1(onTestStart);
  onVerdict({version:1,counts:null});
  const outcome=await runRepositoryCommand(invocation,executable,[port.argument],root,label,
   {version:1,maximumElapsedMilliseconds:preparationMs*port.preparationCeilingFactor+executionMs,output:{maximumBytes:134217728,maximumLines:65536,stream:true}},
   {stdout:"stderr",env:{...environment,[port.request]:request},outputConsumer:(bytes,stream)=>{if(stream==="stdout")observe(bytes);}})
   .then(()=>undefined,(error:unknown)=>({error}));
  checkScriptInvocation(invocation);
  if(outcome&&isOwnedCommandFailureV1(outcome.error)&&outcome.error.outcome.signal===null){
   const status=outcome.error.outcome.status;
   if(status===port.unavailable){
    const missing=await lstat(file).then(()=>false,(error:unknown)=>(error as NodeJS.ErrnoException).code==="ENOENT");
    checkScriptInvocation(invocation);
    if(missing){onVerdict(undefined);return false;}
    throw outcome.error;
   }
   const verdict=await readVerdict(file).catch(()=>undefined);
   checkScriptInvocation(invocation);
   if(verdict!==undefined)onVerdict(verdict);
   const message=(port.phaseErrors as Readonly<Record<string,string>>)[String(status)];
   throw message===undefined?outcome.error:Error(message);
  }
  if(outcome)throw outcome.error;
  const verdict=await readVerdict(file);
  checkScriptInvocation(invocation);
  onVerdict(verdict);
  return true;
 }finally{await rm(scratch,{recursive:true,force:true});}
}
