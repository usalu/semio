import{spawnSync}from"node:child_process";
import{existsSync,linkSync,lstatSync,readdirSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync}from"node:fs";
import{basename,dirname,join}from"node:path";
import{freshWriteV1,heldLeasesV1,leaseDatabaseNameV1,PARTITION_USE_POLICY_V1,partitionUseV1,systemPartitionPortsV1,type PartitionHolderV1,type PartitionPortsV1,type PartitionUseV1}from"../🔎️holders/🟨️.mjs";
import{bindCatalogV1,CATALOG_LANGUAGES_V1,textV1,type TextValuesV1}from"../../🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{isRepoErrorV1,repoErrorV1,type RepoErrorV1}from"../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import catalog from"./📖️texts/🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import cache from"../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json"with{type:"json"};

/** 🏷️ The authored form of the note beside a set-aside folder.
 * @see ./🧬️schema/🔣️.json */
export const PARTITION_ORIGIN_FORM_V1=schema.definitions.OriginForm.const;
/** 🧭️ Which step sets a folder aside and why. */
export type PartitionOriginV1=Readonly<{step:string;cause:"stray-write"|"torn-receiver"|"unpublished-birth"|"emergency"}>;

/** 📖️ The texts of a stay, English and German.
 * @see ./📖️texts/🔣️.json */
export const PARTITION_MOVE_TEXTS_V1=bindCatalogV1("partition-move",catalog);

/** 🚚️ One move of partition content as its mover does it: `from` is the partition directory, `to` where the content goes, `origin` what the note beside `to` says once the content lies there, `taken` lists the old names that exist (again); `back` undoes what `move` did and is only called while `taken` is empty. `own` is the lease resource the mover itself holds: neither it nor whoever waits for it works in the partition. `noLooseFiles` says that the partition holds no loose file ({@link partitionHoldsNoLooseFilesV1}), so that the first question counts only who is there now and no earlier write (from the next millisecond on, because file times are finer than the clock). */
export type PartitionMoveV1=Readonly<{from:string;to:string;own?:string;noLooseFiles?:boolean;origin?:PartitionOriginV1;move():void;back():void;taken():readonly string[]}>;
/** 🔌️ What a guarded move asks of the machine: the shared check, the clock and the output; a test replaces them. */
export type PartitionMovePortsV1=Readonly<{use(request:Readonly<{paths:readonly string[];writesSinceMs?:number;own?:string}>):PartitionUseV1;now():number;say(line:string):void;warn?(line:string):void}>;
/** 🛑️ Why content stays where it is (or, `created-again`, lies at both places): a message of the partition-move catalog and its values. */
export type PartitionMoveStayV1=Readonly<{key:Extract<keyof typeof catalog.messages,`content-stays-${string}`>;values:TextValuesV1}>;
/** ⚖️ The content moved, or it did not and here is why. */
export type PartitionMoveAnswerV1=Readonly<{moved:true}>|Readonly<{moved:false}>&PartitionMoveStayV1;

const RANK:readonly PartitionHolderV1["by"][]=["open-file","working-directory","lock","lease","recent-write"];

/** 🗨️ The one line of a stay, English and German. */
export const partitionMoveLineV1=(stay:PartitionMoveStayV1):string=>CATALOG_LANGUAGES_V1.map(language=>textV1(PARTITION_MOVE_TEXTS_V1.catalog,stay.key,language,stay.values)).join(" / ");
/** 🚨️ The typed refusal of a stay, for a mover whose caller must not go on. */
export const refusePartitionMoveV1=(stay:PartitionMoveStayV1):RepoErrorV1=>repoErrorV1(PARTITION_MOVE_TEXTS_V1,"failed",stay.key,stay.values);
/** 🔎️ Whether a caught value is such a refusal. */
export const isPartitionMoveRefusalV1=(error:unknown):boolean=>isRepoErrorV1(error)&&error.key.startsWith(PARTITION_MOVE_TEXTS_V1.id+".");

