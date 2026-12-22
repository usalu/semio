#!/usr/bin/env repo
import {dirname,relative,resolve,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {Script,ScriptRouter,scriptResourceProcessEnvironmentV1,withScriptInvocationSignalV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runRepoScriptMain} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🏃️process/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {withRootCommandCapacityV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";

const dev="✏️s/🧑‍💻dev",registry="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry",osdev="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript";
const routes={
 "claims-generate":{cwd:dev,script:dev+"/📜️script.ts",args:["stdio-format-claims"]},
 "claims-check":{cwd:dev,script:dev+"/📜️script.ts",args:["stdio-format-claims","check"]},
 "catalog-generate":{cwd:dev,script:dev+"/🧩️catalog/📣️publication/📜️script.ts",args:["generate"]},
 "catalog-check":{cwd:dev,script:dev+"/🧩️catalog/📣️publication/📜️script.ts",args:["check"]},
 "catalog-verify":{cwd:dev,script:dev+"/🧩️catalog/📣️publication/📜️script.ts",args:["verify"]},
 "catalog-inputs":{cwd:dev,script:dev+"/🧩️catalog/📣️publication/📜️script.ts",args:["inputs"]},
 "channel-check":{cwd:osdev,script:osdev+"/📜️script.ts",args:["channel-version","check-descriptors"]},
 "session-2d":{cwd:registry,script:registry+"/📜️script.ts",args:["session","generation2d"],catalog:true},
 "session-3d":{cwd:registry,script:registry+"/📜️script.ts",args:["session","generation3d"],catalog:true},
} as const;
class Managed extends Script {
 async run(args:string[]):Promise<void>{
  if(resolve(process.cwd())!==resolve(this.repoRoot)||args.length!==1||!Object.hasOwn(routes,args[0]!))throw Error("publication fallback requires workspace cwd and one declared route");
  const name=args[0] as keyof typeof routes,row=routes[name],control=scriptCompilerAdmissionControlV1(this.invocation,"publication-fallback:"+name,0);
  await withRootCommandCapacityV1("publication-fallback:"+name,async grant=>{
   if(!grant.SEMIO_HOST_CAPACITY_GRANT)throw Error("Publication fallback requires a genuine host capacity grant");
   await withScriptInvocationSignalV1(this.invocation,control.signal,async child=>{
    const childControl=scriptCompilerAdmissionControlV1(child,"publication-fallback:owner",0),extra="catalog" in row?{SEMIO_PLUGIN_CATALOG:resolve(this.repoRoot,dev,"🧩️catalog/🤖️generated")}:{},env=scriptResourceProcessEnvironmentV1(childControl,{...process.env,...grant,...extra});
    await runOwnedCommand("repo",[resolve(this.repoRoot,row.script),...row.args],resolve(this.repoRoot,row.cwd),"publication-fallback:owner",0,{env,control:childControl,signal:childControl.signal});
   });
  },{environment:process.env,signal:control.signal});
 }
}
class Plan extends Script {
 run(args:string[]):void{
  if(args.length)throw Error("publication fallback plan takes no arguments");
  const authority=readNativeCallerAuthorityV1(this.invocation.capabilities);if(authority.role!=="build-orchestration"||resolve(authority.repositoryRoot)!==resolve(this.repoRoot))throw Error("Actual caller authority required");
  console.log(JSON.stringify({authority:authority.role,routes},null,2));
 }
}
if(process.env.SEMIO_BUILD_MODE!==undefined&&process.env.SEMIO_BUILD_MODE!=="prototype")throw Error("publication fallback requires prototype");
process.env.SEMIO_BUILD_MODE="prototype";
const router=new ScriptRouter(dirname(fileURLToPath(import.meta.url))).register("run",Managed).register("plan",Plan);
await runRepoScriptMain(router,import.meta.url,{freshCapabilities:argv=>createNativeBuildCallerCapabilitiesV1(router.repoRoot,["./"+relative(router.repoRoot,import.meta.path).split(sep).join("/"),...argv],"semio",process.env)});
