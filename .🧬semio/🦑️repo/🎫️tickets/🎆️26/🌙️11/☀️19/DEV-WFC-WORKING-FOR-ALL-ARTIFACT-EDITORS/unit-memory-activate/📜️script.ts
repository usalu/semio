/** 🔀️ Builds the signed native release and activates it with every check of the native installer and nothing after it: no Nx storage, no daemon staging, no fleet publication and no graph service start. */
import {BundleScript,ScriptRouter,checkScriptInvocation,createIssuedResourceControlV1,requireIssuedResourceControlInvocationV1,scriptInvocationBudget,scriptInvocationEnvironment,scriptResourceProcessEnvironmentV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {compilerAdmissionBudgetV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {runOwnedCommand} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {nativeRepoPublicationV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📍️publication/🟦️.ts";
import {withNativeRepoInstallationArtifactV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/✅️verification/📦️release/🟦️.ts";
import {nativeRepoActiveFrontendV1,nativeRepoInstallationPlanV1,probeNativeRepoToolDispatchV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🟦️.ts";
import installation from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json" with {type:"json"};
import generation from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️schema/🧬️generation.json" with {type:"json"};
import {homedir} from "node:os";
import {runRepoScriptMain} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🧭️routing/🚪️entrypoint/🟦️.ts";
import {createNxBootstrapCapabilitiesV1} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📥️caller/🟦️.ts";
import {runBuildScript} from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🟦️.ts";

class BuildScript extends BundleScript {
 async run():Promise<void>{
  await runBuildScript({root:this.repoRoot+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp",repoRoot:this.repoRoot,invocation:this.invocation});
 }
}

class ActivateScript extends BundleScript {
 async run():Promise<void>{
  const control=createIssuedResourceControlV1(this.invocation,"repo:install",0);
  requireIssuedResourceControlInvocationV1(control,this.invocation);
  const check=()=>{checkScriptInvocation(this.invocation);checkResourceLeaseControl(control);};
  const {binary:source,mode}=nativeRepoPublicationV1(this.repoRoot,this.invocation,control);
  if(mode!=="release")throw Error("Release build required / Release-Build erforderlich");
  const run=async(program:string,args:string[],env:NodeJS.ProcessEnv,silent=false)=>{
   check();
   await runOwnedCommand(program,args,this.repoRoot,"repo:install",scriptInvocationBudget(this.invocation,compilerAdmissionBudgetV1(control)),{control,...silent?{stdout:"ignore" as const}:{},env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(this.invocation,env)),signal:control.signal});
   check();
  };
  const plan=await withNativeRepoInstallationArtifactV1({source,mode,platform:process.platform,leaseDirectory:repositoryLeaseDirectoryV1(this.originalRoot),control,check},async digest=>{
   const candidate=nativeRepoInstallationPlanV1(process.platform,homedir(),process.env.LOCALAPPDATA??"",digest);
   await run(source,["--help"],process.env,true);
   await probeNativeRepoToolDispatchV1(source,this.repoRoot,process.env,this.invocation,control);
   await run(source,[...installation.$defs.Protocol.const.nativeProbe],process.env);
   return candidate;
  },(digest,receipt)=>run(source,[generation.$defs.Protocol.const.publishFlag,digest,mode,...receipt?[receipt]:[],generation.$defs.Protocol.const.userPathFlag],process.env));
  const key=Object.keys(process.env).find(name=>name.toLowerCase()==="path")??"PATH",environment={...process.env,[key]:plan.directory+(process.platform==="win32"?";":":")+(process.env[key]??"")};
  await run("repo",["--help"],environment,true);
  await probeNativeRepoToolDispatchV1("repo",this.repoRoot,environment,this.invocation,control);
  const active=nativeRepoActiveFrontendV1(process.platform,plan.root,plan.digest,check);
  console.log(`[repo] generation ${active.generation} (${active.frontend}) / Generation ${active.generation}`);
 }
}

const router=new ScriptRouter(import.meta.dirname).register("build",BuildScript).register("activate",ActivateScript);
await runRepoScriptMain(router,import.meta.url,{freshCapabilities:async()=>createNxBootstrapCapabilitiesV1(router.repoRoot,["nx","run","repo-mcp:build"],process.env)});
