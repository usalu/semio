import {landBareResolverV1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
import {importKeysV1} from "../../🔬️typecheck/🟦️.ts";
import {javascriptLockInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
import {javascriptDependencyPatchInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🩹️patch-integrity/🟦️.ts";
import {existsSync,readdirSync,realpathSync} from "node:fs";
import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {landBaseProblemsV1,landHashV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landSuiteLawReasonsV1} from "../⚖️suite-law/🟦️.ts";
import {landAffectedLimitV1,landTestPlanV1} from "../🧮️test-parts/🟦️.ts";
import {landAffectedTestsV1,landCheckedScriptsV1,landDeclaredTestsV1,landTouchedCratesV1,type LandGatePortsV1,type LandGateRowV1} from "../🔬️gates/🟦️.ts";
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {journalMachineV1,journalReadV1,journalSettleV1,type JournalCursorV1} from "../../📜️change-journal/🟦️.ts";
import {rustClosureV1,rustGraphV1,rustMountedRootsByCrateV1,type RustGraphV1} from "../../🦀️rust-change/🟦️.ts";
import {landRustReadsV1,landScriptReadsV1,type LandReadsV1} from "../🧾️unlisted/🟦️.ts";
import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
import {landLiveBytesV1,landLiveTextV1} from "../📖️live-read/🟦️.ts";

/** 🔁️ What a recheck must run again: the keys of the gates whose inputs changed (`typecheck`, `dangling-imports`, `suite-law`, `tests`, `test:<file>`, `rust`, `bench`), and the verdicts of the first run to keep for the others. */
export type LandRecheckScopeV1=Readonly<{stale:ReadonlySet<string>;previous:readonly LandGateRowV1[]}>;

/** 🗂️ What a later round did not repeat: the changed files it judged, the gates and the test files it kept the verdict of. */
export type LandKeptV1=Readonly<{changed:number;gates:readonly string[];tests:readonly string[]}>;

/** 📸️ The state of the first check a recheck compares with: per gate key the inputs it depends on (a checkout-relative file, a glob of `*` and `**` over such files, or `*` for any recorded file), the live digest of each named file, the place in the change journal the check started at, and the verdicts. */
export type LandSnapshotV1=Readonly<{inputs:Readonly<Record<string,readonly string[]>>;hashes:ReadonlyMap<string,string|null>;staged:ReadonlyMap<string,string|null>;rows:readonly LandGateRowV1[];journal?:Readonly<{store:string;cursor:JournalCursorV1}>}>;

const EVERY="*";
const ANY="**";
const PROGRAM=["**/tsconfig*.json","**/package.json","**/*.d.ts"] as const;
const BUILT=new Set(["target","node_modules",".git",".cache"]);
const TESTS="/🧪️tests/";
const DATA=["🧬️schema","🧫️fixtures","🔮️oracles","📖️texts"] as const;
const WORKSPACE=["Cargo.toml","Cargo.lock","rust-toolchain.toml",".cargo/**"] as const;

/** 🎯️ Whether one input of a gate covers a changed path: the file itself, or a glob where `**` spans folders and `*` stays in one; the lone `*` covers no journal path, it stands for any recorded file.
 * @see ./🧪️tests/🔣️.json */
export const landInputMatchesV1=(input:string,path:string):boolean=>input!==EVERY&&(input.includes("*")?new Bun.Glob(input).match(path):input===path);

/** 🧫️ What a test file reads beside its imports: the files of its own folder (for the entry test the direct files and the fixtures of the tests folder, for a case its whole folder), and the direct files and data folders of the member it tests.
 * @see ./🧪️tests/🔣️.json */
export function landTestDataV1(file:string):readonly string[]{
 const at=file.indexOf(TESTS);
 if(at<0)return [];
 const member=file.slice(0,at),tests=member+"/🧪️tests",folder=file.slice(0,file.lastIndexOf("/"));
 return Object.freeze([...folder===tests?[tests+"/*",tests+"/🧫️fixtures/**"]:[folder+"/**",tests+"/🧫️fixtures/**"],member+"/*",...DATA.map(name=>member+"/"+name+"/**")]);
}

/** 🧪️ What a set of test files reads: their import closure, the data beside each and the literal paths their sources name; when one source of the closure reads a path it computes, every changed file is an input. */
export function landTestInputsV1(overlay:string,files:readonly string[],live:string=overlay):readonly string[]{
 const found=new Set<string>(files.flatMap(landTestDataV1));
 for(const file of landClosureV1(overlay,files,live)){
  found.add(file);
  if(!/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u.test(file)||file.endsWith(".d.ts"))continue;
  const reads=landScriptReadsV1(overlay,file,landLiveTextV1(resolve(overlay,file)));
  for(const input of reads.inputs)found.add(input);
  if(!reads.listed)found.add(ANY);
 }
 return Object.freeze([...found]);
}

/** 📚️ How a long source read is watched: cancelled by `signal`, and `tick` hears how many sources were read. */
export type LandReadingV1=Readonly<{signal?:AbortSignal;tick?:(count:number)=>void}>;

/** 🦀️ What the sources and build scripts of a set of folders read from outside them; unlisted when one computes a path. The folders are read in the order given and the first unlisted source ends the read, because then every change is an input. */
export async function landRustFoldersReadV1(root:string,folders:readonly string[],crate:(folder:string)=>string=folder=>folder,reading:LandReadingV1={}):Promise<LandReadsV1>{
 const inputs=new Set<string>(),seen=new Set<string>();let listed=true;
 const walk=async(folder:string,owner:string):Promise<void>=>{
  let rows;try{rows=readdirSync(resolve(root,folder),{withFileTypes:true});}catch{return;}
  for(const row of rows){
   if(!listed)return;
   const path=folder+"/"+row.name;
   if(row.isDirectory()){if(!BUILT.has(row.name))await walk(path,owner);continue;}
   if(!row.name.endsWith(".rs")||seen.has(path))continue;
   seen.add(path);
   if(seen.size%64===0)await new Promise(setImmediate);
   reading.signal?.throwIfAborted();
   reading.tick?.(seen.size);
   const reads=landRustReadsV1(root,path,landLiveTextV1(resolve(root,path)),owner);
   for(const input of reads.inputs)inputs.add(input);
   listed&&=reads.listed;
  }
 };
 for(const folder of folders)if(listed)await walk(folder,crate(folder));
 return {inputs:Object.freeze([...inputs].sort()),listed};
}

/** 🦀️ The inputs of the Rust gate: the folders and mounted source roots of the touched crates, of every crate that depends on one and of everything those need, the workspace files and what their sources include from anywhere; a source that computes such a path makes every changed file an input. */
export async function landRustInputsV1(graph:RustGraphV1,touched:readonly string[],root?:string,reading:LandReadingV1={}):Promise<readonly string[]>{
 const crates=new Set([...touched,...rustClosureV1(graph,touched).map(row=>row.crate)]);
 for(const crate of crates)for(const need of graph.dependencies.get(crate)??[])crates.add(need);
 const roots=rustMountedRootsByCrateV1(graph,crates),found=new Set<string>(WORKSPACE);
 for(const crate of crates){
  for(const folder of [graph.directories.get(crate),...roots.get(crate)??[]])if(folder!==undefined)found.add(folder.endsWith(".rs")?folder:folder+"/**");
  const workspace=graph.workspaces.get(crate);
  if(workspace!==undefined){found.add(workspace);found.add(workspace.replace(/Cargo\.toml$/u,"Cargo.lock"));}
 }
 if(root!==undefined){
  const owners=new Map<string,string>();
  for(const crate of crates){const home=graph.directories.get(crate);for(const folder of [home,...roots.get(crate)??[]])if(folder!==undefined&&!folder.endsWith(".rs"))owners.set(folder,home??folder);}
  const reads=await landRustFoldersReadV1(root,[...owners.keys()],folder=>owners.get(folder)??folder,reading);
  for(const input of reads.inputs)found.add(input);
  if(!reads.listed)found.add(ANY);
 }
 return Object.freeze([...found].sort());
}

/** 🕸️ The files a set of sources imports, transitively, through relative specifiers and through package names and `tsconfig` aliases that name a file of the checkout (checkout-relative, sorted); sources and imports are read from `root`, and a package file the overlay does not hold from `live`, the checkout the overlay was built from. */
export function landClosureV1(root:string,starts:readonly string[],live:string=root):readonly string[]{
 const roots=[...new Set([root,live])],bare=landBareResolverV1(roots),seen=new Set<string>(),queue=starts.map(file=>resolve(root,file));
 const bases=[...new Set([...roots,...roots.map(base=>{try{return realpathSync(base);}catch{return base;}})])];
 const keyOf=(path:string):string|undefined=>{for(const base of bases){const part=relative(base,path);if(part!==""&&!part.startsWith("..")&&!isAbsolute(part))return part.split(sep).join("/");}return undefined;};
 while(queue.length){
  const path=queue.pop()!,key=keyOf(path);
  if(key===undefined||seen.has(key)||!existsSync(path))continue;
  seen.add(key);
  if(!/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u.test(path)||path.endsWith(".d.ts"))continue;
  for(const specifier of landSpecifiersV1(landLiveTextV1(path),true)){
   const found=specifier.startsWith(".")?landResolveSpecifierV1(dirname(path),specifier):bare(path,specifier);
   if(found!==undefined){const part=keyOf(found);queue.push(part!==undefined&&existsSync(resolve(root,part))?resolve(root,part):found);}
  }
 }
 return Object.freeze([...seen].sort());
}

/** 🧮️ The inputs of every gate of a check: the import closure of the checked scripts (type check and dangling imports), and of the suite law tests and each test file with the data they read; a Rust gate without listed inputs depends on everything. */
export function landGateInputsV1(overlay:string,input:Readonly<{scripts:readonly string[];law:readonly string[];tests:readonly string[];rust:boolean|readonly string[];lawRules?:readonly string[]}>,live:string=overlay):Readonly<Record<string,readonly string[]>>{
 const inputs:Record<string,readonly string[]>={},tested=(files:readonly string[])=>landTestInputsV1(overlay,files,live);
 if(input.scripts.length)inputs.typecheck=[...landClosureV1(overlay,input.scripts,live),...PROGRAM];
 if(input.law.length)inputs["suite-law"]=[...tested(input.law),...input.lawRules??[]];
 for(const file of input.tests)inputs["test:"+file]=tested([file]);
 if(input.rust)inputs.rust=input.rust===true?[EVERY]:input.rust;
 const locks=[...new Set([...javascriptLockInputFilesV1(overlay),...javascriptDependencyPatchInputFilesV1(overlay)])].sort();
 if(locks.length)inputs["lock-sync"]=Object.freeze(locks);
 return Object.freeze(inputs);
}

/** 🧮️ The inputs of the gates a changeset puts under check in an overlay (the same selection as the gates make); `affected` are the tests the import graph selected on top of the declared ones, `journaled` whether changes are told by the journal, without which the Rust gate depends on everything. */
export async function landChangesetInputsV1(overlay:string,changeset:LandChangesetV1,cacheDirectory:string,limits:LandPolicyV1=readLandPolicyV1(),live:string=overlay,affected:readonly string[]=[],journaled=false,reading:LandReadingV1={},stages=1):Promise<Readonly<Record<string,readonly string[]>>>{
 const law=landSuiteLawReasonsV1(changeset.entries,limits.gates.suiteLaw).length>0,rule=limits.gates.suiteLaw,crates=landTouchedCratesV1(overlay,changeset,limits,live);
 return landGateInputsV1(overlay,{scripts:landCheckedScriptsV1(overlay,changeset,cacheDirectory,limits),law:law?rule.tests:[],lawRules:[...rule.paths.map(suffix=>"**"+suffix),"**"+rule.testSegment+"**/*"+rule.testExtension],tests:landTestPlanV1(landDeclaredTestsV1(overlay,changeset),affected,landAffectedLimitV1()*stages,limits.gates.maximumTests).run,rust:crates.length===0?false:journaled?await landRustInputsV1(rustGraphV1(overlay),crates,overlay,reading):true},live);
}

/** 📸️ Records the live digest of every named input file a changeset does not itself write and the content every staged path leaves, with the verdicts of this run. */
export function landSnapshotV1(root:string,changeset:LandChangesetV1,inputs:Readonly<Record<string,readonly string[]>>,rows:readonly LandGateRowV1[],journal?:LandSnapshotV1["journal"]):LandSnapshotV1{
 const staged=new Set(changeset.entries.map(entry=>entry.path)),hashes=new Map<string,string|null>();
 for(const files of Object.values(inputs))for(const file of files)if(!file.includes("*")&&!staged.has(file)&&!hashes.has(file))hashes.set(file,liveDigestV1(root,file));
 return {inputs,hashes,staged:new Map(changeset.entries.map(entry=>[entry.path,entry.after])),rows,...journal===undefined?{}:{journal}};
}

/** 🚩️ The place the change journal of this machine stands at, `undefined` when the machine has none that answers. */
export async function landJournalMarkV1(root:string,environment:NodeJS.ProcessEnv):Promise<LandSnapshotV1["journal"]>{
 await journalSettleV1(root,environment);
 const machine=journalMachineV1(root,environment);
 return machine===undefined?undefined:{store:machine.store,cursor:journalReadV1(machine.store,undefined).cursor};
}

/** 🚪️ Asks the journal store of a snapshot again, so the next sync read of the journal is not refused because the last answer grew old. */
export const landSettleSnapshotV1=async(snapshot:Pick<LandSnapshotV1,"journal">):Promise<void>=>{if(snapshot.journal!==undefined)await storeGateV1.settle(snapshot.journal.store);};

/** 🗞️ Every path the change journal gained since a mark. */
function journaledV1(journal:NonNullable<LandSnapshotV1["journal"]>):readonly string[]{
 const paths=new Set<string>();let cursor=journal.cursor;
 for(;;){
  const read=journalReadV1(journal.store,cursor);
  if(read.events.length===0)return [...paths];
  for(const event of read.events)paths.add(event.path);
  cursor=read.cursor;
 }
}

/** 👣️ The steps of a snapshot that report themselves, and the reporter a caller hands in. */
export type LandStepNameV1="step.closure"|"step.record";
export type LandStepReportV1=<Value>(name:LandStepNameV1,work:(tick:(count:number)=>void)=>Promise<Value>,count:(value:Value)=>number)=>Promise<Value>;

/** 🧾️ Takes the snapshot of one check before its gates run: the journal mark first, so a change during the check counts, then the inputs of every gate the changeset puts under check. */
export async function landChangesetSnapshotV1(input:Readonly<{root:string;overlay:string;changeset:LandChangesetV1;cacheDirectory:string;limits:LandPolicyV1;environment:NodeJS.ProcessEnv;affected?:LandGatePortsV1["affected"];step?:LandStepReportV1;journal?:(root:string,environment:NodeJS.ProcessEnv)=>Promise<LandSnapshotV1["journal"]>;reading?:LandReadingV1;unselected?:(reason:string)=>void;stages?:number}>):Promise<LandSnapshotV1>{
 const mark=await(input.journal??landJournalMarkV1)(input.root,input.environment);
 let affected:readonly string[]=[];
 if(input.limits.gates.affected)try{affected=await(input.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path)});}catch(error){input.unselected?.(String((error as Error).message??error).split("\n",1)[0]!);}
 const step=input.step??(<Value>(_name:LandStepNameV1,work:(tick:(count:number)=>void)=>Promise<Value>)=>work(()=>{}));
 const inputs=await step("step.closure",tick=>landChangesetInputsV1(input.overlay,input.changeset,input.cacheDirectory,input.limits,input.root,affected,mark!==undefined,{...input.reading,tick:count=>{input.reading?.tick?.(count);tick(count);}},input.stages),found=>Object.values(found).reduce((sum,list)=>sum+list.length,0));
 return step("step.record",async()=>landSnapshotV1(input.root,input.changeset,inputs,[],mark),snapshot=>snapshot.hashes.size);
}

const liveDigestV1=(root:string,file:string):string|null=>{try{return landHashV1(landLiveBytesV1(resolve(root,file)));}catch{return null;}};

/** 🔎️ What changed under a check: the recorded files whose live digest is not the recorded one now, and the paths the journal gained since the check started that an input glob covers and no digest and no staged entry already judges. */
export function landChangedLiveV1(root:string,snapshot:LandSnapshotV1,rule:LandPolicyV1["recheck"]=readLandPolicyV1().recheck):readonly string[]{
 const ignored=rule.ignored.map(glob=>new Bun.Glob(glob));
 const changed=new Set([...snapshot.hashes].filter(([file,hash])=>liveDigestV1(root,file)!==hash).map(([file])=>file));
 if(snapshot.journal!==undefined){
  const globs=[...new Set(Object.values(snapshot.inputs).flat().filter(input=>input!==EVERY&&input.includes("*")))].map(input=>new Bun.Glob(input));
  for(const path of journaledV1(snapshot.journal))if(!snapshot.hashes.has(path)&&!snapshot.staged.has(path)&&!ignored.some(glob=>glob.match(path))&&(!rule.narrow||globs.some(glob=>glob.match(path))))changed.add(path);
 }
 return Object.freeze([...changed].sort());
}

/** 🧬️ The staged paths whose content differs from the one a snapshot recorded: what a rebase onto a moved live tree merged into them. */
export const landChangedStagedV1=(changeset:LandChangesetV1,snapshot:Pick<LandSnapshotV1,"staged">):readonly string[]=>Object.freeze(changeset.entries.filter(entry=>snapshot.staged.get(entry.path)!==entry.after).map(entry=>entry.path).sort());

/** 🔦️ What a landing lands on although its gates never saw it: the input files of the gates that changed on live since the snapshot, the ones that import a landed file or are imported by one first, at most `merge.listedDrift` of them named; nothing when none changed. */
export function landLateChangesV1(root:string,snapshot:LandSnapshotV1,changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1()):Readonly<{count:number;paths:readonly string[]}>|undefined{
 const ignored=limits.recheck.ignored.map(glob=>new Bun.Glob(glob)),changed=landChangedLiveV1(root,snapshot,limits.recheck).filter(path=>!ignored.some(glob=>glob.match(path)));
 if(!changed.length)return undefined;
 const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,""),script=(file:string):boolean=>limits.gates.scriptExtensions.some(extension=>file.endsWith(extension)),decoder=new TextDecoder();
 const landed=new Set(changeset.entries.map(entry=>keyOf(entry.path))),imported=new Set(changeset.entries.flatMap(entry=>{const content=changeset.bytes.get(entry.path);return content&&script(entry.path)?importKeysV1(entry.path,decoder.decode(content)):[];}));
 const near=(file:string):boolean=>{if(imported.has(keyOf(file)))return true;if(!script(file))return false;try{return importKeysV1(file,decoder.decode(landLiveBytesV1(resolve(root,file)))).some(key=>landed.has(key));}catch{return false;}};
 const beside=new Set(changed.filter(near));
 return Object.freeze({count:changed.length,paths:Object.freeze([...beside,...changed.filter(path=>!beside.has(path))].slice(0,limits.merge.listedDrift))});
}

