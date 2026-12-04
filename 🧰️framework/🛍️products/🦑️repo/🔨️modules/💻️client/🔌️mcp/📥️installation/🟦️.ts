import { BundleScript, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkScriptInvocation, createIssuedResourceControlV1, requireIssuedResourceControlInvocationV1, scriptInvocationBudget, scriptInvocationEnvironment, scriptResourceProcessEnvironmentV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { compilerAdmissionBudgetV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { captureOwnedCommandResultV1, runOwnedCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {nativeRepoPublicationV1} from "../🔨️build/📍️publication/🟦️.ts";
import { repositoryLeaseDirectoryV1 } from "../../../📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { randomBytes } from "node:crypto";
import { homedir } from "node:os";
import { basename, dirname, join } from "node:path";
import { nativeRepoLayoutV1 } from "./✅️verification/🟨️.mjs";
import {withNativeRepoInstallationArtifactV1,type ExpectedNativeRepoReleaseV1} from "./✅️verification/📦️release/🟦️.ts";
import installationSchema from "./🧬️schema/🔣️.json" with { type: "json" };

import generationSchema from "./🧬️schema/🧬️generation.json" with { type: "json" };

const generationPolicy = generationSchema.$defs.Protocol.const;
const installationPolicy = installationSchema.$defs.Protocol.const;

/** 🐹️ Keeps the Go compiler output in its own artifact directory. */
export function nativeRepoGoArtifactPathV1(executable:string):string {
 return join(dirname(executable)+".go",basename(executable));
}

/** 📍️Selects the real native executable's user installation without a shell alias or wrapper. */
export function nativeRepoInstallationPlanV1(platform:string,home:string,localAppData:string,digest:string):Readonly<{platform:string;home:string;localAppData:string;digest:string;directory:string;executable:string;root:string}> {
 if(!/^([a-f0-9]{64})$/u.test(digest))throw Error("Exact executable digest required");
 return Object.freeze({platform,home,localAppData,digest,...nativeRepoLayoutV1(platform,home,localAppData)});
}

/** 🧭️ Proves that an installation can launch a registered tool under its caller's control. */
export async function probeNativeRepoToolDispatchV1(program:string,root:string,environment:NodeJS.ProcessEnv,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkScriptInvocation(invocation);
 const challenge=randomBytes(16).toString("hex");
 const result=await captureOwnedCommandResultV1(program,[...installationPolicy.toolProbe,challenge],root,{
  control,signal:control.signal,env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(invocation,environment)),
  output:{maximumBytes:4096,maximumLines:16},
 });
 checkResourceLeaseControl(control);
 checkScriptInvocation(invocation);
 if(result.signal!==null)throw Error(`Repository tool dispatch stopped by ${result.signal} / Repo-Werkzeugaufruf durch ${result.signal} beendet`);
 if(result.status!==0)throw Error(`Repository tool dispatch exited with ${result.status} / Repo-Werkzeugaufruf endete mit ${result.status}`);
 if(result.stdout!==challenge)throw Error("Repository tool dispatch produced an incorrect response / Repo-Werkzeugaufruf hat eine falsche Antwort geliefert");
}

/** 📦️Publishes the owned native executable, persists PATH and verifies the installed command under its Original. */
export class InstallScript extends BundleScript {
 incomingControl?:ResourceLeaseControl;
 expectedRelease?:ExpectedNativeRepoReleaseV1;
 async run(segments:string[]):Promise<void>{
  if(segments.length)throw Error("Expected install without arguments");
  const control=this.incomingControl??createIssuedResourceControlV1(this.invocation,"repo:install",0);
  requireIssuedResourceControlInvocationV1(control,this.invocation);
  const check=()=>{checkScriptInvocation(this.invocation);checkResourceLeaseControl(control);};
  check();
  const {binary:source,mode}=nativeRepoPublicationV1(this.repoRoot,this.invocation,control);
  const run=async(program:string,args:string[],env:NodeJS.ProcessEnv)=>{
   check();
   await runOwnedCommand(program,args,this.repoRoot,"repo:install",scriptInvocationBudget(this.invocation,compilerAdmissionBudgetV1(control)),{control,env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(this.invocation,env)),signal:control.signal});
   check();
  };
  const plan=await withNativeRepoInstallationArtifactV1({source,mode,platform:process.platform,leaseDirectory:repositoryLeaseDirectoryV1(this.originalRoot),control,check,...this.expectedRelease?{expectedRelease:this.expectedRelease}:{}},async digest=>{
   const candidate=nativeRepoInstallationPlanV1(process.platform,homedir(),process.env.LOCALAPPDATA??"",digest);
   await run(source,["--help"],process.env);
   await probeNativeRepoToolDispatchV1(source,this.repoRoot,process.env,this.invocation,control);
   return candidate;
  },(digest,receiptDigest)=>run(source,[generationPolicy.publishFlag,digest,mode,...receiptDigest?[receiptDigest]:[],generationPolicy.userPathFlag],process.env));
  const pathKey=Object.keys(process.env).find(key=>key.toLowerCase()==="path")??"PATH",environment={...process.env,[pathKey]:plan.directory+(process.platform==="win32"?";":":")+(process.env[pathKey]??"")};
  await run("repo",["--help"],environment);
  await probeNativeRepoToolDispatchV1("repo",this.repoRoot,environment,this.invocation,control);
  console.log("[repo] Installed native repository command: "+plan.executable);
 }
}

/** 🔗️Invokes the native installer with the existing authenticated root invocation. */
export async function installNativeRepoV1(context:Readonly<{root:string;repoRoot:string;invocation:ScriptInvocation;control?:ResourceLeaseControl;expectedRelease?:ExpectedNativeRepoReleaseV1}>):Promise<void>{
 await Object.assign(new InstallScript(context.root,context.repoRoot,context.invocation),{incomingControl:context.control,expectedRelease:context.expectedRelease}).run([]);
}
