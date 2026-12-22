#!/usr/bin/env repo
import {dirname,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {Script,ScriptRouter,scriptResourceProcessEnvironmentV1,withScriptInvocationSignalV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runRepoScriptMain} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {requireRanHereV1,withBuildCapacityV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {CARGO_RELAY_SCRIPT} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";

const common=["test","--locked","--no-fail-fast","-j","1"];
const selections={
 hub:[...common,"--manifest-path","🌎️hub/Cargo.toml","-p","semio-hub-procedural","--test","boot_deadline","--test","close_ladder","--test","idle_turns"],
 composition:[...common,"--manifest-path","✏️s/🧑‍💻dev/🧩️composition/Cargo.toml","-p","semio-s-composition-laws","--test","generation2d-mounted-viewer","--test","generation2d-example-export","--test","generation3d-example-geometry"],
} as const;
class Laws extends Script {
 async run(args:string[]):Promise<void>{
  if(resolve(process.cwd())!==resolve(this.repoRoot))throw Error("native-laws requires workspace cwd");
  if(args.length!==1||!Object.hasOwn(selections,args[0]))throw Error("native-laws run hub|composition");
  if(process.env.SEMIO_BUILD_MODE!==undefined&&process.env.SEMIO_BUILD_MODE!=="prototype")throw Error("native-laws requires prototype");
  process.env.SEMIO_BUILD_MODE="prototype";
  const cargo=[...selections[args[0] as keyof typeof selections]],admission=["cargo","--store=shared","--configuration=prototype","--parallelism=1","--",...cargo];
  const control=scriptCompilerAdmissionControlV1(this.invocation,"native-laws:"+args[0],0);
  const outcome=await withBuildCapacityV1(admission,process.env,async({signal,handle})=>{
   const signals=[control.signal,signal,handle?.preempted].filter((value):value is AbortSignal=>value!==undefined);
   await withScriptInvocationSignalV1(this.invocation,AbortSignal.any(signals),async child=>{
    const childControl=scriptCompilerAdmissionControlV1(child,"native-laws:relay",0);
    const env=scriptResourceProcessEnvironmentV1(childControl,process.env);
    await runOwnedCommand("repo",[CARGO_RELAY_SCRIPT,"relay",...cargo],this.repoRoot,"native-laws:relay",0,{env,control:childControl,signal:childControl.signal});
   });
  },{control,cwd:this.repoRoot,repositoryRoot:this.repoRoot,exitCode:()=>process.exitCode});
  requireRanHereV1(outcome);
 }
}
class Plan extends Script {run(args:string[]):void{if(args.length)throw Error("native-laws plan accepts no arguments");const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);if(authority.role!=="build-orchestration"||resolve(authority.repositoryRoot)!==resolve(this.repoRoot))throw Error("native caller authority refused");console.log(JSON.stringify({authority:authority.role,selections},null,2));}}
const router=new ScriptRouter(dirname(fileURLToPath(import.meta.url))).register("run",Laws).register("plan",Plan);
await runRepoScriptMain(router,import.meta.url,{freshCapabilities:argv=>createNativeBuildCallerCapabilitiesV1(router.repoRoot,["./"+relative(router.repoRoot,import.meta.path).split(sep).join("/"),...argv],"semio",process.env)});
