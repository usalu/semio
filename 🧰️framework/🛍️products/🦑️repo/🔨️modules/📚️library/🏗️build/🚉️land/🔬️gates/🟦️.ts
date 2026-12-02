import {LAND_SCRIPT_EXTENSIONS_V1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
import {landSpawnWaitV1} from "../🪟️overlay/🟦️.ts";
import {debugProbeAlternativeV1,debugProbesOfV1,type DebugProbeHitV1} from "../../🚧️limits/🐞️probes/🟦️.ts";
import {limitsTextFitV1,limitsTextV1} from "../../🚧️limits/📖️texts/🟦️.ts";
import {existsSync,readFileSync,realpathSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {readTypecheckPolicyV1,resolveTypecheckPathsV1,renderTypecheckResultV1,runTypecheckV1,typecheckCacheDirectoryV1,typecheckImportersV1,type TypecheckPolicyV1} from "../../🔬️typecheck/🟦️.ts";
import {readTestFilePolicyV1,readTestFileTablesV1} from "../../🔬️test-file/🟦️.ts";
import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {rustGraphV1,rustTouchedCratesV1} from "../../🦀️rust-change/🟦️.ts";
import {landCopyInputsV1,landMissingInputsV1} from "../📥️inputs/🟦️.ts";
import {writeLandCheckoutRecordV1} from "../🏷️checkout/🟦️.ts";
import {landTestSourceV1} from "../🎯️declared/🟦️.ts";
import {landTextV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import {landLiveLawsV1} from "../🏝️live-laws/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../🛰️remote/🟦️.ts";
import type {LandRecheckScopeV1} from "../🔁️recheck/🟦️.ts";
import {landSuiteLawReasonsV1,type LandSuiteLawReasonV1} from "../⚖️suite-law/🟦️.ts";
import {landBaselineSplitV1,type LandBaselinePortV1} from "../📒️baseline/🟦️.ts";
import {landTypecheckSplitV1,type LandTypecheckBaselinePortV1,type LandTypecheckRunV1} from "../📒️baseline/🔬️typecheck/🟦️.ts";

/** 🔑️ The text of each reason the suite laws are selected. */
const LAW_REASON_KEYS={table:"law.reason.table","test-added":"law.reason.test-added","test-removed":"law.reason.test-removed","test-changed":"law.reason.test-changed"} as const satisfies Record<LandSuiteLawReasonV1,LandTextKeyV1>;

/** 🚦️ The checks of a landing in the order they run. */
export type LandGateIdV1="debug-lines"|"dangling-imports"|"limits"|"typecheck"|"rust"|"suite-law"|"tests"|"bench";
/** 📍️ Where a gate ran: on a fleet worker (`detail` names it) or on this machine (`detail` names why no worker verified it, empty when none was asked). */
export type LandRanV1=Readonly<{kind:"fleet"|"local";detail:string}>;
/** 🧾️ The verdict of one check. */
export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";seconds:number;detail:readonly string[];notVerified?:readonly string[];ran?:LandRanV1;reason?:"capacity"}>;
/** 🧪️ The outcome of a test run: the lines to show and, per failing file, the names of its failing tests (empty when the file failed without naming one, then `detail` holds the tail of its output). `bound` marks a failure caused by the live workspace binding of the file. */
export type LandTestFailureV1=Readonly<{file:string;names:readonly string[];detail:string;bound?:boolean}>;
/** 🙈️ A test file that was not verified: its declared needs are unmet on the machine that ran it (`missing` says which), so it neither passed nor failed. */
export type LandNotVerifiedV1=Readonly<{file:string;missing:string}>;
/** ⏱️ A test file that did not run because its wait for a capacity grant outlasted the declared bound (stopped by the gate, or reported not run by `repo test-file`); `holder` is the wait line it printed (who it was waiting behind). It is not a failure: no test ran. */
export type LandExpiredV1=Readonly<{file:string;holder:string}>;
export type LandTestOutcomeV1=Readonly<{passed:boolean;lines:readonly string[];failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[];expired?:readonly LandExpiredV1[];ran?:LandRanV1;unverified?:boolean;reason?:"capacity";tail?:string}>;

/** 🔌️ The seams of the checks; tests replace them, the defaults run the real tools against the overlay. */
export type LandGatePortsV1=Readonly<{
 clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;
 typecheck?:(overlay:string,paths:readonly string[],language:LandLanguageV1,signal?:AbortSignal)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
 rust?:(request:Readonly<{root:string;overlay:string;changeset:LandChangesetV1;language:LandLanguageV1;crates:readonly string[];notice:(line:string)=>void;environment?:NodeJS.ProcessEnv;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[];unverified?:boolean}>>;
 tests?:(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>)=>Promise<LandTestOutcomeV1>;
 bench?:(request:Readonly<{root:string;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
 remote?:LandRemotePortV1;
 remove?:(path:string)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;
 affected?:(request:Readonly<{overlay:string;paths:readonly string[]}>)=>Promise<readonly string[]>;
 baseline?:LandBaselinePortV1;
 typecheckBaseline?:LandTypecheckBaselinePortV1;
 deferred?:string[];notice?:(line:string)=>void;now?:()=>number;signal?:AbortSignal;environment?:NodeJS.ProcessEnv;
}>;

const SKIPPED=new Set(["node_modules","dist","target",".cache","🤖️generated","🗑️generated"]);
const REGEX_PRECEDERS=new Set([..."(,=:[!&|?{};+-*%<>~^","return","typeof","case","do","else","in","of","void","delete","throw","new","yield","await"]);
type TokenV1=readonly ["str"|"word"|"punct"|"num",string];
const isWordStart=(c:string):boolean=>/[\p{L}_$]/u.test(c)||c.charCodeAt(0)>127,isWordPart=(c:string):boolean=>/[\p{L}\p{N}_$]/u.test(c)||c.charCodeAt(0)>127;

/** 🔤️ Tokenizes a TypeScript or JavaScript source into words, punctuation and string literals (a template literal without substitutions is a string literal, so `import(`../x.ts`)` is seen); comments, template text with substitutions and regular expressions are skipped, so fixtures and `toContain("import …")` never count as imports. */
export function landScanV1(text:string):readonly TokenV1[]{
 const n=text.length,out:TokenV1[]=[],braces:string[]=[];let i=0;
 const template=(resume=false):"expr"|undefined=>{
  if(!resume)i++;
  while(i<n){const c=text[i]!;if(c==="\\")i+=2;else if(c==="`"){i++;return undefined;}else if(c==="$"&&text[i+1]==="{"){i+=2;braces.push("t");return "expr";}else i++;}
  return undefined;
 };
 const regexAllowed=():boolean=>{if(!out.length)return true;const [kind,value]=out[out.length-1]!;if(kind==="str"||kind==="num")return false;if(kind==="word")return REGEX_PRECEDERS.has(value);return ![")","]","}"].includes(value);};
 while(i<n){
  const c=text[i]!;
  if(" \t\r\n".includes(c))i++;
  else if(text.startsWith("//",i)){const j=text.indexOf("\n",i);i=j<0?n:j;}
  else if(text.startsWith("/*",i)){const j=text.indexOf("*/",i+2);i=j<0?n:j+2;}
  else if(c==="\""||c==="'"){let j=i+1;while(j<n&&text[j]!==c&&text[j]!=="\n")j+=text[j]==="\\"?2:1;out.push(["str",decode(text.slice(i+1,j))]);i=j+1;}
  else if(c==="`"){const begin=i+1;if(template()==="expr")out.push(["punct","${"]);else if(text[i-1]==="`"&&i-1>=begin)out.push(["str",decode(text.slice(begin,i-1))]);}
  else if(c==="{"){braces.push("b");out.push(["punct",c]);i++;}
  else if(c==="}"){if(braces.length&&braces.pop()==="t"){out.push(["punct","}"]);i++;if(template(true)==="expr")out.push(["punct","${"]);}else{out.push(["punct",c]);i++;}}
  else if(c==="/"&&regexAllowed()){let j=i+1,inClass=false;while(j<n&&text[j]!=="\n"){if(text[j]==="\\"){j+=2;continue;}if(text[j]==="[")inClass=true;else if(text[j]==="]")inClass=false;else if(text[j]==="/"&&!inClass)break;j++;}i=j+1;while(i<n&&/\p{L}/u.test(text[i]!))i++;out.push(["num","regex"]);}
  else if(isWordStart(c)){let j=i;while(j<n&&isWordPart(text[j]!))j++;out.push(["word",text.slice(i,j)]);i=j;}
  else if(c>="0"&&c<="9"){let j=i;while(j<n&&(/[\p{L}\p{N}]/u.test(text[j]!)||text[j]==="."||text[j]==="_"))j++;out.push(["num",text.slice(i,j)]);i=j;}
  else{out.push(["punct",c]);i++;}
 }
 return out;
}
const decode=(value:string):string=>value.includes("\\")?value.replace(/\\u\{([0-9a-fA-F]+)\}|\\u([0-9a-fA-F]{4})|\\x([0-9a-fA-F]{2})|\\([\s\S])/gu,(_all,brace,unit,byte,char)=>{const code=brace??unit??byte;return code?String.fromCodePoint(parseInt(code,16)):char==="n"?"\n":char==="t"?"\t":char;}):value;

/** 🔗️ The relative module specifiers a source really imports (static import, export-from, dynamic `import()`, `require()`); with `bare` every specifier, package names and aliases included. */
export function landSpecifiersV1(text:string,bare:boolean=false):readonly string[]{
 const tokens=landScanV1(text),found:string[]=[];
 tokens.forEach(([kind,value],index)=>{
  if(kind!=="str"||!(bare||value.startsWith("./")||value.startsWith("../")))return;
  const before=tokens.slice(Math.max(0,index-3),index).map(row=>row[1]),last=before[before.length-1];
  if(last==="from"||last==="import"||(before[before.length-2]==="import"&&last==="(")||(before[before.length-2]==="require"&&last==="(")){if(before[before.length-2]===".")return;found.push(value);}
 });
 return found;
}

const resolves=(directory:string,specifier:string):boolean=>landResolveSpecifierV1(directory,specifier)!==undefined;

/** 🔎️ Lists the relative imports of the given files (checkout-relative) that resolve to no existing file under the root. */
export function landDanglingImportsV1(root:string,files:readonly string[]):readonly Readonly<{file:string;specifier:string}>[]{
 const rows:{file:string;specifier:string}[]=[];
 for(const file of files){
  const path=resolve(root,file);
  if(!existsSync(path)||!LAND_SCRIPT_EXTENSIONS_V1.some(extension=>file.endsWith(extension))||file.endsWith(".d.ts"))continue;
  for(const specifier of landSpecifiersV1(readFileSync(path,"utf8")))if(!resolves(dirname(path),specifier))rows.push({file,specifier});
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

/** 🦀️ The crate names a changeset puts under check: the owners (`🦀️rust-change` ownership, so a module mounted into a crate from outside its manifest directory counts) of every Rust source, build script, manifest and `Cargo.lock` it touches, in the overlay and, for a crate the overlay does not hold, in the live tree `root`; a lock file or a workspace manifest selects every member of its workspace. Never empty for a changeset that touches Rust of a crate. */
export function landTouchedCratesV1(overlay:string,changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1(),root:string=overlay):readonly string[]{
 const paths=changeset.entries.map(entry=>entry.path).filter(path=>limits.gates.rustExtensions.some(extension=>path.endsWith(extension)));
 if(paths.length===0)return Object.freeze([]);
 const graph=rustGraphV1(overlay),crates=new Set(rustTouchedCratesV1(graph,paths)),lost=paths.filter(path=>rustTouchedCratesV1(graph,[path]).length===0);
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
  try{text=bytes===undefined?readFileSync(join(overlay,path),"utf8"):decoder.decode(bytes);}catch{return false;}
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
export const landAffectedTestsV1:NonNullable<LandGatePortsV1["affected"]>=request=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1()).then(selection=>selection.tests);

const typecheckRunV1=async(overlay:string,paths:readonly string[],language:LandLanguageV1,noImporters:boolean,signal?:AbortSignal):Promise<Readonly<{passed:boolean;lines:readonly string[]}>>=>{
 const real=realpathSync(overlay),rules=landTypecheckPolicyV1(real),touched=resolveTypecheckPathsV1(real,real,paths,rules),result=await runTypecheckV1(real,touched,{paths,json:false,dryRun:false,noImporters,allErrors:false,declarations:false,language},language,{cacheDirectory:typecheckCacheDirectoryV1(real),signal},rules);
 return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,language).split("\n")};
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

/** ⚙️ The default Rust check: the dependents scope of the changeset (`🦀️rust-change`) checked as `cargo check --tests` in groups on idle fleet workers with the changeset delta, in the overlay when no worker takes a group. A refusal goes on the broken board (author, crate, failing dependents), a passing landing takes its own refusal off again. */
export const landRustV1:NonNullable<LandGatePortsV1["rust"]>=async request=>{
 const [{rustGateV1},{rustPublishOutcomeV1}]=await Promise.all([import("../../🦀️rust-change/🚦️gate/🟦️.ts"),import("../../🦀️rust-change/🛡️guard/🟦️.ts")]);
 const environment=request.environment??process.env,skipped=await (await import("../../📜️change-journal/🟦️.ts")).journalSettleV1(request.root,environment);
 if(skipped!==undefined)request.notice(skipped[request.language]);
 const result=await rustGateV1({root:request.root,overlay:request.overlay,changeset:request.changeset,language:request.language},{notice:request.notice,environment,...request.signal?{signal:request.signal}:{}});
 rustPublishOutcomeV1({root:request.root,environment,changeset:request.changeset,verdict:result.verdict,nowMs:Date.now()});
 return {passed:result.passed,lines:result.lines,unverified:result.unverified};
};

/** 🧾️ The names of the failing tests in a runner output: every `(fail) <name>` line, timing removed, each name once, sorted. */
export function landFailedTestNamesV1(output:string):readonly string[]{
 return Object.freeze([...new Set([...output.matchAll(/^\s*\(fail\) (.*?)(?: \[[\d.]+m?s\])?\s*$/gmu)].map(match=>match[1]!.trim()).filter(Boolean))].sort());
}

/** 🧪️ The lines and typed failures of one `repo test-file --json` document: a file whose declared needs are unmet is not verified (listed with what is missing, neither passed nor failed); a file that was not run for lack of capacity is expired (its wait line is the holder), also neither passed nor failed; every other file that did not pass names its failing tests, its status and the tail of its output. */
export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1()):Readonly<{lines:readonly string[];failures:readonly LandTestFailureV1[];notVerified:readonly LandNotVerifiedV1[];expired:readonly LandExpiredV1[]}>{
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];
 for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[];notRun?:string}[]}).files)if(row.unverified!==undefined)notVerified.push({file:row.file,missing:row.error??""});
 else if(row.notRun==="capacity")expired.push({file:row.file,holder:row.error??""});
 else if(row.status!=="passed"){
  const output=(row.error??"")+"\n"+(row.tail??""),detail=row.status+" "+output.split("\n").filter(Boolean).slice(-6).join(" | ");
  lines.push(row.file+": "+detail);
  failures.push({file:row.file,names:landFailedTestNamesV1(output),detail,bound:limits.gates.workspaceBound.some(marker=>output.includes(marker))});
 }
 return {lines,failures,notVerified,expired};
}

/** 👂️ Watches the lines written to stderr for a wait on a capacity grant: `waiting()` is the first wait line since the last admission (and when it was seen), or undefined while nothing waits. */
export function landTapWaitsV1(rule:LandPolicyV1["gates"]["grantWait"],now:()=>number=Date.now):Readonly<{waiting:()=>Readonly<{since:number;line:string}>|undefined;release:()=>void}>{
 const original=process.stderr.write.bind(process.stderr);let held:{since:number;line:string}|undefined;
 process.stderr.write=((chunk:string|Uint8Array,...rest:unknown[])=>{
  for(const line of String(chunk).split("\n")){
   if(rule.admitted.some(marker=>line.includes(marker)))held=undefined;
   else if(rule.waiting.some(marker=>line.includes(marker)))held={since:held?.since??now(),line:held?.line??line.trim()};
  }
  return (original as (...values:unknown[])=>boolean)(chunk,...rest);
 }) as typeof process.stderr.write;
 return {waiting:()=>held,release:()=>{process.stderr.write=original;}};
}

/** 🔌️ The seams of the default test run; tests replace the command and the bound. */
export type LandTestSeamsV1=Readonly<{run?:typeof import("../../🔬️test-file/⌨️command/🟦️.ts").runTestFileCliV1;grantWaitMs?:number}>;

/** ⚙️ The default test run: `repo test-file --json` per file, in the overlay, with the checkout-test offload switched off (a worker would run the live copy of the files, not the overlay). A file that waits for a capacity grant for longer than the declared bound (`gates.grantWait.milliseconds`, handed to the runner as its own capacity wait bound) is not run and is reported expired with the wait it printed named, so the wait never counts against the running budget of the file (a running file is bounded by the runner only); a file whose declared needs this machine cannot meet is reported as not verified with the missing needs, and neither passes silently nor refuses the landing. */
export async function landTestFilesV1(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>,seams:LandTestSeamsV1={}):Promise<LandTestOutcomeV1>{
 const run=seams.run??(await import("../../🔬️test-file/⌨️command/🟦️.ts")).runTestFileCliV1,policy=readLandPolicyV1(),real=realpathSync(request.overlay),bound=seams.grantWaitMs??policy.gates.grantWait.milliseconds;
 const name=MACHINE_STATE_PROTOCOL_V1.environment,saved=process.env[name];
 if(request.state!==undefined)process.env[name]=request.state;
 const lines:string[]=[],failures:LandTestFailureV1[]=[],notVerified:LandNotVerifiedV1[]=[],expired:LandExpiredV1[]=[];let red=false;
 try{
  for(const file of request.files){
   if(request.signal?.aborted)break;
   const out:string[]=[],tap=landTapWaitsV1(policy.gates.grantWait);let handle:ReturnType<typeof setInterval>|undefined;
   try{
    const stopped=new Promise<"expired">(accept=>{handle=setInterval(()=>{const held=tap.waiting();if(held!==undefined&&Date.now()-held.since>=bound)accept("expired");},Math.max(5,Math.min(1000,Math.floor(bound/4))));});
    const code=await Promise.race([run(real,["--json","--",file],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real,run:{capacityWaitMs:bound}}),stopped]);
    if(code==="expired"){expired.push({file,holder:tap.waiting()?.line??""});continue;}
    if(code!==0&&code!==3)red=true;
   }finally{clearInterval(handle);tap.release();}
   let rows:ReturnType<typeof landTestRowsV1>;
   try{rows=landTestRowsV1(JSON.parse(out.join("\n")),policy);}catch{rows={lines:out.slice(-6),failures:[],notVerified:[],expired:[]};}
   lines.push(...rows.lines);failures.push(...rows.failures);notVerified.push(...rows.notVerified);expired.push(...rows.expired);
  }
 }finally{if(saved===undefined)delete process.env[name];else process.env[name]=saved;}
 return {passed:!red&&failures.length===0&&expired.length===0,lines,failures,notVerified,expired};
}

