import assert from "node:assert/strict";
import { isAbsolute,join,relative,sep } from "node:path";
import { realpath } from "node:fs/promises";
import { readGuardedBimBuildV1 } from "./bim-compiled-component.ts";
import { withBimCandidatePlannedRuntimeV1 } from "./bim-candidate-planned-runtime.ts";
import { withBimPrivateBuildRuntimeV1 } from "./bim-private-build-runtime.ts";

type Options=Readonly<{sourceRoot:string;sourceCut:string;buildPath:string;buildPin:string;signal:AbortSignal}>;
type Runtime=Readonly<{sourceRoot:string;root:string;verify:()=>Promise<void>}>;
type Ports=Readonly<{read:typeof readGuardedBimBuildV1;capture:typeof withBimCandidatePlannedRuntimeV1;project:typeof withBimPrivateBuildRuntimeV1}>;
const native:Ports={read:readGuardedBimBuildV1,capture:withBimCandidatePlannedRuntimeV1,project:withBimPrivateBuildRuntimeV1};

/** 🧭 Holds the exact retained candidate provider and source projection through browser work. */
export async function withBimBrowserRuntimeV1<T>(request:Options,body:(runtime:Runtime)=>Promise<T>,ports:Ports=native):Promise<T>{
 const {sourceRoot,sourceCut,buildPath,buildPin,signal}=request,build=await ports.read(buildPath,buildPin,signal);
 assert.ok(build.candidateDigest===sourceCut&&await realpath(sourceRoot)===sourceRoot&&await realpath(build.workspace)===build.workspace&&build.state===join(build.workspace,".cache")&&await realpath(build.state)===build.state,"Exact retained candidate runtime required");
 const output=relative(build.workspace,build.storeReceipt);
 assert.ok(output&&!isAbsolute(output)&&output!==".."&&!output.startsWith(".."+sep),"Candidate build output is outside its workspace");
 const previous=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 process.env.SEMIO_MACHINE_STATE_DIRECTORY=build.state;
 try{
  const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_BUILD_MODE:"release"};
  const capacityEnvironment=Object.fromEntries(Object.entries(environment).filter((entry):entry is [string,string]=>typeof entry[1]==="string"));
  return await ports.capture({workspace:build.workspace,source:sourceRoot,digest:sourceCut,argv:["run",build.task,"--language=en","--configuration=release","--skip-cache","--skip-remote-cache"],commandId:"run",environment,capacityEnvironment,signal},issued=>
   ports.project(issued,[output.split(sep).join("/")],runtime=>body(runtime)));
 }finally{
  if(previous===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=previous;
 }
}