/** 👥️ Names who is in the way: the strongest holder of the answer and how many further ones there are, or why the answer is not known. */
function stayV1(directory:string,use:Exclude<PartitionUseV1,{state:"free"}>):PartitionMoveStayV1{
 if(use.state==="unknown")return{key:"content-stays-unchecked",values:{directory,reason:use.reason}};
 const[holder,...rest]=[...use.holders].sort((left,right)=>RANK.indexOf(left.by)-RANK.indexOf(right.by)),who=(row:PartitionHolderV1):string=>String(row.pid??row.by+row.path),path=holder!.path;
 if(holder!.by==="recent-write"){const age=holder!.ageMs??0;return{key:"content-stays-written",values:{directory,path,minutes:Math.floor(age/60000),again:Math.max(1,Math.ceil((PARTITION_USE_POLICY_V1.quietMilliseconds-age)/60000))}};}
 return{key:`content-stays-${holder!.by==="lock"||holder!.by==="lease"?holder!.by:"process"}`,values:{directory,path,pid:holder!.pid??"-",command:holder!.command??"-",more:new Set(rest.map(who).filter(other=>other!==who(holder!))).size}};
}

/** 🔒️ The live leases of one checkout without `own`: its database is never looked at, and its queue, which holds the ticket of the mover and of everybody waiting behind it, does not count; every other lease counts, also one of this process. A lease database is read by another process, because under POSIX advisory locks closing any descriptor of a file drops the locks this process holds on it.
 * @see https://www.sqlite.org/howtocorrupt.html#_posix_advisory_locks_canceled_by_a_separate_thread_doing_close_ */
function partitionLeasesV1(own:string|undefined):PartitionPortsV1["leases"]{
 const database=own===undefined?undefined:leaseDatabaseNameV1(own),queue=database?.replace(/\.sqlite$/u,"");
 return(worktree,rows,now)=>{
  const found=heldLeasesV1(worktree,PARTITION_USE_POLICY_V1 as never,{
   open:()=>(rows as readonly Readonly<{path:string}>[]).filter(row=>basename(row.path).replace(/-(journal|wal|shm)$/u,"")!==database),
   exists:(path:string)=>existsSync(path),
   device:(path:string)=>{try{return lstatSync(path).dev;}catch{return undefined;}},
   readKnown:(path:string)=>{const read=spawnSync("cat",[path],{encoding:"utf8",timeout:10_000,maxBuffer:64*2**20});return read.status===0?read.stdout:null;},
   listKnown:(path:string)=>{try{return readdirSync(path,{withFileTypes:true});}catch{return null;}},
   mtime:(path:string)=>{try{return statSync(path).mtimeMs;}catch{return 0;}}
  }as never,now);
  return found&&{held:found.held.filter(resource=>resource!==own),queued:found.queued.filter(name=>name!==queue&&name!==own),owners:(found as unknown as{owners:readonly Readonly<{resource:string;pid:number;command:string}>[]}).owners.filter(owner=>owner.resource!==own)};
 };
}

/** 💽️ The image of a partition, its anchor and its receipt: nobody writes them between two calls unless the image is attached or mounted, which shows as a holder or is walked as files. */
const IMAGE_FILES:readonly string[]=[PARTITION_USE_POLICY_V1.leaseMountedBacking,PARTITION_USE_POLICY_V1.leaseDirectoryBacking,PARTITION_USE_POLICY_V1.leaseReceipt];

/** 🪹️ Whether a partition holds no loose file: beside its image files only folders, system markers and the entries `beside` names, and nothing on another device, so nothing is mounted in it. Loose files are the only content somebody writes between two calls. */
export function partitionHoldsNoLooseFilesV1(directory:string,beside:readonly string[]=[],deviceOf:(path:string)=>number=path=>lstatSync(path).dev):boolean{
 const device=deviceOf(directory),ignored:readonly string[]=PARTITION_USE_POLICY_V1.ignoredEntries;
 const bare=(path:string,top:boolean):boolean=>readdirSync(path).every(name=>{if(ignored.includes(name)||top&&beside.includes(name))return true;const child=join(path,name),row=lstatSync(child);return row.isDirectory()?deviceOf(child)===device&&bare(child,false):top&&row.isFile()&&(IMAGE_FILES.includes(name)||name.endsWith(PARTITION_ORIGIN_FORM_V1.suffix));});
 return bare(directory,true);
}

/** 📄️ The origin notes directly in a folder: bookkeeping of a move, no content somebody writes. */
const originNotesV1=(folder:string):string[]=>{try{return readdirSync(folder).filter(name=>name.endsWith(PARTITION_ORIGIN_FORM_V1.suffix));}catch{return[];}};

/** 🏷️ The id the cache policy gives the partition in `directory`; `undefined` for a folder that is no partition directly below a `.cache/b`. */
export function partitionIdV1(directory:string):string|undefined{
 const base=dirname(directory);
 if(basename(base)!=="b"||basename(dirname(base))!==".cache")return undefined;
 return Object.entries(cache.partitions).find(([,row])=>row.directory===".cache/b/"+basename(directory))?.[0];
}

