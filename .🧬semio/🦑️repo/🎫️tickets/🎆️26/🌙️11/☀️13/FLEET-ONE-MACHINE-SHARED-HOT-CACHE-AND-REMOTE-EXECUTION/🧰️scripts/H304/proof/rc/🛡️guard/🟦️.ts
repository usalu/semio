import {mkdirSync,readFileSync,readdirSync,renameSync,statSync,unlinkSync,writeFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import {interfaceDigestV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts";
import type {LandChangesetV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import {journalMachineV1} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📜️change-journal/🟦️.ts";
import {readRustPolicyV1,validateRustDocumentV1,type RustDecisionV1,type RustFailureV1,type RustGraphV1,type RustPolicyV1,type RustVerdictV1} from "../🟦️.ts";
import {rustTextV1,type RustLanguageV1} from "../📖️texts/🟦️.ts";

/** 🧾️ One held or refused change on the board: who wrote it, from which lane, which crate, when, the files and the failures that stopped it. */
export type RustHeldRowV1=Readonly<{id:string;kind:"refused"|"held";author:string;lane:string;title?:string;crate:string;atMs:number;reason?:string;files?:readonly string[];failures:readonly RustFailureV1[]}>;
/** 🗂️ The held record one machine publishes (`origins/<origin>/held.json`). */
export type RustHeldV1=Readonly<{version:1;origin:string;atMs:number;rows:readonly RustHeldRowV1[]}>;

const rules=readRustPolicyV1();

/** 🔐️ The interface digest of a crate: the masked-source digest of the unit-cache interface module over the files a dependant can observe, i.e. every `.rs` file outside `tests`, `benches` and `examples` (text without the bodies of plain functions that no dependant can see), the manifest and the build script (by their bytes). Equal digests mean no dependant can see a difference, so none can stop compiling; a file the mask cannot read or an `include!` makes the digest count the bytes, which only makes it more sensitive. It is not a key for reusing compiled output (a closure in a body renumbers items; that is the unit-cache's concern), only a bound on what dependants compile against. `files` are crate-relative names with their bytes (`null`: absent). */
export function rustInterfaceDigestV1(files:readonly Readonly<{name:string;bytes:Uint8Array|null}>[],limits:RustPolicyV1=rules):string{
 const seen=files.filter(file=>file.name===limits.manifestName||file.name===limits.buildScriptName||(file.name.endsWith(limits.rustExtension)&&!(limits.observableExclusions as readonly string[]).includes(file.name.split("/")[0]!)));
 return interfaceDigestV1(seen).digest;
}

/** 📂️ Reads the observable files of a crate directory (relative names with bytes), target and generated folders skipped, nested crates left out. */
export function rustCrateFilesV1(root:string,directory:string,graph:RustGraphV1,limits:RustPolicyV1=rules):readonly Readonly<{name:string;bytes:Uint8Array|null}>[]{
 const rows:{name:string;bytes:Uint8Array|null}[]=[];
 const walk=(relative:string):void=>{
  let names:string[];try{names=readdirSync(join(root,directory,relative));}catch{return;}
  for(const name of names.sort()){
   if(limits.excludedSegments.includes(name))continue;
   const next=relative===""?name:relative+"/"+name;
   try{
    if(statSync(join(root,directory,next)).isDirectory()){if(!graph.byDirectory.has(posix.join(directory,next)))walk(next);}
    else rows.push({name:next,bytes:readFileSync(join(root,directory,next))});
   }catch{}
  }
 };
 walk("");
 return rows;
}

/** 🤝️ Whether a crate is shared: declared in the policy, or with at least `directDependentsThreshold` direct dependents; `exempt` crates never are. */
export function rustSharedV1(graph:RustGraphV1,crate:string,limits:RustPolicyV1=rules):boolean{
 if((limits.shared.exempt as readonly string[]).includes(crate))return false;
 return (limits.shared.declared as readonly string[]).includes(crate)||(graph.reverse.get(crate)?.length??0)>=limits.shared.directDependentsThreshold;
}

/** ⚖️ What the replica does with a raw edit of a crate. Only a changed interface of a shared crate is ever held: an unchanged digest (a body edit) or a crate that is not shared flows as today. A shared crate with a changed interface is held until the dependents check answers: `passed` publishes, `failed` refuses (the pending change stays on the author's machine and goes on the board), `unverified` or no answer yet holds. */
export function rustDecideV1(input:Readonly<{shared:boolean;before:string;after:string;check?:"passed"|"failed"|"unverified"}>):RustDecisionV1{
 if(!input.shared||input.before===input.after)return "flow";
 return input.check==="passed"?"publish":input.check==="failed"?"refuse":"hold";
}

/** 📥️ Reads the held records of every origin; an unreadable, oversized, invalid or expired record is skipped, never an error. */
export function rustHeldReadV1(store:string,nowMs:number,limits:RustPolicyV1=rules):readonly RustHeldV1[]{
 const base=join(store,...limits.held.directory),records:RustHeldV1[]=[];let origins:string[];
 try{origins=readdirSync(base).sort();}catch{return records;}
 for(const origin of origins){
  try{
   const file=join(base,origin,limits.held.file);
   if(statSync(file).size>1048576)continue;
   const value=JSON.parse(readFileSync(file,"utf8"));
   if(validateRustDocumentV1("Held",value).length)continue;
   const rows=(value as RustHeldV1).rows.filter(row=>nowMs-row.atMs<=limits.held.timeToLiveMinutes*60000);
   if(rows.length)records.push({...(value as RustHeldV1),rows});
  }catch{}
 }
 return records;
}

/** 💾️ Adds a row to this machine's held record atomically (hidden temporary file, then rename): the newest rows stay, at most `maximumRows`, rows of the same id are replaced, expired rows are dropped. */
export function rustHeldWriteV1(store:string,origin:string,row:RustHeldRowV1,nowMs:number,limits:RustPolicyV1=rules):string{
 const file=join(store,...limits.held.directory,origin,limits.held.file);let rows:RustHeldRowV1[]=[];
 try{const old=JSON.parse(readFileSync(file,"utf8")) as RustHeldV1;if(validateRustDocumentV1("Held",old).length===0)rows=[...old.rows];}catch{}
 rows=[row,...rows.filter(old=>old.id!==row.id&&nowMs-old.atMs<=limits.held.timeToLiveMinutes*60000)].slice(0,limits.held.maximumRows);
 const record:RustHeldV1={version:1,origin,atMs:nowMs,rows},problems=validateRustDocumentV1("Held",record);
 if(problems.length)throw Error("rust-held-invalid:"+problems[0]);
 const temporary=`${file}.${process.pid}.tmp`;
 mkdirSync(dirname(file),{recursive:true});writeFileSync(temporary,JSON.stringify(record));renameSync(temporary,file);
 return file;
}

/** 🗑️ Removes a row by id from this machine's held record (the file is deleted when no row is left); a missing record is not an error. */
export function rustHeldRemoveV1(store:string,origin:string,id:string,nowMs:number,limits:RustPolicyV1=rules):void{
 const file=join(store,...limits.held.directory,origin,limits.held.file);let old:RustHeldV1;
 try{old=JSON.parse(readFileSync(file,"utf8")) as RustHeldV1;}catch{return;}
 if(validateRustDocumentV1("Held",old).length||!old.rows.some(row=>row.id===id))return;
 const rows=old.rows.filter(row=>row.id!==id),temporary=`${file}.${process.pid}.tmp`;
 if(!rows.length){try{unlinkSync(file);}catch{}return;}
 writeFileSync(temporary,JSON.stringify({version:1,origin,atMs:nowMs,rows}));renameSync(temporary,file);
}

/** 📣️ The board row of a landing the Rust gate stopped: the lane and title of the stage, the crate that changed (the first touched one), at most 20 of its files, why (`unverified` reason) and the failures, i.e. the dependents that no longer compile with their first error. */
export function rustRefusalRowV1(input:Readonly<{changeset:LandChangesetV1;verdict:RustVerdictV1;author:string;nowMs:number}>):RustHeldRowV1{
 const stage=input.changeset.stage;
 return {id:`${stage.lane}:${stage.id}`,kind:"refused",author:input.author,lane:stage.lane,title:stage.title.slice(0,200),crate:input.verdict.touched[0]??"(none)",atMs:input.nowMs,...input.verdict.reason===undefined?{}:{reason:input.verdict.reason},files:input.changeset.entries.slice(0,20).map(entry=>entry.path),failures:input.verdict.failures.slice(0,rules.gate.listedFailures)};
}

/** 📢️ Puts the outcome of the Rust gate on the board of this machine: a failed or unverified landing becomes a `refused` row (author, crate, failing dependents), a passed one removes the row its earlier attempts left. Best effort: a machine without a fleet store, or a fault while writing, changes nothing and never fails the landing. */
export function rustPublishOutcomeV1(input:Readonly<{root:string;environment:NodeJS.ProcessEnv;changeset:LandChangesetV1;verdict:RustVerdictV1;nowMs:number}>,limits:RustPolicyV1=rules):void{
 try{
  const machine=journalMachineV1(input.root,input.environment);
  if(machine===undefined)return;
  if(input.verdict.status==="passed")rustHeldRemoveV1(machine.store,machine.origin,`${input.changeset.stage.lane}:${input.changeset.stage.id}`,input.nowMs,limits);
  else rustHeldWriteV1(machine.store,machine.origin,rustRefusalRowV1({changeset:input.changeset,verdict:input.verdict,author:machine.origin,nowMs:input.nowMs}),input.nowMs,limits);
 }catch{}
}

/** 🖨️ Renders the held and refused changes of all machines as lines: the head with the count, one line per change (newest first) with kind, crate, author, lane, age and the first failure with the crate that broke. */
export function rustHeldLinesV1(records:readonly RustHeldV1[],nowMs:number,language:RustLanguageV1,limit:number=20):readonly string[]{
 const rows=records.flatMap(record=>record.rows.map(row=>({row,origin:record.origin}))).sort((a,b)=>b.row.atMs-a.row.atMs);
 if(!rows.length)return [rustTextV1(language,"held.none")];
 const age=(ms:number):string=>{const seconds=Math.max(0,Math.round((nowMs-ms)/1000));return seconds<90?`${seconds} s`:seconds<5400?`${Math.round(seconds/60)} min`:`${Math.round(seconds/3600)} h`;};
 return [rustTextV1(language,"held.head",{count:rows.length}),...rows.slice(0,limit).map(({row})=>{
  const failure=row.failures.find(item=>item.preexisting!==true)??row.failures[0],place=failure===undefined?"-":failure.crate+": "+(failure.error.code===undefined?"":failure.error.code+" ")+failure.error.message.split("\n")[0]!.slice(0,200)+(failure.error.file===undefined?"":" ("+failure.error.file+(failure.error.line===undefined?"":":"+failure.error.line)+")");
  return rustTextV1(language,"held.row",{kind:row.kind,crate:row.crate,author:row.author,lane:row.lane,age:age(row.atMs),first:place});
 })];
}
