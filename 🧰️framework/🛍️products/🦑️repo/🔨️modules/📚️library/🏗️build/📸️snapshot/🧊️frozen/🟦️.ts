import {createHash} from "node:crypto";
import {appendFileSync,constants,copyFileSync,lstatSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {snapshotBasePathsV1,snapshotInClosureV1} from "../⏩️advance/🟦️.ts";
import {readUsedRecordV1,recordUsedV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📋️used-record/🟦️.ts";
import {snapshotEnumerateV1,snapshotFingerprintV1,snapshotReadManifestV1,validateSnapshotDocumentV1,type ManifestV1,type SnapshotPolicyV1,type SnapshotToolV1} from "../🟦️.ts";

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

/** 🔖️ Adds paths (checkout-relative, `/`) to the record of files the running command used (the file the snapshot run names in its environment); nothing happens outside a snapshot run. */
export const snapshotRecordUsedV1=recordUsedV1;

/** 📋️ Reads the record of used files; nothing when the command wrote none or it is not valid. */
export const snapshotReadUsedV1=readUsedRecordV1;

/** 🧲️ The lock files of a snapshot lane, saved before the command starts: where the copies are and the hash of each. */
export type FrozenOwnV1=Readonly<{directory:string;hashes:ReadonlyMap<string,string>}>;

/** 🧲️ Saves the own-writable files (the policy's lock file names) of the lane's snapshot before the command starts: the paths come from the manifests the capture wrote (the lane's and the persistent base's), so no tree is walked. */
export function snapshotFreezeOwnV1(request:Readonly<{base:string;lane:string;snapshotRoot:string}>,limits:SnapshotPolicyV1=rules):FrozenOwnV1{
 const names=new Set(limits.ownWrites.names),paths=new Set<string>(),directory=join(request.base,request.lane+".frozen"),hashes=new Map<string,string>();
 for(const manifest of [join(request.base,request.lane+"."+limits.storage.manifestFile),snapshotBasePathsV1(request.base,limits).manifest])
  for(const path of Object.keys(snapshotReadManifestV1(manifest).entries))if(names.has(path.split("/").at(-1)!))paths.add(path);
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

/** 🗺️ Reads the cut of a lane at the start of a command: the lane's manifest, else the persistent base's. */
export function snapshotCutV1(base:string,lane:string,limits:SnapshotPolicyV1=rules):FrozenCutV1{
 const own=snapshotReadManifestV1(join(base,lane+"."+limits.storage.manifestFile)),manifest:ManifestV1=Object.keys(own.entries).length?own:snapshotReadManifestV1(snapshotBasePathsV1(base,limits).manifest);
 return {prints:new Map(Object.entries(manifest.entries).map(([path,row])=>[path,row[0]] as const)),hashes:new Map(Object.entries(manifest.entries).map(([path,row])=>[path,row[1]] as const))};
}

/** ⚖️ The verdict over the whole closure, for a command that recorded no files: every file whose live identity differs from the cut (or that appeared or vanished) counts as changed, except a lock file the command wrote back itself. Never `unknown`. */
export function snapshotWholeVerdictV1(request:Readonly<{liveRoot:string;cut:FrozenCutV1;heavyMembers:readonly string[];adopted:ReadonlyMap<string,string>}>,limits:SnapshotPolicyV1=rules):FrozenVerdictV1{
 const live=snapshotEnumerateV1(request.liveRoot,request.heavyMembers,limits),changed:string[]=[];
 for(const [path,stat] of live)if(request.cut.prints.get(path)!==snapshotFingerprintV1(stat)&&!(request.adopted.has(path)&&hashOf(place(request.liveRoot,path))===request.adopted.get(path)))changed.push(path);
 for(const path of request.cut.prints.keys())if(!live.has(path))changed.push(path);
 return {kind:changed.length?"void":"valid",used:request.cut.prints.size,changed:changed.sort(bytes)};
}

/** ⚖️ Judges one finished command: the files it recorded as used (those outside the closure, such as the excluded memos of the offload, never count) are hashed in the snapshot and on the live tree and compared by {@link frozenVerdictV1}; a command that recorded none is judged over the whole closure by {@link snapshotWholeVerdictV1}, so the answer is always `valid` or `void`. */
export function snapshotJudgeV1(request:Readonly<{liveRoot:string;snapshotRoot:string;usedFile:string;adopted:ReadonlyMap<string,string>;cut:FrozenCutV1;heavyMembers:readonly string[]}>,limits:SnapshotPolicyV1=rules):FrozenVerdictV1{
 const recorded=snapshotReadUsedV1(request.usedFile);
 if(recorded===undefined||recorded.length===0)return snapshotWholeVerdictV1(request,limits);
 const paths=recorded.filter(path=>snapshotInClosureV1(path,request.heavyMembers,limits));
 const frozen=new Map(paths.map(path=>[path,hashOf(place(request.snapshotRoot,path))] as const)),live=new Map(paths.map(path=>[path,hashOf(place(request.liveRoot,path))] as const));
 return frozenVerdictV1(frozen,live,request.adopted);
}

/** 👁️ Judges a command that keeps running in this process (`run`, `run-many`): the cut is read now, and the returned function, called when the process exits, compares the live tree with it over the whole closure and appends the ledger row. A command shorter than the declared seconds costs nothing at exit. */
export function snapshotWatchV1(request:Readonly<{liveRoot:string;base:string;lane:string;command:string;digest:string;heavyMembers:readonly string[];notice:(key:"verdict.valid"|"verdict.void",values:Readonly<Record<string,string|number>>)=>void;now?:()=>number}>,limits:SnapshotPolicyV1=rules):()=>void{
 const now=request.now??Date.now,startedMs=now(),cut=snapshotCutV1(request.base,request.lane,limits);
 return ()=>{
  if(now()-startedMs<limits.ledger.exitJudgeMinimumSeconds*1000||cut.prints.size===0)return;
  const verdict=snapshotWholeVerdictV1({liveRoot:request.liveRoot,cut,heavyMembers:request.heavyMembers,adopted:new Map()},limits);
  request.notice(verdict.kind==="valid"?"verdict.valid":"verdict.void",{used:verdict.used,changed:verdict.changed.length,first:verdict.changed[0]??"-"});
  snapshotLedgerAppendV1(join(request.base,limits.ledger.file),{version:1,atMs:now(),command:request.command,digest:request.digest,verdict:verdict.kind as "valid"|"void",used:verdict.used,changed:verdict.changed.length,...verdict.changed.length?{first:verdict.changed.slice(0,limits.ledger.firstExamples)}:{},adopted:0,conflicts:0,seconds:Math.round((now()-startedMs)/10)/100},limits);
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
