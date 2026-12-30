import {FLEET_STORE_FULL_REASON_V1,fleetStoreRefusalV1} from "../../🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts";
import {createHostAvailableBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {LAND_SCRIPT_EXTENSIONS_V1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
import {landJsonReachV1,landMissingJsonFilesV1} from "../🧾️json-reach/🟦️.ts";
import {landRepeatedKeysV1} from "../🔑️repeated-keys/🟦️.ts";
import {landProvideWithheldV1,landSpawnWaitV1} from "../🪟️overlay/🟦️.ts";
import {debugProbeAlternativeV1,debugProbesOfV1,type DebugProbeHitV1} from "../../🚧️limits/🐞️probes/🟦️.ts";
import {limitsTextFitV1,limitsTextV1} from "../../🚧️limits/📖️texts/🟦️.ts";
import {existsSync,realpathSync} from "node:fs";
import {availableParallelism,loadavg} from "node:os";
import {basename,dirname,join,resolve} from "node:path";
import {typecheckNativeCompileV1} from "../../🔬️typecheck/🔷️native-program/🟦️.ts";
import {readTypecheckPolicyV1,resolveTypecheckPathsV1,renderTypecheckResultV1,runTypecheckV1,typecheckCacheDirectoryV1,typecheckImportersV1,type TypecheckPolicyV1} from "../../🔬️typecheck/🟦️.ts";
import {readTestFilePolicyV1,readTestFileTablesV1} from "../../🔬️test-file/🟦️.ts";
import {readTestFileBansV1,testFileBannedV1,TEST_FILE_BANNED_EXIT_V1} from "../../🔬️test-file/🚫️banned/🟦️.ts";
import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
import {testFileLooseFailureV1} from "../../🔬️test-file/🩻️failures/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {writeDiagnosticLineV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📤️output/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {missingPinnedToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🔎️missing/🟦️.ts";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {rustGraphV1,rustSelectionsV1,rustTouchedCratesV1} from "../../🦀️rust-change/🟦️.ts";
import {landCopyInputsV1,landMissingInputsV1} from "../📥️inputs/🟦️.ts";
import {writeLandCheckoutRecordV1} from "../🏷️checkout/🟦️.ts";
import {landTestSourceV1} from "../🎯️declared/🟦️.ts";
import {landTextV1,landUnverifiedKeyV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import {landLiveLawsV1} from "../🏝️live-laws/🟦️.ts";
import {LAND_CHEAP_GATES_V1,landGateEndsLandingV1,landTestOrderV1} from "./🔀️order/🟦️.ts";
import {landDanglingSplitV1,type LandDanglingV1} from "./🧵️dangling/🟦️.ts";
import {LAND_TOOLS_ROOT_V1,LAND_TOOLS_STORE_V1,landToolRunV1,landToolVerdictV1,landToolViewV1,type LandToolPortV1,type LandToolReportV1} from "./🧰️tool-check/🟦️.ts";
import {landAffectedLimitV1,landHubTestsV1,landTestPartsV1,landTestPlanV1,landWriteOmittedV1} from "../🧮️test-parts/🟦️.ts";
import {landWorkspaceCargoV1,landWorkspaceCheckV1,landWorkspacesV1,type LandWorkspacePortV1} from "./🦀️workspace/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../🛰️remote/🟦️.ts";
import {LAND_FLEET_CIRCUIT_REASON_V1,landFleetCircuitV1} from "../🛰️remote/🛑️circuit/🟦️.ts";
import type {LandRecheckScopeV1} from "../🔁️recheck/🟦️.ts";
import {landGrantWaitV1,type LandGrantRuleV1} from "../⏳️grant-wait/🟦️.ts";
import {landSuiteLawReasonsV1,type LandSuiteLawReasonV1} from "../⚖️suite-law/🟦️.ts";
import {landBaselineSplitV1,landBaselineUnsteadyListV1,landBaselineUnsteadyV1,type LandBaselineHostV1,type LandBaselinePortV1} from "../📒️baseline/🟦️.ts";
import {landTypecheckSplitV1,type LandTypecheckBaselinePortV1,type LandTypecheckRunV1} from "../📒️baseline/🔬️typecheck/🟦️.ts";
import {staleImplementationOfV1} from "../../🧷️format-stamps/🟨️.mjs";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { resolveLanguageV1 } from "../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";
import { CATALOG_LANGUAGES_V1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";

/** 🔑️ The text of each reason the suite laws are selected. */
const LAW_REASON_KEYS={table:"law.reason.table","test-added":"law.reason.test-added","test-removed":"law.reason.test-removed","test-changed":"law.reason.test-changed"} as const satisfies Record<LandSuiteLawReasonV1,LandTextKeyV1>;

/** 🚦️ The checks of a landing in the order they run. */
export type LandGateIdV1="lock-sync"|"debug-lines"|"dangling-imports"|"tool-check"|"limits"|"rust-workspace"|"typecheck"|"rust"|"suite-law"|"tests"|"bench";
/** 📍️ Where a gate ran: on a fleet worker (`detail` names it) or on this machine (`detail` names why no worker verified it, empty when none was asked). */
export type LandRanV1=Readonly<{kind:"fleet"|"local";detail:string}>;
/** ⚖️ The one typed verdict of a gate that ran: `passed`, `caused` (it failed because of the stage, or the stage cannot be verified as it is: too large), `live-red` (it passed, every red it saw fails on the live tree too) or `unverified` (an infrastructure `cause`, see `LandGateCauseV1`: never a refusal that needs a restage and never a pass). A skipped gate has none. */
export type LandGateVerdictV1="passed"|"caused"|"live-red"|"unverified";
/** 🩺️ Why a gate is unverified: its test files waited past the capacity bound (`capacity`), the baseline of the live tree did not complete (`baseline`), no fleet worker could verify it and the machine did not either (`fleet`), or the host budget or machinery ended the run (`host`). Every cause is an outcome of the infrastructure, never of the stage. */
export type LandGateCauseV1="capacity"|"baseline"|"fleet"|"host";
/** 🧾️ The verdict of one check. */
export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";verdict?:LandGateVerdictV1;cause?:LandGateCauseV1;seconds:number;detail:readonly string[];notVerified?:readonly string[];unjudged?:readonly string[];ran?:LandRanV1;reason?:"capacity"|"too-large"|"baseline";blame?:readonly string[];unsteady?:readonly string[];green?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>;
/** 🧺️ Affected tests a gate did not run, because the selection is above its limit (`omitted`) or no worker took them and this machine runs no more (`unplaced`): how many, and the file that lists them. */
export type LandOmittedV1=Readonly<{count:number;list:string}>;
/** 🧪️ The outcome of a test run: the lines to show and, per failing file, the names of its failing tests (empty when the file failed without naming one, then `detail` holds the tail of its output). `bound` marks a failure caused by the live workspace binding of the file. */
export type LandTestFailureV1=Readonly<{file:string;names:readonly string[];detail:string;bound?:boolean;timedOut?:readonly string[]}>;
/** 🙈️ A test file that was not verified: its declared needs are unmet on the machine that ran it (`missing` says which), so it neither passed nor failed. */
export type LandNotVerifiedV1=Readonly<{file:string;missing:string;fault?:boolean;banned?:boolean;unanswered?:boolean}>;
/** ⏱️ A test file that did not run because its wait for a capacity grant outlasted the declared bound (stopped by the gate, or reported not run by `repo test-file`); `holder` is the wait line it printed (who it was waiting behind). It is not a failure: no test ran. */
export type LandExpiredV1=Readonly<{file:string;holder:string}>;
export type LandTestOutcomeV1=Readonly<{passed:boolean;counts?:LandTestCountsV1;lines:readonly string[];failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[];expired?:readonly LandExpiredV1[];ran?:LandRanV1;unverified?:boolean;liveRed?:boolean;reason?:"capacity"|"too-large"|"baseline";tail?:string;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]}>;

/** 🔌️ The seams of the checks; tests replace them, the defaults run the real tools against the overlay. */
export type LandGatePortsV1=Readonly<{
 clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;
 typecheck?:(overlay:string,paths:readonly string[],language:LandLanguageV1,signal?:AbortSignal)=>Promise<Readonly<{passed:boolean;lines:readonly string[];blame?:readonly string[];unjudged?:readonly string[]}>>;
 rust?:(request:Readonly<{root:string;overlay:string;changeset:LandChangesetV1;language:LandLanguageV1;crates:readonly string[];notice:(line:string)=>void;environment?:NodeJS.ProcessEnv;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[];unverified?:boolean;blame?:readonly string[]}>>;
 tests?:(request:LandTestRequestV1)=>Promise<LandTestOutcomeV1>;
 /** 🧠️ The memory the host has available now, in megabytes; `undefined` when it cannot be read. */
 availableMegabytes?:()=>number|undefined;
 /** 🧰️ One tool check of the changeset. */
 tools?:LandToolPortV1;
 /** 🗂️ One `cargo metadata` of a touched workspace. */
 workspace?:LandWorkspacePortV1;
 bench?:(request:Readonly<{root:string;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
 remote?:LandRemotePortV1;
 remove?:(path:string)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;
 affected?:(request:Readonly<{overlay:string;paths:readonly string[];signal?:AbortSignal}>)=>Promise<readonly string[]>;
 baseline?:LandBaselinePortV1;
 host?:()=>LandBaselineHostV1;
 typecheckBaseline?:LandTypecheckBaselinePortV1;
 /** ⏩️ A judging run of a batch: the first red gate skips every gate after it, because the planner only needs to know that the run is red and which stage a gate names; the slow gates run again on the next, smaller list anyway. */
 failFast?:boolean;
 /** 🧺️ How many stages this run judges together (a batch): the affected limit counts per stage. */
 stages?:number;
 /** 🔂️ The test files this landing already ran once more; one set per landing, so no file is repeated twice. */
 repeated?:Set<string>;
 deferred?:string[];notice?:(line:string)=>void;now?:()=>number;signal?:AbortSignal;environment?:NodeJS.ProcessEnv;
}>;

const SKIPPED=new Set(["node_modules","dist","target",".cache","🤖️generated","🗑️generated"]);
const resolves=(directory:string,specifier:string):boolean=>landResolveSpecifierV1(directory,specifier)!==undefined;

/** 🔎️ Lists the relative imports of the given files (checkout-relative) that resolve to no existing file under the root. */
export function landDanglingImportsV1(root:string,files:readonly string[]):readonly Readonly<{file:string;specifier:string}>[]{
 const rows:{file:string;specifier:string}[]=[];
 for(const file of files){
  const path=resolve(root,file);
  if(!existsSync(path)||!LAND_SCRIPT_EXTENSIONS_V1.some(extension=>file.endsWith(extension))||file.endsWith(".d.ts"))continue;
  for(const specifier of landSpecifiersV1(landLiveTextV1(path)))if(!resolves(dirname(path),specifier))rows.push({file,specifier});
 }
 return Object.freeze(rows);
}

const isScript=(path:string,limits:LandPolicyV1):boolean=>limits.gates.scriptExtensions.some(extension=>path.endsWith(extension));
const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,"");

/** 📐️ The type-check policy of an overlay: the declared scan roots when the overlay holds them, else the cloned roots, so importers are found wherever the overlay was cloned. */
export function landTypecheckPolicyV1(overlay:string,limits:LandPolicyV1=readLandPolicyV1()):TypecheckPolicyV1{
 const base=readTypecheckPolicyV1();
 return base.scanRoots.some(scan=>existsSync(join(overlay,scan)))?base:{...base,scanRoots:[...limits.overlay.roots]};
}

/** 🧭️ The scripts a changeset puts under check: every written script plus the importers of every deleted one. */
export function landCheckedScriptsV1(overlay:string,changeset:LandChangesetV1,cacheDirectory:string,limits:LandPolicyV1=readLandPolicyV1()):readonly string[]{
 const written=changeset.entries.filter(entry=>entry.op==="write"&&isScript(entry.path,limits)).map(entry=>entry.path),removed=changeset.entries.filter(entry=>entry.op==="delete"&&isScript(entry.path,limits)).map(entry=>entry.path);
 const importers=removed.length?typecheckImportersV1(overlay,removed.map(keyOf),cacheDirectory,landTypecheckPolicyV1(overlay,limits)).filter(file=>existsSync(resolve(overlay,file))):[];
 return Object.freeze([...new Set([...written,...importers])].sort());
}

/** 🦀️ The crate names a changeset puts under check: the owners (`🦀️rust-change` ownership, so a module mounted into a crate from outside its manifest directory counts) of every Rust source, build script, manifest and `Cargo.lock` it touches, in the overlay and, for a crate the overlay does not hold, in the live tree `root`; a lock file selects the members whose resolved dependency set changed (the changed `[[package]]` entries of members and the members that use a changed package; the scope closure adds their dependents), a workspace manifest edit confined to `[workspace.dependencies]` the members that inherit a changed entry, any other workspace manifest edit every member of its workspace. Never empty for a changeset that touches Rust of a crate. */
export function landTouchedCratesV1(overlay:string,changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1(),root:string=overlay):readonly string[]{
 const paths=changeset.entries.map(entry=>entry.path).filter(path=>limits.gates.rustExtensions.some(extension=>path.endsWith(extension)));
 if(paths.length===0)return Object.freeze([]);
 const graph=rustGraphV1(overlay),selections=rustSelectionsV1(graph,paths,{before:root,after:overlay}),crates=new Set(rustTouchedCratesV1(graph,paths,undefined,selections)),lost=paths.filter(path=>!selections.has(path)&&rustTouchedCratesV1(graph,[path]).length===0);
 if(lost.length>0)for(const crate of rustTouchedCratesV1(rustGraphV1(root),lost))crates.add(crate);
 return Object.freeze([...crates].sort());
}

/** 🧪️ The declared tests of the touched members: a written test file itself (a source that imports a test API and that no suite table names a helper, see `landTestSourceV1`), the `🧪️tests/🟦️.ts` entry beside any other written path below a `🧪️tests` folder (a fixture, a helper), else the `🧪️tests/🟦️.ts` entry of the nearest member above every other touched path. The tests that import a written helper are selected by the affected tests gate. */
export function landDeclaredTestsV1(overlay:string,changeset:LandChangesetV1):readonly string[]{
 const tests=new Set<string>(),decoder=new TextDecoder();let rules:ReturnType<typeof readTestFilePolicyV1>|undefined,helpers:ReadonlySet<string>|undefined;
 const isTest=(path:string):boolean=>{
  rules??=readTestFilePolicyV1();
  if(helpers===undefined){
   const found=new Set<string>();
   try{const tables=readTestFileTablesV1(overlay,rules);for(const row of rules.tables)for(const helper of tables.get(row.id)?.helpers??[])found.add(row.root+"/"+helper);}catch{}
   helpers=found;
  }
  const bytes=changeset.bytes.get(path);
  let text:string;
  try{text=bytes===undefined?landLiveTextV1(join(overlay,path)):decoder.decode(bytes);}catch{return false;}
  return landTestSourceV1(path,text,helpers,rules);
 };
 for(const entry of changeset.entries){
  if(entry.op!=="write")continue;
  if(entry.path.includes("/🧪️tests/")){
   if(entry.path.endsWith(".ts")&&isTest(entry.path)){tests.add(entry.path);continue;}
   const entryTest=entry.path.slice(0,entry.path.indexOf("/🧪️tests/"))+"/🧪️tests/🟦️.ts";
   if(existsSync(join(overlay,entryTest)))tests.add(entryTest);
   continue;
  }
  for(let directory=dirname(entry.path);directory!=="."&&directory!=="";directory=dirname(directory)){
   const file=join(directory,"🧪️tests","🟦️.ts");
   if(existsSync(join(overlay,file))){tests.add(file.split("\\").join("/"));break;}
  }
 }
 return Object.freeze([...tests].sort());
}

/** 🎯️ The test files the changed paths of a changeset affect, selected through the import graph and the suite tables of the overlay (the same selection as `repo test-file --affected`): a leaf module selects its importing tests, a widely imported module the declared suite that owns it. */
export const landAffectedTestsV1:NonNullable<LandGatePortsV1["affected"]>=request=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1(),{ranked:true,...request.signal?{signal:request.signal}:{}}).then(selection=>selection.tests);

/** 🛑️ A compiler run that ended in an abort nobody on this machine asked for (the host, a worker or a budget cut it) says nothing about the change, so it is unverified and never caused: a `typecheck.compiler.failed` refusal whose reason names an abort, or a bare abort error, qualifies; the cancellation of the land itself and every other compiler failure do not. */
export const landCompilerAbortedV1=(error:unknown,cancelled:boolean):boolean=>{
 const row=error as {name?:unknown;code?:unknown;key?:unknown;values?:{reason?:unknown}}|null;
 if(cancelled||typeof row!=="object"||row===null)return false;
 if(row.name==="AbortError")return true;
 const reason=row.values?.reason;
 return row.code==="failed"&&row.key==="typecheck.compiler.failed"&&typeof reason==="string"&&/\babort(?:ed)?\b/iu.test(reason);
};

const typecheckRunV1=async(overlay:string,paths:readonly string[],language:LandLanguageV1,noImporters:boolean,signal?:AbortSignal):Promise<Readonly<{passed:boolean;lines:readonly string[];blame:readonly string[];unjudged?:readonly string[]}>>=>{
 const real=realpathSync(overlay),rules=landTypecheckPolicyV1(real),touched=resolveTypecheckPathsV1(real,real,paths,rules),result=await runTypecheckV1(real,touched,{paths,json:false,dryRun:false,noImporters,allErrors:false,declarations:false,language},language,{cacheDirectory:typecheckCacheDirectoryV1(real),compile:typecheckNativeCompileV1,signal},rules);
 return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,language).split("\n"),blame:[...result.diagnostics.filter(row=>row.checked).map(row=>row.file),...result.drift.map(row=>row.declaration)],...result.unjudged?{unjudged:result.unjudged}:{}};
};

/** ⚙️ The default type check: `repo typecheck` of the checked scripts and their importers in the overlay. */
export const landTypecheckV1:NonNullable<LandGatePortsV1["typecheck"]>=(overlay,paths,language,signal)=>typecheckRunV1(overlay,paths,language,false,signal);

/** 🪞️ The default live type check of the typecheck baseline: `repo typecheck` of the named files alone (no importers) on the live checkout, the same compiler run as the gate without the stage. */
export const landTypecheckLiveV1:LandTypecheckRunV1=request=>typecheckRunV1(request.root,request.files,request.language,true,request.signal);

/** 🐞️ The temporary debug probes a changeset writes under the checked roots (the markers, `dbg!` and print macros of library code, `debugger` statements, see the limits policy): every probe of every written file below an area root, read from `root` (the overlay) for the crate manifests. Scoped to the changeset, so a peer's in-flight line elsewhere never blocks a landing. */
export function landDebugLinesV1(changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1(),root?:string):readonly DebugProbeHitV1[]{
 const rows:DebugProbeHitV1[]=[],decoder=new TextDecoder(),cache=new Map<string,boolean>();
 for(const entry of changeset.entries){
  const bytes=changeset.bytes.get(entry.path);
  if(entry.op!=="write"||bytes===undefined||!limits.areas.some(rule=>entry.path.startsWith(rule.prefix+"/")))continue;
  rows.push(...debugProbesOfV1(entry.path,decoder.decode(bytes),{cache,...root===undefined?{}:{root}}));
 }
 return Object.freeze(rows);
}

/** ⚙️ The default latency check: `repo bench latency --strict` on the live checkout (the budgets measure the installed commands, not the overlay). */
export const landBenchV1:NonNullable<LandGatePortsV1["bench"]>=async request=>{
 const run=await landSpawnWaitV1(process.env.SEMIO_REPO_BINARY??"repo",[...readLandPolicyV1().gates.benchCommand],{cwd:request.root,signal:request.signal});
 return {passed:run.status===0,lines:run.output.split("\n").filter(line=>/breach|warn|over/iu.test(line)).slice(0,10)};
};

/** ⚙️ The default Rust check: the dependents scope of the changeset (`🦀️rust-change`) checked as `cargo check --tests` in groups on idle fleet workers with the changeset delta, in the overlay when no worker takes a group; a failing crate that fails the same way on the live tree is a pre-existing failure, not a regression. A refusal goes on the broken board (author, crate, failing dependents), a passing landing takes its own refusal off again. */
export const landRustV1:NonNullable<LandGatePortsV1["rust"]>=async request=>{
 const [{rustGateV1,rustBaselineV1},{rustPublishOutcomeV1}]=await Promise.all([import("../../🦀️rust-change/🚦️gate/🟦️.ts"),import("../../🦀️rust-change/🛡️guard/🟦️.ts")]);
 const environment=request.environment??process.env,skipped=await (await import("../../📜️change-journal/🟦️.ts")).journalSettleV1(request.root,environment);
 if(skipped!==undefined)request.notice(skipped[request.language]);
 const result=await rustGateV1({root:request.root,overlay:request.overlay,changeset:request.changeset,language:request.language},{notice:request.notice,environment,baseline:rustBaselineV1(),...request.signal?{signal:request.signal}:{}});
 if(!request.signal?.aborted)rustPublishOutcomeV1({root:request.root,environment,changeset:request.changeset,verdict:result.verdict,nowMs:Date.now()});
 return {passed:result.passed,lines:result.lines,unverified:result.unverified,blame:result.verdict.failures.flatMap(row=>row.preexisting===true||row.error.file===undefined?[]:[row.error.file]),...result.reason===undefined?{}:{reason:result.reason}};
};

/** 🧾️ The names of the failing tests in a runner output: every `(fail) <name>` line, timing removed, each name once, sorted; an error outside every test, such as a file that does not load, counts under a name of its own. */
export function landFailedTestNamesV1(output:string):readonly string[]{
 const loose=testFileLooseFailureV1(output);
 return Object.freeze([...new Set([...[...output.matchAll(/^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$/gmu)].map(match=>match[1]!.trim()).filter(name=>name!==""&&name!=="(unnamed)"),...loose===undefined?[]:[loose.name]])].sort());
}

/** 🔢️ How many cases of a run passed, failed and were skipped. */
export type LandTestCountsV1=Readonly<{passed:number;failed:number;skipped:number}>;
/** 🔢️ The counted cases of the rows of a result document, `undefined` when no row counts. */
export function landTestCountsV1(result:unknown):LandTestCountsV1|undefined{
 const rows=(result as {files?:readonly {pass?:number;fail?:number;skip?:number}[]}|undefined)?.files?.filter(row=>row.pass!==undefined)??[],sum=(key:"pass"|"fail"|"skip"):number=>rows.reduce((total,row)=>total+(row[key]??0),0);
 return rows.length?Object.freeze({passed:sum("pass"),failed:sum("fail"),skipped:sum("skip")}):undefined;
}
/** 🔢️ The sum of counts, `undefined` when none is known. */
export function landSumCountsV1(counts:readonly (LandTestCountsV1|undefined)[]):LandTestCountsV1|undefined{
 const known=counts.filter((row):row is LandTestCountsV1=>row!==undefined);
 return known.length?Object.freeze({passed:known.reduce((sum,row)=>sum+row.passed,0),failed:known.reduce((sum,row)=>sum+row.failed,0),skipped:known.reduce((sum,row)=>sum+row.skipped,0)}):undefined;
}
/** 🕳️ Whether counted cases show nothing: none passed and none failed, as when every test of the file is skipped on this machine. */
export const landNothingShownV1=(counts:LandTestCountsV1|undefined):boolean=>counts!==undefined&&counts.passed===0&&counts.failed===0;
/** 📍️ Whether the row of `answered` is about the asked file: the same path, or the feature of the case folder the asked adapter lies in, under which a run names every adapter of that case. */
export const landRowAnswersV1=(asked:string,answered:string):boolean=>answered===asked||answered.endsWith(".feature")&&dirname(answered)===dirname(asked)&&basename(dirname(dirname(asked)))==="🧪️tests";

/** 🧪️ The lines and typed failures of one `repo test-file --json` document: a file whose declared needs are unmet, or whose failing run says a pinned test tool is not provisioned on its host, is not verified (listed with what is missing, neither passed nor failed); a file that was not run for lack of capacity is expired (its wait line is the holder), also neither passed nor failed; a file whose test program ended without any test result (`notRun` `fault`) is not verified as well, and keeps its gate from reading as passed; every other file that did not pass names its failing tests, its status and the tail of its output.; with `asked`, every file no row answers is left not verified. */
export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1(),asked:readonly string[]=[]):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];notVerified:readonly LandNotVerifiedV1[];expired:readonly LandExpiredV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];
 for(const file of asked)if(!(result as {files:readonly {file:string}[]}).files.some(row=>landRowAnswersV1(file,row.file)))notVerified.push({file,missing:"no test ran for it / kein Test lief dafür",fault:true});
 for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[];notRun?:string}[]}).files)if(row.unverified!==undefined)notVerified.push({file:row.file,missing:row.error??""});
 else if(row.notRun==="capacity")expired.push({file:row.file,holder:row.error??""});
 else if(row.notRun==="banned"){lines.push(row.error??row.file);notVerified.push({file:row.file,missing:row.error??"",banned:true});}
 else if(row.notRun==="fault")notVerified.push({file:row.file,missing:row.error??"",fault:true});
 else if(row.status!=="passed"){
  const output=(row.error??"")+"\n"+(row.tail??""),detail=row.status+" "+output.split("\n").filter(Boolean).slice(-6).join(" | "),tool=missingPinnedToolV1(output);
  if(tool!==undefined){notVerified.push({file:row.file,missing:"tool "+tool});continue;}
  lines.push(row.file+": "+detail);
  failures.push({file:row.file,names:landFailedTestNamesV1(output),timedOut:landTimedOutTestNamesV1(output),detail,bound:limits.gates.workspaceBound.some(marker=>output.includes(marker))});
 }
 return {lines,failures,notVerified,expired};
}

