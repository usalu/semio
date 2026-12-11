import { BundleScript, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkScriptInvocation, createIssuedResourceControlV1, requireIssuedResourceControlInvocationV1, scriptInvocationBudget, scriptInvocationEnvironment, scriptResourceProcessEnvironmentV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { compilerAdmissionBudgetV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { captureOwnedCommandResultV1, runOwnedCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {nativeRepoPublicationV1} from "../🔨️build/📍️publication/🟦️.ts";
import { repositoryLeaseDirectoryV1 } from "../../../📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { createHash, randomBytes } from "node:crypto";
import { readFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join } from "node:path";
import { nativeRepoLayoutV1 } from "./✅️verification/🟨️.mjs";
import {withNativeRepoInstallationArtifactV1,type ExpectedNativeRepoReleaseV1} from "./✅️verification/📦️release/🟦️.ts";
import installationSchema from "./🧬️schema/🔣️.json" with { type: "json" };

import generationSchema from "./🧬️schema/🧬️generation.json" with { type: "json" };

const generationPolicy = generationSchema.$defs.Protocol.const;
const installationPolicy = installationSchema.$defs.Protocol.const;

/** 📍️Selects the real native executable's user installation without a shell alias or wrapper. */
export function nativeRepoInstallationPlanV1(platform:string,home:string,localAppData:string,digest:string):Readonly<{platform:string;home:string;localAppData:string;digest:string;directory:string;executable:string;root:string}> {
 if(!/^([a-f0-9]{64})$/u.test(digest))throw Error("Exact executable digest required");
 return Object.freeze({platform,home,localAppData,digest,...nativeRepoLayoutV1(platform,home,localAppData)});
}

/** 🎯️ The generation that the stable public entry dispatches to and the digest of its frontend file as it lies on disk. The public entry itself is a frozen dispatcher: a new build is delivered as a new active generation below the receipt root, never by replacing the entry, so only this file says which native code runs. Refuses when the pointer, the receipt or the frontend is missing or does not hold the expected digest. */
export function nativeRepoActiveFrontendV1(platform:string,root:string,expected:string):Readonly<{generation:string;frontend:string;path:string}>{
 const read=(file:string):any=>JSON.parse(readFileSync(file,"utf8")),generation=read(join(root,generationPolicy.pointer)).generation;
 if(typeof generation!=="string"||!/^[a-f0-9]{64}$/u.test(generation))throw Error("Active installation generation required / Aktive Installationsgeneration erforderlich");
 const directory=join(root,generationPolicy.directory,generation),path=join(directory,platform==="win32"?"repo.exe":"repo"),frontend=createHash("sha256").update(readFileSync(path)).digest("hex");
 if(read(join(directory,generationPolicy.receipt)).frontend!==frontend||frontend!==expected)throw Error(`The active generation ${generation} holds ${frontend}, not the built ${expected} / Die aktive Generation ${generation} enthält ${frontend}, nicht das gebaute ${expected}`);
 return Object.freeze({generation,frontend,path});
}

/** 🧭️ Proves that an installation can launch a registered tool under its caller's control. */
export async function probeNativeRepoToolDispatchV1(program:string,root:string,environment:NodeJS.ProcessEnv,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkScriptInvocation(invocation);
 const challenge=randomBytes(16).toString("hex");
 const result=await captureOwnedCommandResultV1(program,[...installationPolicy.toolProbe,challenge],root,{
  control,env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(invocation,environment)),
  output:{maximumBytes:4096,maximumLines:16},
 });
 checkResourceLeaseControl(control);
 checkScriptInvocation(invocation);
 if(result.signal!==null)throw Error(`Repository tool dispatch stopped by ${result.signal} / Repo-Werkzeugaufruf durch ${result.signal} beendet`);
 if(result.status!==0){const cause=result.stderr.split(/\r?\n/u).find(line=>line.trim()!=="")?.trim().slice(0,240);throw Error(`Repository tool dispatch exited with ${result.status} / Repo-Werkzeugaufruf endete mit ${result.status}${cause===undefined?"":`: ${cause}`}`);}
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
  if(mode!=="release")throw Error("The installed repo command is always the optimized release build; run repo run repo-mcp:install, which selects release itself / Der installierte repo-Befehl ist immer der optimierte Release-Build; repo run repo-mcp:install wählt Release selbst");
  const run=async(program:string,args:string[],env:NodeJS.ProcessEnv)=>{
   check();
   await runOwnedCommand(program,args,this.repoRoot,"repo:install",scriptInvocationBudget(this.invocation,compilerAdmissionBudgetV1(control)),{control,env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(this.invocation,env)),signal:control.signal});
   check();
  };
  const plan=await withNativeRepoInstallationArtifactV1({source,mode,platform:process.platform,leaseDirectory:repositoryLeaseDirectoryV1(this.originalRoot),control,check,...this.expectedRelease?{expectedRelease:this.expectedRelease}:{}},async digest=>{
   const candidate=nativeRepoInstallationPlanV1(process.platform,homedir(),process.env.LOCALAPPDATA??"",digest);
   await run(source,["--help"],process.env);
   await probeNativeRepoToolDispatchV1(source,this.repoRoot,process.env,this.invocation,control);
   await run(source,[...installationPolicy.nativeProbe],process.env);
   return candidate;
  },(digest,receiptDigest)=>run(source,[generationPolicy.publishFlag,digest,mode,...receiptDigest?[receiptDigest]:[],generationPolicy.userPathFlag],process.env));
  const pathKey=Object.keys(process.env).find(key=>key.toLowerCase()==="path")??"PATH",environment={...process.env,[pathKey]:plan.directory+(process.platform==="win32"?";":":")+(process.env[pathKey]??"")};
  await run("repo",["--help"],environment);
  await probeNativeRepoToolDispatchV1("repo",this.repoRoot,environment,this.invocation,control);
  const active=nativeRepoActiveFrontendV1(process.platform,plan.root,plan.digest);
  console.log(`[repo] Installed native repository command: ${plan.executable} dispatching to generation ${active.generation} (${active.frontend}) at ${active.path}`);
  const [{requireGreenPublicationV1},{fleetFetchContextV1}]=await Promise.all([import("../🔨️build/🟢️green/🟦️.ts"),import("../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts")]);
  await requireGreenPublicationV1({binary:source,context:fleetFetchContextV1(process.env,this.repoRoot),generation:active.generation});
  await startGraphServiceAfterInstallV1(run,environment,line=>console.log(line));
 }
}

