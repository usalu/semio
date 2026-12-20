import {landBareResolverV1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
import {javascriptLockInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
import {javascriptDependencyPatchInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🩹️patch-integrity/🟦️.ts";
import {existsSync,realpathSync} from "node:fs";
import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {landBaseProblemsV1,landHashV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landSuiteLawReasonsV1} from "../⚖️suite-law/🟦️.ts";
import {landCheckedScriptsV1,landDeclaredTestsV1,landTouchedCratesV1,type LandGateRowV1} from "../🔬️gates/🟦️.ts";
import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
import {landLiveBytesV1,landLiveTextV1} from "../📖️live-read/🟦️.ts";

/** 🔁️ What a recheck must run again: the keys of the gates whose inputs changed (`typecheck`, `dangling-imports`, `suite-law`, `tests`, `test:<file>`, `rust`, `bench`), and the verdicts of the first run to keep for the others. */
export type LandRecheckScopeV1=Readonly<{stale:ReadonlySet<string>;previous:readonly LandGateRowV1[]}>;

/** 📸️ The state of the first check a recheck compares with: per gate key the checkout-relative files it depends on, the live digest of each, and the verdicts. */
export type LandSnapshotV1=Readonly<{inputs:Readonly<Record<string,readonly string[]>>;hashes:ReadonlyMap<string,string|null>;staged:ReadonlyMap<string,string|null>;rows:readonly LandGateRowV1[]}>;

const EVERY="*";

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

/** 🧮️ The inputs of every gate of a check: the import closure of the checked scripts (type check and dangling imports), of the suite law tests and of each declared test file; a Rust gate depends on everything. */
export function landGateInputsV1(overlay:string,input:Readonly<{scripts:readonly string[];law:readonly string[];tests:readonly string[];rust:boolean}>,live:string=overlay):Readonly<Record<string,readonly string[]>>{
 const inputs:Record<string,readonly string[]>={};
 if(input.scripts.length)inputs.typecheck=landClosureV1(overlay,input.scripts,live);
 if(input.law.length)inputs["suite-law"]=landClosureV1(overlay,input.law,live);
 for(const file of input.tests)inputs["test:"+file]=landClosureV1(overlay,[file],live);
 if(input.rust)inputs.rust=[EVERY];
 const locks=[...new Set([...javascriptLockInputFilesV1(overlay),...javascriptDependencyPatchInputFilesV1(overlay)])].sort();
 if(locks.length)inputs["lock-sync"]=Object.freeze(locks);
 return Object.freeze(inputs);
}

/** 🧮️ The inputs of the gates a changeset puts under check in an overlay (the same selection as the gates make). */
export function landChangesetInputsV1(overlay:string,changeset:LandChangesetV1,cacheDirectory:string,limits:LandPolicyV1=readLandPolicyV1(),live:string=overlay):Readonly<Record<string,readonly string[]>>{
 const law=landSuiteLawReasonsV1(changeset.entries,limits.gates.suiteLaw).length>0;
 return landGateInputsV1(overlay,{scripts:landCheckedScriptsV1(overlay,changeset,cacheDirectory,limits),law:law?limits.gates.suiteLaw.tests:[],tests:landDeclaredTestsV1(overlay,changeset).slice(0,limits.gates.maximumTests),rust:landTouchedCratesV1(overlay,changeset,limits,live).length>0},live);
}

/** 📸️ Records the live digest of every input file a changeset does not itself write and the content every staged path leaves, with the verdicts of this run. */
export function landSnapshotV1(root:string,changeset:LandChangesetV1,inputs:Readonly<Record<string,readonly string[]>>,rows:readonly LandGateRowV1[]):LandSnapshotV1{
 const staged=new Set(changeset.entries.map(entry=>entry.path)),hashes=new Map<string,string|null>();
 for(const files of Object.values(inputs))for(const file of files)if(file!==EVERY&&!staged.has(file)&&!hashes.has(file))hashes.set(file,liveDigestV1(root,file));
 return {inputs,hashes,staged:new Map(changeset.entries.map(entry=>[entry.path,entry.after])),rows};
}

const liveDigestV1=(root:string,file:string):string|null=>{try{return landHashV1(landLiveBytesV1(resolve(root,file)));}catch{return null;}};

/** 🔎️ The recorded input files whose live digest is not the recorded one now. */
export const landChangedLiveV1=(root:string,snapshot:LandSnapshotV1):readonly string[]=>Object.freeze([...snapshot.hashes].filter(([file,hash])=>liveDigestV1(root,file)!==hash).map(([file])=>file).sort());

/** 🧬️ The staged paths whose content differs from the one a snapshot recorded: what a rebase onto a moved live tree merged into them. */
export const landChangedStagedV1=(changeset:LandChangesetV1,snapshot:Pick<LandSnapshotV1,"staged">):readonly string[]=>Object.freeze(changeset.entries.filter(entry=>snapshot.staged.get(entry.path)!==entry.after).map(entry=>entry.path).sort());

/** 🌊️ Whether the live tree moved under a landing since its gates ran: a staged base that is not the live file any more, or a live input file of a gate with another digest. A drift is settled by a rebase and a scoped recheck, never by running every gate again.
 * @see ./🧪️tests/🟦️.ts */
export const landDriftedV1=(root:string,changeset:LandChangesetV1,snapshot:LandSnapshotV1):boolean=>landBaseProblemsV1(root,changeset).length>0||landChangedLiveV1(root,snapshot).length>0;

/** 🎯️ The gates a recheck runs again: those with an input among the changed files (live files, and staged files a rebase merged anew) (the type check also stands for the dangling-import check, any stale test file for the `tests` gate), the lock check when a manifest or lock moved, the Rust gate and the latency check whenever anything changed. Nothing changed: nothing is stale. */
export function landRecheckScopeV1(snapshot:Pick<LandSnapshotV1,"inputs"|"rows">,changed:readonly string[]):LandRecheckScopeV1{
 const set=new Set(changed),stale=new Set<string>();
 if(set.size){
  stale.add("bench");
  for(const [key,files] of Object.entries(snapshot.inputs))if(files.includes(EVERY)||files.some(file=>set.has(file))){
   stale.add(key);
   if(key==="typecheck")stale.add("dangling-imports");
   if(key.startsWith("test:"))stale.add("tests");
  }
 }
 return {stale,previous:snapshot.rows};
}