/** ⏱️ The names of the failing tests of a runner output that failed by their per-test timeout: a `(fail) <name>` line followed by `this test timed out after <n>ms`, each name once, sorted. */
export function landTimedOutTestNamesV1(output:string):readonly string[]{
 const found=new Set<string>();let current:string|undefined;
 for(const line of output.split("\n")){
  const failed=/^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$/u.exec(line);
  if(failed!==null)current=failed[1]!.trim();
  else if(current!==undefined&&/^\s*\^ this test timed out after \d+ms/u.test(line)){found.add(current);current=undefined;}
 }
 return Object.freeze([...found].sort());
}

/** 🚫️ The typed failure of a test file whose run printed no result document: the command refused it before running (a file no rule of the test-file table gives a runner, a plan that does not validate) or crashed. Such a file is a red like any other, so the baseline can excuse it when the live tree is red the same way; its `detail` is `refused` (exit 2) or `failed` and the last six lines the command printed, so the summary always names why. */
export function landUnansweredRowsV1(file:string,exit:number,printed:readonly string[],limits:LandPolicyV1=readLandPolicyV1()):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];notVerified:readonly LandNotVerifiedV1[];expired:readonly LandExpiredV1[]}>{
 const output=printed.filter(Boolean).join("\n"),detail=(exit===2?"refused":"failed")+" "+output.split("\n").slice(-6).join(" | ");
 return {lines:[file+": "+detail],failures:[{file,names:[],detail,bound:limits.gates.workspaceBound.some(marker=>output.includes(marker))}],notVerified:[],expired:[]};
}

