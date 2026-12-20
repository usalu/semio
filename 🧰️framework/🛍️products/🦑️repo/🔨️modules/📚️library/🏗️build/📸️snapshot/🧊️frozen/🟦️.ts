import {createHash} from "node:crypto";
import {appendFileSync,closeSync,constants,copyFileSync,fstatSync,lstatSync,openSync,mkdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import manifestPolicy from "../📜️manifest/🔣️.json" with {type:"json"};
import policy from "../🔣️.json" with {type:"json"};
import {snapshotInClosureV1} from "../⏩️advance/🟦️.ts";
import {readUsedRecordV1,recordUsedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import {snapshotEnumerateV1,snapshotObservedFilesV1,snapshotLeasedDeltaV1,snapshotFingerprintV1,snapshotDigestV1,snapshotRequirePackedManifestV1,validateSnapshotDocumentV1,type SnapshotToolV1} from "../🟦️.ts";
import {SNAPSHOT_OWN_BACKUP_SUFFIX_V1,type SnapshotPolicyV1} from "../🪨️lane-store/🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

import {comparePhysicalSourceExtentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {snapshotRequireLeaseV1} from "../🔒️lease/🟦️.ts";
import {snapshotPackedExtentV1} from "./🗺️extent/🟦️.ts";

const rules=policy as SnapshotPolicyV1;
const place=(root:string,path:string):string=>join(root,...path.split("/"));
const bytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));
const hashOf=(file:string):string|null=>{try{return createHash("sha256").update(readFileSync(file)).digest("hex");}catch{return null;}};

/** 🧊️ What the command did to a lock file it may rewrite, judged against three contents: `keep` it did not write it, `adopt` it wrote it and the live file still holds what the snapshot held, `same` the live file already holds what it wrote, `conflict` someone else changed the live file meanwhile, `removed` it deleted it (a deletion never reaches the live tree). */
export type FrozenDecisionV1="keep"|"adopt"|"same"|"conflict"|"removed";

/** 🤝️ Decides what happens to one own-written file from the hashes of the frozen content, the content after the command and the live content now (`null` when the file is gone). */
export function frozenDecisionV1(frozen:string,after:string|null,live:string|null):FrozenDecisionV1{
 if(after===frozen)return "keep";
 if(after===null)return "removed";
 if(live===frozen)return "adopt";
 return live===after?"same":"conflict";
}

/** ⚖️ Whether a result still holds for the live tree: `void` when a file the command used changed (its live hash differs from the frozen one and is not what the command itself wrote back), `valid` otherwise, there is no third answer: a command that recorded no files is judged over the whole closure. Edits to files it never used do not appear in `live` and never count. */
export type FrozenVerdictV1=Readonly<{kind:"valid"|"void";used:number;changed:readonly string[]}>;

/** ⚖️ Compares the frozen hashes of the used files with their live hashes; a file whose live hash is the one the command wrote back is unchanged. The changed paths are sorted by UTF-8 bytes. */
export function frozenVerdictV1(frozen:ReadonlyMap<string,string|null>,live:ReadonlyMap<string,string|null>,adopted:ReadonlyMap<string,string>=new Map()):FrozenVerdictV1{
 const changed=[...frozen.keys()].sort(bytes).filter(path=>{const now=live.get(path)??null;return now!==(frozen.get(path)??null)&&!(adopted.has(path)&&adopted.get(path)===now);});
 return {kind:changed.length?"void":"valid",used:frozen.size,changed};
}

/** 🔖️ Adds paths (checkout-relative, `/`) to the record of files the running command used (the receipt directory named by the snapshot run); nothing happens outside a snapshot run. */
export const snapshotRecordUsedV1=recordUsedV1;

/** 📋️ Reads the record of used files; nothing when the command wrote none or it is not valid. */
export const snapshotReadUsedV1=readUsedRecordV1;

/** 🧲️ The lock files of a snapshot lane, saved before the command starts: where the copies are and the hash of each. */
export type FrozenOwnV1=Readonly<{directory:string;hashes:ReadonlyMap<string,string>}>;

const packedKeysV1=(file:string):Iterable<string>=>{try{return snapshotRequirePackedManifestV1(file).entries.column(0).keys();}catch{return [];}};

/** 🧲️ Saves the lane's own-writable files from its admitted cut before the child starts. */
export function snapshotFreezeOwnV1(request:Readonly<{base:string;lane:string;snapshotRoot:string;cut?:FrozenCutV1;owned?:readonly string[]}>,limits:SnapshotPolicyV1=rules):FrozenOwnV1{
 const names=new Set(limits.ownWrites.names),paths=new Set<string>(),directory=join(request.base,request.lane+SNAPSHOT_OWN_BACKUP_SUFFIX_V1),hashes=new Map<string,string>();
 const known=request.owned??request.cut?.prints.keys()??packedKeysV1(join(request.base,request.lane+"."+limits.storage.manifestFile));
 for(const path of known)if(names.has(path.slice(path.lastIndexOf("/")+1)))paths.add(path);
 rmSync(directory,{recursive:true,force:true});
 for(const path of [...paths].sort(bytes)){
  const from=place(request.snapshotRoot,path),to=place(directory,path);
  try{
   const stat=lstatSync(from);
   if(!stat.isFile()||stat.size>limits.ownWrites.maximumBytes)continue;
   mkdirSync(dirname(to),{recursive:true});copyFileSync(from,to,constants.COPYFILE_FICLONE);
   const hash=hashOf(to);if(hash!==null)hashes.set(path,hash);
  }catch{}
 }
 return {directory,hashes};
}

/** 🏁️ What happened to the command's own writes: the files written back to the live tree with their new hash, the files the live tree already held, the files someone else changed meanwhile, the files the command deleted, the snapshot files put back to the frozen content. */
export type FrozenAdoptionV1=Readonly<{adopted:ReadonlyMap<string,string>;same:readonly string[];conflicts:readonly string[];removed:readonly string[];restored:readonly string[]}>;

/** 🏁️ Settles the lock files after the command: a file it rewrote goes to the live tree when the live file still holds the frozen content (atomically: a hidden file beside it, then a rename), and every rewritten snapshot file is put back to the frozen content, so the snapshot still equals its digest and its own write never counts as an outside edit. A failure on one file makes it a conflict and never reaches the exit code. */
export function snapshotAdoptOwnV1(request:Readonly<{liveRoot:string;snapshotRoot:string;frozen:FrozenOwnV1}>,limits:SnapshotPolicyV1=rules):FrozenAdoptionV1{
 const adopted=new Map<string,string>(),same:string[]=[],conflicts:string[]=[],removed:string[]=[],restored:string[]=[];
 for(const [path,frozen] of request.frozen.hashes){
  const inside=place(request.snapshotRoot,path),outside=place(request.liveRoot,path),saved=place(request.frozen.directory,path),after=hashOf(inside);
  try{
   let decision=frozenDecisionV1(frozen,after,hashOf(outside));
   if(decision==="adopt"&&lstatSync(inside).size>limits.ownWrites.maximumBytes)decision="conflict";
   if(decision==="adopt"){const temporary=`${outside}.own-${process.pid}`;copyFileSync(inside,temporary);renameSync(temporary,outside);adopted.set(path,after!);}
   else if(decision==="same")same.push(path);else if(decision==="conflict")conflicts.push(path);else if(decision==="removed")removed.push(path);
   if(decision!=="keep"){const temporary=`${inside}.own-${process.pid}`;copyFileSync(saved,temporary);renameSync(temporary,inside);restored.push(path);}
  }catch{conflicts.push(path);}
 }
 rmSync(request.frozen.directory,{recursive:true,force:true});
 return {adopted,same,conflicts,removed,restored};
}

/** 🗺️ What the frozen cut held per file: the identity string of every file as the capture recorded it, the content hash of the files it knows. */
export type FrozenCutV1=Readonly<{prints:ReadonlyMap<string,string>;hashes:ReadonlyMap<string,string|null>}>;

/** 🗺️ Reads the immutable cut recorded for this lane at acquisition. */
export function snapshotCutV1(base:string,lane:string,limits:SnapshotPolicyV1=rules):FrozenCutV1&{lockfiles:ReadonlyMap<string,string|null>}{
 return readCutV1(join(base,lane+"."+limits.storage.manifestFile));
}

function readCutV1(source:string|number):FrozenCutV1&{lockfiles:ReadonlyMap<string,string|null>}{
 const {entries}=snapshotRequirePackedManifestV1(source),lockfiles=new Map<string,string|null>(),hashes=entries.column(1);
 for(const path of entries.keysWithBasename(manifestPolicy.lockfiles))lockfiles.set(path,hashes.get(path)!);
 return {prints:entries.column(0) as ReadonlyMap<string,string>,hashes,lockfiles};
}

type HeldLane=Readonly<{base:string;lane:string;release:()=>void}>;

/** 📌️ Holds the admitted file independently of subsequent atomic replacement of its lane path. */
export function snapshotHoldCutV1(path:string){
 const handle=openSync(path,"r");
 let pinned:import("node:fs").BigIntStats;
 try{pinned=fstatSync(handle,{bigint:true});}catch(error){closeSync(handle);throw error;}
 let cached:ReturnType<typeof readCutV1>|undefined,closed=false;
 const requireOpen=()=>{if(closed)throw refuseBuildV1("failed","snapshot.snapshot-cut-closed");};
 const same=(live:typeof pinned|undefined)=>live!==undefined&&live.dev===pinned.dev&&live.ino===pinned.ino&&live.size===pinned.size&&live.mtimeNs===pinned.mtimeNs;
 const current=()=>{
  try{return same(statSync(path,{bigint:true,throwIfNoEntry:false}));}catch{return false;}
 };
 const requireBound=()=>{if(!same(fstatSync(handle,{bigint:true})))throw refuseBuildV1("failed","snapshot.snapshot-manifest-changed");};
 const requireHeld=(lease:HeldLane,signal:AbortSignal,limits:SnapshotPolicyV1)=>{
  signal.throwIfAborted();requireOpen();requireBound();
  if(resolve(path)!==resolve(lease.base,lease.lane+"."+limits.storage.manifestFile))throw refuseBuildV1("invalid","snapshot.actual-held-snapshot-lease-required");
  snapshotRequireLeaseV1(lease.release,lease.base,lease.lane,limits.storage.lockSuffix);
  const physical=lstatSync(path,{bigint:true,throwIfNoEntry:false});
  if(!physical?.isFile()||physical.nlink!==1n||physical.ctimeNs!==pinned.ctimeNs||!same(physical))throw refuseBuildV1("failed","snapshot.snapshot-manifest-changed");
 };
 return {
  read(){
   requireOpen();if(cached)return cached;
   requireBound();const result=readCutV1(handle);requireBound();return cached=result;
  },
  dropRead(){cached=undefined;},
  async inspect<T>(run:(path:string)=>Promise<T>,signal?:AbortSignal):Promise<T|undefined>{
   signal?.throwIfAborted();requireOpen();if(!current())return undefined;
   try{const result=await run(path);return current()?result:undefined;}
   catch(error){if(signal?.aborted||current())throw error;return undefined;}
  },
  async extent(lease:HeldLane,selection:unknown,signal:AbortSignal,limits:SnapshotPolicyV1=rules){
   const check=()=>requireHeld(lease,signal,limits);
   check();
   const packed=snapshotRequirePackedManifestV1(handle),entries=await snapshotPackedExtentV1(packed.entries,selection,signal);
   const binding=entries&&Object.freeze({lane:lease.lane,manifestDigest:packed.digest()});
   check();
   return binding&&Object.freeze({version:1 as const,binding,entries:entries!});
  },
  async physicalExtent(lease:HeldLane,selection:unknown,expectedDigest:string,signal:AbortSignal,limits:SnapshotPolicyV1=rules){
   const check=()=>requireHeld(lease,signal,limits);
   check();
   if(!/^sha256:[a-f0-9]{64}$/u.test(expectedDigest))return;
   const packed=snapshotRequirePackedManifestV1(handle),entries=await snapshotPackedExtentV1(packed.entries,selection,signal);
   if(!entries){check();return;}
   const hashes=packed.entries.column(1);
   for(const hash of hashes.values())if(typeof hash!=="string"){check();return;}
   const sourceDigest=snapshotDigestV1(hashes as ReadonlyMap<string,string>,packed.entries.column(0) as ReadonlyMap<string,string>);
   if(sourceDigest!==expectedDigest){check();return;}
   const root=resolve(lease.base,lease.lane),physical=join(realpathSync(lease.base),lease.lane);
   if(!await comparePhysicalSourceExtentV1(root,physical,entries,signal,check)){check();return;}
   const binding=Object.freeze({lane:lease.lane,manifestDigest:packed.digest()});
   check();
   return Object.freeze({version:1 as const,binding,entries,sourceDigest});
  },
  close(){if(!closed){closed=true;closeSync(handle);}}
 };
}

/** ⚖️ The verdict over the whole closure, for a command that recorded no files: every file whose live identity differs from the cut (or that appeared or vanished) counts as changed, except a lock file the command wrote back itself. Never `unknown`. */
export function snapshotWholeVerdictV1(request:Readonly<{liveRoot:string;cut:Pick<FrozenCutV1,"prints">;heavyMembers:readonly string[];adopted:ReadonlyMap<string,string>}>,limits:SnapshotPolicyV1=rules,live:Awaited<ReturnType<typeof snapshotObservedFilesV1>>=snapshotEnumerateV1(request.liveRoot,request.heavyMembers,limits)):FrozenVerdictV1{
 const changed:string[]=[];
 for(const [path,stat] of live)if(request.cut.prints.get(path)!==(typeof stat==="string"?stat:snapshotFingerprintV1(stat))&&!(request.adopted.has(path)&&hashOf(place(request.liveRoot,path))===request.adopted.get(path)))changed.push(path);
 for(const path of request.cut.prints.keys())if(!live.has(path))changed.push(path);
 return {kind:changed.length?"void":"valid",used:request.cut.prints.size,changed:changed.sort(bytes)};
}

type WholeSelectionV1=Readonly<{liveRoot:string;readCut:()=>Pick<FrozenCutV1,"prints">;files?:number;reference?:ReturnType<typeof snapshotHoldCutV1>;heavyMembers:readonly string[];adopted:ReadonlyMap<string,string>}>;

async function judgeWholeV1(request:WholeSelectionV1,limits:SnapshotPolicyV1,signal?:AbortSignal):Promise<FrozenVerdictV1>{
 if(request.reference){
  const delta=await request.reference.inspect(path=>snapshotLeasedDeltaV1(request.liveRoot,request.heavyMembers,limits,path,signal),signal);
  if(delta){
   const changed=delta.todo.filter(path=>!request.adopted.has(path)||hashOf(place(request.liveRoot,path))!==request.adopted.get(path));
   return {kind:changed.length||delta.gone.length?"void":"valid",used:request.files??request.readCut().prints.size,changed:changed.concat(delta.gone).sort(bytes)};
  }
 }
 return snapshotWholeVerdictV1({...request,cut:request.readCut()},limits,await snapshotObservedFilesV1(request.liveRoot,request.heavyMembers,limits,signal));
}

/** ⚖️ Judges one finished command: the files it recorded as used (those outside the closure, such as the excluded memos of the offload, never count) are hashed in the snapshot and on the live tree and compared by {@link frozenVerdictV1}; a command that recorded none is judged over the whole closure by {@link snapshotWholeVerdictV1}, so the answer is always `valid` or `void`. */
export async function snapshotJudgeV1(request:Readonly<{liveRoot:string;snapshotRoot:string;usedFile:string;adopted:ReadonlyMap<string,string>;readCut:()=>FrozenCutV1;files?:number;reference?:ReturnType<typeof snapshotHoldCutV1>;heavyMembers:readonly string[];environment?:NodeJS.ProcessEnv}>,limits:SnapshotPolicyV1=rules,signal?:AbortSignal):Promise<FrozenVerdictV1>{
 signal?.throwIfAborted();
 const recorded=snapshotReadUsedV1(request.usedFile);
 if(recorded===undefined||recorded.length===0)return judgeWholeV1(request,limits,signal);
 const paths=recorded.filter(path=>snapshotInClosureV1(path,request.heavyMembers,limits));
 const {recordedSnapshotHashesV1}=await import("../🧮️digest/📁️files/🟦️.ts");
 const [frozen,live]=await recordedSnapshotHashesV1(request.snapshotRoot,request.liveRoot,paths,signal??new AbortController().signal,request.environment??process.env);
 return frozenVerdictV1(frozen,live,request.adopted);
}

/** 👁️ Judges a command that keeps running in this process (`run`, `run-many`): the admitted fingerprints are retained and the returned function, called when the process exits, compares the live tree with it over the whole closure and appends the ledger row. A command shorter than the declared seconds costs nothing at exit. */
export function snapshotWatchV1(request:Readonly<{liveRoot:string;base:string;files:number;manifest:string;command:string;digest:string;heavyMembers:readonly string[];notice:(key:"verdict.valid"|"verdict.void",values:Readonly<Record<string,string|number>>)=>void;now?:()=>number}>,limits:SnapshotPolicyV1=rules):Readonly<{exit():void;discard():void;finish(signal?:AbortSignal):Promise<void>}>{
 const now=request.now??Date.now,startedMs=now();
 const reference=snapshotHoldCutV1(request.manifest);
 const selection=()=>({liveRoot:request.liveRoot,cut:reference.read(),heavyMembers:request.heavyMembers,adopted:new Map<string,string>()});
 let settled=false,closed=false;
 const close=()=>{if(!closed){closed=true;reference.close();}};
 const due=()=>!closed&&request.files>0&&now()-startedMs>=limits.ledger.exitJudgeMinimumSeconds*1000;
 const publish=(verdict:FrozenVerdictV1)=>{
  if(settled)return;
  settled=true;
  if(verdict.kind==="valid")request.notice("verdict.valid",{used:verdict.used});
  else request.notice("verdict.void",{used:verdict.used,changed:verdict.changed.length,first:verdict.changed[0]??"-"});
  snapshotLedgerAppendV1(join(request.base,limits.ledger.file),{version:1,atMs:now(),command:request.command,digest:request.digest,verdict:verdict.kind as "valid"|"void",used:verdict.used,changed:verdict.changed.length,...verdict.changed.length?{first:verdict.changed.slice(0,limits.ledger.firstExamples)}:{},adopted:0,conflicts:0,seconds:Math.round((now()-startedMs)/10)/100},limits);
 };
 return {
  discard:close,
  exit(){try{if(due())publish(snapshotWholeVerdictV1(selection(),limits));}finally{close();}},
  async finish(signal){
   try{
    if(!due())return;
    const delta=await reference.inspect(path=>snapshotLeasedDeltaV1(request.liveRoot,request.heavyMembers,limits,path,signal),signal);
    if(delta){
     const changed=delta.todo.concat(delta.gone).sort(bytes);
     publish({kind:changed.length?"void":"valid",used:request.files,changed});return;
    }
    publish(snapshotWholeVerdictV1(selection(),limits,await snapshotObservedFilesV1(request.liveRoot,request.heavyMembers,limits,signal)));
   }finally{close();}
  }
 };
}

/** 📌️ Pins the tool code of a run: the SHA-256 of the entry file as the snapshot holds it, with the runtime that runs it; nothing when the entry is not in the snapshot. */
export function snapshotToolPinV1(snapshotRoot:string,entry:string):SnapshotToolV1|undefined{
 const sha256=hashOf(place(snapshotRoot,entry));
 return sha256===null?undefined:{entry,sha256,runtime:process.versions.bun!==undefined?"bun "+process.versions.bun:"node "+process.version};
}

/** 📒️ One finished command in the ledger: how it ended for the live tree, how many files it used and how many of them changed, its own lock writes and how long it ran. */
export type FrozenLedgerRowV1=Readonly<{version:1;atMs:number;command:string;digest:string;tool?:string;verdict:"valid"|"void";used:number;changed:number;first?:readonly string[];adopted:number;conflicts:number;seconds:number}>;

/** 📒️ Appends one row to the ledger (a JSON line; an invalid row is dropped); the file is cut to the newest `keep` rows once it holds twice as many. */
export function snapshotLedgerAppendV1(file:string,row:FrozenLedgerRowV1,limits:SnapshotPolicyV1=rules):void{
 if(validateSnapshotDocumentV1("LedgerRow",row).length)return;
 mkdirSync(dirname(file),{recursive:true});
 appendFileSync(file,JSON.stringify(row)+"\n");
 const lines=readFileSync(file,"utf8").split("\n").filter(line=>line!=="");
 if(lines.length>2*limits.ledger.keep){const temporary=`${file}.${process.pid}.tmp`;writeFileSync(temporary,lines.slice(-limits.ledger.keep).join("\n")+"\n");renameSync(temporary,file);}
}

/** 📊️ How often commands ended valid or void, the lock files written back and the conflicts, in total and per command. */
export type FrozenLedgerSummaryV1=Readonly<{runs:number;valid:number;void:number;adopted:number;conflicts:number;byCommand:Readonly<Record<string,Readonly<{runs:number;void:number}>>>}>;

/** 📊️ Reads the ledger back (rows that are not valid are skipped). */
export function snapshotLedgerSummaryV1(file:string):FrozenLedgerSummaryV1{
 const total={runs:0,valid:0,void:0,adopted:0,conflicts:0},byCommand:Record<string,{runs:number;void:number}>={};
 let text="";try{text=readFileSync(file,"utf8");}catch{}
 for(const line of text.split("\n")){
  if(line==="")continue;
  let row:FrozenLedgerRowV1;try{row=JSON.parse(line);}catch{continue;}
  if(validateSnapshotDocumentV1("LedgerRow",row).length)continue;
  total.runs++;total[row.verdict]++;total.adopted+=row.adopted;total.conflicts+=row.conflicts;
  const entry=byCommand[row.command]??={runs:0,void:0};entry.runs++;if(row.verdict==="void")entry.void++;
 }
 return {...total,byCommand};
}