/** 📝️ Writes `<to>.origin.json` beside a set-aside folder, never inside it, whole or not at all; a note that cannot be written is told in one line and changes nothing else. */
function noteOriginV1(move:PartitionMoveV1,ports:PartitionMovePortsV1):void{
 if(move.origin===undefined)return;
 const note=move.to+PARTITION_ORIGIN_FORM_V1.suffix,draft=note+"."+process.pid,partition=partitionIdV1(move.from);
 try{
  writeFileSync(draft,JSON.stringify({version:PARTITION_ORIGIN_FORM_V1.version,step:move.origin.step,cause:move.origin.cause,...partition===undefined?{}:{partition},atMs:ports.now()})+"\n",{flag:"wx"});
  renameSync(draft,note);
 }catch(error){
  try{rmSync(draft,{force:true});}catch{}
  const values={note,reason:String((error as NodeJS.ErrnoException).code??(error as Error).message)};
  (ports.warn??(line=>{process.stderr.write(line+"\n");}))(CATALOG_LANGUAGES_V1.map(language=>textV1(PARTITION_MOVE_TEXTS_V1.catalog,"origin-note-unwritten",language,values)).join(" / "));
 }
}

/** 🔌️ The real ports. The question about recent writes of the full quiet time skips the image files, so the age of the content decides and not that of the image; the question after a move counts them. They say nothing by default, because a mover whose stay refuses lets its caller say the line. */
export function systemPartitionMovePortsV1(say:(line:string)=>void=()=>{},machine:PartitionPortsV1=systemPartitionPortsV1):PartitionMovePortsV1{
 const written:PartitionPortsV1["written"]=(paths,quietMs,deadline,sinceMs)=>sinceMs===undefined?freshWriteV1(paths,{quietMs,deadline,now:machine.now,policy:{...PARTITION_USE_POLICY_V1,bookkeepingFiles:[...PARTITION_USE_POLICY_V1.bookkeepingFiles,...IMAGE_FILES,...paths.flatMap(originNotesV1)]}as never}):machine.written(paths,quietMs,deadline,sinceMs);
 return{use:({own,...request})=>partitionUseV1(request,{...machine,written,leases:partitionLeasesV1(own)}),now:machine.now,say};
}

/** 🔙️ Puts one moved entry back and fails where its old name exists again: a folder rename refuses a file and a folder with content (an empty folder is replaced and holds nothing), a file is linked, which refuses every existing name. */
export function restorePartitionEntryV1(from:string,to:string):void{if(lstatSync(from).isDirectory())renameSync(from,to);else{linkSync(from,to);unlinkSync(from);}}

/** 🧳️ Whether the path exists, as `taken` of a mover asks. */
export const partitionNameTakenV1=(path:string):boolean=>lstatSync(path,{throwIfNoEntry:false})!==undefined;

/** 🛡️ Moves content of a partition only while nobody works in it: the shared check must answer `free` before, and `free` again for the old and the new path counting only writes after the move began, else the content moves back. The move waits two milliseconds, so that a write before it is never taken for one after it (file times are finer than the clock). Where the old names exist again nothing is moved back and both places stay; nothing is ever merged. Every stay is said in one line. Where content lies set aside afterwards, its origin note is written beside it.
 * @see ./🧪️tests/🔣️.json */
export function guardedPartitionMoveV1(move:PartitionMoveV1,ports:PartitionMovePortsV1=systemPartitionMovePortsV1()):PartitionMoveAnswerV1{
 const stays=(stay:PartitionMoveStayV1):PartitionMoveAnswerV1=>{ports.say(partitionMoveLineV1(stay));return{moved:false,...stay};};
 const own=move.own===undefined?{}:{own:move.own},before=ports.use({paths:[move.from],...own,...move.noLooseFiles?{writesSinceMs:ports.now()+1}:{}});
 if(before.state!=="free")return stays(stayV1(move.from,before));
 const since=ports.now()+1;Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,2);
 try{move.move();}catch(error){if(!move.taken().length)try{move.back();}catch{}throw error;}
 const after=ports.use({paths:[move.from,move.to],...own,writesSinceMs:since});
 if(after.state==="free"){noteOriginV1(move,ports);return{moved:true};}
 let names=move.taken();
 if(!names.length)try{move.back();return stays(stayV1(move.from,after));}catch{names=move.taken().length?move.taken():[move.from];}
 noteOriginV1(move,ports);
 return stays({key:"content-stays-created-again",values:{directory:move.from,moved:move.to,names:names.join(", ")}});
}
