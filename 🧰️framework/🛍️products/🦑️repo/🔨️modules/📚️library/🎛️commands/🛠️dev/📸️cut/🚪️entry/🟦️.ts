import {existsSync,lstatSync} from "node:fs";
import {join,resolve} from "node:path";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {pythonEnvironmentInterpreterV1,pythonEnvironmentOfProjectV1,toolchainRootsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🧰️toolchains/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {rootDevPlaygroundRequestV1} from "../../🌱️birth/📨️playground-request/🟦️.ts";
import {requireReceivedPlaygroundCutControlV1,requireReceivedPlaygroundExecutionRootV1,withReceivedPlaygroundCutV1,type PlaygroundSourceCutV1} from "../🟦️.ts";
import { refuseDevV1 } from "../../📖️texts/🟦️.ts";

type RootPlaygroundCutV1=Readonly<{cut:PlaygroundSourceCutV1;control:ResourceLeaseControl;root:string;workspace:string}>;
const received=new WeakMap<ScriptInvocation,RootPlaygroundCutV1>();

/** 🛂️ Retains the exact parent-issued overlay before the dependency gate and router dispatch. */
export async function withRootReceivedPlaygroundV1<T>(root:string,argv:readonly string[],invocation:ScriptInvocation,dispatch:()=>Promise<T>):Promise<T>{
 if(!rootDevPlaygroundRequestV1(argv)?.sourceCut)return dispatch();
 const workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot;
 if(resolve(root)===workspace)return dispatch();
 return withReceivedPlaygroundCutV1(invocation,argv,async(cut,control)=>{
  const actual=requireReceivedPlaygroundExecutionRootV1(invocation,cut);
  if(actual!==resolve(root)||received.has(invocation))throw refuseDevV1("invalid","cut.exact-captured-playground-router-required");
  received.set(invocation,Object.freeze({cut,control,root:actual,workspace}));
  try{return await dispatch();}finally{received.delete(invocation);}
 });
}

/** 🎟️ Reads the cut retained by this exact root router invocation. */
export function rootReceivedPlaygroundV1(invocation:ScriptInvocation):RootPlaygroundCutV1|undefined{
 const scope=received.get(invocation);
 if(scope)requireReceivedPlaygroundCutControlV1(invocation,scope.cut,scope.control);
 return scope;
}

/** 🐍️ Resolves captured dependency declarations against the original managed toolchain. */
function admitCapturedDependenciesV1(root:string,workspace:string):true{
 if(!lstatSync(join(root,"node_modules"),{throwIfNoEntry:false})?.isDirectory())throw refuseDevV1("invalid","cut.captured-workspace-dependency-bindings-required");
 const project=existsSync(join(root,"pyproject.toml")),lock=existsSync(join(root,"uv.lock"));
 if(project!==lock)throw refuseDevV1("invalid","cut.complete-captured-python-dependency-declaration-required");
 if(project&&!existsSync(pythonEnvironmentInterpreterV1(pythonEnvironmentOfProjectV1(root,"workspace",toolchainRootsV1(workspace)))))throw refuseDevV1("invalid","cut.prepared-python-environment-for-captured-workspace-lock");
 return true;
}

/** 🐍️ Admits the exact received product overlay only after its captured dependencies are ready. */
export function admitRootReceivedPlaygroundDependenciesV1(invocation:ScriptInvocation):boolean{
 const scope=rootReceivedPlaygroundV1(invocation);
 return scope?admitCapturedDependenciesV1(scope.root,scope.workspace):false;
}

/** 🪟️ Admits the verified bound runtime with the same captured dependency checks. */
export async function admitRootBoundPlaygroundDependenciesV1(root:string,argv:readonly string[],invocation:ScriptInvocation):Promise<boolean>{
 let workspace:string;
 try{workspace=readNativeCallerAuthorityV1(invocation.capabilities).repositoryRoot;}catch{return false;}
 const {requireHeldBoundRuntimePlaygroundV1}=await import("../🌱️bootstrap/🟦️.ts");
 return requireHeldBoundRuntimePlaygroundV1(invocation,root,workspace,argv)?admitCapturedDependenciesV1(root,workspace):false;
}