/** 👂️ Watches the lines written to stderr for a wait on a capacity grant: `waiting()` is the first wait line since the last admission (and when it was seen), or undefined while nothing waits; `latest()` the newest wait line that says something new (one that only repeats the line before does not count), `closed()` the milliseconds of the waits that ended with an admission. */
export function landTapWaitsV1(rule:LandGrantRuleV1,now:()=>number=Date.now):Readonly<{waiting:()=>Readonly<{since:number;line:string}>|undefined;latest:()=>string;closed:()=>number;release:()=>void}>{
 const original=process.stderr.write.bind(process.stderr);let held:{since:number;line:string}|undefined,newest="",closed=0;
 process.stderr.write=((chunk:string|Uint8Array,...rest:unknown[])=>{
  for(const line of String(chunk).split("\n")){
   if(rule.admitted.some(marker=>line.includes(marker))){if(held!==undefined)closed+=Math.max(0,now()-held.since);held=undefined;newest="";}
   else if(rule.waiting.some(marker=>line.includes(marker))){held={since:held?.since??now(),line:held?.line??line.trim()};if(!rule.repeated.some(marker=>line.includes(marker)))newest=line.trim();}
  }
  return (original as (...values:unknown[])=>boolean)(chunk,...rest);
 }) as typeof process.stderr.write;
 return {waiting:()=>held,latest:()=>newest||held?.line||"",closed:()=>closed,release:()=>{process.stderr.write=original;}};
}

