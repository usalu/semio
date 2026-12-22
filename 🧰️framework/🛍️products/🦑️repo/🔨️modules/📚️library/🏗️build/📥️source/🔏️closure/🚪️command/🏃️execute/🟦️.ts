import {capturedCommandLineFitsV1,capturedLoaderArgumentsV1} from "../../🍞️bun/🚚️launch/🟨️.mjs";
import { refuseBuildV1 } from "../../../../📖️texts/🟦️.ts";
import{prepareRepoCpuProfileArgumentsV1}from"../../../../⏱️profile/📊️cpu/🟨️.mjs";
import{resolve}from"node:path";
import{captureCompilerBuildSourceClosureV1,captureCompilerBuildSourceInventoryV1,type NxAuthorizerCatalogueCollectorV1}from"../../🏗️compiler/🟦️.ts";
import{nativeSourceMaterializerV1,sourceSnapshotFileVariableV1,withNativeSourceSnapshotV1}from"../../🧱️materialization/🟦️.ts";
import{buildSourceClosureTextV1,buildSourceClosureStreamLoaderV1,leaseBuildSourceContentsV1,publishBuildSourceClosureV1}from"../../🟦️.ts";
import{contentStoreDirectoryV1}from"../../../../🏛️sealed/🌳️state/🟦️.ts";
import contentStoreSchema from"../../../../🏛️sealed/🌳️state/🧬️schema/🔣️.json"with{type:"json"};
import{runOwnedCommand,writeOwnedCommandOutputV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,requireIssuedScriptInvocationV1,scriptResourceProcessEnvironmentV1,scriptInvocationBudget,withIssuedResourceOperationV1,type ScriptInvocation}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{implementationProcessEnvironmentV1,withRecapturedSnapshotV1}from"../🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};

/** 🏃️ Streams an admitted command with unchanged caller stdin, Original, output and cancellation; the child never uses Bun's transpiler cache, which is keyed by file content and replays the absolute import paths of whichever checkout or overlay it saw first. */
export async function executeCapturedBuildSourceV1(workspace:string,entry:string,args:readonly string[],original:ScriptInvocation,control:ResourceLeaseControl,environment:Readonly<Record<string,string|undefined>>=process.env,catalogueData:false|NxAuthorizerCatalogueCollectorV1=false):Promise<void>{
 requireIssuedScriptInvocationV1(original);
 requireIssuedResourceControlInvocationV1(control,original);
 await withIssuedResourceOperationV1(control,async()=>{
  const launch=async(sha256:string,size:number,source:{file:string}|{text:string},tap:(line:string)=>void)=>{
   const argv=[...prepareRepoCpuProfileArgumentsV1(environment),...capturedLoaderArgumentsV1(buildSourceClosureStreamLoaderV1,[sha256,...args])];
   if(size>schema.definitions.Policy.const.maximumSnapshotBytes||!capturedCommandLineFitsV1(process.execPath,argv))throw refuseBuildV1("invalid","source.bounded-captured-command-publication-required");
   requireIssuedResourceControlInvocationV1(control,original);
   const env={...implementationProcessEnvironmentV1(args,scriptResourceProcessEnvironmentV1(control,environment),environment),[sourceSnapshotFileVariableV1]:"file" in source?source.file:undefined,[contentStoreSchema.definitions.Policy.const.contentsEnvironment]:contentStoreDirectoryV1(workspace)};
   await runOwnedCommand(process.execPath,argv,process.cwd(),"repository:command",scriptInvocationBudget(original,0),{
    control,signal:control.signal,env,...(process.platform==="darwin"&&environment.SEMIO_SERVICE_ROUTE==="launchd"&&args.length===3&&args[0]==="service"&&args[1]==="host"&&args[2]==="run"?{diagnosticDescriptor:2 as const}:{}),...("text" in source?{auxiliaryInput:{version:1,text:source.text}}:{}),outputStyle:"stream-without-prefixes",onProgress:line=>{tap(line);return writeOwnedCommandOutputV1(process.stderr,line+"\n",control);},
   });
   requireIssuedResourceControlInvocationV1(control,original);
  };
  const executable=nativeSourceMaterializerV1(resolve(workspace),environment);
  await withRecapturedSnapshotV1(async tap=>{
   if(executable){
    const inventory=await captureCompilerBuildSourceInventoryV1(workspace,entry,original,control,environment,catalogueData);
    const release=leaseBuildSourceContentsV1(contentStoreDirectoryV1(workspace),inventory.files.map(row=>row.sha256));
    try{if(await withNativeSourceSnapshotV1(executable,inventory,original,control,contentStoreDirectoryV1(workspace),({file,sha256,bytes})=>launch(sha256,bytes,{file},tap)))return;}finally{release();}
   }
   const closure=await captureCompilerBuildSourceClosureV1(workspace,entry,original,control,environment,catalogueData),{text,sha256}=buildSourceClosureTextV1(closure),release=publishBuildSourceClosureV1(closure,contentStoreDirectoryV1(workspace));
   try{await launch(sha256,Buffer.byteLength(text),{text},tap);}finally{release();}
  },line=>writeOwnedCommandOutputV1(process.stderr,line,control),undefined,environment);
 });
}