/** 🏡️ Leaves the graph service of this host running once an install has landed, so the first `repo run` after it never pays a cold start (the service of a replaced generation stops itself when its implementation is replaced, and nothing else starts the next one). A failure never fails the install; it is said in both languages.
 * @see ../../../../📚️library/🏗️build/🏡️resident */
export async function startGraphServiceAfterInstallV1(run:(program:string,args:string[],env:NodeJS.ProcessEnv)=>Promise<void>,environment:NodeJS.ProcessEnv,say:(line:string)=>void):Promise<boolean>{
 try{await run("repo",["service","host","start"],environment);say("[repo] The graph service of this host is running / Der Graphdienst dieses Rechners läuft");return true;}
 catch(error){const reason=String((error as Error)?.message??error).slice(0,200);say(`[repo] The graph service could not be started after the install (${reason}); the first repo run starts it / Der Graphdienst konnte nach der Installation nicht gestartet werden (${reason}); der erste repo-Aufruf startet ihn`);return false;}
}

/** 🔗️Invokes the native installer with the existing authenticated root invocation. */
export async function installNativeRepoV1(context:Readonly<{root:string;repoRoot:string;invocation:ScriptInvocation;control?:ResourceLeaseControl;expectedRelease?:ExpectedNativeRepoReleaseV1}>):Promise<void>{
 await Object.assign(new InstallScript(context.root,context.repoRoot,context.invocation),{incomingControl:context.control,expectedRelease:context.expectedRelease}).run([]);
}