/** 🔌️ The seams of the default test run; tests replace the command, the clock and the capacity rule. */
export type LandTestSeamsV1=Readonly<{run?:typeof import("../../🔬️test-file/⌨️command/🟦️.ts").runTestFileCliV1;grantWait?:Partial<LandGrantRuleV1>;now?:()=>number}>;

/** 🧪️ What a test run of the gates is asked: the files in the overlay, the progress notice and its language, and `offload`, which asks the fleet to run one file (a verdict ends the local wait of that file). */
export type LandTestRequestV1=Readonly<{overlay:string;files:readonly string[];state?:string;machineRoot?:string;signal?:AbortSignal;language?:LandLanguageV1;notice?:(line:string)=>void;offload?:(file:string,signal:AbortSignal)=>Promise<LandRemoteOutcomeV1|undefined>}>;

const hostAvailableBytes=createHostAvailableBytesV1();
const landAvailableMegabytesV1=():number|undefined=>{const bytes=hostAvailableBytes();return bytes===undefined?undefined:bytes/1048576;};

/** 🧠️ Runs the gates beside each other as far as the memory allows: a gate starts when none runs, or when its declared memory fits both what the host had available when the first one started (less the reserve, beside the declared memory of the running ones) and what it has available now; else it waits for a running gate to end, so a host short of memory runs them one after another. A gate with nothing to do needs none. It returns, or throws the first fault, only after every started gate ended. */
async function landSideBySideV1(gates:readonly Readonly<{id:LandGateIdV1;busy:()=>boolean;run:()=>Promise<void>}>[],rules:LandPolicyV1["gates"]["sideBySide"],available:()=>number|undefined,waits:(gate:LandGateIdV1,available:number|undefined,needed:number)=>void):Promise<void>{
 const pending=[...gates],running=new Set<Promise<void>>(),said=new Set<LandGateIdV1>(),budget=(available()??0)-rules.reserveMegabytes,faults:unknown[]=[];
 let used=0;
 const need=(gate:(typeof gates)[number]):number=>gate.busy()?(rules.megabytes as Readonly<Record<string,number>>)[gate.id]!:0;
 const fits=(gate:(typeof gates)[number]):boolean=>{const own=need(gate);if(own===0)return true;const now=available();return now!==undefined&&used+own<=budget&&own<=now-rules.reserveMegabytes;};
 while(pending.length>0){
  const at=running.size===0?0:pending.findIndex(fits);
  if(at<0){
   const first=pending[0]!;if(!said.has(first.id)){said.add(first.id);waits(first.id,available(),need(first)+used+rules.reserveMegabytes);}
   await Promise.race(running);continue;
  }
  const gate=pending.splice(at,1)[0]!,own=need(gate);used+=own;
  const started:Promise<void>=gate.run().catch((error:unknown)=>{faults.push(error);}).finally(()=>{used-=own;running.delete(started);});
  running.add(started);
 }
 await Promise.all(running);
 if(faults.length>0)throw faults[0];
}

const environmentHolds=new Map<string,{count:number;before:string|undefined}>();
/** 🧷️ Sets one variable of this process for as long as at least one holder keeps it: gates that run side by side share it, and the value of before returns when the last one lets go. */
function holdEnvironmentV1(name:string,value:string):()=>void{
 const held=environmentHolds.get(name)??{count:0,before:process.env[name]};
 held.count++;environmentHolds.set(name,held);process.env[name]=value;
 return ()=>{
  if(--held.count>0)return;
  environmentHolds.delete(name);
  if(held.before===undefined)delete process.env[name];else process.env[name]=held.before;
 };
}

/** 🚫️ Whether the list bans one of the files on a fleet worker: then the gate does not offer them to one. With no usable list nothing is held back here, because the worker itself then starts nothing. */
/** 🚫️ Whether the ban list keeps one of the files off every worker. */
export const landBannedOnWorkerV1=(liveRoot:string,root:string,files:readonly string[],language:LandLanguageV1):boolean=>{const bans=readTestFileBansV1(liveRoot);return !bans.unusable&&testFileBannedV1({root,liveRoot,files,place:"worker",environment:{},language},bans).refused.size>0;};

/** ⚙️ The default test run: `repo test-file --json` per file, in the overlay, with the checkout-test offload switched off (a worker would run the live copy of the files, not the overlay). The files queue for capacity as one caller: the gate takes its place in the line when its first file asks and every later file asks from that same place (`capacityQueuedSinceMs`), so newer arrivals never overtake a landing that is half through its files, and they wait together for at most `gates.grantWait.deadlineMilliseconds` of waiting (the time a file runs never counts, a running file is bounded by the runner only). While a file waits the gate says every `progressMilliseconds` where it stands (position and holders as the capacity gate prints them); a file that waited past `offloadAfterMilliseconds` is offered to the fleet (`offload`) and a verdict ends its local wait. Files that find the deadline spent are reported expired with the last wait named, so nothing ran and nothing failed; a file whose declared needs this machine cannot meet is reported as not verified with the missing needs, and neither passes silently nor refuses the landing.
 * @see ../⏳️grant-wait/🟦️.ts */
export async function landTestFilesV1(request:LandTestRequestV1,seams:LandTestSeamsV1={}):Promise<LandTestOutcomeV1>{
 const run=seams.run??(await import("../../🔬️test-file/⌨️command/🟦️.ts")).runTestFileCliV1,policy=readLandPolicyV1(),real=realpathSync(request.overlay),rule={...policy.gates.grantWait,...seams.grantWait},now=seams.now??Date.now,language=request.language??resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,say=request.notice??(()=>{});
 const name=MACHINE_STATE_PROTOCOL_V1.environment,queuedSinceMs=now(),release=request.state===undefined?()=>{}:holdEnvironmentV1(name,request.state);
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];let red=false,finished=0,last="",counts:LandTestCountsV1|undefined;
 try{
  for(const [at,file] of request.files.entries()){
   if(request.signal?.aborted){red=true;break;}
   const before=landGrantWaitV1(rule,{finishedMs:finished,nowMs:now(),offloaded:false});
   if(before.expired){expired.push({file,holder:last});continue;}
   let code:number|"expired"|"offloaded"|"cancelled"=0;const out:string[]=[],printed:string[]=[],tap=landTapWaitsV1(rule,now),own=new AbortController();let handle:ReturnType<typeof setInterval>|undefined,offered=false,lapsed=false,progressed:number|undefined,verdict:Extract<LandRemoteOutcomeV1,{kind:"verdict"}>|undefined;
   const spent=():number=>tap.closed()+(tap.waiting()===undefined?0:Math.max(0,now()-tap.waiting()!.since));
   if(request.machineRoot!==undefined)landProvideWithheldV1(request.machineRoot,real,[file]);
   try{
    const stopped=new Promise<"expired"|"offloaded"|"cancelled">(accept=>{const cancel=():void=>{own.abort();accept("cancelled");};request.signal?.addEventListener("abort",cancel,{once:true});if(request.signal?.aborted)cancel();handle=setInterval(()=>{
     const held=tap.waiting();
     if(held===undefined)return;
     const state=landGrantWaitV1(rule,{finishedMs:finished+tap.closed(),waitingSinceMs:held.since,nowMs:now(),offloaded:offered,...progressed===undefined?{}:{progressedAtMs:progressed}});
     last=tap.latest();
     if(state.expired){lapsed=true;own.abort();accept("expired");return;}
     if(state.offload&&request.offload!==undefined&&!landBannedOnWorkerV1(request.machineRoot??real,real,[file],language)){offered=true;void request.offload(file,own.signal).then(outcome=>{if(outcome?.kind==="verdict"){verdict=outcome;own.abort();accept("offloaded");}},()=>{});}
     if(state.progress){progressed=now();say(rule.deadlineMilliseconds===undefined?landTextV1(language,"tests.queue-waiting-open",{file,index:at+1,total:request.files.length,waited:Math.round((now()-held.since)/1000),line:last||"-"}):landTextV1(language,"tests.queue-waiting",{file,index:at+1,total:request.files.length,waited:Math.round((now()-held.since)/1000),remaining:Math.round(state.remainingMs/1000),deadline:Math.round(rule.deadlineMilliseconds/1000),line:last||"-"}));}
    },Math.max(5,Math.min(1000,Math.floor(Math.min(rule.progressMilliseconds,rule.deadlineMilliseconds??rule.progressMilliseconds)/4))));});
    code=await Promise.race([run(real,["--json","--",file],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real,ban:{overlay:true,...request.machineRoot===undefined?{}:{liveRoot:request.machineRoot}},notice:line=>{printed.push(line);writeDiagnosticLineV1(line);},run:{...request.machineRoot===undefined?{}:{toolRoot:request.machineRoot},capacityWaitMs:Number.isFinite(before.remainingMs)?before.remainingMs:null,capacityQueuedSinceMs:queuedSinceMs,capacitySignal:own.signal}}),stopped]);
    finished+=spent();
    if(request.signal?.aborted){red=true;break;}
    if(verdict!==undefined){
     const done=verdict as Extract<LandRemoteOutcomeV1,{kind:"verdict"}>;
     lines.push(landTextV1(language,"tests.offloaded",{file,waited:Math.round(spent()/1000),worker:done.worker}),...done.lines);failures.push(...done.failures??[]);notVerified.push(...done.notVerified??[]);expired.push(...done.expired??[]);counts=landSumCountsV1([counts,done.counts]);
     if(!done.passed&&(done.failures?.length??0)+(done.expired?.length??0)+(done.notVerified?.length??0)===0)red=true;
     continue;
    }
    if(lapsed||code==="expired"){expired.push({file,holder:tap.latest()||last});continue;}
    if(code!==0&&code!==3&&code!==TEST_FILE_BANNED_EXIT_V1)red=true;
   }finally{clearInterval(handle);tap.release();if(offered)own.abort();}
   let rows:ReturnType<typeof landTestRowsV1>;
   try{const document=JSON.parse(out.join("\n")) as unknown;rows=landTestRowsV1(document,policy,[file]);counts=landSumCountsV1([counts,landTestCountsV1(document)]);}catch{rows=typeof code==="number"&&code!==0&&code!==3&&code!==TEST_FILE_BANNED_EXIT_V1?landUnansweredRowsV1(file,code,[...printed,...out],policy):{lines:[],failures:[],notVerified:[{file,missing:landTextV1(language,"tests.no-result",{exit:String(code),lines:[...printed,...out].filter(Boolean).slice(-6).join(" | ")}),fault:true,unanswered:true}],expired:[]};}
   lines.push(...rows.lines);failures.push(...rows.failures);notVerified.push(...rows.notVerified);expired.push(...rows.expired);
  }
 }finally{release();}
 return {passed:!red&&failures.length===0&&expired.length===0&&!notVerified.some(row=>row.fault),lines,failures,notVerified,expired,...counts===undefined?{}:{counts}};
}

