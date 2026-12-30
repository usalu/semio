import {refuseHeldInstallerV1} from "../../../📚️library/🏗️build/✋️holds/🟦️.ts";
import { BundleScript, type ScriptInvocation } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkScriptInvocation, createIssuedResourceControlV1, requireIssuedResourceControlInvocationV1, scriptInvocationBudget, scriptInvocationEnvironment, scriptResourceProcessEnvironmentV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { compilerAdmissionBudgetV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { captureOwnedCommandResultV1, runOwnedCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {nativeRepoPublicationV1} from "../🔨️build/📍️publication/🟦️.ts";
import { repositoryLeaseDirectoryV1 } from "../../../📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { randomBytes } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { nativeRepoDigestV1, nativeRepoLayoutV1 } from "./✅️verification/🟨️.mjs";
import { replacementEnvironmentV1 } from "../../../📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🤝️supervision/🟨️.mjs";
import {withNativeRepoInstallationArtifactV1,type ExpectedNativeRepoReleaseV1} from "./✅️verification/📦️release/🟦️.ts";
import installationSchema from "./🧬️schema/🔣️.json" with { type: "json" };

import generationSchema from "./🧬️schema/🧬️generation.json" with { type: "json" };

const generationPolicy = generationSchema.$defs.Protocol.const;
const installationPolicy = installationSchema.$defs.Protocol.const;
import {installRefusedV1,INSTALL_BY_HAND_WORD_V1,publicationHoldTextV1,publicationRefusedV1} from "../../../📚️library/🏗️build/✋️holds/📤️publication/🟦️.ts";
import {readyFitBackgroundInstallV1} from "../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧲️fit/🟦️.ts";

/** 📍️Selects the real native executable's user installation without a shell alias or wrapper. */
export function nativeRepoInstallationPlanV1(platform:string,home:string,localAppData:string,digest:string):Readonly<{platform:string;home:string;localAppData:string;digest:string;directory:string;executable:string;root:string}> {
 if(!/^([a-f0-9]{64})$/u.test(digest))throw Error("Exact executable digest required");
 return Object.freeze({platform,home,localAppData,digest,...nativeRepoLayoutV1(platform,home,localAppData)});
}

/** 🎯️ The generation that the stable public entry dispatches to and the digest of its frontend file as it lies on disk. The public entry itself is a frozen dispatcher: a new build is delivered as a new active generation below the receipt root, never by replacing the entry, so only this file says which native code runs. Refuses when the pointer, the receipt or the frontend is missing or does not hold the expected digest. */
export function nativeRepoActiveFrontendV1(platform:string,root:string,expected:string,check:()=>void=()=>{}):Readonly<{generation:string;frontend:string;path:string}>{
 const read=(file:string):any=>JSON.parse(readFileSync(file,"utf8")),generation=read(join(root,generationPolicy.pointer)).generation;
 if(typeof generation!=="string"||!/^[a-f0-9]{64}$/u.test(generation))throw Error("Active installation generation required / Aktive Installationsgeneration erforderlich");
 const directory=join(root,generationPolicy.directory,generation),path=join(directory,platform==="win32"?"repo.exe":"repo"),frontend=nativeRepoDigestV1(path,check,platform);
 if(read(join(directory,generationPolicy.receipt)).frontend!==frontend||frontend!==expected)throw Error(`The active generation ${generation} holds ${frontend}, not the built ${expected} / Die aktive Generation ${generation} enthält ${frontend}, nicht das gebaute ${expected}`);
 return Object.freeze({generation,frontend,path});
}

/** 🧭️ Proves that an installation can launch a registered tool under its caller's control. The probed command is another implementation than the sealed door that runs this install, so the partition pin it inherited names a door that is not the probed one and is refused ("Strict inherited partition admission required"); the probe starts without it.
 * @see ../../../📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🧬️schema/🔣️.json `replacementUnset` */
export async function probeNativeRepoToolDispatchV1(program:string,root:string,environment:NodeJS.ProcessEnv,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 checkScriptInvocation(invocation);
 const challenge=randomBytes(16).toString("hex");
 const result=await captureOwnedCommandResultV1(program,[...installationPolicy.toolProbe,challenge],root,{
  control,env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(invocation,replacementEnvironmentV1(environment))),
  output:{maximumBytes:4096,maximumLines:16,overflow:"elide"},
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
  if(segments.some(word=>word!==INSTALL_BY_HAND_WORD_V1)||segments.length>1)throw Error(`Expected install without arguments, or with ${INSTALL_BY_HAND_WORD_V1} / install ohne Argumente erwartet, oder mit ${INSTALL_BY_HAND_WORD_V1}`);
  const {fleetFetchContextV1:heldContextV1}=await import("../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts");
  if(installRefusedV1(this.repoRoot,heldContextV1(process.env,this.repoRoot).storeRoot!==undefined,segments,line=>console.log(line),process.env))return;
  const control=this.incomingControl??createIssuedResourceControlV1(this.invocation,"repo:install",0);
  requireIssuedResourceControlInvocationV1(control,this.invocation);
  const check=()=>{checkScriptInvocation(this.invocation);checkResourceLeaseControl(control);};
  check();
  const {binary:source,mode}=nativeRepoPublicationV1(this.repoRoot,this.invocation,control);
  if(mode!=="release")throw Error("The installed repo command is always the optimized release build; run repo run repo-mcp:install, which selects release itself / Der installierte repo-Befehl ist immer der optimierte Release-Build; repo run repo-mcp:install wählt Release selbst");
  const run=async(program:string,args:string[],env:NodeJS.ProcessEnv,silent=false)=>{
   check();
   await runOwnedCommand(program,args,this.repoRoot,"repo:install",scriptInvocationBudget(this.invocation,compilerAdmissionBudgetV1(control)),{control,...silent?{stdout:"ignore" as const}:{},env:scriptResourceProcessEnvironmentV1(control,scriptInvocationEnvironment(this.invocation,env)),signal:control.signal});
   check();
  };
  let published:ExpectedNativeRepoReleaseV1|undefined;
  const plan=await withNativeRepoInstallationArtifactV1({source,mode,platform:process.platform,leaseDirectory:repositoryLeaseDirectoryV1(this.originalRoot),control,check,...this.expectedRelease?{expectedRelease:this.expectedRelease}:{}},async digest=>{
   const candidate=nativeRepoInstallationPlanV1(process.platform,homedir(),process.env.LOCALAPPDATA??"",digest);
   await run(source,["--help"],process.env,true);
   await probeNativeRepoToolDispatchV1(source,this.repoRoot,process.env,this.invocation,control);
   await run(source,[...installationPolicy.nativeProbe],process.env);
   return candidate;
  },(digest,receiptDigest)=>{published=receiptDigest===undefined?undefined:{binaryDigest:digest,receiptDigest};return run(source,[generationPolicy.publishFlag,digest,mode,...receiptDigest?[receiptDigest]:[],generationPolicy.userPathFlag],process.env);});
  const pathKey=Object.keys(process.env).find(key=>key.toLowerCase()==="path")??"PATH",environment={...process.env,[pathKey]:plan.directory+(process.platform==="win32"?";":":")+(process.env[pathKey]??"")};
  await run("repo",["--help"],environment,true);
  await probeNativeRepoToolDispatchV1("repo",this.repoRoot,environment,this.invocation,control);
  const active=nativeRepoActiveFrontendV1(process.platform,plan.root,plan.digest,check);
  console.log(`[repo] Installed native repository command: ${plan.executable} dispatching to generation ${active.generation} (${active.frontend}) at ${active.path}`);
  const [{requireGreenPublicationV1},{fleetFetchContextV1}]=await Promise.all([import("../🔨️build/🟢️green/🟦️.ts"),import("../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts")]);
  const {readFleetMachineV1}=await import("../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts");
  const recovery=greenContractRecoveryV1({workspace:this.repoRoot,binary:source,platform:process.platform,leaseDirectory:repositoryLeaseDirectoryV1(this.originalRoot),control,expectedRelease:this.expectedRelease??published,check,checkActive:()=>{nativeRepoActiveFrontendV1(process.platform,plan.root,plan.digest,check);}});
  if(nativeReleaseOriginV1(readFleetMachineV1(this.repoRoot)))await requireGreenPublicationV1({binary:source,context:fleetFetchContextV1(process.env,this.repoRoot),generation:active.generation,...recovery});
  else console.log("[repo] This worker publishes no green generation; only the server of the group releases one / Dieser Arbeiter veröffentlicht keine grüne Generation; nur der Server der Gruppe gibt eine frei");
  await stageNativeDaemonAfterInstallV1(active.path,this.repoRoot,process.env,line=>console.log(line));
  await publishNativeAfterInstallV1(active.path,active.generation,this.repoRoot,process.env,line=>console.log(line),source);
  await startGraphServiceAfterInstallV1(run,environment,line=>console.log(line));
 }
}

/** 🩹️ The recovery the green publication of a release origin's install runs when its build left no contract record (a release taken from the artifact cache or published before its record existed): `recoverRetainedGreenContractsV1` reopens the exact source cut the verified release `expectedRelease` was built from, records its contracts after confirming that cut, the signed pair and the active generation still hold, and only then publishes; a failed confirmation writes no record and the publication refuses with the bilingual reason. Without a verified release (a prototype build) nothing can be recovered and the publication refuses as before. `recover` replaces the recovery in tests.
 * @see ../🔨️build/🟢️green/📎️recovery.ts
 * @see ../🔨️build/🟢️green/🟦️.ts `publishGreenRepoReleaseV1` */
export function greenContractRecoveryV1(options:Readonly<{workspace:string;binary:string;platform:string;leaseDirectory:string;control:ResourceLeaseControl;expectedRelease:ExpectedNativeRepoReleaseV1|undefined;check:()=>void;checkActive:()=>void}>,recover?:<T>(request:Readonly<{workspace:string;binary:string;platform:string;leaseDirectory:string;control:ResourceLeaseControl;expectedRelease:ExpectedNativeRepoReleaseV1;check:()=>void;checkActive:()=>void}>,publish:()=>Promise<T>)=>Promise<T>):Readonly<{recoverMissingContracts?:<T>(publish:()=>Promise<T>)=>Promise<T>}>{
 const {expectedRelease}=options;
 if(expectedRelease===undefined)return {};
 return {recoverMissingContracts:async publish=>(recover??(await import("../🔨️build/🟢️green/📎️recovery.ts")).recoverRetainedGreenContractsV1)({...options,expectedRelease},publish)};
}

/** 🏛️ Whether an install of this machine releases its native and its green generation to the fleet: only the server of the group (the origin that holds the admin role) does, and a machine outside a fleet decides for itself. Every worker rebuilds whenever the sources change, so without this rule each state of a running edit became a binary that its daemon ran and, after the promotion dwell, the whole fleet; a worker takes the promoted binary of the fleet instead.
 * @see ./🧪️tests/🏛️release-origin.json */
export const nativeReleaseOriginV1=(machine:Readonly<{originId:string;group:string}>|undefined):boolean=>machine===undefined||machine.originId===nativeReleaseServerV1(machine);

/** 🏛️ The one origin of a group whose published native bytes a worker of that group may adopt: the server of the group (`<group>-server`), the only origin that releases (`nativeReleaseOriginV1`).
 * @see ../../../🤝️shared-worktree/🔁️replica/🔄️native/README.md */
export const nativeReleaseServerV1=(machine:Readonly<{group:string}>):string=>`${machine.group}-server`;

/** 🚚️ Whether an install of this machine stages its own build onto its local fleet daemon (and so restarts the local replica onto it): only a machine outside a fleet, which has no promotion to wait for. The server of the group publishes its build but runs only promoted natives, its daemon adopts a native once the fleet promoted it; every worker trials the published natives of the store on its own upgrade timer. An install that staged its unpromoted build on the server restarted the hub onto an untried binary that did not come back (2026-12-21 06:35).
 * @see ./🧪️tests/🚚️local-stage.json */
export const nativeLocalStageV1=(machine:Readonly<{originId:string;group:string}>|undefined):boolean=>machine===undefined;

/** 🚛️ Hands the installed generation to the fleet daemon of a machine outside a fleet (`nativeLocalStageV1`): its `repo` becomes `native/repo` of the entry directory when that entry belongs to this worktree (a fresh file after its self-check, never an in-place overwrite), and the daemon supervisor restarts onto it by itself once the file changed. Without this the installed generation never reaches the daemon, which keeps running the binary it was last given and none of the native fixes of an install is live. A machine without an entry for this worktree is left alone; a failure never fails the install, it is said in both languages. Resolves to whether the daemon binary is now the installed generation.
 * @see ../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs `stageNativeV1` */
export async function stageNativeDaemonAfterInstallV1(binary:string,worktree:string,environment:NodeJS.ProcessEnv,say:(line:string)=>void):Promise<boolean>{
 try{
  const {stageNativeV1,entryDirectoryV1,limitsV1}=await import("../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs");
  const entry=entryDirectoryV1(environment),manifest=existsSync(join(entry,"entry.json"))?JSON.parse(readFileSync(join(entry,"entry.json"),"utf8")) as {worktree?:string}:undefined;
  if(manifest?.worktree===undefined||resolve(manifest.worktree)!==resolve(worktree)){say("[repo] This machine runs no fleet daemon of this worktree, the native daemon binary stays / Dieser Rechner führt keinen Flotten-Daemon dieses Arbeitsverzeichnisses aus, die native Daemon-Binärdatei bleibt");return false;}
  const {readFleetMachineV1}=await import("../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts");
  if(!nativeLocalStageV1(readFleetMachineV1(worktree))){say("[repo] The fleet daemon of this machine keeps its binary and runs only natives the fleet promoted; the install never stages its own build onto it / Der Flotten-Daemon dieses Rechners behält seine Binärdatei und führt nur von der Flotte beförderte native Binärdateien aus; die Installation setzt ihren eigenen Build nie bei ihm ein");return false;}
  const result=await stageNativeV1(entry,binary,environment,limitsV1(environment),line=>say(`[repo] ${line}`));
  if(result.action==="refused")say(`[repo] The installed generation was not handed to the fleet daemon (${result.reason}); the daemon keeps its binary / Die installierte Generation wurde nicht an den Flotten-Daemon übergeben (${result.reason}); der Daemon behält seine Binärdatei`);
  return result.action!=="refused";
 }catch(error){
  say(`[repo] The fleet daemon binary could not be refreshed after the install (${String((error as Error)?.message??error).slice(0,200)}) / Die Binärdatei des Flotten-Daemons konnte nach der Installation nicht erneuert werden`);
  return false;
 }
}

/** 📤️ Offers the installed generation to the whole fleet: its binary is published below `<store>/v1/native/<target>/` with the digest of the native sources it reports in its self-check (a binary that does not pass its self-check is never published), content addressed and complete by one rename, so every worker of this platform stages it by itself on its own upgrade timer instead of waiting for a human copy. With it go the members of its release (`nativeReleaseMembersV1`): the receipt and the dispatcher of the generation and the native inputs the build recorded for the binary `released` of the release output, so a worker adopts the build instead of compiling; a release without them is published without, said in both languages. A machine that belongs to no fleet publishes nothing; a failure never fails the install, it is said in both languages. Resolves to whether a record was written.
 * @see ../../../🤝️shared-worktree/🔁️replica/🔄️native/🧬️schema/🔣️.json `Publication`
 * @see ../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs `publishNativeV1` */
export async function publishNativeAfterInstallV1(binary:string,generation:string,worktree:string,environment:NodeJS.ProcessEnv,say:(line:string)=>void,released?:string):Promise<boolean>{
 try{
  const [{publishNativeV1,nativeSelfCheckV1,limitsV1},{fleetFetchContextV1},{readFleetMachineV1}]=await Promise.all([import("../../../🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs"),import("../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts"),import("../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts")]);
  const store=fleetFetchContextV1(environment,worktree).storeRoot,machine=readFleetMachineV1(worktree);
  if(readyFitBackgroundInstallV1(environment)){say(publicationHoldTextV1("background",{},environment));return false;}
  const held=()=>publicationRefusedV1(worktree,store!==undefined,say,environment);
  if(held())return false;
  if(store===undefined||machine===undefined){say("[repo] This machine belongs to no fleet, no native binary is published / Dieser Rechner gehört zu keiner Flotte, es wird keine native Binärdatei veröffentlicht");return false;}
  if(!nativeReleaseOriginV1(machine)){say("[repo] This worker publishes no native binary; only the server of the group releases one / Dieser Arbeiter veröffentlicht keine native Binärdatei; nur der Server der Gruppe gibt eine frei");return false;}
  const check=await nativeSelfCheckV1(binary,environment,limitsV1(environment));
  if(!check.ok){say(`[repo] The native binary is not published, its self-check failed (${check.reason}) / Die native Binärdatei wird nicht veröffentlicht, ihr Selbsttest ist fehlgeschlagen (${check.reason})`);return false;}
  const release=await nativeReleaseMembersV1(binary,released);
  if(typeof release==="string")say(`[repo] The native binary is published without its release members (${release}); workers compile instead of adopting it / Die native Binärdatei wird ohne ihre Release-Teile veröffentlicht (${release}); Arbeiter kompilieren, statt sie zu übernehmen`);
  if(held())return false;
  const written=publishNativeV1(store,binary,{sourceDigest:check.digest,generation,publisher:machine.originId,...typeof release==="string"?{}:{release}});
  say(written?`[repo] The native binary is published for the fleet (sources ${check.digest===null?"unknown":check.digest.slice(0,12)}) / Die native Binärdatei ist für die Flotte veröffentlicht (Quellen ${check.digest===null?"unbekannt":check.digest.slice(0,12)})`:"[repo] The store already holds this native binary / Der Store enthält diese native Binärdatei schon");
  return written;
 }catch(error){
  say(`[repo] The native binary could not be published (${String((error as Error)?.message??error).slice(0,200)}) / Die native Binärdatei konnte nicht veröffentlicht werden`);
  return false;
 }
}

/** 📎️ The release members of an installed generation binary for its fleet record: the receipt `release-source.json` and the dispatcher it names in the generation directory, and the native inputs the build recorded for exactly this binary beside the binary `released` of the release output (`nativeInputsFileV1`), whose source cut must be the receipt's. Resolves their paths, or the reason (English) why the release has none.
 * @see ../🔨️build/📦️release/🧾️native-inputs/🟦️.ts */
export async function nativeReleaseMembersV1(binary:string,released:string|undefined):Promise<Readonly<{receipt:string;inputs:string;dispatcher?:string}>|string>{
 const [{nativeInputsFileV1,readNativeInputsV1},{verifyNativeReleaseReceiptV1,nativeRepoExecutableEvidenceV1}]=await Promise.all([import("../🔨️build/📦️release/🧾️native-inputs/🟦️.ts"),import("./✅️verification/🟨️.mjs")]);
 if(released===undefined)return "no release output";
 const receipt=join(dirname(binary),"release-source.json"),evidence=nativeRepoExecutableEvidenceV1(binary,()=>{},process.platform);
 let facts;try{facts=verifyNativeReleaseReceiptV1(readFileSync(receipt,"utf8"),process.platform,evidence.digest,evidence.bytes);}catch{return "no verified release receipt beside the generation";}
 const inputs=nativeInputsFileV1(released,evidence.digest),recorded=existsSync(inputs)?readNativeInputsV1(readFileSync(inputs,"utf8")):undefined;
 if(recorded===undefined)return "no native inputs recorded for this binary";
 if(recorded.source!==facts.source)return "the native inputs name another source cut than the receipt";
 return Object.freeze({receipt,inputs,...facts.dispatcher?{dispatcher:join(dirname(binary),facts.dispatcher.name)}:{}});
}

/** 🏡️ Leaves the graph service of this host running once an install has landed, so the first `repo run` after it never pays a cold start (the service of a replaced generation stops itself when its implementation is replaced, and nothing else starts the next one). The service is another implementation than the sealed door that runs this install, so it starts without that door's partition pin (otherwise "Strict inherited partition admission required" ends the start). A failure never fails the install; it is said in both languages.
 * @see ../../../../📚️library/🏗️build/🏡️resident */
export async function startGraphServiceAfterInstallV1(run:(program:string,args:string[],env:NodeJS.ProcessEnv)=>Promise<void>,environment:NodeJS.ProcessEnv,say:(line:string)=>void):Promise<boolean>{
 try{await run("repo",["service","host","start"],replacementEnvironmentV1(environment));say("[repo] The graph service of this host is running / Der Graphdienst dieses Rechners läuft");return true;}
 catch(error){const reason=String((error as Error)?.message??error).slice(0,200);say(`[repo] The graph service could not be started after the install (${reason}); the first repo run starts it / Der Graphdienst konnte nach der Installation nicht gestartet werden (${reason}); der erste repo-Aufruf startet ihn`);return false;}
}

/** 🔗️Invokes the native installer with the existing authenticated root invocation. */
export async function installNativeRepoV1(context:Readonly<{root:string;repoRoot:string;invocation:ScriptInvocation;control?:ResourceLeaseControl;expectedRelease?:ExpectedNativeRepoReleaseV1}>):Promise<void>{
 refuseHeldInstallerV1("repo");
 await Object.assign(new InstallScript(context.root,context.repoRoot,context.invocation),{incomingControl:context.control,expectedRelease:context.expectedRelease}).run([]);
}