/** 🌊️ Whether the live tree moved under a landing since its gates ran: a staged base that is not the live file any more, or a live input file of a gate with another digest. A drift is settled by a rebase and a scoped recheck, never by running every gate again.
 * @see ./🧪️tests/🟦️.ts */
export const landDriftedV1=(root:string,changeset:LandChangesetV1,snapshot:LandSnapshotV1):boolean=>landBaseProblemsV1(root,changeset).length>0||landChangedLiveV1(root,snapshot).length>0;

/** 🗂️ Names what a scope keeps: every gate of the first run that is not stale, and every recorded test file that is not. */
export function landKeptV1(snapshot:Pick<LandSnapshotV1,"inputs">,scope:LandRecheckScopeV1,changed:number):LandKeptV1{
 const keys=Object.keys(snapshot.inputs),gates=keys.filter(key=>!key.startsWith("test:")&&!scope.stale.has(key)),tests=keys.filter(key=>key.startsWith("test:")&&!scope.stale.has(key)).map(key=>key.slice("test:".length));
 return Object.freeze({changed,gates:Object.freeze(gates.sort()),tests:Object.freeze(tests.sort())});
}

/** 🎯️ The gates a recheck runs again: those with an input among the changed files (live files, and staged files a rebase merged anew) (the type check also stands for the dangling-import check, any stale test file for the `tests` gate), the lock check when a manifest or lock moved, the Rust gate and the latency check whenever anything changed. Nothing changed: nothing is stale. */
export function landRecheckScopeV1(snapshot:Pick<LandSnapshotV1,"inputs"|"rows"|"journal">,changed:readonly string[],rule:LandPolicyV1["recheck"]=readLandPolicyV1().recheck):LandRecheckScopeV1{
 const ignored=rule.ignored.map(glob=>new Bun.Glob(glob)),counted=changed.filter(path=>!ignored.some(glob=>glob.match(path)));
 const set=new Set(changed),stale=new Set<string>(),blind=snapshot.journal!==undefined&&!storeGateV1.open(snapshot.journal.store);
 if(set.size){
  stale.add("bench");
  for(const [key,files] of Object.entries(snapshot.inputs))if(!rule.narrow||files.includes(EVERY)||blind&&key==="rust"||files.includes(ANY)&&counted.length>0||changed.some(path=>files.some(input=>input!==ANY&&landInputMatchesV1(input,path)))){
   stale.add(key);
   if(key==="typecheck")stale.add("dangling-imports");
   if(key.startsWith("test:"))stale.add("tests");
  }
 }
 return {stale,previous:snapshot.rows};
}