/** ⚙️ The default test run of the gates: the files one by one, each inside its bound (see `landTestFilesV1`). */
export const landTestsV1:NonNullable<LandGatePortsV1["tests"]>=request=>landTestFilesV1(request);

/** 🗒️ Explains incomplete test results for both staged runs and landing gates. */
export function landIncompleteTestLinesV1(language:LandLanguageV1,missing:readonly LandNotVerifiedV1[],deferred:readonly string[],expired:readonly LandExpiredV1[],deadlineMilliseconds?:number):string[]{
 return [
  ...missing.map(row=>landTextV1(language,row.unanswered?"tests.unanswered":"tests.not-verified",{file:row.file,missing:row.missing})),
  ...deferred.map(file=>landTextV1(language,"tests.deferred-live",{file})),
  ...expired.map(row=>deadlineMilliseconds===undefined?landTextV1(language,"tests.expired-open",{file:row.file,holder:row.holder||"-"}):landTextV1(language,"tests.expired",{file:row.file,seconds:Math.round(deadlineMilliseconds/1000),holder:row.holder||"-"}))
 ];
}

/** 🚦️ Runs the checks of a landing against the overlay and returns one verdict per check; a check with nothing to look at is skipped, never passed. The cheap checks all run first and to their end; a failed one ends the landing. A slow check with a certain failure (see `landGateEndsLandingV1`) ends it too: no other slow check starts, the running ones are cancelled, and every one of them is `skipped` with the reason, never `passed`. A check that fails because a module of the running implementation was half edited by a peer while this process held an older image of it (`Export named … not found`, a vanished or moved module) is not a verdict on the stage: it is thrown, so the front door starts the landing again with a new snapshot. */
export async function landRunGatesV1(input:Readonly<{root:string;overlay:string;cacheDirectory:string;changeset:LandChangesetV1;language:LandLanguageV1;bench:boolean;scope?:LandRecheckScopeV1}>,ports:LandGatePortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<readonly LandGateRowV1[]>{
 const now=ports.now??Date.now,notice=ports.notice??(()=>{}),rows:LandGateRowV1[]=[],language=input.language,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),cut=(lines:readonly string[])=>lines.slice(0,20).map(line=>line.slice(0,limits.limits.diagnosticCharacters));
 let judging:Promise<unknown>=Promise.resolve();
 const inTurn=<Value>(work:()=>Promise<Value>):Promise<Value>=>{const next=judging.then(work);judging=next.catch(()=>{});return next;};
 const repeated=ports.repeated??new Set<string>();
 const halt=new AbortController(),gateSignal=ports.signal===undefined?halt.signal:AbortSignal.any([ports.signal,halt.signal]),ending:LandGateIdV1[]=[],unrun:LandGateIdV1[]=[];
 const halted=(error:unknown):undefined=>{if(halt.signal.aborted&&!ports.signal?.aborted)return undefined;throw error;};
 const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean;open:readonly string[]}>>=>{
  const judged=await judgeOnce(outcome,repeats),steady=new Set(judged.unsteady??[]);
  return {...judged,open:[...(outcome.failures??[]).map(row=>row.file).filter(file=>!steady.has(file)),...(outcome.notVerified??[]).map(row=>row.file),...(outcome.expired??[]).map(row=>row.file)]};
 };
 const judgeOnce=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
  const laws=ports.deferred===undefined?[]:landLiveLawsV1((outcome.notVerified??[]).filter(row=>!row.fault).map(row=>row.file),readTestFilePolicyV1()).filter(file=>existsSync(join(input.root,file)));
  for(const file of laws)ports.deferred!.push(file);
  const waiting=(fresh:readonly unknown[],open:readonly unknown[]):Readonly<{unverified?:true;reason?:"capacity"|"too-large"|"baseline"}>=>fresh.length>0?{}:expired.length>0?{unverified:true,reason:"capacity"}:open.length>0?{unverified:true,reason:"baseline"}:notVerified.some(row=>row.fault)?{unverified:true}:{};
  const notVerified=(outcome.notVerified??[]).filter(row=>!laws.includes(row.file)),expired=outcome.expired??[],shown=landIncompleteTestLinesV1(language,notVerified,laws,expired);
  if(halt.signal.aborted||outcome.passed||outcome.failures===undefined)return {...outcome,notVerified,lines:[...shown,...outcome.lines]};
  if(outcome.failures.length===0&&notVerified.length===0&&expired.length===0)return {...outcome,notVerified,lines:[...shown,...outcome.lines.length?outcome.lines:[text("tests.unexplained")]]};
  const bound=outcome.failures.filter(row=>row.bound===true&&existsSync(join(input.root,row.file))&&ports.deferred!==undefined),red=outcome.failures.filter(row=>!bound.includes(row));
  for(const row of bound)ports.deferred!.push(row.file);
  const split=ports.baseline===undefined||red.length===0?undefined:await landBaselineSplitV1({failures:red,fresh:limits.gates.suiteLaw.tests,port:ports.baseline,language,notice,stage:input.changeset.stage.id,repeated,history:file=>landBaselineUnsteadyListV1(input.root,now()).find(row=>row.file===file)?.times.length??0,record:rows=>{if(halt.signal.aborted)return;try{landBaselineUnsteadyV1(input.root,rows,now());}catch(error){notice(String((error as Error).message??error));}},...repeats?{retry:async(files:readonly string[])=>{if(gateSignal.aborted)return new Map();const again=await (ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:gateSignal,language,notice}),unrun=new Set([...again.notVerified??[],...again.expired??[]].map(row=>row.file)),answered=again.passed||(again.failures?.length??0)>0;return new Map(files.flatMap(file=>{const failed=again.failures?.find(row=>row.file===file);return unrun.has(file)||failed===undefined&&!answered?[]:[[file,{passed:failed===undefined,names:failed?.names??[],detail:failed?.detail??""}] as const];}));}}:{},host:ports.host??(()=>({load:loadavg()[0]??0,cpus:availableParallelism()})),signal:gateSignal}).catch(halted),fresh=split?.refused??red,open=split?.unverified??[],excused=(split?.preexisting.length??0)+(split?.unsteady.length??0);
  for(const line of split?.warnings??[])notice(line);
  const named=(row:LandTestFailureV1)=>{const why=split?.suffix.get(row.file)??"",missing=landMissingInputsV1(row.detail,input.overlay,input.root),hint=missing.length?" "+text("tests.missing-input",{paths:missing.join(", ")}):"";return (row.names.length?text("tests.failed",{file:row.file,count:row.names.length,names:row.names.join("; ")})+why:text("tests.crashed",{file:row.file,detail:(why.trim()+" "+row.detail).trim()}))+hint;};
  return {passed:fresh.length===0&&open.length===0&&expired.length===0&&bound.length+excused>0,liveRed:excused>0,lines:[...fresh.map(named),...open.map(named),...shown,...bound.map(row=>text("tests.deferred",{file:row.file})),...split?.warnings??[]],failures:fresh,blame:fresh.map(row=>row.file),notVerified,expired,...waiting(fresh,open),...outcome.ran?{ran:outcome.ran}:{},...outcome.seconds===undefined?{}:{seconds:outcome.seconds},...split?.unsteady.length?{unsteady:split.unsteady}:{}};
 };
 const judgeTypecheck=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
  if(halt.signal.aborted||outcome.passed||outcome.unverified===true||ports.typecheckBaseline===undefined)return outcome;
  const split=await landTypecheckSplitV1({lines:outcome.tail===undefined?outcome.lines:outcome.tail.split("\n"),root:input.root,overlay:input.overlay,port:ports.typecheckBaseline,language,notice,signal:gateSignal}).catch(halted);
  if(split===undefined)return {...outcome,blame:[]};
  for(const line of split.lines)notice(line);
  return {...outcome,blame:split.refused,passed:split.passed,lines:split.lines,liveRed:split.preexisting.length>0,...split.outcome==="unverified"?{unverified:true,reason:"baseline" as const}:{}};
 };
 const unverified=(error:unknown):boolean=>(error as {code?:string})?.code==="timeout"||landCompilerAbortedV1(error,ports.signal?.aborted===true);
 const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;green?:readonly string[];lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]}>,key:string=id):Promise<void>=>{
  if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
  if(skip!==undefined){rows.push({id,status:"skipped",seconds:0,detail:[text(skip)]});notice(text("gate.skipped",{gate:id,reason:text(skip)}));return;}
  if(ports.failFast===true&&!LAND_CHEAP_GATES_V1.includes(id)&&!halt.signal.aborted&&rows.some(row=>row.status==="failed")){rows.push({id,status:"skipped",seconds:0,detail:[text("skip.earlier-red")]});notice(text("gate.skipped",{gate:id,reason:text("skip.earlier-red")}));return;}
  const before=input.scope?.previous.find(row=>row.id===id);
  if(input.scope!==undefined&&before!==undefined&&!input.scope.stale.has(key)){rows.push({...before,detail:[text("recheck.kept"),...before.detail.slice(0,19)]});notice(text("gate.skipped",{gate:id,reason:text("recheck.kept")}));return;}
  const notRun=(key:"skip.not-run"|"skip.cancelled",seconds:number,found:readonly string[]):void=>{
   const reason=text(key,{gates:ending.join(", ")});unrun.push(id);rows.push({id,status:"skipped",seconds,detail:[reason,...cut(found).slice(0,19)]});
   notice(text("gate.skipped",{gate:id,reason}));for(const line of cut(found))notice("  "+line);
  };
  if(halt.signal.aborted){notRun("skip.not-run",0,[]);return;}
  notice(text("progress.gate",{gate:id}));
  const begin=now();let thrown=false,outcome:{passed:boolean;green?:readonly string[];lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]};
  try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");if(staleImplementationOfV1(error)!==undefined)throw error;thrown=true;outcome={passed:false,lines:[String((error as Error).message??error)]};}
  const seconds=Math.max(Math.round((now()-begin)/10)/100,outcome.seconds??0),files=outcome.notVerified?.map(row=>row.file)??[];
  if(halt.signal.aborted&&!ports.signal?.aborted&&!LAND_CHEAP_GATES_V1.includes(id)){notRun("skip.cancelled",seconds,thrown?[]:outcome.lines);return;}
  if(outcome.skipped){rows.push({id,status:"skipped",seconds,detail:cut(outcome.lines)});notice(text("gate.skipped",{gate:id,reason:outcome.lines[0]??""}));return;}
  const open=outcome.unverified===true&&outcome.reason!=="too-large",cause:LandGateCauseV1=outcome.reason==="capacity"?"capacity":outcome.reason==="baseline"?"baseline":outcome.ran?.kind==="local"&&(outcome.ran.detail==="infrastructure"||outcome.ran.detail===FLEET_STORE_FULL_REASON_V1||outcome.ran.detail===LAND_FLEET_CIRCUIT_REASON_V1)?"fleet":"host";
  const green=[...outcome.green??[],...id==="tests"&&input.scope!==undefined?(before?.green??[]).filter(file=>!input.scope!.stale.has("test:"+file)):[]];
  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",verdict:open?"unverified":outcome.unverified||!outcome.passed?"caused":outcome.liveRed===true?"live-red":"passed",...open?{cause}:{},seconds,...outcome.unjudged?.length?{unjudged:outcome.unjudged}:{},detail:[...cut(outcome.lines),...outcome.kept??[]],...files.length?{notVerified:files}:{},...outcome.unsteady?.length?{unsteady:outcome.unsteady}:{},...green.length?{green:[...new Set(green)].sort()}:{},...outcome.ran?{ran:outcome.ran}:{},...outcome.omitted?{omitted:outcome.omitted}:{},...outcome.unplaced?{unplaced:outcome.unplaced}:{},...outcome.unverified&&outcome.reason!==undefined?{reason:outcome.reason}:{},...!outcome.unverified&&!outcome.passed&&outcome.blame?.length?{blame:[...new Set(outcome.blame)].sort()}:{}});
  const row=rows[rows.length-1]!;
  if(ports.failFast===true&&row.status==="failed")stop.abort();
  notice(outcome.unverified?text(landUnverifiedKeyV1(id,outcome.reason),{gate:id,seconds,running:outcome.lines[0]??""}):text(outcome.passed?"gate.passed":"gate.failed",{gate:id,seconds}));
  if(id!=="bench"&&landGateEndsLandingV1(row,thrown)){ending.push(id);if(!LAND_CHEAP_GATES_V1.includes(id))halt.abort();}
 };
 const circuit=landFleetCircuitV1(limits.gates.fleetCircuit),stop=new AbortController(),refusedGates=new Set<LandGateIdV1>(),refusedFiles=new Set<string>(),busy=limits.gates.remote.capacityReasons;
 const fleet=(gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>,signal:AbortSignal|undefined=ports.signal):Promise<LandRemoteOutcomeV1|undefined>=>{
  if(gate.kind==="tests"&&landBannedOnWorkerV1(input.root,input.overlay,gate.paths,language))return Promise.resolve(undefined);
  if(ports.remote===undefined)return Promise.resolve(undefined);
  if(circuit.open())return Promise.resolve({kind:"unavailable",reason:LAND_FLEET_CIRCUIT_REASON_V1,detail:text("remote.circuit",{count:circuit.streak()})});
  notice(text("remote.progress",{gate:gate.kind,files:gate.paths.length}));
  return ports.remote({gate,changeset:input.changeset,language,notice,signal:AbortSignal.any([...signal===undefined?[]:[signal],stop.signal,halt.signal])}).catch((error:unknown):LandRemoteOutcomeV1=>({kind:"unavailable",reason:"fault",detail:String((error as Error)?.message??error)})).then(answer=>{if(halt.signal.aborted||signal?.aborted)return answer;circuit.record(answer);if(circuit.open()&&!stop.signal.aborted){notice(text("remote.circuit",{count:circuit.streak()}));stop.abort();}return answer;});
 };
 const offloadOf=(id:LandGateIdV1):LandTestRequestV1["offload"]=>ports.remote===undefined?undefined:(file,signal)=>refusedGates.has(id)||refusedFiles.has(file)?Promise.resolve(undefined):fleet({kind:"tests",paths:[file]},ports.signal===undefined?signal:AbortSignal.any([ports.signal,signal]));
 const viaFleet=async(id:LandGateIdV1,gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>,pending:Promise<LandRemoteOutcomeV1|undefined>,local:(paths:readonly string[])=>Promise<LandTestOutcomeV1>):Promise<LandTestOutcomeV1>=>{
  const verdict=(row:Exclude<LandRemoteOutcomeV1,{kind:"unavailable"}>):LandTestOutcomeV1=>({passed:row.passed,seconds:row.seconds,ran:{kind:"fleet",detail:row.worker},...row.tail===undefined?{}:{tail:row.tail},lines:[text("gate.remote",{gate:id,worker:row.worker,seconds:row.seconds}),...row.lines],...row.failures?{failures:row.failures}:{},...row.notVerified?.length?{notVerified:row.notVerified}:{},...row.expired?.length?{expired:row.expired}:{}});
  const completed=async(part:Extract<LandRemoteOutcomeV1,{kind:"partial"}>):Promise<LandTestOutcomeV1>=>{
   const there=verdict(part),files=part.open.map(row=>row.file),ran:LandRanV1={kind:"fleet",detail:text("remote.ran-mixed",{workers:part.worker,count:files.length})};
   for(const row of part.open)if(!busy.includes(row.reason))refusedFiles.add(row.file);
   notice(text("remote.partial",{gate:id,remote:gate.paths.length-files.length,here:files.length}));
   let here:LandTestOutcomeV1;
   try{here=await local(files);}catch(error){
    if(!unverified(error)||halt.signal.aborted)throw error;
    notice(text("remote.retry",{gate:id}));
    const again=await fleet({kind:"tests",paths:files}),message=String((error as Error).message??error);
    here=again?.kind==="verdict"?verdict(again):{passed:false,lines:[message],failures:[],expired:files.map(file=>({file,holder:message}))};
   }
   const unexplained=!here.passed&&!here.failures?.length&&!here.expired?.length&&!here.notVerified?.length;
   return {passed:there.passed&&here.passed,seconds:part.seconds,ran,lines:[...there.lines,...here.lines],failures:[...there.failures??[],...here.failures??[],...unexplained?files.map(file=>({file,names:[],detail:here.lines.slice(-6).join(" | ")})):[]],notVerified:[...there.notVerified??[],...here.notVerified??[]],expired:[...there.expired??[],...here.expired??[]]};
  };
  let first=await pending;
  if(first?.kind==="verdict")return verdict(first);
  if(halt.signal.aborted)return {passed:false,lines:[]};
  if(first?.kind==="partial")return completed(first);
  const full=first!==undefined&&first.reason==="infrastructure"&&fleetStoreRefusalV1(first.detail),reason=full?FLEET_STORE_FULL_REASON_V1:first?.reason??"";
  if(first!==undefined){if(!busy.includes(first.reason))refusedGates.add(id);notice(full?text("remote.store-full",{gate:id}):text("remote.local",{gate:id,reason:first.reason+": "+first.detail}));}
  const ran:LandRanV1={kind:"local",detail:reason};
  try{return {...await local(gate.paths),ran};}catch(error){
   if(!unverified(error)||halt.signal.aborted)throw error;
   if(first!==undefined){notice(text("remote.retry",{gate:id}));first=await fleet(gate);if(first?.kind==="verdict")return verdict(first);}
   return {passed:false,unverified:true,ran,lines:[gate.kind+": "+gate.paths.slice(0,3).join(", ")+(gate.paths.length>3?" +"+(gate.paths.length-3):""),String((error as Error).message??error)]};
  }
 };
 const state=machinePathV1(realpathSync(input.root),".cache"),scripts=landCheckedScriptsV1(input.overlay,input.changeset,input.cacheDirectory,limits),lawReasons=landSuiteLawReasonsV1(input.changeset.entries,limits.gates.suiteLaw),law=lawReasons.length>0;
 const limitPaths=input.changeset.entries.filter(entry=>entry.op==="write").map(entry=>entry.path),limitRemoved=input.changeset.entries.filter(entry=>entry.op==="delete"&&entry.path.endsWith(".rs")).map(entry=>entry.path);
 const declared=landDeclaredTestsV1(input.overlay,input.changeset);
 let affected:readonly string[]=[],unselected:string|undefined;
 if(limits.gates.affected)try{
  affected=(await (ports.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path),...ports.signal?{signal:ports.signal}:{}})).filter(file=>!declared.includes(file));
  if(affected.length)notice(text("tests.affected",{count:affected.length}));
 }catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");unselected=text("tests.affected-refused",{reason:String((error as Error).message??error).split("\n",1)[0]!.slice(0,limits.limits.diagnosticCharacters)});notice(unselected);}
 const plan=landTestPlanV1(declared,affected,landAffectedLimitV1()*(ports.stages??1),limits.gates.maximumTests),chosen=plan.run,wanted=(key:string,file?:string):boolean=>input.scope===undefined||input.scope.stale.has(file===undefined?key:"test:"+file);
 const debugRoots=input.changeset.entries.some(entry=>entry.op==="write"&&limits.areas.some(rule=>entry.path.startsWith(rule.prefix+"/")));
 const members=input.changeset.entries.map(entry=>entry.path),tooled=ports.tools!==undefined||existsSync(join(input.root,LAND_TOOLS_ROOT_V1));
 const stored=tooled&&existsSync(join(input.root,LAND_TOOLS_STORE_V1));
 const asked=stored&&!ports.signal?.aborted&&(input.scope===undefined||input.scope.stale.has("bench")||!input.scope.previous.some(row=>row.id==="tool-check"));
 const toolBegin=now(),pendingTools=asked?(async()=>(ports.tools??landToolRunV1)({root:input.root,language,members,view:landToolViewV1(input.root,input.overlay,input.changeset),...ports.signal?{signal:ports.signal}:{}}))():undefined;
 const toolSettled=pendingTools?.then((report:LandToolReportV1)=>({report}),(error:unknown)=>({error}));
 await timed("lock-sync",undefined,async()=>{
  if(!existsSync(join(input.overlay,"package.json")))return{passed:true,lines:[]};
  const {javascriptDependencyPatchTextsV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🩹️patch-integrity/🟦️.ts");
  const patches=javascriptDependencyPatchTextsV1(input.overlay,[language]);
  if(patches.length)return{passed:false,lines:patches};
  const {javascriptStaleLockTextsV1}=await import("../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts");
  const found=javascriptStaleLockTextsV1(input.overlay,[language]);
  return{passed:!found.length,lines:found};
 });
 await timed("debug-lines",debugRoots?undefined:"skip.roots",async()=>{const found=landDebugLinesV1(input.changeset,limits,input.overlay);return {passed:!found.length,lines:found.map(row=>limitsTextFitV1(language,`debug.${row.rule}`,{status:limitsTextV1(language,"status.over"),file:row.file,line:row.line,item:row.item,alternative:debugProbeAlternativeV1(row.file)})),blame:found.map(row=>row.file)};});
 const jsonChanged=input.changeset.entries.filter(entry=>entry.path.endsWith(".json")).map(entry=>entry.path),jsonReaders=jsonChanged.length?typecheckImportersV1(input.overlay,jsonChanged,input.cacheDirectory,landTypecheckPolicyV1(input.overlay,limits)).filter(file=>existsSync(resolve(input.overlay,file))):[],reached=[...new Set([...scripts,...jsonReaders])].sort();
 const jsonWritten=input.changeset.entries.filter(entry=>entry.op==="write"&&entry.path.endsWith(".json")).map(entry=>entry.path);
 await timed("dangling-imports",reached.length||jsonWritten.length?undefined:"skip.scripts",async()=>{
  const repeated=jsonWritten.flatMap(file=>landRepeatedKeysV1(new TextDecoder().decode(input.changeset.bytes.get(file)!)).map(row=>({file,line:text("json.repeated-key",{file,...row})})));
  const missing=landMissingJsonFilesV1(input.overlay,reached),jsonKeys=new Set(missing.map(row=>row.file+"\0"+row.specifier));
  const found:(LandDanglingV1&Readonly<{line:string}>)[]=[
   ...landDanglingImportsV1(input.overlay,scripts).filter(row=>!jsonKeys.has(row.file+"\0"+row.specifier)).map(row=>({...row,kind:"module" as const,line:text("dangling.row",row)})),
   ...missing.map(row=>({...row,kind:"json-file" as const,line:text("dangling.json-file",row)})),
   ...landJsonReachV1(input.overlay,reached).map(row=>({...row,kind:"json-key" as const,line:text("dangling.json",row)}))
  ];
  const detectors={module:landDanglingImportsV1,"json-file":landMissingJsonFilesV1,"json-key":landJsonReachV1};
  const {caused,liveRed}=landDanglingSplitV1(found,input.changeset.entries.map(entry=>entry.path),(kind,file)=>detectors[kind](input.root,[file]));
  const excused=liveRed.map(row=>text("dangling.live-red",{row:row.line}));
  for(const line of excused)notice(line);
  return {passed:!caused.length&&!repeated.length,liveRed:excused.length>0,lines:[...caused,...repeated].map(row=>row.line),kept:excused,blame:[...caused,...repeated].map(row=>row.file)};
 });
 if(tooled)await timed("tool-check",stored?undefined:"tool.no-tools",async()=>{
  const speaking=setInterval(()=>notice(text("tool.progress",{seconds:Math.round((now()-toolBegin)/1000)})),10000);
  const answer=await toolSettled!.finally(()=>clearInterval(speaking)),seconds=Math.round((now()-toolBegin)/10)/100;
  if("error" in answer){
   if(ports.signal?.aborted)throw answer.error;
   return {passed:false,unverified:true,seconds,lines:[text("tool.not-run",{reason:String((answer.error as Error)?.message??answer.error).slice(0,limits.limits.diagnosticCharacters)})]};
  }
  const {report}=answer,verdict=landToolVerdictV1(report,members.length),named=(row:LandToolReportV1["findings"][number])=>text("tool.finding",{kind:row.kind,path:row.path,line:row.line,target:row.target??"-",reason:row.reason});
  const excused=report.findings.filter(row=>row.alreadyOnLive).map(row=>text("tool.live-red",{row:named(row)})),own=report.findings.filter(row=>!row.alreadyOnLive);
  for(const line of excused)notice(line);
  if(verdict==="unused")return {passed:true,skipped:true,seconds,lines:[text("tool.unused")]};
  return {passed:verdict!=="caused",liveRed:excused.length>0,seconds,lines:own.map(named),kept:excused,blame:own.map(row=>row.path)};
 },"bench");
 await timed("limits",limitPaths.length||limitRemoved.length?undefined:"skip.limits",async()=>{
  const {limitsRunV1,limitsFormatV1,limitsRefusalsV1,limitsTelemetryDirectoryV1}=await import("../../🚧️limits/🟦️.ts"),{limitsBudgetRefusalsV1,limitsBudgetLinesV1}=await import("../../🚧️limits/👷️worker-class/🟦️.ts"),{journalMachineV1,journalSettleV1}=await import("../../📜️change-journal/🟦️.ts"),skipped=await journalSettleV1(input.root,ports.environment??process.env),machine=journalMachineV1(input.root,ports.environment??process.env);
  if(skipped!==undefined)notice(skipped[language]);
  const run=(root:string)=>limitsRunV1(root,limitPaths,{...machine===undefined?{}:{store:machine.store},telemetry:limitsTelemetryDirectoryV1(input.root),debug:false,removed:limitRemoved,pathRoot:input.root,environment:ports.environment??process.env});
  const report=await run(input.overlay),over=report.rows.some(row=>(row.kind==="estimate"||row.kind==="predict")&&row.status==="over"),refused=over?limitsBudgetRefusalsV1(report,await run(input.root)):[],lines=[...limitsFormatV1(report,language),...limitsBudgetLinesV1(refused,language)];
  for(const line of lines)notice(line);
  const {lockHoldersV1,lockIntroducedV1}=await import("../../🚧️limits/🔒️lock/🟦️.ts"),manifests=input.changeset.entries.filter(entry=>entry.op==="write"&&(entry.path==="Cargo.toml"||entry.path.endsWith("/Cargo.toml"))).map(entry=>entry.path);
  const lagging=manifests.length?lockIntroducedV1(input.root,input.overlay,manifests,{holders:lockHoldersV1(input.root)}):[],lag=cut(lagging.map(row=>text("lock.introduced",{file:row.file,item:row.item,lock:String(row.detail.lock)})));
  for(const line of lag)notice(line);
  const long=report.rows.flatMap(row=>row.kind==="path"&&row.status==="over"?[row.subject]:[]),found=limitsRefusalsV1(report);
  return {passed:!lagging.length&&!long.length&&!refused.length&&!found.length,lines:[...lines,...lag],blame:[...long,...refused.map(row=>row.subject),...found.map(row=>row.file),...lagging.map(row=>row.file)]};
 });
 const rustPaths=input.changeset.entries.map(entry=>entry.path).filter(path=>limits.gates.rustExtensions.some(extension=>path.endsWith(extension)));
 let blocked:readonly string[]=[];
 if(rustPaths.length>0)await timed("rust-workspace",undefined,async()=>{
  const {verdict,rows:found}=await landWorkspaceCheckV1({root:input.root,overlay:input.overlay,directories:landWorkspacesV1(input.overlay,rustPaths),command:limits.gates.workspaceCheck.arguments,milliseconds:limits.gates.workspaceCheck.milliseconds,port:ports.workspace??landWorkspaceCargoV1,...ports.signal?{signal:ports.signal}:{}});
  const red=found.filter(row=>row.verdict!=="passed"),lines=red.map(row=>text(`workspace.${row.verdict as "caused"|"live-red"|"unverified"}`,{manifest:row.manifest,by:row.by,reason:row.reason}));
  if(verdict==="caused")return {passed:false,lines,blame:red.filter(row=>row.verdict==="caused").map(row=>row.manifest)};
  for(const line of lines)notice(line);
  if(verdict==="live-red"){blocked=lines;return {passed:false,unverified:true,reason:"baseline" as const,lines};}
  return {passed:verdict==="passed",skipped:verdict==="unverified",lines};
 },"rust");
 if(ending.length>0)halt.abort();
 const recent=(()=>{try{return landBaselineUnsteadyListV1(input.root,now()).map(row=>row.file);}catch{return [];}})(),first=new Set([...recent,...input.changeset.entries.filter(entry=>entry.op==="write").map(entry=>entry.path)]);
 const crates=halt.signal.aborted||ending.length>0?[]:landTouchedCratesV1(input.overlay,input.changeset,limits,input.root);
 const typecheckGate={kind:"typecheck" as const,paths:scripts},lawGate={kind:"tests" as const,paths:limits.gates.suiteLaw.tests},testsGate={kind:"tests" as const,paths:landTestOrderV1(chosen.filter(file=>wanted("tests",file)),first)};
 const dispatch=(wanted:boolean,gate:Parameters<typeof fleet>[0],signal?:AbortSignal)=>wanted&&!halt.signal.aborted?fleet(gate,signal):Promise.resolve(undefined);
 const pendingTypecheck=dispatch(Boolean(scripts.length)&&wanted("typecheck"),typecheckGate),pendingLaw=dispatch(law&&wanted("suite-law"),lawGate),parts=landTestPartsV1(testsGate.paths,limits.gates.maximumTests),hub=landHubTestsV1(declared,plan,limits.gates.maximumTests),abandoned=new AbortController(),partSignal=AbortSignal.any([...ports.signal===undefined?[]:[ports.signal],abandoned.signal]),pendingParts=parts.map(paths=>dispatch(true,{kind:"tests",paths},partSignal));
 if(law&&wanted("suite-law"))notice(text("law.selected",{reasons:lawReasons.map(reason=>text(LAW_REASON_KEYS[reason])).join(", ")}));
 type Judged=LandTestOutcomeV1&Readonly<{unverified?:boolean}>;
 /** 🧩️ Asks the fleet for every part at once and judges each as it answers: what no worker takes runs here, one file at a time and only what `landHubTestsV1` allows. A certain red ends the other parts, a part that did not run leaves the gate unverified, and what was not run is named by why. */
 const testParts=async():Promise<Judged&Readonly<{green:readonly string[];kept?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>>=>{
  const judged:Judged[]=[],unplaced:string[]=[],green:string[]=[],begin=now(),total=testsGate.paths.length;
  const waiting=new Map(pendingParts.map((pending,at)=>[at,pending.then(answer=>({at,answer}))]));
  if(parts.length>1)for(const [at,paths] of parts.entries())notice(text("tests.part",{part:at+1,parts:parts.length,files:paths.length}));
  let done=0,ran=0,finished="";
  while(waiting.size>0&&!halt.signal.aborted){
   const {at,answer}=await Promise.race(waiting.values());waiting.delete(at);
   if(halt.signal.aborted)break;
   const outcome=await viaFleet("tests",{kind:"tests",paths:parts[at]!},Promise.resolve(answer),async files=>{
    const here=files.filter(file=>hub.has(file));unplaced.push(...files.filter(file=>!hub.has(file)));
    return here.length===0?{passed:true,lines:[]}:(ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files:here,signal:gateSignal,language,notice,offload:offloadOf("tests")});
   });
   const part=await inTurn(()=>judge(outcome,true));judged.push(part);done+=parts[at]!.length;ran++;
   if(part.passed)green.push(...parts[at]!.filter(file=>!part.open.includes(file)&&!unplaced.includes(file)));
   if(parts.length>1){
    finished=text("tests.progress",{done:ran,parts:parts.length,files:done,total});
    notice(ran<parts.length?finished+" "+text("tests.estimate",{seconds:Math.round((now()-begin)/done*(total-done)/1000)}):finished);
   }
   if(!part.passed&&!part.unverified&&part.blame?.length){abandoned.abort();break;}
  }
  const red=judged.filter(part=>!part.passed&&!part.unverified),open=judged.filter(part=>part.unverified),left=total-done;
  const lines=[...[...red,...open,...judged.filter(part=>part.passed)].flatMap(part=>part.lines),...left>0&&red.length?[text("tests.unrun-after-red",{count:left})]:[],...finished?[finished]:[]];
  const named=(files:readonly string[],why:"limit"|"no-worker"):LandOmittedV1|undefined=>files.length?{count:files.length,list:landWriteOmittedV1(input.cacheDirectory,input.changeset.stage.id,files,why)}:undefined;
  const omitted=named(plan.omitted,"limit"),absent=named(plan.run.filter(file=>unplaced.includes(file)),"no-worker");
  const kept=[...omitted===undefined?[]:[text("tests.omitted",omitted)],...absent===undefined?[]:[text("tests.unplaced",absent)]];
  for(const line of kept)notice(line);
  const blame=judged.flatMap(part=>part.blame??[]),notVerified=judged.flatMap(part=>part.notVerified??[]),unsteady=judged.flatMap(part=>part.unsteady??[]),where=judged.at(-1)?.ran;
  const whole:Judged={passed:red.length===0&&open.length===0,lines,...red.length===0&&open.length>0?{unverified:true,...open[0]!.reason===undefined?{}:{reason:open[0]!.reason}}:{},...judged.some(part=>part.liveRed)?{liveRed:true}:{},...blame.length?{blame}:{},...notVerified.length?{notVerified}:{},...unsteady.length?{unsteady}:{},...where===undefined?{}:{ran:where},seconds:judged.reduce((sum,part)=>sum+(part.seconds??0),0)};
  const verdict:Judged=unselected===undefined||!whole.passed&&!whole.unverified?whole:{...whole,passed:false,unverified:true,lines:[unselected,...whole.lines]};
  return {...verdict,green,...kept.length?{kept}:{},...omitted===undefined?{}:{omitted},...absent===undefined?{}:{unplaced:absent}};
 };
 const slow:readonly Readonly<{id:LandGateIdV1;busy:()=>boolean;run:()=>Promise<void>}>[]=[
  {id:"typecheck" as const,busy:()=>!halt.signal.aborted&&Boolean(scripts.length),run:()=>timed("typecheck",scripts.length?undefined:"skip.scripts",async()=>judgeTypecheck(await viaFleet("typecheck",typecheckGate,pendingTypecheck,()=>(ports.typecheck??landTypecheckV1)(input.overlay,scripts,language,gateSignal))),"typecheck")},
  {id:"rust" as const,busy:()=>!halt.signal.aborted&&!blocked.length&&Boolean(crates.length),run:()=>timed("rust",crates.length||blocked.length||halt.signal.aborted&&rustPaths.length?undefined:"skip.rust",async()=>blocked.length?{passed:false,unverified:true,reason:"baseline" as const,lines:blocked}:(ports.rust??landRustV1)({root:input.root,overlay:input.overlay,changeset:input.changeset,language,crates,notice,...ports.environment?{environment:ports.environment}:{},signal:gateSignal}))},
  {id:"suite-law" as const,busy:()=>!halt.signal.aborted&&Boolean(law),run:()=>timed("suite-law",law?undefined:"skip.law",async()=>{const outcome=await viaFleet("suite-law",lawGate,pendingLaw,files=>(ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:gateSignal,language,notice,offload:offloadOf("suite-law")}));return inTurn(()=>judge(outcome,false));})},
  {id:"tests" as const,busy:()=>!halt.signal.aborted&&Boolean(chosen.length),run:()=>timed("tests",chosen.length||unselected!==undefined?undefined:"skip.tests",async()=>chosen.length?testParts():{passed:false,unverified:true,lines:[unselected!]})}
 ];
 if(ports.failFast===true)for(const gate of slow)await gate.run();
 else{
  await landSideBySideV1(slow,limits.gates.sideBySide,ports.availableMegabytes??landAvailableMegabytesV1,(gate,available,needed)=>notice(text("gate.waits-for-memory",{gate,available:available===undefined?"-":Math.round(available),needed})));
  const order=["lock-sync","debug-lines","dangling-imports","tool-check","limits","rust-workspace","typecheck","rust","suite-law","tests"];
  rows.sort((left,right)=>order.indexOf(left.id)-order.indexOf(right.id));
 }
 await timed("bench",input.bench?undefined:"skip.bench",()=>(ports.bench??landBenchV1)({root:input.root,signal:ports.signal}));
 if(ending.length>0)notice(text("gates.ended",{gates:ending.join(", "),skipped:unrun.join(", ")||"-"}));
 return Object.freeze(rows);
}