/** ⚙️ The default test run of the gates: the files one by one, each inside its bound (see `landTestFilesV1`). */
export const landTestsV1:NonNullable<LandGatePortsV1["tests"]>=request=>landTestFilesV1(request);

/** 🚦️ Runs the checks of a landing against the overlay and returns one verdict per check; a check with nothing to look at is skipped, never passed. */
export async function landRunGatesV1(input:Readonly<{root:string;overlay:string;cacheDirectory:string;changeset:LandChangesetV1;language:LandLanguageV1;bench:boolean;scope?:LandRecheckScopeV1}>,ports:LandGatePortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<readonly LandGateRowV1[]>{
 const now=ports.now??Date.now,notice=ports.notice??(()=>{}),rows:LandGateRowV1[]=[],language=input.language,text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),cut=(lines:readonly string[])=>lines.slice(0,20).map(line=>line.slice(0,limits.limits.diagnosticCharacters));
 const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
  const laws=ports.deferred===undefined?[]:landLiveLawsV1((outcome.notVerified??[]).map(row=>row.file),readTestFilePolicyV1()).filter(file=>existsSync(join(input.root,file)));
  for(const file of laws)ports.deferred!.push(file);
  const waiting=(fresh:readonly unknown[]):Readonly<{unverified?:true;reason?:"capacity"}>=>fresh.length===0&&expired.length>0?{unverified:true,reason:"capacity"}:{};
  const notVerified=(outcome.notVerified??[]).filter(row=>!laws.includes(row.file)),expired=outcome.expired??[],shown=[...notVerified.map(row=>text("tests.not-verified",{file:row.file,missing:row.missing})),...laws.map(file=>text("tests.deferred-live",{file})),...expired.map(row=>text("tests.expired",{file:row.file,seconds:Math.round(limits.gates.grantWait.milliseconds/1000),holder:row.holder||"-"}))];
  if(outcome.passed||outcome.failures===undefined)return {...outcome,notVerified,lines:[...shown,...outcome.lines]};
  const bound=outcome.failures.filter(row=>row.bound===true&&existsSync(join(input.root,row.file))&&ports.deferred!==undefined),red=outcome.failures.filter(row=>!bound.includes(row));
  for(const row of bound)ports.deferred!.push(row.file);
  const split=ports.baseline===undefined||red.length===0?undefined:await landBaselineSplitV1({failures:red,paths:input.changeset.entries.map(entry=>entry.path),port:ports.baseline,language,notice,retry:async files=>{const again=await (ports.tests??landTestsV1)({overlay:input.overlay,state,files,signal:ports.signal});const rows=[...again.failures??[],...again.notVerified??[],...again.expired??[]];return new Set(files.filter(file=>again.passed||(rows.length>0&&!rows.some(row=>row.file===file))));},...ports.signal?{signal:ports.signal}:{}}),fresh=split?.refused??red,excused=(split?.preexisting.length??0)+(split?.flaky.length??0);
  for(const line of split?.warnings??[])notice(line);
  const named=(row:LandTestFailureV1)=>{const why=split?.suffix.get(row.file)??"",missing=landMissingInputsV1(row.detail,input.overlay,input.root),hint=missing.length?" "+text("tests.missing-input",{paths:missing.join(", ")}):"";return (row.names.length?text("tests.failed",{file:row.file,count:row.names.length,names:row.names.join("; ")})+why:text("tests.crashed",{file:row.file,detail:(why.trim()+" "+row.detail).trim()}))+hint;};
  return {passed:fresh.length===0&&expired.length===0&&bound.length+excused>0,lines:[...shown,...bound.map(row=>text("tests.deferred",{file:row.file})),...split?.warnings??[],...fresh.map(named)],failures:fresh,notVerified,expired,...waiting(fresh),...outcome.ran?{ran:outcome.ran}:{}};
 };
 const judgeTypecheck=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
  if(outcome.passed||outcome.unverified===true||ports.typecheckBaseline===undefined)return outcome;
  const split=await landTypecheckSplitV1({lines:outcome.tail===undefined?outcome.lines:outcome.tail.split("\n"),changeset:input.changeset,root:input.root,overlay:input.overlay,importers:targets=>typecheckImportersV1(input.overlay,targets,input.cacheDirectory,landTypecheckPolicyV1(input.overlay,limits)),port:ports.typecheckBaseline,language,notice,...ports.signal?{signal:ports.signal}:{}});
  if(split===undefined)return outcome;
  for(const line of split.warnings)notice(line);
  return {...outcome,passed:split.passed,lines:split.lines};
 };
 const unverified=(error:unknown):boolean=>(error as {code?:string})?.code==="timeout";
 const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:boolean;reason?:"capacity";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1}>,key:string=id):Promise<void>=>{
  if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
  if(skip!==undefined){rows.push({id,status:"skipped",seconds:0,detail:[text(skip)]});notice(text("gate.skipped",{gate:id,reason:text(skip)}));return;}
  const before=input.scope?.previous.find(row=>row.id===id);
  if(input.scope!==undefined&&before!==undefined&&!input.scope.stale.has(key)){rows.push({...before,detail:[text("recheck.kept"),...before.detail.slice(0,19)]});notice(text("gate.skipped",{gate:id,reason:text("recheck.kept")}));return;}
  notice(text("progress.gate",{gate:id}));
  const begin=now();let outcome:{passed:boolean;lines:readonly string[];unverified?:boolean;reason?:"capacity";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1};
  try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");outcome={passed:false,lines:[String((error as Error).message??error)]};}
  const seconds=Math.round((now()-begin)/10)/100,files=outcome.notVerified?.map(row=>row.file)??[];
  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",seconds,detail:cut(outcome.lines),...files.length?{notVerified:files}:{},...outcome.ran?{ran:outcome.ran}:{},...outcome.unverified&&outcome.reason!==undefined?{reason:outcome.reason}:{}});
  notice(outcome.unverified?text(outcome.reason==="capacity"?"gate.not-run-capacity":"gate.unverified",{gate:id,seconds,running:outcome.lines[0]??""}):text(outcome.passed?"gate.passed":"gate.failed",{gate:id,seconds}));
 };
 const fleet=(gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>):Promise<LandRemoteOutcomeV1|undefined>=>ports.remote===undefined?Promise.resolve(undefined):(notice(text("remote.progress",{gate:gate.kind,files:gate.paths.length})),ports.remote({gate,changeset:input.changeset,language,notice,...ports.signal?{signal:ports.signal}:{}}).catch((error:unknown):LandRemoteOutcomeV1=>({kind:"unavailable",reason:"fault",detail:String((error as Error)?.message??error)})));
 const viaFleet=async(id:LandGateIdV1,gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>,pending:Promise<LandRemoteOutcomeV1|undefined>,local:()=>Promise<LandTestOutcomeV1>):Promise<LandTestOutcomeV1>=>{
  const verdict=(row:Extract<LandRemoteOutcomeV1,{kind:"verdict"}>):LandTestOutcomeV1=>({passed:row.passed,ran:{kind:"fleet",detail:row.worker},...row.tail===undefined?{}:{tail:row.tail},lines:[text("gate.remote",{gate:id,worker:row.worker,seconds:row.seconds}),...row.lines],...row.failures?{failures:row.failures}:{},...row.notVerified?.length?{notVerified:row.notVerified}:{},...row.expired?.length?{expired:row.expired}:{}});
  let first=await pending;
  if(first?.kind==="verdict")return verdict(first);
  if(first!==undefined)notice(text("remote.local",{gate:id,reason:first.reason+": "+first.detail}));
  const ran:LandRanV1={kind:"local",detail:first?.reason??""};
  try{return {...await local(),ran};}catch(error){
   if(!unverified(error))throw error;
   if(first!==undefined){notice(text("remote.retry",{gate:id}));first=await fleet(gate);if(first?.kind==="verdict")return verdict(first);}
   return {passed:false,unverified:true,ran,lines:[gate.kind+": "+gate.paths.slice(0,3).join(", ")+(gate.paths.length>3?" +"+(gate.paths.length-3):""),String((error as Error).message??error)]};
  }
 };
 const state=join(realpathSync(input.root),".cache"),scripts=landCheckedScriptsV1(input.overlay,input.changeset,input.cacheDirectory,limits),crates=landTouchedCratesV1(input.overlay,input.changeset,limits,input.root),lawReasons=landSuiteLawReasonsV1(input.changeset.entries,limits.gates.suiteLaw),law=lawReasons.length>0;
 const limitPaths=input.changeset.entries.filter(entry=>entry.op==="write").map(entry=>entry.path);
 const declared=landDeclaredTestsV1(input.overlay,input.changeset);
 let affected:readonly string[]=[];
 if(limits.gates.affected)try{
  affected=(await (ports.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path)})).filter(file=>!declared.includes(file));
  if(affected.length)notice(text("tests.affected",{count:affected.length}));
 }catch(error){notice(text("tests.affected-refused",{reason:String((error as Error).message??error).split("\n",1)[0]!.slice(0,limits.limits.diagnosticCharacters)}));}
 const all=[...declared,...affected],chosen=all.slice(0,limits.gates.maximumTests),wanted=(key:string,file?:string):boolean=>input.scope===undefined||input.scope.stale.has(file===undefined?key:"test:"+file);
 const typecheckGate={kind:"typecheck" as const,paths:scripts},lawGate={kind:"tests" as const,paths:limits.gates.suiteLaw.tests},testsGate={kind:"tests" as const,paths:chosen.filter(file=>wanted("tests",file))};
 const pendingTypecheck=scripts.length&&wanted("typecheck")?fleet(typecheckGate):Promise.resolve(undefined),pendingLaw=law&&wanted("suite-law")?fleet(lawGate):Promise.resolve(undefined),pendingTests=testsGate.paths.length?fleet(testsGate):Promise.resolve(undefined);
 const debugRoots=input.changeset.entries.some(entry=>entry.op==="write"&&limits.areas.some(rule=>entry.path.startsWith(rule.prefix+"/")));
 await timed("debug-lines",debugRoots?undefined:"skip.roots",async()=>{const found=landDebugLinesV1(input.changeset,limits,input.overlay);return {passed:!found.length,lines:found.map(row=>limitsTextFitV1(language,`debug.${row.rule}`,{status:limitsTextV1(language,"status.over"),file:row.file,line:row.line,item:row.item,alternative:debugProbeAlternativeV1(row.file)}))};});
 await timed("dangling-imports",scripts.length?undefined:"skip.scripts",async()=>{const found=landDanglingImportsV1(input.overlay,scripts);return {passed:!found.length,lines:found.map(row=>text("dangling.row",{file:row.file,specifier:row.specifier}))};});
 await timed("limits",limitPaths.length?undefined:"skip.limits",async()=>{
  const {limitsRunV1,limitsFormatV1,limitsTelemetryDirectoryV1}=await import("../../🚧️limits/🟦️.ts"),{journalMachineV1,journalSettleV1}=await import("../../📜️change-journal/🟦️.ts"),skipped=await journalSettleV1(input.root,ports.environment??process.env),machine=journalMachineV1(input.root,ports.environment??process.env);
  if(skipped!==undefined)notice(skipped[language]);
  const lines=limitsFormatV1(await limitsRunV1(input.overlay,limitPaths,{...machine===undefined?{}:{store:machine.store},telemetry:limitsTelemetryDirectoryV1(input.root),debug:false}),language);
  for(const line of lines)notice(line);
  return {passed:true,lines};
 });
 await timed("typecheck",scripts.length?undefined:"skip.scripts",async()=>judgeTypecheck(await viaFleet("typecheck",typecheckGate,pendingTypecheck,()=>(ports.typecheck??landTypecheckV1)(input.overlay,scripts,language,ports.signal))),"typecheck");
 await timed("rust",crates.length?undefined:"skip.rust",()=>(ports.rust??landRustV1)({root:input.root,overlay:input.overlay,changeset:input.changeset,language,crates,notice,...ports.environment?{environment:ports.environment}:{},signal:ports.signal}));
 if(law&&wanted("suite-law"))notice(text("law.selected",{reasons:lawReasons.map(reason=>text(LAW_REASON_KEYS[reason])).join(", ")}));
 await timed("suite-law",law?undefined:"skip.law",async()=>judge(await viaFleet("suite-law",lawGate,pendingLaw,()=>(ports.tests??landTestsV1)({overlay:input.overlay,state,files:limits.gates.suiteLaw.tests,signal:ports.signal}))));
 if(all.length>chosen.length)notice(text("tests.truncated",{count:all.length,maximum:limits.gates.maximumTests}));
 await timed("tests",chosen.length?undefined:"skip.tests",async()=>judge(await viaFleet("tests",testsGate,pendingTests,()=>(ports.tests??landTestsV1)({overlay:input.overlay,state,files:testsGate.paths,signal:ports.signal}))));
 await timed("bench",input.bench?undefined:"skip.bench",()=>(ports.bench??landBenchV1)({root:input.root,signal:ports.signal}));
 return Object.freeze(rows);
}
