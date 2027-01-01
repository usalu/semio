#!/usr/bin/env repo
import {OffloadOutputCustodyErrorV1} from "../../../🏗️build/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts";
import {finalPlacementLineV1} from "./🏁️placement/🟦️.ts";
import {fleetOnlyTextV1,lendJobTokenV1,placeFleetOnlyV1} from "./🛰️fleet-only/🟦️.ts";
import{normalizeCargoLaunchEnvironmentV1}from"./🍎️sdk-environment/🟦️.ts";
import {checkoutSnapshotRootOfV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧭️place/🟦️.ts";
import {checkoutSnapshotOfV1,checkoutSnapshotProtocolV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {spawnSync} from "node:child_process";
import {PARENT_MEMORY_EXIT_V1,compilerAttemptMeasurementsV1,settleRefusedUnitV1,trackLocalAttemptV1} from "./🔁️refused-unit/🟦️.ts";
import {closeSync,existsSync,mkdtempSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,realpathSync,renameSync,rmdirSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {availableParallelism,constants as osConstants,loadavg,tmpdir,totalmem} from "node:os";
import {basename,dirname,join,resolve} from "node:path";
import {admitFactsV1,canonicalExtraFilenameV1,expandRustcArgumentsV1,extraFilenameV1,extraNeutralV1,extraRestoreV1,withCanonicalExtraFilenameV1,withCanonicalMetadataV1,keyEnvironmentV1,linkedUnitV1,laneRestoreV1,localCompilerInputKeyV1,normalizeRustcArgumentsV1,outputContractLineV1,parseRustcUnitV1,rustcBypassV1,rustCommitV1,rustSysrootV1,sha256V1,sourceValueV1,toolchainIdentityV1,withoutIncrementalV1,deterministicFrontEndArgumentsV1,frontEndThreadsV1,unitKeyPartsV1,unitKeyV1,UNIT_CACHE_POLICY_V1} from "./🔏️key/🟦️.ts";
import {SlotWaitTimeoutV1,acquireLightSlotV1,acquireSlotV1,acquireUnitClaimV1,tryAcquireSlotV1,type ClaimV1} from "./🔒️lock/🟦️.ts";
import {digestFileV1,emitUnitEventV1,forgetCrateEntriesV1,localEntryV1,lookupUnitV1,newestEntryV1,publishUnitV1,churnReportV1,readEvictionsV1,readLookupsV1,recordLookupV1,restoreUnitV1,unitTraceV1,type UnitEventV1,type EntryMissReasonV1} from "./💾️store/🟦️.ts";
import {compilerTemporaryArgumentsV1,compilerTemporaryEnvironmentV1,withCompilerTemporaryOwnerV1,lanePathsV1} from "./🧵️lane/🟦️.ts";
import {assertLaneOwnedV1} from "./🧵️lane/🔐️ownership/🟦️.ts";
import {unitThreadsArgumentsV1,unitThreadsVerdictV1} from "./🧵️threads/🟦️.ts";
import {jobserverChildEnvironmentV1,jobserverClosedMessageV1,jobserverPlanV1,jobserverBunStdioV1} from "./🎰️jobserver/🟦️.ts";
import {buildScriptsEnabledV1,installBuildScriptShimV1,isBuildScriptUnitV1} from "./🏗️buildscript/🟦️.ts";
import {awaitCompileAdmissionV1} from "./⏳️admit/🟦️.ts";
import {awaitsAdmissionV1,brokerHeadroomV1,brokerWouldWaitV1,compilerBrokerOfV1,recallProvenanceV1,replayCachedUnitV1} from "./🛰️broker/🟦️.ts";
import {supersedingSealV1} from "./🏛️seal/🟦️.ts";
import {collectGarbageV1,measureGcV1,measureVolumeV1,planGcV1} from "./🧹️gc/🟦️.ts";
import {selectedLaneArgumentsV1,selectedLaneV1} from "./🧹️gc/🎯️selected/🟦️.ts";
import {collectGarbageNativeV1} from "./🧹️gc/🚰️single-flight/🟦️.ts";
import {fillRatesV1,readFillSamplesV1} from "./🧹️gc/📈️fill/🟦️.ts";
import {canonicalDepInfoV1,observesCompilerResourcesV1,keyGapV1,sourceEnvironmentV1,unitSourcesV1} from "./🔏️key/🔗️sources/🟦️.ts";
import {manifestCoversV1,manifestDeclarationV1,manifestDirectoriesV1,manifestFilesV1,manifestIdV1,manifestOfV1,manifestUnionV1,manifestWithinBoundsV1,observedManifestV1,obtainManifestV1,refreshManifestV1,shareManifestV1,writeManifestV1,type InputManifestV1} from "./🛰️fleet/📋️manifest/🟦️.ts";
import {fleetClientV1,knownCostV1} from "./🛰️fleet/🟦️.ts";
import {UNIT_WAIT_POLICY_V1,machineWaitLimitsV1,unitWaitDecisionV1,unitWaitHolderV1,unitWaitTextV1} from "./🔒️lock/⚖️wait/🟦️.ts";
import {recordSeedSlotV1} from "./🛰️fleet/🌱️seed/🟦️.ts";
import {laneMessageV1} from "./🚪️launch/🟦️.ts";
import {noteLaneOutOfSpaceV1} from "./🧹️gc/🚨️lane-full/🟦️.ts";
import {processStatesV1,stallLimitsV1,superviseStallV1,type ProcessRowV1,type StallCauseV1,type StallLimitsV1} from "./🧯️stall/🟦️.ts";
import {buildRunKeyV1,markBuildScriptIdentityV1} from "./🏗️buildscript/🔑️run-key/🟦️.ts";
import {announceLinkedUnitV1,canonicalOutDirectoryArgumentsV1,canonicalSourceArgumentsV1,canonicalWorkspaceArgumentsV1,debugMapArgumentsV1,frameDepInfoV1,linkCargoNameV1,linkCargoNamesV1,neutralDirectoryV1,neutralFrameV1,linkRootArgumentsV1,frameRootV1,remappedNameV1,rustSourceRemapArgumentsV1,remappedV1,remapsOfV1,spellCargoDepInfoV1,workspaceFrameV1,type CargoLinkV1} from "./🧭️remap/🟦️.ts";
import {pathSensitiveV1} from "./🧭️remap/🔍️embedding/🟦️.ts";
import {unwrittenOutDirectoryEnvironmentV1} from "./🧭️remap/🫥️unwritten/🟦️.ts";
import {canonicalRequestArgumentsV1} from "./📐️canon/🟦️.ts";
import {describeDivergenceV1,divergenceReportV1} from "./📊️divergence/🟦️.ts";
import {externIdentityV1,markExternIdentityV1,markProducerKeyV1,producerKeyV1} from "./🪪️extern/🟦️.ts";
import {currentHashV1,dependencyDirectoriesV1,interfaceEligibilityV1,interfaceIdentityV1,rebaseRestoredUnitV1,restoredClosureViolationV1,settleUnitInterfaceV1,writeDependenciesV1} from "./🔭️interface/🟦️.ts";
import {announcedPathsV1,expectedOutputsV1,missingOutputsV1,relayCompilerOutputV1,uncoveredOutputsV1} from "./✅️complete/🟦️.ts";
import {FLEET_POLICY_V1,localKeyV1,localUnitKeyComponentsV1,platformOfV1,portableKeyV1,portableRootsV1,portableTextV1,slotMetadataV1,toolRootsV1} from "./🛰️fleet/🪪️identity/🟦️.ts";
import {awaitFleetSettlesV1,endFleetHitV1,explainFleetMissV1,fetchFleetUnitV1,fleetUnidentifiedReasonV1,holdFleetKeyV1,leakedRootKindsV1,obtainFleetUnitV1,offerFleetUnitV1,prepareFleetV1,publishRootHintV1,rootHintV1,rootPathsV1,ROOT_KINDS_V1,shareFleetUnitAwaitingV1,shareFleetUnitV1,unitBasicsV1,unsharedReasonV1,unitToolchainV1,type FleetHoldV1,type FleetUnitV1} from "./🛰️fleet/🟦️.ts";
import {fleetFaultReasonV1} from "./🛰️fleet/📡️client/🟦️.ts";
import {drainUploadsV1} from "./🛰️fleet/📤️uploader/🟦️.ts";
import {countFallbackV1,countSkipV1,countUnitV1,readFallbacksV1,skipNameV1} from "./🛰️fleet/📊️counters/🟦️.ts";
import {offloadCrateTypeRefusalV1,offloadGateModeV1,offloadModeV1,offloadUnitModeAllowsV1} from "../../../🏗️build/🌐️remote-execution/🚀️offload/📐️policy/🟦️.ts";
import type {OffloadAdmissionPortsV1} from "../../../🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts";
import { isMainModuleV1 } from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏁️main/🟦️.ts";
import {exitWithStatusOfV1,UNFINISHED_EXIT_STATUS_V1} from "./🏁️exit/🟦️.ts";
import { refuseCachingV1 } from "../../📖️texts/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1;
type Environment=Readonly<Record<string,string|undefined>>;
const attemptOfV1=(environment:Environment):string|undefined=>/^[a-f0-9]{64}$/u.test(environment.SEMIO_UNIT_CACHE_ATTEMPT??"")?environment.SEMIO_UNIT_CACHE_ATTEMPT:undefined;
/** 📸️ Selects a retained checkout as the compiler frame when its place and receipt match the live workspace. */
export function snapshotWorkspaceV1(cwd:string,environment:Environment,fallback:string|undefined):string|undefined{
 const protocol=checkoutSnapshotProtocolV1(),root=checkoutSnapshotRootOfV1(cwd);
 const digest=environment.SEMIO_UNIT_CACHE_SNAPSHOT_DIGEST,origin=environment.SEMIO_UNIT_CACHE_SNAPSHOT_ORIGIN;
 if(root===undefined||fallback===undefined||!checkoutSnapshotOfV1(root,fallback,environment)||environment.SEMIO_UNIT_CACHE_SNAPSHOT_ROOT!==root||origin!==resolve(fallback)||digest===undefined||!/^[0-9a-f]{64}$/u.test(digest)||basename(root)!==digest.slice(0,protocol.idCharacters))return fallback;
 try{const receipt=JSON.parse(readFileSync(join(root,protocol.receiptName),"utf8")) as {digest?:string;origin?:string};return receipt.origin===origin&&receipt.digest===digest?root:fallback;}catch{return fallback;}
}
type Settings=Readonly<{root:string;lane:string;laneRoot:string|undefined;inner:readonly string[];slots:number;lightSlots:number;focus:ReadonlySet<string>;stamps:string|undefined}>;

/** ⚙️ Reads the wrapper's settings, which the repository launcher exports; `undefined` when the cache is off. */
export function readSettingsV1(environment:Environment):Settings|undefined{
 const root=environment.SEMIO_UNIT_CACHE_ROOT;if(!root||environment.SEMIO_UNIT_CACHE==="off")return undefined;
 const lane=environment.SEMIO_UNIT_CACHE_LANE??"d",inner=environment.SEMIO_UNIT_CACHE_INNER?JSON.parse(environment.SEMIO_UNIT_CACHE_INNER) as string[]:["rustc"];
 if(!Array.isArray(inner)||inner.length<1||inner.some(part=>typeof part!=="string"))throw Error("SEMIO_UNIT_CACHE_INNER must be a JSON array of strings");
 const laneRoot=environment.SEMIO_UNIT_CACHE_LANE_ROOT;
 return Object.freeze({root:resolve(root),lane,laneRoot,inner:Object.freeze(inner),slots:Number(environment.SEMIO_UNIT_CACHE_SLOTS??0),lightSlots:Number(environment.SEMIO_UNIT_CACHE_LIGHT_SLOTS??0),focus:new Set((environment.SEMIO_UNIT_CACHE_FOCUS??"").split(",").filter(Boolean)),stamps:laneRoot?join(laneRoot,policy.layout.stamps):lanePathsV1(resolve(root),lane).stamps});
}

type Outcome=Readonly<{status:number;stdout:string;stderr:string;peakRssBytes?:number;threadsUsed?:string;served?:true;stalled?:Readonly<{pid:number;tree:readonly ProcessRowV1[];ancestors:readonly ProcessRowV1[];cause:StallCauseV1}>}>;
/** 📜️ Keeps existing response references and unrepresentable arguments in place while shortening a Windows compiler invocation; the host platform is `process.platform` unless `SEMIO_UNIT_CACHE_PLATFORM` names another one, so the Windows command limit is exercised on every host. */
function compilerArgumentsV1(inner:readonly string[],args:readonly string[],platform:string):Readonly<{args:readonly string[];close:()=>void}>{
 if(platform!=="win32"||[...inner,...args].reduce((n,arg)=>n+2*arg.length+3,0)<32767)return{args,close:()=>{}};
 const directory=mkdtempSync(join(tmpdir(),"semio-rustc-")),files:string[]=[],result:string[]=[],pending:string[]=[];
 const close=()=>{for(const file of files)try{unlinkSync(file);}catch{}try{rmdirSync(directory);}catch{}};
 const flush=()=>{if(!pending.length)return;const file=join(directory,String(files.length)+".rsp");files.push(file);writeFileSync(file,pending.join("\n")+"\n",{flag:"wx"});result.push("@"+file);pending.length=0;};
 try{for(const arg of args){if(arg===""||arg.startsWith("@")||/[\r\n]/u.test(arg)){flush();result.push(arg);}else pending.push(arg);}flush();return{args:result,close};}catch(error){close();throw error;}
}
/** 🧯️ Runs the compiler under the stall watchdog (see `🧯️stall` and the `stall` policy): a compiler that is stopped by the host warden, queued by the broker or merely starved on an overloaded host is left alone; a compiler that is hung (no CPU progress for the policy window, extended on an overloaded host) is killed and its unit compiled again at most `retries` times on `retryThreads` front-end threads, with a bilingual progress line and a `stall-retry` event; only then the compilation fails with the policy's exit status, a bilingual line naming the typed cause and the process states, and a `stall` event. A killed attempt published nothing and the retry writes the same output names, so no output is duplicated and the cache is not touched. */
type RunOptionsV1=Readonly<{directory?:string;artifact?:(path:string)=>void;attempt?:string;temporaryBase?:string}>;
async function run(inner:readonly string[],args:readonly string[],environment:Environment,capture:boolean,options:RunOptionsV1={}):Promise<Outcome>{
 const limits=stallLimitsV1(environment),crate=args[args.indexOf("--crate-name")+1]??"-",attempts=policy.stall.retries+1;
 const say=(kind:"compilerStalled"|"compilerRetry",parameters:Readonly<Record<string,string|number>>,cause:StallCauseV1)=>process.stderr.write((["en","de"] as const).map(language=>laneMessageV1(kind,{...parameters,cause:laneMessageV1(cause==="hung"?"stallCauseHung":"stallCauseStarved",{},language)},language)).join(" / ")+"\n");
 const record=(kind:"stall"|"stall-retry",reason:string):void=>{try{if(environment.SEMIO_UNIT_CACHE_ROOT)emitUnitEventV1(resolve(environment.SEMIO_UNIT_CACHE_ROOT),{lane:environment.SEMIO_UNIT_CACHE_LANE??"d",...options.attempt?{attempt:options.attempt}:{},kind,crate,key:null,milliseconds:limits?.idleMilliseconds??0,waitedMs:0,reason});}catch{}};
 const waited=(stalled:NonNullable<Outcome["stalled"]>):number=>Math.round((limits?.idleMilliseconds??0)*(stalled.cause==="starved"?limits?.starvedFactor??1:1)/1000);
 const attemptRun=(arguments_:readonly string[])=>options.temporaryBase?withCompilerTemporaryOwnerV1(options.temporaryBase,directory=>runOnce(inner,[...arguments_,...compilerTemporaryArgumentsV1(directory,arguments_,environment,inner)],{...environment,...compilerTemporaryEnvironmentV1(directory)},capture,limits,options)):runOnce(inner,arguments_,environment,capture,limits,options);
 let outcome=await attemptRun(args),attempt=1;
 while(outcome.stalled!==undefined&&attempt<attempts){
  const stalled=outcome.stalled;attempt++;
  say("compilerRetry",{crate,pid:stalled.pid,seconds:waited(stalled),threads:policy.stall.retryThreads,attempt,attempts},stalled.cause);
  record("stall-retry",stalled.cause+":"+processStatesV1(stalled.tree));
  outcome=await attemptRun([...args,"-Z","threads="+policy.stall.retryThreads]);
 }
 const stalled=outcome.stalled;
 if(stalled===undefined)return outcome;
 const tree=processStatesV1(stalled.tree);
 say("compilerStalled",{crate,pid:stalled.pid,seconds:waited(stalled),attempts:attempt,tree,ancestors:processStatesV1(stalled.ancestors)},stalled.cause);
 record("stall",stalled.cause+":"+tree);
 return{...outcome,status:policy.stall.exitStatus};
}
function runOnce(inner:readonly string[],args:readonly string[],environment:Environment,capture:boolean,limits:StallLimitsV1|undefined,options:RunOptionsV1):Promise<Outcome>{
 const jobs=jobserverPlanV1(environment),message=jobserverClosedMessageV1(jobs);
 if(message)process.stderr.write(message+"\n");
 const childEnvironment=jobserverChildEnvironmentV1(environment,jobs);
 let prepared:ReturnType<typeof compilerArgumentsV1>|undefined;
 let child:Bun.Subprocess<"inherit","pipe"|"inherit","pipe"|"inherit">;
 try{
  prepared=compilerArgumentsV1(inner,args,environment.SEMIO_UNIT_CACHE_PLATFORM??process.platform);
  const stdio=jobserverBunStdioV1(jobs.descriptors,capture);
  child=Bun.spawn([inner[0]!,...inner.slice(1),...prepared.args],{windowsHide:true,...options.directory===undefined?{}:{cwd:options.directory},env:childEnvironment,stdio}) as typeof child;
 }catch(error){prepared?.close();jobs.release?.();return Promise.reject(error);}
 const signals=(["SIGINT","SIGTERM"] as const).map(signal=>{const relay=()=>child.kill(signal);process.once(signal,relay);return[signal,relay] as const;});
 let stalled:NonNullable<Outcome["stalled"]>|undefined;const stop=limits===undefined?()=>{}:superviseStallV1(child.pid,limits,(tree,ancestors,cause)=>{stalled={pid:child.pid,tree,ancestors,cause};},{queued:tree=>awaitsAdmissionV1(environment,tree.map(row=>row.pid))});
 const out:Buffer[]=[],err:Buffer[]=[];
 const pump=async(stream:unknown,chunks:Buffer[],sink:NodeJS.WriteStream,announce?:(path:string)=>void):Promise<void>=>{if(stream instanceof ReadableStream)await relayCompilerOutputV1(stream as AsyncIterable<Uint8Array>,chunks,sink,announce);};
 return Promise.all([child.exited,pump(child.stdout,out,process.stdout),pump(child.stderr,err,process.stderr,options.artifact)]).then(async([code])=>{
  const signal=child.signalCode,number=signal?(osConstants.signals as Readonly<Record<string,number|undefined>>)[signal]:undefined;
  const status=number===undefined?code:128+number;
  stop();
  if(stalled===undefined&&(signal==="SIGTERM"||signal==="SIGKILL"))await reportWardenCancelV1(child.pid);
  return{...stalled===undefined?{}:{stalled},status,stdout:Buffer.concat(out).toString("utf8"),stderr:Buffer.concat(err).toString("utf8"),...compilerAttemptMeasurementsV1(status,frontEndThreadsV1(args),child.resourceUsage()?.maxRSS)};
 }).finally(()=>{stop();for(const [signal,relay] of signals)process.off(signal,relay);prepared?.close();jobs.release?.();});
}

/** 🧯️ Tells where the build log is read when the host warden killed the compiler of this unit (its cancel record names the pid): the bilingual line with the typed reason, for a unit over its ceiling the unit, its peak and its ceiling and that it must be carved. The build owner ends the build with the same record, see `HostWardenCancelledErrorV1`. */
export async function reportWardenCancelV1(pid:number,options:Readonly<{directory?:string;write?:(line:string)=>void}>={}):Promise<void>{
 try{
  const warden=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),words=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts"),record=warden.readHostWardenCancelV1(pid,options.directory);
  if(record!==null)(options.write??(line=>{process.stderr.write(line);}))(`[unit-cache] ${(["en","de"] as const).map(language=>words.formatHostWardenCancelLineV1(language,record)).join(" / ")}\n`);
 }catch{}
}

/** 🧵️ The `-Z threads` argument the policy gives this unit (see `🧵️threads`): its peak is the larger of the carving measurement and the learned peak, the host is the warden's published state; any failure to learn either leaves the repository's rustflags in force. */
async function frontEndThreadsArgumentsV1(root:string,crate:string,target:string|undefined,args:readonly string[]):Promise<readonly string[]>{
 try{
  const limits=(await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json")).default.definitions.UnitCeilingPolicyV1.const;
  const budgetMegabytes=limits.classes[limits.workerClass as keyof typeof limits.classes].libraryMegabytes as number,carved=limits.carving.find(entry=>entry.crate===crate&&entry.target===(target??"host"))?.measuredMegabytes;
  const offload=await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts"),learned=offload.readUnitPeakV1(root,offload.unitPeakKeyV1(crate,offload.unitProfileKeyV1(args)),1);
  const peaks=[carved,learned].filter((value):value is number=>typeof value==="number"),warden=(await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).readHostWardenStateV1();
  return unitThreadsArgumentsV1(unitThreadsVerdictV1({args,budgetMegabytes,...peaks.length>0?{peakMegabytes:Math.max(...peaks)}:{},...warden===null?{}:{host:{level:warden.level,availableMegabytes:warden.host.availableMegabytes,guardMegabytes:warden.guardMegabytes}}}));
 }catch{return[];}
}

/** 🔑️ The unit key of a compile for the ceiling report (`<crate>@<crate>|<target>|<mode>|<crate types>`): a unit without `--crate-type` (a `--test` or `bin` executable) is a linked `bin`, the default of `unitKeyV1`, so the report budgets it like the warden does (`final`).
 * @see ./🧪️tests/🏔️ceiling/🟦️.ts */
export function unitCeilingKeyV1(crate:string,target:string|undefined,mode:string|undefined,types:readonly string[]):string{
 return`${crate}@${crate}|${target??"host"}|${mode??"-"}|${(types.length?types:["bin"]).join(",")}`;
}

/** 🏔️ Compares the peak resident memory a compiler run of this unit reached with the budget of its kind in the admission policy (`final` for a linked unit, test executables included) and writes the bilingual alarm line to the build log and fails the unit (the compile exits 1, nothing is cached) when an unlisted unit is above it (the same verdict `unitCeilingAlarmV1` gives the component pass; the peak itself is in the `miss` event of the lane log). */
async function reportUnitCeilingV1(crate:string,target:string|undefined,types:readonly string[],environment:Environment,peakRssBytes:number):Promise<boolean>{
 try{
  const policy=(await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json")).default.definitions.UnitCeilingPolicyV1.const,admission=await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts");
  const key=unitCeilingKeyV1(crate,target,environment.SEMIO_BUILD_MODE,types);
  if(peakRssBytes<=admission.unitBudgetMegabytesV1(admission.ADMISSION_POLICY_V1.unitCeiling,key)*1048576)return false;
  const alarm=admission.unitCeilingAlarmV1(admission.ADMISSION_POLICY_V1.unitCeiling,{key,peakRssBytes});
  if(alarm)process.stderr.write(`[unit-cache] ${alarm}\n`);
  return alarm!==null&&policy.enforcement==="fail";
 }catch{return false;}
}

/** 🪞️ Drops the compiler path Cargo puts before the arguments when it runs the stand-in as `<wrapper> <rustc> <arguments>`; every compiler argument list starts with a flag, a response file or a stdin dash. */
export function withoutCompilerPathV1(argv:readonly string[]):readonly string[]{
 const first=argv[0];
 return first!==undefined&&!first.startsWith("-")&&!first.startsWith("@")&&!first.endsWith(".rs")?argv.slice(1):argv;
}

/** 🧭️ Appended to every compilation that Cargo gave a `--remap-path-scope` (the repository's `trim-paths = "object"` profile remaps only object code): rustc then remaps the source names of the metadata as well, so a unit gives the same bytes on every machine and at every checkout path, whoever compiles it (an extern's content hash is part of the key of its dependants). The scope Cargo gave is replaced (rustc refuses the option twice). */
export const PATH_NEUTRAL_FLAGS_V1:readonly string[]=Object.freeze(["--remap-path-scope=all"]);

/** 🧼️ Rewrites a finished dependency file without what the compilation itself wrote (see {@link canonicalDepInfoV1}), so every compilation of a unit leaves the same bytes; a file that cannot be read or replaced stays as the compiler wrote it. */
const canonicalDepInfoFileV1=(path:string,frame?:string):void=>{try{const text=readFileSync(path,"utf8"),framed=frame===undefined?text:frameDepInfoV1(text,frame,dirname(path)),canonical=observesCompilerResourcesV1(framed)?framed:canonicalDepInfoV1(framed);if(canonical!==text){const temporary=path+".semio-canonical";writeFileSync(temporary,canonical);renameSync(temporary,path);}}catch{}};

/** 🔭️ Whether any dependency file among these outputs marks a unit that observes compiler resources. */
const observingOutputsV1=(paths:readonly string[]):boolean=>paths.some(path=>{try{return path.endsWith(".d")&&observesCompilerResourcesV1(readFileSync(path,"utf8"));}catch{return false;}});

/** 🏠️ The checkout this wrapper script lives in (eight directories above its folder, confirmed by `.cargo/config.toml`), `undefined` when the script is elsewhere: the workspace root of a unit whose launcher did not export `SEMIO_UNIT_CACHE_WORKSPACE_ROOT`, so the module remap of a unit does not depend on how its Cargo process was started. */
function checkoutRootOfScriptV1():string|undefined{
 try{const root=resolve(import.meta.dir,"../../../../../../../..");return existsSync(join(root,".cargo","config.toml"))?root:undefined;}catch{return undefined;}
}

/** 🛠️ Serves one rustc command line from the cache or compiles it exactly once across all lanes. Never throws on cache faults: any fault is a miss. A miss compiles the command line Cargo gave, so a workspace unit Cargo compiles incrementally keeps rustc's incremental session in the lane (the next edit of that crate, also when it is a dependency of the focused one, recompiles incrementally) and is published locally with its session marked (`session`), so it is never shared with the fleet, neither on the compile nor on a later local hit; a unit that is shared through the fleet is always compiled without a session, the focused crates keep theirs and stay local. */
export async function wrapRustcV1(argv:readonly string[],environment:Environment,cwd:string,ports:Readonly<{admission?:OffloadAdmissionPortsV1}>={}):Promise<number>{
 const id=attemptOfV1(environment),attempt=id===undefined?{}:{attempt:id};
 if(environment.SEMIO_UNIT_CACHE_ATTEMPT!==undefined)environment={...environment,SEMIO_UNIT_CACHE_ATTEMPT:undefined};
 argv=withoutCompilerPathV1(argv);const settings=readSettingsV1(environment);
 if(settings&&argv.some(argument=>argument.startsWith("--remap-path-scope")))argv=[...argv.filter(argument=>!argument.startsWith("--remap-path-scope")),...PATH_NEUTRAL_FLAGS_V1];
 if(!settings)return(await run(environment.SEMIO_UNIT_CACHE_INNER?JSON.parse(environment.SEMIO_UNIT_CACHE_INNER):["rustc"],argv,environment,false,attempt)).status;
 environment=unwrittenOutDirectoryEnvironmentV1(environment);
 assertLaneOwnedV1(settings.root,environment);
 const cargoCwd=cwd,workspace=frameRootV1(snapshotWorkspaceV1(cwd,environment,environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||checkoutRootOfScriptV1()),cwd,environment.CARGO_MANIFEST_DIR),snapshotFramed=workspace!==undefined&&workspace===environment.SEMIO_UNIT_CACHE_SNAPSHOT_ROOT;let framed=false;
 try{
  const expanded=expandRustcArgumentsV1(argv,cwd),parsed=parseRustcUnitV1(expanded),frame=rustcBypassV1(parsed,expanded)===undefined?workspaceFrameV1({args:expanded,cwd,manifest:environment.CARGO_MANIFEST_DIR,workspace,source:parsed.source}):undefined;
  if(frame!==undefined){argv=frame.args;cwd=frame.cwd;environment={...environment,PWD:cwd};framed=true;}
 }catch{}
 let moduleDeclined:string|undefined;
 const moduleRemapped=async():Promise<readonly string[]|undefined>=>{
  const manifest=environment.CARGO_MANIFEST_DIR;
  if(manifest===undefined||!(cwd===manifest||cwd.startsWith(manifest+"/")||cwd.startsWith(manifest+"\\")))return undefined;
  try{
   const outcome=(await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts")).moduleRemapV1(expandRustcArgumentsV1(argv,cwd),environment,cwd,workspace);
   if("declined" in outcome){moduleDeclined=outcome.declined;return undefined;}
   return"arguments" in outcome?outcome.arguments:undefined;
  }catch{moduleDeclined="error";return undefined;}
 };
 argv=(await moduleRemapped())??argv;
 argv=(()=>{try{return canonicalSourceArgumentsV1(argv,parseRustcUnitV1(expandRustcArgumentsV1(argv,cwd)).source,cwd);}catch{return argv;}})();
 argv=canonicalOutDirectoryArgumentsV1(argv,environment.OUT_DIR);
 argv=canonicalWorkspaceArgumentsV1(argv,cwd);
 argv=canonicalRequestArgumentsV1(expandRustcArgumentsV1(argv,cwd),cwd,workspace);
 const sourceRemapped=():readonly string[]=>{
  try{
   const commit=rustCommitV1(settings.root,settings.inner,environment),sysroot=rustSysrootV1(settings.root,settings.inner,environment);if(commit===undefined||sysroot===undefined){moduleDeclined="rust-source";return argv;}
   const extra=rustSourceRemapArgumentsV1(expandRustcArgumentsV1(argv,cwd),sysroot,commit);
   if(extra.length===0)return argv;
   const first=argv.findIndex(argument=>argument==="--remap-path-prefix"||argument.startsWith("--remap-path-prefix=")),at=first<0?argv.length:first;
   return Object.freeze([...argv.slice(0,at),...extra,...argv.slice(at)]);
  }catch{moduleDeclined="rust-source";return argv;}
 };
 argv=sourceRemapped();
 let args:readonly string[]=expandRustcArgumentsV1(argv,cwd);const unit=parseRustcUnitV1(args),refused=rustcBypassV1(unit,args),natives=refused==="native-link"?await(async()=>{try{return (await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🗺️paths/🟦️.ts")).nativeKeyInputsV1({args,cwd,digest:path=>digestFileV1(path,settings.stamps)});}catch{return undefined;}})():undefined,bypass=natives===undefined?refused:undefined,crate=unit.crateName||"-";
 const acceptRemoteOutputs=(names:readonly string[],stdout:string,stderr:string)=>missingOutputsV1({directory:outDir,cwd,expected,text:stderr+stdout,pending:names}).length===0;
  const offloadAllowed=()=>offloadUnitModeAllowsV1(offloadModeV1(environment),{linked:linkedUnitV1(unit),primary:environment.CARGO_PRIMARY_PACKAGE!==undefined,buildScript:isBuildScriptUnitV1(unit)});
  const finalFacts={mode:offloadModeV1(environment),primary:environment.CARGO_PRIMARY_PACKAGE!==undefined,linked:linkedUnitV1(unit),finalTarget:!isBuildScriptUnitV1(unit)&&unit.crateTypes.some(kind=>["bin","cdylib","staticlib"].includes(kind)),crate,target:unit.target??"host"};let placementReported=false;
  const placement=(outcome:string,late=false):void=>{if(placementReported&&!late)return;const line=finalPlacementLineV1({...finalFacts,event:outcome});if(line===undefined)return;placementReported=true;try{process.stderr.write(line+"\n");}catch{}};
 const event=(kind:UnitEventV1["kind"],key:string|null,milliseconds:number,waitedMs=0,reason?:string,peakRssBytes?:number,compileOutcome?:UnitEventV1["compileOutcome"])=>emitUnitEventV1(settings.root,{lane:settings.lane,...attempt,kind,crate,key,milliseconds,waitedMs,...(reason?{reason}:{}),...(peakRssBytes?{peakRssBytes}:{}),...compileOutcome===undefined?{}:{compileOutcome}});
 let localCommandMilliseconds:number|undefined;
 const bypassOutcome=(outcome:Outcome):UnitEventV1["compileOutcome"]=>({exitStatus:outcome.status,...localCommandMilliseconds===undefined?{}:{localCommandMilliseconds:Math.round(localCommandMilliseconds)}});
 let linking:()=>CargoLinkV1|undefined=()=>undefined,shared=false,held:ClaimV1|undefined,ranMs:number|undefined,alone=false,hold:FleetHoldV1|undefined,threadsUsed:string|undefined,unanswered=false,turnedAway=false,silent=false;
 const stripIncremental=()=>shared&&unit.incremental!==undefined&&!settings.focus.has(crate);
 const incrementalSession=()=>unit.incremental!==undefined&&!stripIncremental();
 let slotWaitedMs=0;
 const compile=async(capture:boolean,localInputKey?:string,recheck?:(signal?:AbortSignal)=>Promise<boolean>):Promise<Outcome>=>{
  let slot=held;held=undefined;slotWaitedMs=0;
  if(slot===undefined&&settings.slots>0&&unit.source.endsWith(".rs")){
   const stop=new AbortController();
   let stopped:number|undefined;
   const signals=(["SIGINT","SIGTERM"] as const).map(name=>{const handler=()=>{stopped=name==="SIGINT"?130:143;stop.abort(Error(name));};process.once(name,handler);return[name,handler] as const;});
   try{const admission=await awaitCompileAdmissionV1({root:settings.root,slots:settings.slots,crate,since:started,environment,facts:alone?undefined:admitFactsV1(args,environment,cwd),alone,hold,...recheck?{recheck,recheckKey:fleet?.key,recheckAlways:unanswered&&fleet!==undefined&&(knownCostV1(fleet)??0)>=FLEET_POLICY_V1.lookup.askAgainMilliseconds}:{},signal:stop.signal,report:text=>{process.stderr.write(text+"\n");},event:(waited,reason)=>event("slot-wait",null,0,waited,reason),count:reason=>countFallbackV1(settings.root,reason)});if(stopped!==undefined){admission.slot?.release();return{status:stopped,stdout:"",stderr:""};}if(admission.served)return{status:0,stdout:"",stderr:"",served:true};if(admission.tempfail)return{status:PARENT_MEMORY_EXIT_V1,stdout:"",stderr:""};slot=admission.slot;slotWaitedMs=admission.waitedMs;}
   catch(error){if(stopped!==undefined)return{status:stopped,stdout:"",stderr:""};throw error;}
   finally{for(const[name,handler] of signals)process.off(name,handler);}
  }
  try{const temporaries=settings.laneRoot?join(settings.laneRoot,policy.layout.compilerTemporaries):lanePathsV1(settings.root,settings.lane).temporaries,final=[...(shared?deterministicFrontEndArgumentsV1(stripIncremental()?withoutIncrementalV1(argv):argv):stripIncremental()?withoutIncrementalV1(argv):argv),...linkRootArgumentsV1(args,resolve(cwd,unit.outDir)),...debugMapArgumentsV1(args),...await frontEndThreadsArgumentsV1(settings.root,crate,unit.target,args)],placed=bypass?undefined:neutralFrameV1({args:final,cwd,source:unit.source,directory:neutralDirectoryV1(join(settings.root,policy.layout.neutral))});threadsUsed=frontEndThreadsV1(final);const again=async()=>{const began=performance.now();
    const result=await trackLocalAttemptV1(()=>run(settings.inner,placed?.args??final,{...environment,...placed===undefined?{}:{PWD:placed.cwd},SEMIO_RUSTC_UNIT_LOCAL_INPUT_KEY:localInputKey,...alone?{SEMIO_RUSTC_UNIT_ALONE:"1"}:{}},capture,{...attempt,temporaryBase:temporaries,...placed!==undefined?{directory:placed.cwd}:framed?{directory:cwd}:{},artifact:path=>{const link=linking();if(link!==undefined)linkCargoNameV1(resolve(cwd,path),link);}}),()=>performance.now(),value=>{ranMs=value;});
    if(!capture)localCommandMilliseconds=(localCommandMilliseconds??0)+performance.now()-began;
    threadsUsed=result.threadsUsed;noteLaneOutOfSpaceV1({root:settings.root,lane:settings.lane,crate,status:result.status,stderr:result.stderr});return result;},retryStarted=performance.now(),got=await again();
   if(got.status!==PARENT_MEMORY_EXIT_V1)return got;
   let stopped:number|undefined,wake:(()=>void)|undefined;const offloadStop=new AbortController(),handlers=(["SIGINT","SIGTERM"] as const).map((name,index)=>{const handler=()=>{stopped=index===0?130:143;offloadStop.abort();wake?.();};process.on(name,handler);return[name,handler] as const;});
   try{return await settleRefusedUnitV1<Outcome>({first:got,environment,unit:crate,startedAt:retryStarted,now:()=>performance.now(),attempt:again,release:()=>{slot?.release();slot=undefined;},offload:async()=>{try{const offload=await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts");if(!offloadAllowed())return undefined;const answer=await offload.offloadRustcUnitV1({args,environment,cwd,recorded:recorded.map(row=>row.path),root:settings.root,lane:settings.lane,crate,key,compiler:settings.inner,acceptOutputs:acceptRemoteOutputs,digest:path=>digestFileV1(path,settings.stamps),signal:offloadStop.signal,beyondHost:{report:text=>{process.stderr.write(`[unit-cache] ${text}\n`);}}});return answer.kind==="done"&&!(answer.status===0&&observingOutputsV1([...announcedPathsV1(answer.stderr),...announcedPathsV1(answer.stdout)].map(path=>resolve(cwd,path))))?{status:answer.status,stdout:answer.stdout,stderr:answer.stderr}:undefined;}catch(error){if(error instanceof OffloadOutputCustodyErrorV1)throw error;return undefined;}},wait:milliseconds=>new Promise<void>(done=>{const timer=setTimeout(()=>{wake=undefined;done();},milliseconds);wake=()=>{clearTimeout(timer);wake=undefined;done();};if(stopped!==undefined)wake();}),pauseMilliseconds:15000,cancelled:()=>stopped,report:text=>{process.stderr.write(`[unit-cache] ${text}\n`);}});}finally{for(const[name,handler] of handlers)process.off(name,handler);}
  }finally{slot?.release();}
 };
 const started=Date.now(),workspaceOf=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||undefined;
 if(bypass){
  const outcome=await compile(false);
  if(outcome.status===0&&unit.source===""&&args.includes("-vV"))process.stdout.write(outputContractLineV1());
  if(unit.source.endsWith(".rs")){event("bypass",null,Date.now()-started,0,bypass,undefined,bypassOutcome(outcome));if(environment.SEMIO_REMOTE_CACHE_ENDPOINT)countSkipV1(workspaceOf,"bypass-"+skipNameV1(bypass));}
  return outcome.status;
 }
 const cargoExtra=extraFilenameV1(args);let expected=expectedOutputsV1(unit,args),extra=cargoExtra,neutralExpected=expected.map(name=>extraNeutralV1(name,extra));
 linking=()=>cargoExtra===""||extra===cargoExtra?undefined:{directory:outDir,canonical:extra,cargo:cargoExtra,frame:cwd,cargoCwd};
 let key:string,baseKey:string,parts="",keyInput:Parameters<typeof unitKeyV1>[0],sourcesRead:Awaited<ReturnType<typeof unitSourcesV1>>=null,keyedNames:ReadonlySet<string>=new Set();
 const digests=new Map<string,string>(),rawExterns:string[]=[],producers:string[]=[],metadataOnly=unit.emit.every(kind=>kind==="metadata"||kind==="dep-info");let ifaceKeyed=false;
 const remaps=remapsOfV1(args),covered=remappedV1(remaps,cwd),manifestDir=environment.CARGO_MANIFEST_DIR,tools=toolRootsV1(environment,(()=>{try{return rustSysrootV1(settings.root,settings.inner,environment);}catch{return undefined;}})()),snapshotRoot=checkoutSnapshotRootOfV1(cwd)??(manifestDir===undefined?undefined:checkoutSnapshotRootOfV1(manifestDir)),roots=portableRootsV1({cwd,workspace:snapshotRoot??workspaceOf,hints:[manifestDir,environment.PWD],...tools});
 const outDir=resolve(cwd,unit.outDir),named:Readonly<Record<string,string|undefined>>={cwd,manifest:manifestDir,workspace:snapshotRoot??workspaceOf,"cargo-home":tools.cargoHome,"rustup-home":tools.rustupHome,sysroot:tools.sysroot,lane:settings.laneRoot,output:outDir,generated:environment.OUT_DIR};
 const nameForCargo=():void=>{try{const link=linking(),depInfo=expected.find(name=>name.endsWith(".d"));if(link!==undefined)linkCargoNamesV1(link);else if(framed&&depInfo!==undefined)spellCargoDepInfoV1(join(outDir,depInfo),{frame:cwd,cargoCwd});}catch{}};
 const scope=(kinds:readonly string[])=>{
  const paths=rootPathsV1(kinds,named);if(paths===undefined)return undefined;
  return paths.flatMap(path=>{const index=path.indexOf("="),value=path.slice(index+1);try{const actual=realpathSync(value);if(actual!==value)return[path,path.slice(0,index)+"-resolved="+actual];}catch{}return[path];});
 };
 const basicsEarly=unitBasicsV1({root:settings.root,environment,inner:settings.inner,unit,args,cwd}),slotEarly=basicsEarly?.slot,manifestId=slotEarly===undefined||!unit.source.endsWith(".rs")?undefined:manifestIdV1(slotEarly),manifestClient=manifestId===undefined?undefined:fleetClientV1(settings.root,environment);
 if(manifestId!==undefined)recordSeedSlotV1(settings.laneRoot,slotEarly!);
 const manifestHeld=manifestId===undefined?undefined:await obtainManifestV1(settings.root,manifestId,manifestClient),manifestUsed0=manifestHeld?.state?.manifest,recorded=manifestUsed0===undefined?[]:manifestFilesV1(manifestUsed0,roots),recordedTrees=manifestUsed0===undefined?[]:manifestDirectoriesV1(manifestUsed0,roots);
 let manifestUsed=manifestUsed0;
 if(manifestHeld?.from==="fleet")event("manifest-fetch",null,Date.now()-started,0,"fleet");
 let sensitive:readonly string[]=[];
 let scopedPaths:readonly string[]|undefined;
 const scopedSensitivity=()=>[...sensitive,"⟨output-root-scope⟩",...(scopedPaths??=scope(Object.keys(named).filter(kind=>Boolean(named[kind])))!)];
 const scopedKey=()=>localKeyV1(keyInput,roots,scopedSensitivity());
 const sensitiveTo=(paths:readonly string[])=>[...new Set([...sensitive,...paths])].sort();
 let fixed:Pick<Parameters<typeof unitKeyV1>[0],"toolchain"|"normalized"|"externs">|undefined;
 const keyed=normalizeCargoLaunchEnvironmentV1(environment),inputsOf=(sources:NonNullable<typeof sourcesRead>):Parameters<typeof unitKeyV1>[0]=>({...fixed!,sourceSha256:sources.sha256,environment:[...keyEnvironmentV1(keyed,settings.laneRoot,linkedUnitV1(unit)),...sourceEnvironmentV1(sources.names,environment,new Set(keyEnvironmentV1(keyed,settings.laneRoot,linkedUnitV1(unit)).map(row=>row[0])),(name,text)=>sourceValueV1(name,text,settings.laneRoot)),...snapshotFramed?[["⟨snapshot-frame⟩","1"] as [string,string]]:[],...covered?[["⟨recorded-name⟩",remappedNameV1(remaps,cwd)] as [string,string],["⟨output-root-scan⟩",policy.key.outputRootScanVersion] as [string,string]]:[]]});
 try{
  const sourceFile=resolve(cwd,unit.source),sources=await unitSourcesV1(sourceFile,manifestDir,environment.OUT_DIR,path=>digestFileV1(path,settings.stamps),recorded,manifestUsed0?.env??[],recordedTrees);if(sources===null)throw Error("source");
  const sourceSha=sources.sha256;sourcesRead=sources;
  for(const row of unit.externs){if(row.path==="")continue;const path=resolve(cwd,row.path),sha=digestFileV1(path,settings.stamps);if(sha===null)throw Error("extern "+row.name);rawExterns.push(sha);const producer=producerKeyV1(path,sha);if(producer!==undefined)producers.push(producer);const identity=metadataOnly?interfaceIdentityV1(path,sha):undefined;if(identity!==undefined)ifaceKeyed=true;digests.set(row.path,identity??externIdentityV1(path,sha,settings.stamps)??sha);}
  sensitive=covered?pathSensitiveV1({source:resolve(cwd,unit.source),manifest:manifestDir,cwd,tests:args.includes("--test")}):[...new Set([manifestDir,cwd].filter((path):path is string=>path!==undefined))].sort();
  fixed={toolchain:unitToolchainV1({root:settings.root,environment,inner:settings.inner,unit,args},()=>toolchainIdentityV1(settings.root,settings.inner,environment)),normalized:normalizeRustcArgumentsV1(args,digests,settings.laneRoot),externs:[...unit.externs.map(row=>({name:row.flags+row.name,sha256:row.path===""?"builtin":digests.get(row.path)!})),...natives??[]]};keyInput=inputsOf(sources);key=baseKey=localKeyV1(keyInput,roots,sensitive);{const metadata=slotMetadataV1(keyInput,roots,basicsEarly?.slotParts);argv=withCanonicalMetadataV1(argv,metadata);args=withCanonicalMetadataV1(args,metadata);if(cargoExtra!==""){const canonical=canonicalExtraFilenameV1(metadata);argv=withCanonicalExtraFilenameV1(argv,canonical);args=withCanonicalExtraFilenameV1(args,canonical);extra=canonical;expected=expectedOutputsV1(unit,args);neutralExpected=expected.map(name=>extraNeutralV1(name,extra));}}parts=unitKeyPartsV1(keyInput);keyedNames=new Set([...keyInput.environment.map(row=>row[0]),...sources.names]);
 }catch(error){placement("unreadable-input");const outcome=await compile(false);if(outcome.status===0)nameForCargo();const unreadable=/^extern /u.test(String((error as Error)?.message));event("bypass",null,Date.now()-started,0,"unreadable-input"+(unreadable?": "+(error as Error).message:""),undefined,bypassOutcome(outcome));if(environment.SEMIO_REMOTE_CACHE_ENDPOINT)countSkipV1(workspaceOf,unreadable?"unreadable-extern":"unreadable-source");return outcome.status;}
 const producer=interfaceEligibilityV1(unit,args)===undefined,crateHashOf=(path:string):string|undefined=>currentHashV1(path,file=>digestFileV1(file,settings.stamps),settings.inner,environment);
 let outputSensitive:readonly string[]=sensitive,restoredKinds:readonly string[]|undefined,verifiedOutputs=true;
 const settle=(outputs:readonly string[],entry:Parameters<typeof settleUnitInterfaceV1>[0]["entry"]):void=>{
  if(!ifaceKeyed&&!producer)return;
  try{settleUnitInterfaceV1({outputs,entry,producer,...covered?{identityScope:[policy.key.outputRootScanVersion,...outputSensitive]}:{},identityOf:digest=>sha256V1(JSON.stringify(["iface",portableKeyV1({...keyInput,sourceSha256:"iface:"+digest},roots),outputSensitive,entry.environment.map(row=>[row.name,row.value===null?null:portableTextV1(row.value,roots)])])),neutralName:path=>portableTextV1(path,roots),readFile:path=>{try{return readFileSync(resolve(cwd,laneRestoreV1(path,settings.laneRoot)));}catch{return null;}},digest:path=>digestFileV1(path,settings.stamps),inner:settings.inner,environment});}catch{}
 };
 const entryMissReasons=new Set<EntryMissReasonV1>();
 const lookup=(outcome:"local-hit"|"fleet-hit"|"miss"|"unanswered"|"silent",remote?:string):void=>{
  const named=localUnitKeyComponentsV1(keyInput,roots,key===baseKey?sensitive:scopedSensitivity(),process.platform+"/"+process.arch);
  const platform=()=>{try{const basics=unitBasicsV1({root:settings.root,environment,inner:settings.inner,unit,args,cwd});return basics?JSON.stringify(platformOfV1({release:basics.release,unit,args,environment,toolchain:keyInput.toolchain})):undefined;}catch{return undefined;}};
  const slot=unitBasicsV1({root:settings.root,environment,inner:settings.inner,unit,args,cwd})?.slot;
  recordLookupV1(settings.root,{lane:settings.lane,...attempt,crate,key,...(remote===undefined?{}:{remote}),...(slot===undefined?{}:{slot}),outcome,...outcome==="miss"&&entryMissReasons.size?{entryMissReasons:[...entryMissReasons].sort()}:{},components:named.components,values:named.values,...environment.SEMIO_UNIT_CACHE_TRACE_KEYS?{trace:unitTraceV1(keyInput.normalized.map(argument=>portableTextV1(argument,roots)),keyInput.environment,platform())}:{}});
 };
 const context={cwd,laneRoot:settings.laneRoot,roots,environment,stampDirectory:settings.stamps},shimming=isBuildScriptUnitV1(unit)&&buildScriptsEnabledV1(environment),facts=compilerBrokerOfV1(environment)?admitFactsV1(args,environment,cwd):undefined;
 const shim=(outputs:readonly string[]):void=>{if(!shimming)return;const artifact=outputs.find(path=>!path.endsWith(".d")&&!path.endsWith(".rmeta"));if(artifact){const real=installBuildScriptShimV1(artifact);if(real&&verifiedOutputs)markBuildScriptIdentityV1(real,portableKeyV1(keyInput,roots),outputSensitive,digestFileV1(real,settings.stamps),key);}};
 const serve=async(candidate=key):Promise<boolean>=>{
  const entry=lookupUnitV1(settings.root,candidate,{...context,expected:neutralExpected,onMiss:reason=>entryMissReasons.add(reason)});if(!entry)return false;
  let messages:ReturnType<typeof restoreUnitV1>;
  try{messages=restoreUnitV1(settings.root,entry,{outDir,laneRoot:settings.laneRoot,roots,stampDirectory:settings.stamps,extra,...environment.OUT_DIR?{generated:environment.OUT_DIR}:{}});}catch(error){entryMissReasons.add("restore-failed");throw error;}
  const absent=missingOutputsV1({directory:outDir,cwd,expected,text:messages.stderr+messages.stdout});
  if(absent.length>0){event("incomplete",key,0,0,"restored unit lacks "+absent.join(","));return false;}
  const restoredFiles=entry.outputs.filter(row=>!row.template).map(row=>join(outDir,extraRestoreV1(row.name,extra)));
  if(ifaceKeyed&&!rebaseRestoredUnitV1({outputs:restoredFiles,directories:dependencyDirectoriesV1(args,unit,cwd),digest:path=>digestFileV1(path,settings.stamps),inner:settings.inner,environment})){event("incomplete",key,0,0,"interface: the restored metadata cannot be rebased onto its dependencies");return false;}
  if(!ifaceKeyed){const violation=restoredClosureViolationV1({outputs:restoredFiles,directories:dependencyDirectoriesV1(args,unit,cwd),digest:path=>digestFileV1(path,settings.stamps),inner:settings.inner,environment});if(violation!==undefined){event("incomplete",key,0,0,"closure: "+violation);return false;}}
  if(candidate!==key){
   const leak=leakedRootKindsV1(restoredFiles,named),paths=leak?scope(leak.kinds):[];
   if(paths===undefined)return false;
   outputSensitive=sensitiveTo(paths);restoredKinds=leak?.kinds??[];key=candidate;
  }
  settle(restoredFiles,localEntryV1(entry,roots));
  shim(restoredFiles);
  markExternIdentityV1(restoredFiles,portableKeyV1(keyInput,roots),outputSensitive,settings.stamps,crateHashOf);
  markProducerKeyV1(restoredFiles,key,settings.stamps);
  nameForCargo();
  if(facts){
   const replay=await replayCachedUnitV1(environment,facts,key,entry.provenance);
   if(replay==="recorded")event("broker-replay",key,0);
   if(replay==="refused")event("broker-replay-refused",key,0);
   if(replay==="no-reply")event("broker-unreachable",key,0,0,"replay");
  }
  process.stdout.write(messages.stdout);process.stderr.write(messages.stderr);return true;
 };
 const serveLocal=async()=>covered&&await serve(scopedKey())||await serve();
 const forecastKey=()=>facts?localCompilerInputKeyV1(key,facts.package,facts.version,incrementalSession(),rawExterns):undefined;
 let declined:string|undefined;
 const offloadUnitV1=async():Promise<(Outcome&{origin:string})|undefined>=>{
  declined=undefined;
  const mode=offloadModeV1(environment);
  if(!offloadAllowed()){placement(!finalFacts.primary?"ineligible-primary":!finalFacts.linked?"ineligible-linked":"ineligible-build-script");return undefined;}
  const refusal=!unit.source.endsWith(".rs")?"source-kind" as const:offloadCrateTypeRefusalV1(unit.crateTypes,unit.target)!==undefined?"crate-type" as const:undefined;
  if(refusal!==undefined){try{(await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts")).declineOffloadV1(settings.root,environment,{lane:settings.lane,crate,key,reason:refusal,detail:refusal==="source-kind"?unit.source:unit.crateTypes.join(",")});}catch{}return undefined;}
  const controller=new AbortController();let received:number|undefined;
  const handlers=(["SIGINT","SIGTERM"] as const).map(name=>{const handler=()=>{received=name==="SIGINT"?130:143;controller.abort();};process.once(name,handler);return[name,handler] as const;});
  try{
   const offload=await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts"),admission=await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts");
   const sampling=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts");
   let workerUnavailable=false,previewPeak: number | undefined;
   const profile=offload.unitProfileKeyV1(args),evidence=offload.unitPeakKeyV1(crate,profile),spend=offload.readUnitExpenseV1(settings.root,crate,unit.crateTypes,unit.target,profile),beyondKind=()=>{const serial=environment.SEMIO_UNIT_CACHE_SERIAL_LOCAL_FINAL==="1"&&settings.inner.length===2&&unit.crateTypes.includes("cdylib")&&(args.some(argument=>argument.startsWith("-Z"))||Number(environment.SEMIO_COMPILER_PARALLELISM)>0),learned=offload.localUnitPeakMegabytesV1(offload.readUnitPeaksV1(settings.root,evidence),{linked:unit.crateTypes.includes("cdylib"),serial});return admission.unitBeyondHostKindV1(admission.ADMISSION_POLICY_V1.unitCeiling,{crate,target:unit.target??"host",lto:facts?.lto},learned,Math.round(totalmem()/1048576),admission.localHoldableMegabytesV1(Math.round(totalmem()/1048576)));},beyondHost=()=>beyondKind()!==undefined,gate=await offload.offloadGateV1({mode:offloadGateModeV1(mode),fleetRequired:environment[admission.ADMISSION_POLICY_V1.placementEnvironment]==="fleet-only",door:environment.SEMIO_OFFLOAD_PRESSURE==="door",small:()=>offload.unitTooSmallToSendV1(offload.readUnitCostV1(settings.root,crate)),priorityFinal:async()=>{if(mode!=="finals"||facts===undefined||!admission.strictNativeLinkV1(facts))return false;const preview=await brokerHeadroomV1(environment,facts,forecastKey());previewPeak=offload.finalPreviewMegabytesV1(true,true,preview?.wait===true,preview?.predictedBytes);return previewPeak!==undefined;},expensive:()=>spend.expense.expensive,workerFits:waitMilliseconds=>offload.awaitFleetFitV1(environment,{peakMegabytes:Math.max(spend.peak,previewPeak??0),signal:controller.signal,waitMilliseconds,pollMilliseconds:offload.OFFLOAD_POLICY_V1.finals.pollMilliseconds,onUnavailable:()=>{workerUnavailable=true;}}),localSlot:async waitMilliseconds=>{if(settings.slots<1||!unit.source.endsWith(".rs"))return false;if(held!==undefined)return true;try{held=waitMilliseconds>0?await acquireSlotV1(settings.root,settings.slots,{since:started,signal:AbortSignal.any([controller.signal,AbortSignal.timeout(waitMilliseconds)])}):tryAcquireSlotV1(settings.root,settings.slots);}catch{held=undefined;}return held!==undefined;},worth:()=>offload.worthARoundTripV1(settings.root,crate,loadavg()[0]!/Math.max(1,availableParallelism())),worthWhenIdle:()=>offload.worthARoundTripV1(settings.root,crate,loadavg()[0]!/Math.max(1,availableParallelism()),Date.now(),offload.OFFLOAD_POLICY_V1.limits.fleetIdleOverheadPercent),fleetFirst:()=>offload.fleetFirstUnitV1({environment,root:settings.root,crate,peakMegabytes:spend.peak}),fleetIdle:async()=>((await offload.fleetIdleMemoV1(settings.root,Date.now(),()=>offload.fleetIdleSlotsV1(environment)))??0)>=1,saturated:()=>loadavg()[0]!/Math.max(1,availableParallelism())>=offload.OFFLOAD_POLICY_V1.limits.saturationLoadPerCore,beyondHost:()=>beyondHost(),slotQueueMilliseconds:()=>offload.slotQueueMillisecondsV1(settings.root,settings.slots),host:async()=>{const admitted=await offload.sharedUnitAdmissionV1(settings.root,ports.admission);return admitted.reason==="warden"?"held":admitted.verdict;},broker:async()=>{const wait=facts?await brokerWouldWaitV1(environment,facts,forecastKey()):undefined;return wait===undefined?"unknown":wait?"wait":"admit";}});
   if(!gate.offload){if((gate.reason==="cheap"||gate.reason==="local-slot")&&environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT&&offload.unitTooSmallToSendV1(offload.readUnitCostV1(settings.root,crate)))offload.countSmallUnitKeptV1(environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT,Date.now());placement(controller.signal.aborted?"gate:cancelled":gate.reason==="final-wait"&&workerUnavailable?"gate:fleet-unavailable":"gate:"+gate.reason);offload.declineOffloadV1(settings.root,environment,{crate,key,reason:gate.reason==="local-slot"||gate.reason==="unmeasured"||gate.reason==="final-wait"?gate.reason:"cheap",...gate.reason==="local-slot"&&gate.fleet!==undefined?{detail:"fleet-"+gate.fleet}:{},silent:true});return undefined;}
   let light:ClaimV1|undefined;
   if(settings.lightSlots>0){try{light=await acquireLightSlotV1(settings.root,settings.lightSlots,{signal:controller.signal,maximumWaitMilliseconds:policy.slot.lightMaximumWaitMilliseconds,onWait:waited=>event("slot-wait",null,0,waited)});}catch(error){if(!(error instanceof SlotWaitTimeoutV1))throw error;process.stderr.write((["en","de"] as const).map(language=>laneMessageV1("lightTimeout",{crate,bound:Math.round(policy.slot.lightMaximumWaitMilliseconds/1000)},language)).join(" / ")+"\n");event("slot-wait",null,0,error.waitedMs,"timeout: compiled here without an offload slot");countFallbackV1(settings.root,"light-timeout");placement("offer:light-timeout");declined="queue-timeout";return undefined;}}
   const released=gate.reason==="fleet-first"?offload.beginFleetFirstUnitV1(settings.root):undefined;
   const answer=await offload.offloadRustcUnitV1({args,environment,cwd,recorded:recorded.map(row=>row.path),root:settings.root,lane:settings.lane,crate,key,compiler:settings.inner,acceptOutputs:acceptRemoteOutputs,digest:path=>digestFileV1(path,settings.stamps),signal:controller.signal,queue:gate.queue,...previewPeak===undefined?{}:{peakMegabytes:Math.max(spend.peak,previewPeak)},...gate.reason==="final-beyond-host"?{beyondHost:{budget:beyondKind()==="budget",report:text=>{process.stderr.write(`[unit-cache] ${text}\n`);},localWaitMilliseconds:async()=>offload.expectedLocalWaitMillisecondsV1({peakMegabytes:spend.peak,availableBytes:sampling.hostAvailableBytesV1(),totalBytes:totalmem(),marginBasisPoints:admission.ADMISSION_POLICY_V1.available.marginBasisPoints,drainMilliseconds:offload.OFFLOAD_POLICY_V1.beyondHost.localDrainMilliseconds,brokerWait:facts===undefined?undefined:(await brokerHeadroomV1(environment,facts,forecastKey()))?.wait})}}:{}}).finally(()=>{light?.release();released?.();});
   if(received!==undefined){placement("offer:cancelled");return{status:received,stdout:"",stderr:"",origin:""};}
   if(answer.kind==="local"){declined=answer.reason;placement("offer:"+answer.reason);}
   if(gate.reason==="final-beyond-host"&&answer.kind==="local"&&answer.reason==="beyond-host-local"){alone=true;process.stderr.write(`[unit-cache] ${offload.offloadTextsV1("beyondHost.alone",{crate})}\n`);return undefined;}
   return answer.kind==="done"?{status:answer.status,stdout:answer.stdout,stderr:answer.stderr,origin:answer.origin}:undefined;
  }catch(error){if(error instanceof OffloadOutputCustodyErrorV1){placement("offer:custody-error");throw error;}placement("offer:error");declined="infrastructure";return received===undefined?undefined:{status:received,stdout:"",stderr:"",origin:""};}
  finally{for(const [name,handler] of handlers)process.off(name,handler);}
 };
 const declareManifest=()=>manifestDeclarationV1({toolchain:keyInput.toolchain,entry:resolve(cwd,unit.source),entrySha256:digestFileV1(resolve(cwd,unit.source),settings.stamps),cwd,workspace:workspaceOf});
 const shareHeldManifest=async():Promise<void>=>{if(manifestId!==undefined&&manifestHeld?.from==="local"&&manifestHeld.state?.shared===false&&manifestClient?.settings.upload===true&&manifestClient.usable()){const shared=await shareManifestV1(settings.root,manifestId,manifestHeld.state.manifest,declareManifest(),manifestClient);event("manifest-publish",null,0,0,shared+": "+manifestHeld.state.manifest.files.length+" files, "+manifestHeld.state.manifest.env.length+" names");}};
 const basics=moduleDeclined===undefined?unitBasicsV1({root:settings.root,environment,inner:settings.inner,unit,args,cwd}):undefined,prepare=(paths:readonly string[],localKey=key)=>basics?prepareFleetV1({root:settings.root,environment,basics,unit,args,cwd,laneRoot:settings.laneRoot,localKey,keyInput,toolchain:keyInput.toolchain,crate,sensitive:paths,expected:neutralExpected,tools}):undefined;
 const offer=()=>{
  if(!environment.SEMIO_REMOTE_CACHE_ENDPOINT||environment.SEMIO_REMOTE_CACHE_ACCESS!=="read-write"||newestEntryV1(settings.root,key)?.session===true)return;
  if(restoredKinds===undefined){const unit=prepare(sensitive);if(unit)offerFleetUnitV1(unit);return;}
  if(restoredKinds.length===0||!restoredKinds.every(kind=>(ROOT_KINDS_V1 as readonly string[]).includes(kind)))return;
  const unit=prepare(outputSensitive),base=prepare(sensitive);
  if(unit&&base)offerFleetUnitV1(unit,{neutralKey:base.key,kinds:restoredKinds});
 };
 try{if(await serveLocal()){event("hit",key,Date.now()-started);await shareHeldManifest();lookup("local-hit");countUnitV1(workspaceOf,"localHit");offer();placement("local-cache");return 0;}}catch{}
 let fleet=prepare(sensitive),rooted:readonly string[]|undefined;shared=fleet!==undefined;let neutral=fleet;
 const adopt=async():Promise<FleetUnitV1|undefined>=>{if(!covered||rooted!==undefined||neutral===undefined)return undefined;const kinds=await rootHintV1(neutral),paths=kinds&&scope(kinds),alt=paths?prepare(sensitiveTo(paths),scopedKey()):undefined;if(alt&&kinds){rooted=kinds;fleet=alt;return alt;}return undefined;};
 if(!fleet&&moduleDeclined!==undefined){if(environment.SEMIO_REMOTE_CACHE_ENDPOINT){event("remote-skip",key,0,0,"module-remap-declined: the code lies above the package directory and the remap of its directory was declined ("+moduleDeclined+"), so its recorded names differ from the fleet's and the unit is not shared");countSkipV1(workspaceOf,"module-remap-declined");countFallbackV1(settings.root,"module-remap-declined");}}
 else if(!fleet){const why=fleetUnidentifiedReasonV1(settings.root,environment);if(why!==undefined){event("remote-skip",key,0,0,why);countSkipV1(workspaceOf,why);countFallbackV1(settings.root,why);}}
 const breaker=fleet?.client.state()??"ok";if(fleet&&breaker!=="ok"){event("remote-skip",key,0,0,fleetFaultReasonV1("breaker: "+breaker+", the upload waits in the spool",{category:"shared-unknown",observedAtMs:Date.now()}));countFallbackV1(settings.root,"breaker-"+breaker);}

 let refreshed=false;
 const rekey=async(manifest:InputManifestV1):Promise<boolean>=>{
  const sources=await unitSourcesV1(resolve(cwd,unit.source),manifestDir,environment.OUT_DIR,path=>digestFileV1(path,settings.stamps),manifestFilesV1(manifest,roots),manifest.env,manifestDirectoriesV1(manifest,roots));if(sources===null)return false;
  manifestUsed=manifest;sourcesRead=sources;keyInput=inputsOf(sources);key=baseKey=localKeyV1(keyInput,roots,sensitive);parts=unitKeyPartsV1(keyInput);keyedNames=new Set([...keyInput.environment.map(row=>row[0]),...sources.names]);return true;
 };
 const refreshManifest=async():Promise<boolean>=>{
  if(refreshed||manifestId===undefined||manifestHeld?.from!=="local")return false;
  refreshed=true;
  const newer=await refreshManifestV1(manifestClient,manifestId);if(newer===undefined||manifestCoversV1(manifestUsed,newer))return false;
  const union=manifestUnionV1(manifestUsed,newer);if(!manifestWithinBoundsV1(union)||!await rekey(union))return false;
  writeManifestV1(settings.root,manifestId,union,manifestCoversV1(newer,union));return true;
 };
 const completeInputsV1=async(outputs:readonly string[]):Promise<string[]>=>{
  if(sourcesRead===null)return[];
  const depInfo=outputs.find(path=>path.endsWith(".d"));if(depInfo===undefined)return["dep-info"];
  let found:string[];try{found=keyGapV1({cwd,covered:new Set(sourcesRead.files.map(file=>resolve(file))),keyedNames,depInfo:readFileSync(depInfo,"utf8"),...manifestDir===undefined?{}:{crateDirectory:manifestDir}});}catch{return["dep-info"];}
  const observed=observedManifestV1(found,{cwd,roots}),grown=!manifestCoversV1(manifestUsed,observed),learned=grown?manifestUnionV1(manifestUsed,observed):manifestUsed??manifestOfV1([],[]);
  if(!manifestWithinBoundsV1(learned))return["manifest-bound"];
  if(grown){
   if(!await rekey(learned))return["dep-info"];
   if(fleet){await hold?.release();hold=undefined;rooted=undefined;fleet=prepare(sensitive);neutral=fleet;if(fleet&&fleet.client.state()==="ok")hold=await holdFleetKeyV1(fleet);}
  }
  if(manifestId!==undefined&&(grown||manifestHeld?.state===undefined)){writeManifestV1(settings.root,manifestId,learned,false);if(manifestHeld?.from!=="unknown"){const shared=await shareManifestV1(settings.root,manifestId,learned,declareManifest(),manifestClient);event("manifest-publish",null,0,0,shared+": "+learned.files.length+" files, "+learned.directories.length+" directories, "+learned.env.length+" names");}}
  return[];
 };
 await shareHeldManifest();
 if(await refreshManifest()){
  try{if(await serveLocal()){placement("local-cache");event("hit",key,Date.now()-started,0,"manifest-refreshed");lookup("local-hit");countUnitV1(workspaceOf,"localHit");return 0;}}catch{}
  fleet=prepare(sensitive);neutral=fleet;shared=fleet!==undefined;
 }
 let claim:ClaimV1|undefined,heldBy:string|undefined,sawMs=0,spent:string|undefined;
 const ownCostMs=fleet===undefined?undefined:knownCostV1(fleet),waitVerdict=(waitedMs:number)=>unitWaitDecisionV1({waitedMs,...ownCostMs===undefined?{}:{ownCostMs,expectedMs:ownCostMs},limits:machineWaitLimitsV1});
 try{claim=await acquireUnitClaimV1(join(settings.root,policy.layout.locks),key.slice(0,40),{note:settings.lane+" "+crate,progressMs:UNIT_WAIT_POLICY_V1.progressMilliseconds,decide:(waitedMs,holder)=>{const decision=waitVerdict(waitedMs);sawMs=waitedMs;heldBy=unitWaitHolderV1(holder,Date.now());if(decision.action==="compile")spent=unitWaitTextV1("gaveUp",{crate,holder:heldBy,bound:Math.round(decision.boundMs/1000)});return decision;},onWait:(waitedMs,holder)=>{if(waitedMs>0)process.stderr.write(unitWaitTextV1("waiting",{crate,holder:unitWaitHolderV1(holder,Date.now()),seconds:Math.round(waitedMs/1000),bound:Math.round(waitVerdict(waitedMs).boundMs/1000)})+"\n");}});}catch{claim=undefined;}
 const waited=claim?.waitedMs??sawMs;
 if(spent!==undefined)process.stderr.write(spent+"\n");
 if(waited>50||!claim)event(claim?"lock-wait":"lock-timeout",key,0,waited,heldBy===undefined?undefined:"held by "+heldBy);
 try{
  assertLaneOwnedV1(settings.root,environment);
  if(claim){try{if(await serveLocal()){placement("local-cache");event("hit",key,Date.now()-started,waited,"after-wait");lookup("local-hit");countUnitV1(workspaceOf,"localHit");return 0;}}catch{}}
  let explaining:ReturnType<typeof explainFleetMissV1>|undefined;
  if(fleet&&breaker==="ok"){
   await adopt();
   const decision=await obtainFleetUnitV1(fleet!,(kind,milliseconds,waitedMs,reason)=>event(kind,key,milliseconds,waitedMs,reason),{},adopt);
   if(decision.outcome==="hit"){try{if(await serve(fleet!.localKey)){lookup("fleet-hit",fleet!.key);return await endFleetHitV1({count:()=>countUnitV1(workspaceOf,"remoteHit"),settle:awaitFleetSettlesV1,place:()=>placement("fleet-cache")});}}catch{}countFallbackV1(settings.root,"hit-unservable");}
   else{hold=decision.hold;unanswered=decision.reason==="unanswered";turnedAway=decision.turnedAway===true;silent=decision.reason==="server-silent";if(decision.reason!=="granted")countFallbackV1(settings.root,decision.reason);if(fleet.keyComponents!==undefined&&!unanswered&&!silent)explaining=explainFleetMissV1(fleet);}
  }
  const compiled=Date.now();let remote:(Outcome&{origin:string})|undefined;
  if(environment[(await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts")).ADMISSION_POLICY_V1.placementEnvironment]!=="fleet-only")remote=await offloadUnitV1();
  else{
   let stopped:number|undefined,wake:(()=>void)|undefined,interrupt:()=>void=()=>{};const interrupted=new Promise<void>(done=>{interrupt=done;});const handlers=(["SIGINT","SIGTERM"] as const).map((signal,index)=>{const handler=()=>{stopped=index===0?130:143;wake?.();interrupt();};process.on(signal,handler);return[signal,handler] as const;});
   const placed=await placeFleetOnlyV1<Outcome&{origin:string}>({unit:crate,offer:async()=>{const result=await offloadUnitV1();return result===undefined?{declined}:{result};},cancelled:()=>stopped,interrupted,now:()=>performance.now(),report:text=>{process.stderr.write(text+"\n");},
    wait:milliseconds=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);wake=()=>{clearTimeout(timer);done();};}),
    lend:async()=>{if(!offloadAllowed()||!unit.source.endsWith(".rs")||offloadCrateTypeRefusalV1(unit.crateTypes,unit.target)!==undefined)return undefined;const admission=await import("../../../🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts"),gate=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts"),sampling=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts"),free=await admission.fleetIdleSlotsV1(environment).catch(()=>null),available=sampling.hostAvailableBytesV1();return free===null||available===undefined?undefined:lendJobTokenV1(environment,{directory:gate.hostCapacityDirectoryV1(environment),freeSlots:free,availableMegabytes:Math.floor(available/1048576)});}}).finally(()=>{for(const[signal,handler] of handlers)process.off(signal,handler);});
   if(placed.kind==="cancelled"){await hold?.release();return placed.status;}
   if(placed.kind==="requeue"){await hold?.release();event("failed",key,Date.now()-compiled,waited,"status:"+PARENT_MEMORY_EXIT_V1+" fleet-requeue:"+placed.reason);process.stderr.write(fleetOnlyTextV1("requeued",{unit:crate,reason:placed.reason,seconds:Math.round(placed.waitedMilliseconds/1000)},(await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts")).ADMISSION_BOUNDS_V1.tempfailTag)+"\n");return PARENT_MEMORY_EXIT_V1;}
   remote=placed.kind==="remote"?placed.result:undefined;
  }
  if(remote&&remote.status===0){const absent=missingOutputsV1({directory:outDir,cwd,expected,text:remote.stderr+remote.stdout});if(absent.length>0){placement("offer:incomplete-output");event("incomplete",key,Date.now()-compiled,0,"offload "+remote.origin+" returned a unit without "+absent.join(","));remote=undefined;}}
  if(remote&&remote.status===0&&observingOutputsV1([...announcedPathsV1(remote.stderr),...announcedPathsV1(remote.stdout)].map(path=>resolve(cwd,path)))){placement("offer:observes-compiler-resources");remote=undefined;}
  if(remote)placement(remote.status===0?"offloaded":"remote-status:"+remote.status);
  const localInputKey=remote?undefined:forecastKey();
  const recheck=fleet&&breaker==="ok"?async()=>await fetchFleetUnitV1(fleet!)==="hit":undefined;
  let local=remote===undefined?await compile(true,localInputKey,recheck):undefined;
  if(local?.served){
   await hold?.release();hold=undefined;
   try{if(await serve(fleet!.localKey)){event("hit",key,Date.now()-started,waited,"after-admission-wait");lookup("fleet-hit",fleet!.key);return await endFleetHitV1({count:()=>countUnitV1(workspaceOf,"remoteHit"),settle:awaitFleetSettlesV1,place:()=>placement("fleet-cache-after-wait",true)});}}catch{}
   countFallbackV1(settings.root,"hit-unservable");local=await compile(true,localInputKey);
  }
  const outcome=remote??local!;
  assertLaneOwnedV1(settings.root,environment);
  if(remote)announceLinkedUnitV1(linking(),remote,(stdout,stderr)=>{process.stdout.write(stdout);process.stderr.write(stderr);});
  if(outcome.status!==0){await hold?.release();event("failed",key,Date.now()-compiled,waited,"status:"+outcome.status+(!remote&&outcome.status===PARENT_MEMORY_EXIT_V1?" admission-refused":!remote&&threadsUsed!==undefined?" threads:"+threadsUsed:""),remote?undefined:outcome.peakRssBytes);return outcome.status;}
  if(explaining!==undefined){const nearest=await Promise.race([explaining,new Promise<undefined>(done=>{const wait=setTimeout(()=>done(undefined),1500);wait.unref?.();})]);if(nearest!==undefined)process.stderr.write((["en","de"] as const).map(language=>laneMessageV1("missNearest",{crate,key:nearest.key.slice(0,12),differs:nearest.differs.length===0?"-":nearest.differs.join(",")},language)).join(" / ")+"\n");}
  if(!remote&&outcome.peakRssBytes&&await reportUnitCeilingV1(crate,unit.target,unit.crateTypes,environment,outcome.peakRssBytes)){await hold?.release();event("failed",key,Date.now()-compiled,waited,"ceiling status:1"+(threadsUsed===undefined?"":" threads:"+threadsUsed),outcome.peakRssBytes);return 1;}
  countUnitV1(workspaceOf,silent&&!remote?"silent":(unanswered||turnedAway)&&!remote?"unanswered":"miss");
  const outputs=[...new Set([...announcedPathsV1(outcome.stderr),...announcedPathsV1(outcome.stdout)])].map(path=>resolve(cwd,path)).filter(path=>existsSync(path)),lacking=uncoveredOutputsV1(outputs.map(path=>basename(path)),expected);
  for(const path of outputs)if(path.endsWith(".d"))canonicalDepInfoFileV1(path,neutralFrameV1({args,cwd,source:unit.source,directory:""})===undefined?undefined:cwd);
  assertLaneOwnedV1(settings.root,environment);
  const published=Date.now();
  try{
   const observing=observingOutputsV1(outputs),gap=outputs.length===0||lacking.length>0?[]:await completeInputsV1(outputs);
   const leak=covered?leakedRootKindsV1(outputs,named):undefined,paths=scope(leak?.kinds??[]);
   verifiedOutputs=paths!==undefined;
   if(leak&&paths!==undefined){outputSensitive=sensitiveTo(paths);key=scopedKey();}
   event("miss",key,Date.now()-compiled,waited,(unit.incremental===undefined?parts:parts+" incremental:lane")+(remote?" offloaded:"+remote.origin:"")+(remote||threadsUsed===undefined?"":" threads:"+threadsUsed),remote?undefined:outcome.peakRssBytes);lookup(silent?"silent":unanswered||turnedAway?"unanswered":"miss",fleet?.key);
   if(paths!==undefined){
    markExternIdentityV1(outputs,portableKeyV1(keyInput,roots),outputSensitive,settings.stamps,crateHashOf);
    markProducerKeyV1(outputs,key,settings.stamps);
   }
   let tables=true;
   for(const path of outputs.filter(path=>path.endsWith(".rmeta"))){const written=writeDependenciesV1(path,settings.inner,environment);if(written!==undefined)outputs.push(written);else if(ifaceKeyed)tables=false;}
   const incrementalBuild=ranMs!==undefined&&incrementalSession();
   const verifiedInput=verifiedOutputs&&outputs.length>0&&lacking.length===0&&gap.length===0&&localInputKey===forecastKey()?localInputKey:undefined;
   const provenance=facts&&ranMs!==undefined?await recallProvenanceV1(environment,facts,verifiedInput):undefined;
   if(ranMs!==undefined){const took=ranMs,measure=provenance===undefined?undefined:{wallMs:provenance.wallMs,userMs:provenance.userMs,sysMs:provenance.sysMs};void import("../../../🏗️build/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts").then(module=>{const homeMs=module.readUnitCostV1(settings.root,crate),workspace=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT;if(workspace&&declined===undefined){const slotMs=slotWaitedMs,atMs=Date.now();void import("../../../🏗️build/🌐️remote-execution/🚀️offload/⏳️unit-wait/📒️record/🟦️.ts").then(record=>record.countSmallUnitWaitV1(workspace,{atMs,homeMs,slotMs,ranMs:took,runMs:measure?.wallMs})).catch(()=>undefined);}module.writeUnitCostV1(settings.root,crate,took,measure);void import("../../../🏗️build/🌐️remote-execution/🚀️offload/🪪️profile/🟦️.ts").then(profile=>{const key=profile.unitNativeFinalCostKeyV1(crate,args,environment.CARGO_PRIMARY_PACKAGE!==undefined);if(key!==undefined)module.writeUnitCostV1(settings.root,key,took,measure);}).catch(()=>undefined);}).catch(()=>undefined);}
   if(provenance!==undefined&&provenance.peakRssBytes>0)void import("../../../🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts").then(module=>{module.writeUnitPeakV1(settings.root,module.unitPeakKeyV1(crate,module.unitProfileKeyV1(args)),provenance.peakRssBytes/1048576,1);}).catch(()=>undefined);
   const publish=(spill=false)=>publishUnitV1(settings.root,{key,crate,cwd,outDir,...environment.OUT_DIR?{generated:environment.OUT_DIR}:{},laneRoot:settings.laneRoot,roots,outputs,expected,stdout:outcome.stdout,stderr:outcome.stderr,stampDirectory:settings.stamps,extra,provenance:provenance??null,retention:{workspace:workspaceOf,externs:[...keyInput.externs.map(row=>row.sha256),...rawExterns],units:[...producers,...[buildRunKeyV1(environment.OUT_DIR)].filter((name):name is string=>name!==undefined)],toolchain:keyInput.toolchain},...(basics?{slot:basics.slot}:{}),...(incrementalBuild?{session:true}:{}),...(spill?{spill:true}:{})});
   let entry:ReturnType<typeof publishUnitV1>;
   if(observing||paths===undefined||outputs.length===0||lacking.length>0||!tables)entry=undefined;else try{entry=publish();}catch{await new Promise(done=>setTimeout(done,250));try{entry=publish();}catch(error){if(!fleet)throw error;entry=publish(true);if(entry)event("publish",key,Date.now()-published,0,"spill: the host store refused the objects, the fleet upload reads them from the spill folder");}}
   if(entry)event("publish",key,Date.now()-published,0);
   else{const why=observing?"observes-compiler-resources":paths===undefined?"unreadable-outputs":outputs.length===0?"no-outputs":lacking.length>0?"incomplete: "+lacking.join(","):!tables?"interface: the compiler did not list the crate hashes":outputs.some(path=>path.endsWith(".d"))?"refused":"no-dep-info";event("publish-skip",key,Date.now()-compiled,0,why);if(fleet)countSkipV1(workspaceOf,"publish-"+skipNameV1(why));}
   if(entry)settle(outputs,localEntryV1(entry,roots));
   const kinds=leak?.kinds,shareable=kinds!==undefined&&paths!==undefined&&kinds.every(kind=>(ROOT_KINDS_V1 as readonly string[]).includes(kind)&&(rooted===undefined||rooted.includes(kind)));
   if(fleet&&entry&&incrementalBuild){event("remote-skip",key,0,0,"incremental: the unit was compiled with an incremental session, whose bytes differ on every run");countSkipV1(workspaceOf,"incremental");await hold?.release();}
   else if(fleet&&entry&&gap.length>0){event("remote-skip",key,0,0,"key-incomplete: "+gap.slice(0,4).join(", ")+(gap.length>4?" and "+(gap.length-4)+" more":""));countSkipV1(workspaceOf,"key-incomplete");await hold?.release();}
   else if(fleet&&entry&&(rooted===undefined?leak===undefined:shareable)){if(!await shareFleetUnitAwaitingV1(fleet,{claimed:hold,costMs:ranMs})){countSkipV1(workspaceOf,unsharedReasonV1(fleet));await hold?.release();}}
   else if(fleet&&entry&&shareable&&neutral&&!neutral.client.usable()){
    const alt0=prepare(outputSensitive);
    await hold?.release();
    if(alt0&&shareFleetUnitV1(alt0,{claimed:undefined,costMs:ranMs,hint:{neutralKey:neutral.key,kinds:kinds!}}))countFallbackV1(settings.root,"root-keyed-deferred");
    else{countSkipV1(workspaceOf,"root-key-failed");countFallbackV1(settings.root,"root-key-failed");}
   }
   else if(fleet&&entry&&shareable&&neutral){
    const alt0=prepare(outputSensitive),held0=alt0?await holdFleetKeyV1(alt0):undefined,effective=alt0?await publishRootHintV1(neutral,kinds!):undefined;
    let alt=effective===undefined?undefined:alt0,held=held0;
    if(effective!==undefined&&alt0!==undefined&&(effective.length!==kinds!.length||!kinds!.every(kind=>(effective as readonly string[]).includes(kind)))){await held0?.release();const effectivePaths=kinds!.every(kind=>(effective as readonly string[]).includes(kind))?scope(effective):undefined;alt=effectivePaths?prepare(sensitiveTo(effectivePaths)):undefined;held=alt?await holdFleetKeyV1(alt):undefined;}
    await hold?.release();
    if(alt&&shareFleetUnitV1(alt,{claimed:held,costMs:ranMs}))countFallbackV1(settings.root,"root-keyed");
    else{await held?.release();countSkipV1(workspaceOf,"root-key-failed");countFallbackV1(settings.root,"root-key-failed");}
   }
   else{if(leak!==undefined){event("remote-skip",key,0,0,"path-dependent: the compiled bytes hold "+leak.file+", a directory of this machine that cannot be keyed ("+leak.kinds.join(",")+"), so the unit is not shared");countSkipV1(workspaceOf,"path-dependent");countFallbackV1(settings.root,"path-dependent");}await hold?.release();}
  }catch(error){event("publish-skip",key,Date.now()-compiled,0,"error: "+String((error as Error)?.message??error).slice(0,200));if(fleet)countSkipV1(workspaceOf,"publish-error");await hold?.release();}
  assertLaneOwnedV1(settings.root,environment);
  try{shim(outputs);}catch{}
  nameForCargo();
  return 0;
 }finally{claim?.release();}
}

/** 🧰️ Operator commands, run as `--semio-unit-cache <command> --root <dir> …`: `forget --crate <name>` drops the local entries of one crate (the fleet copy stays), `stats` summarises the event logs (decisions, the reasons units were not shared, evictions, lookup outcomes), `churn [--attempt <id> ...] [--lane <id>] [--since-minutes <n>] [--crate <name>] [--limit <n>]` explains every crate that was looked up under more than one key by the named key components that differ between its keys (see `unitKeyComponentsV1`), `plan` and `gc` run the bounded cleanup; `gc --single-flight` is the background collector (one at a time, progress lines on stderr, SIGINT and SIGTERM cancel it), `gc --single-flight --watch` keeps it alive while compiles run (it collects whenever the image falls below its floor), `fill` prints the fill rates of the last half hour, `fleet-upload` is the machine's upload worker for the fleet cache (`--once` drains the spool and exits). */
export async function manageV1(args:readonly string[]):Promise<unknown>{
 const [command,...rest]=args,value=(flag:string)=>{const index=rest.indexOf(flag);return index<0?undefined:rest[index+1];},rootArgument=value("--root");
 if(rootArgument===undefined||rootArgument==="")throw Error("--root <dir> required");
 const root=resolve(rootArgument);
 if(command==="stats"){
  const totals:Record<string,number>={};let maximumWait=0,files=0;const directory=join(root,policy.layout.events);
  if(existsSync(directory))for(const name of readdirSync(directory)){files++;for(const line of readFileSync(join(directory,name),"utf8").split("\n")){if(!line)continue;try{const row=JSON.parse(line);totals[row.kind]=(totals[row.kind]??0)+1;maximumWait=Math.max(maximumWait,row.waitedMs);}catch{}}}
  const reasons:Record<string,number>={};
  if(existsSync(directory))for(const name of readdirSync(directory)){for(const line of readFileSync(join(directory,name),"utf8").split("\n")){if(!line)continue;try{const row=JSON.parse(line) as {kind:string;reason?:string};if(row.kind==="bypass"||row.kind==="remote-skip"||row.kind==="publish-skip"||row.kind==="incomplete"){const label=row.kind+": "+(row.reason??"").split(/[:,]/u)[0]!.trim();reasons[label]=(reasons[label]??0)+1;}}catch{}}}
  return{lanes:files,totals,maximumWaitMs:maximumWait,notShared:reasons,fallbacks:readFallbacksV1(root),evictions:readEvictionsV1(root),lookups:readLookupsV1(root).reduce<Record<string,number>>((counts,row)=>{counts[row.outcome]=(counts[row.outcome]??0)+1;return counts;},{})};
 }
 if(command==="churn"){
  const minutes=Number(value("--since-minutes")??0),limit=Number(value("--limit")??50),wanted=value("--crate"),ids=rest.flatMap((arg,index)=>arg==="--attempt"?[rest[index+1]??""]:[]),lane=value("--lane")??"g";if(ids.length>16||ids.some(id=>!/^[a-f0-9]{64}$/u.test(id))||! /^[A-Za-z0-9_-]+$/u.test(lane))throw Error("Bounded exact attempt and lane required");
  const selected=new Set(ids),rows=readLookupsV1(root,minutes>0?Date.now()-minutes*60000:0).filter(row=>(wanted===undefined||row.crate===wanted)&&(!ids.length||row.lane===lane&&row.attempt!==undefined&&selected.has(row.attempt)&&["local-hit","fleet-hit","miss"].includes(row.outcome))),report=churnReportV1(rows,Number.isSafeInteger(limit)&&limit>0?limit:50),divergence=divergenceReportV1(rows),language=value("--language");
  if(!ids.length)return{...report,divergence,...language==="en"||language==="de"?{lines:describeDivergenceV1(divergence,language)}:{}};
  const attempts=[...selected].map(attempt=>({attempt,outcomes:Object.create(null) as Record<string,number>,eventOutcomes:Object.create(null) as Record<string,number>,bypassReasons:Object.create(null) as Record<string,number>,unsharedReasons:Object.create(null) as Record<string,number>,entryMissReasons:Object.create(null) as Record<string,number>})),byAttempt=new Map(attempts.map(row=>[row.attempt,row]));for(const row of rows){const tally=byAttempt.get(row.attempt!)!;tally.outcomes[row.outcome]=(tally.outcomes[row.outcome]??0)+1;for(const reason of row.entryMissReasons??[])if(["absent","unreadable","invalid-entry","missing-output","changed-dependency","changed-environment","missing-object","restore-failed"].includes(reason))tally.entryMissReasons[reason]=(tally.entryMissReasons[reason]??0)+1;}
  try{const file=join(root,policy.layout.events,lane+".jsonl"),size=statSync(file).size,start=Math.max(0,size-policy.lookups.maximumFileBytes),fd=openSync(file,"r");let text:string;try{const bytes=Buffer.alloc(size-start),used=readSync(fd,bytes,0,bytes.length,start);text=bytes.subarray(0,used).toString("utf8");}finally{closeSync(fd);}const lines=text.split("\n");if(start)lines.shift();lines.pop();for(const line of lines)try{const event=JSON.parse(line),tally=byAttempt.get(event.attempt);if(tally&&event.lane===lane&&(wanted===undefined||event.crate===wanted)&&["hit","miss","bypass","failed","remote-hit","remote-miss"].includes(event.kind))tally.eventOutcomes[event.kind]=(tally.eventOutcomes[event.kind]??0)+1;if(tally&&event.lane===lane&&(event.kind==="bypass"||["remote-skip","publish-skip","incomplete"].includes(event.kind))&&(wanted===undefined||event.crate===wanted)){const counts=event.kind==="bypass"?tally.bypassReasons:tally.unsharedReasons;let reason=(event.kind==="bypass"?"":event.kind+": ")+(typeof event.reason==="string"?event.reason.split(/[:,]/u)[0]!.trim().slice(0,140):"unknown");if(!Object.hasOwn(counts,reason)&&Object.keys(counts).length>=32)reason="other";counts[reason]=(counts[reason]??0)+1;}}catch{}}catch{}
  return{...report,divergence,coverage:"incomplete",coverageNote:"Best-effort retained lookup and event logs may be rotated, truncated, or missing; counts are lower bounds. Churn groups by crate name, which may represent multiple packages.",attempts,...language==="en"||language==="de"?{lines:describeDivergenceV1(divergence,language)}:{}};
 }
 if(command==="forget"){const crate=value("--crate");if(!crate)throw Error("--crate <name> required");return forgetCrateEntriesV1(root,crate);}
 if(command==="fleet-upload"){const idle=rest.includes("--once")?0:undefined;return await drainUploadsV1(root,process.env,{...idle===undefined?{}:{idleMilliseconds:idle},...rest.includes("--takeover")?{takeover:true}:{}});}
 if(command==="plan"||command==="gc"){const lane=selectedLaneArgumentsV1(rest);if(lane!==undefined)return selectedLaneV1(root,lane,command==="gc");}
 const capacity=Number(value("--capacity")??0);if(!Number.isSafeInteger(capacity)||capacity<1)throw Error("--capacity <bytes> required");
 if(command==="plan")return planGcV1(measureGcV1(root,capacity,Date.now()));
 if(command==="gc"&&!rest.includes("--single-flight"))return collectGarbageV1(root,capacity);
 if(command==="fill"){const volume=measureVolumeV1(root,capacity);return{...fillRatesV1(readFillSamplesV1(root),Date.now()),freeBytes:volume.freeBytes,volumeBytes:volume.volumeBytes};}
 if(command==="gc"){
  const controller=new AbortController();for(const signal of["SIGINT","SIGTERM"] as const)process.once(signal,()=>controller.abort(new Error("cancelled")));
  return collectGarbageNativeV1(root,capacity,{signal:controller.signal,progress:(done,total)=>{process.stderr.write(JSON.stringify({progress:done,total})+"\n");}});
 }
 throw refuseCachingV1("invalid","cargo.unknown-unit-cache-command");
}

/** 🏁️ Runs the wrapper as a process: `--semio-unit-cache <command> …` is an operator command (its JSON result on standard output), anything else is one rustc command line Cargo hands to the wrapper. Resolves to the exit status; shared by the script entry and the native executable entry (`🏁️entry.ts`), whose `argv[1]` is no file the main-module test could match. */
export async function runUnitCacheMainV1(argv:readonly string[],environment:Environment,cwd:string):Promise<number>{
 try{
  if(argv[0]==="--semio-unit-cache"){console.log(JSON.stringify(await manageV1(argv.slice(1))));return 0;}
  return await wrapRustcV1(argv,environment,cwd);
 }catch(error){console.error(String((error as Error)?.message??error));return 1;}
}

export {UNFINISHED_EXIT_STATUS_V1};

if(isMainModuleV1(import.meta.url))exitWithStatusOfV1(()=>runUnitCacheMainV1(process.argv.slice(2),process.env,process.cwd()));
