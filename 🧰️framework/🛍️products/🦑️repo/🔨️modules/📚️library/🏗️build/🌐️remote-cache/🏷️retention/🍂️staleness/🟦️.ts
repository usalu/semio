import {createHash} from "node:crypto";
import {mkdir,readFile,rename,stat,writeFile} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {requireSlotShapeV1,type DeclarationV1,type StaleCauseV1,type StalenessModeV1} from "../../../🪢️slots/🟦️.ts";
import {RemoteCacheIndexV1} from "../../🗂️index/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ One stored entry as the staleness judge sees it: its key, when it was stored (server clock), the blobs it references and what it declared it was built from (`undefined` for entries that declared nothing). */
export type StalenessEntryV1=Readonly<{key:string;storedAt:number;refs:readonly string[];declaration:DeclarationV1|undefined}>;

/** 🥀️ Why an entry is out: a recorded source digest differs from the tree (`edited`), a recorded source is gone (`deleted`), its toolchain is not the fleet's (`toolchain`), an entry it consumed is stale or gone (`extern`), no live entry consumes it any more (`unreached`). */
export type StalenessReasonV1="edited"|"deleted"|"toolchain"|"extern"|"unreached";

/** 🚦️ The verdict on one entry: `live` (current against the tree), `grace` (stored within the grace, never retired), `stale` with the cause at the root of its chain (the source or toolchain that went stale), `unreached` (a registry or standard library entry no live entry consumes) or `undeclared` (not judged here). */
export type StalenessVerdictV1=Readonly<{state:"live"|"grace"|"stale"|"unreached"|"undeclared";reason?:StalenessReasonV1;detail?:string;cause?:StaleCauseV1}>;

/** 🗂️ The inputs of one judgement: the clock and grace, the keys of the entries that are roots by explicit authority (an authenticated source cut retains them and, transitively, the entries they consume), the digest of a tree file (`null` when it is gone), the toolchain identities that are the fleet's (`undefined` judges no toolchain) and the tombstones: the output blobs enforce retired for stale content, each with the cause that keeps it stale. */
export type StalenessInputV1=Readonly<{now:number;graceMilliseconds:number;unreachedGraceMilliseconds?:number;digest:(path:string)=>Promise<string|null>;toolchains?:ReadonlySet<string>|undefined;retired?:Readonly<{get(blob:string):StaleCauseV1|undefined;values():Iterable<StaleCauseV1>}>|undefined;roots?:ReadonlySet<string>|undefined;signal?:AbortSignal|undefined;turn?:()=>Promise<void>|undefined}>;

type Stale=Readonly<{reason:StalenessReasonV1;detail:string;cause:StaleCauseV1}>;

const LIVE:StalenessVerdictV1=Object.freeze({state:"live"}),GRACE:StalenessVerdictV1=Object.freeze({state:"grace"}),UNDECLARED:StalenessVerdictV1=Object.freeze({state:"undeclared"}),UNREACHED:StalenessVerdictV1=Object.freeze({state:"unreached",reason:"unreached",detail:"no live consumer"});

/** 🧮️ Judges every entry against the synchronized tree, as a function of the entries and the tree alone: an entry is stale when a recorded source digest differs from the tree or the file is gone, its toolchain is not the fleet's, or every entry that produced one of the blobs it consumed is stale (a blob nobody holds that an earlier retirement took for stale content counts as stale while the cause of its tombstone still holds against the tree; one nobody ever held, one retired only because nothing consumed it and one whose cause no longer holds are unknown and ignored); entries that are no root (anything without workspace sources: registry crates, host units, proc-macro libraries, build script executables and build script runs; only stage outputs are roots whatever they read) are live while a live entry reaches them, transitively, through the digest of a file it consumed or the name of an entry it consumed (`units`: the producer of each extern file, the build script run of its OUT_DIR, the build script executable of a run), and unreached otherwise. A declaration that is not of the current version is not judged (the entry counts as undeclared and only the age and the budget retire it). An entry stored within the grace is never stale or unreached. Entries without a declaration are `undeclared`. The entries are taken into one {@link RemoteCacheIndexV1} and judged by {@link judgeStalenessIndexV1}; the verdicts come back in the order they were reached. */
export async function judgeStalenessV1(all:readonly StalenessEntryV1[],input:StalenessInputV1):Promise<Map<string,StalenessVerdictV1>>{
 const index=new RemoteCacheIndexV1();
 for(const entry of all){const row=index.upsert(entry.key,0,0);index.setMeta(row,entry);}
 const order=await judgeStalenessIndexV1(index,input),verdicts=new Map<string,StalenessVerdictV1>();
 for(const row of order)verdicts.set(index.key(row),index.verdictOf(row)!);
 return verdicts;
}

/** 🧮️ The judge of {@link judgeStalenessV1} over the rows of one index (every row but content blobs), without a JavaScript object per row: the producers of every blob and the entries of every own name are compressed rows of two `Int32Array`s keyed by digest id, the tree digest of every declared path is looked up once per path id, the state of every row is one byte. Writes the verdict of every judged row into the index (`judge`) and answers the rows in the order their verdicts were reached; the index is paused while it runs, so rows removed meanwhile keep their verdict until the caller resumes it.
 * @see ../../../🗂️index/🟦️.ts */
export async function judgeStalenessIndexV1(index:RemoteCacheIndexV1,input:StalenessInputV1):Promise<Int32Array>{
 const pass=index.pause();
 try{
  const all=index.rows();let count=0;for(const row of all)if(index.keyspaceOf(row)!=="cas")all[count++]=row;
  const rows=all.subarray(0,count),digests=index.digests,declared=(row:number):boolean=>index.declaredKindOf(row)!==undefined;
  const pathState=new Int32Array(index.paths.extent).fill(-3),queue:number[]=[];
  for(const row of rows){const sources=index.sourceIds(row);for(let at=0;at<sources.length;at+=2){const path=sources[at]!;if(pathState[path]===-3){pathState[path]=-4;queue.push(path);}}}
  const causePaths=new Map<string,string|null>();for(const cause of input.retired?.values()??[])if("path" in cause)causePaths.set(cause.path,null);
  const named=[...causePaths.keys()];let next=0,nextCause=0;
  await Promise.all(Array.from({length:Math.min(32,queue.length+named.length)},async()=>{
   for(;;){
    input.signal?.throwIfAborted();
    if(next<queue.length){const path=queue[next++]!,hex=await input.digest(index.paths.text(path));const id=hex===null?-1:digests.find(hex);pathState[path]=hex===null?-1:id<0?-2:id;continue;}
    if(nextCause<named.length){const path=named[nextCause++]!;causePaths.set(path,await input.digest(path));continue;}
    return;
   }
  }));
  const extent=digests.extent,ownerStart=new Int32Array(extent+1),nameStart=new Int32Array(extent+1);
  for(const row of rows){for(const id of index.refIds(row))if(id<extent)ownerStart[id+1]!++;const self=index.selfId(row);if(declared(row)&&self>=0&&self<extent)nameStart[self+1]!++;}
  for(let id=0;id<extent;id++){ownerStart[id+1]!+=ownerStart[id]!;nameStart[id+1]!+=nameStart[id]!;}
  const owners=new Int32Array(ownerStart[extent]!),names=new Int32Array(nameStart[extent]!),ownerFill=ownerStart.slice(0,extent),nameFill=nameStart.slice(0,extent);
  for(const row of rows){for(const id of index.refIds(row))if(id<extent)owners[ownerFill[id]!++]=row;const self=index.selfId(row);if(declared(row)&&self>=0&&self<extent)names[nameFill[self]!++]=row;}
  const holdersOf=(list:Int32Array,start:Int32Array,id:number):Int32Array=>id<0||id>=extent?list.subarray(0,0):list.subarray(start[id]!,start[id+1]!);
  const toolchains=input.toolchains===undefined?undefined:new Set([...input.toolchains].map(hex=>digests.find(hex)));
  const holds=(cause:StaleCauseV1):boolean=>"path" in cause?causePaths.get(cause.path)!==cause.sha256:input.toolchains!==undefined&&!input.toolchains.has(cause.toolchain);
  const own=new Map<number,Stale>();
  for(const row of rows){
   await input.turn?.();
   const kind=index.declaredKindOf(row);if(kind===undefined)continue;
   const toolchain=index.toolchainId(row);
   if(toolchains!==undefined&&!toolchains.has(toolchain)){const hex=digests.hex(toolchain);own.set(row,{reason:"toolchain",detail:hex.slice(0,12),cause:{toolchain:hex}});continue;}
   const sources=index.sourceIds(row);
   for(let at=0;at<sources.length;at+=2){
    const path=sources[at]!,sha=sources[at+1]!,current=pathState[path]!;
    if(current===-1){own.set(row,{reason:"deleted",detail:index.paths.text(path),cause:{path:index.paths.text(path),sha256:digests.hex(sha)}});break;}
    if(kind==="input-manifest")continue;
    if(current!==sha){own.set(row,{reason:"edited",detail:index.paths.text(path),cause:{path:index.paths.text(path),sha256:digests.hex(sha)}});break;}
   }
  }
  const settled=new Map<number,Stale|false>(),visiting=new Uint8Array(index.extent);
  const everyStale=(holders:Int32Array,row:number):number=>{let first=-1;for(const other of holders){if(other===row)continue;if(staleOf(other)===false)return -2;if(first<0)first=other;}return first;};
  const staleOf=(row:number):Stale|false=>{
   const known=settled.get(row);if(known!==undefined)return known;
   if(!declared(row))return false;
   const direct=own.get(row);if(direct){settled.set(row,direct);return direct;}
   if(visiting[row]===1)return false;
   visiting[row]=1;let verdict:Stale|false=false;
   for(const hash of index.externIds(row)){
    const first=everyStale(holdersOf(owners,ownerStart,hash),row);
    if(first===-1){const cause=input.retired?.get(digests.hex(hash));if(cause!==undefined&&holds(cause)){verdict={reason:"extern",detail:digests.hex(hash).slice(0,12)+" gone",cause};break;}continue;}
    if(first>=0){verdict={reason:"extern",detail:digests.hex(hash).slice(0,12)+" "+index.key(first).slice(-12),cause:(staleOf(first) as Stale).cause};break;}
   }
   if(verdict===false)for(const name of index.unitIds(row)){
    const first=everyStale(holdersOf(names,nameStart,name),row);
    if(first>=0){verdict={reason:"extern",detail:"unit "+digests.hex(name).slice(0,12),cause:(staleOf(first) as Stale).cause};break;}
   }
   visiting[row]=0;settled.set(row,verdict);return verdict;
  };
  const rooted=(row:number):boolean=>{const kind=index.declaredKindOf(row);return index.sourceIds(row).length>0||kind==="stage-output"||kind==="graph"||kind==="input-manifest"||input.roots?.has(index.key(row))===true;};
  const young=(row:number):boolean=>input.now-(index.storedAtOf(row)??0)<input.graceMilliseconds,state=new Uint8Array(index.extent),reached=new Uint8Array(index.extent),order=new Int32Array(rows.length),pending:number[]=[];
  let ordered=0;const decide=(row:number,verdict:StalenessVerdictV1):void=>{index.judge(row,verdict);state[row]=1;order[ordered++]=row;};
  for(const row of rows){
   await input.turn?.();
   const kind=index.declaredKindOf(row);
   if(kind===undefined){decide(row,UNDECLARED);continue;}
   if(kind==="graph"){decide(row,LIVE);pending.push(row);continue;}
   if(kind==="input-manifest"&&index.sourceIds(row).length===0&&!own.has(row)){decide(row,LIVE);continue;}
   const stale=staleOf(row);
   if(stale!==false&&!young(row)){decide(row,{state:"stale",reason:stale.reason,detail:stale.detail,cause:stale.cause});continue;}
   if(rooted(row)){decide(row,young(row)&&stale!==false?GRACE:LIVE);pending.push(row);}
  }
  for(let at=0;at<pending.length;at++){
   input.signal?.throwIfAborted();await input.turn?.();
   const row=pending[at]!,visit=(holders:Int32Array):void=>{for(const holder of holders){if(holder===row||reached[holder]===1||!declared(holder)||rooted(holder)||state[holder]===1)continue;reached[holder]=1;pending.push(holder);}};
   for(const hash of index.externIds(row))visit(holdersOf(owners,ownerStart,hash));
   for(const name of index.unitIds(row))visit(holdersOf(names,nameStart,name));
  }
  for(const row of rows){
   await input.turn?.();
   if(state[row]===1||!declared(row))continue;
   if(reached[row]===1)decide(row,LIVE);
   else decide(row,input.now-(index.storedAtOf(row)??0)<(input.unreachedGraceMilliseconds??input.graceMilliseconds)?GRACE:UNREACHED);
  }
  return order.subarray(0,ordered);
 }finally{index.resume(pass);}
}

/** 🌿️ The workspace source rows of one compilation from the dependency rows it recorded: a file below the workspace root (the working directory when the root is not known) that is a regular source, not one of the generated roots (`.cache`, `target`, …), not a lane-neutral token and not unreadable; portable path with forward slashes, sorted and without duplicates. */
export function workspaceRowsV1(input:Readonly<{dependencies:readonly Readonly<{path:string;sha256:string|null}>[];cwd:string;workspace?:string|undefined;generatedRoots:readonly string[]}>):readonly Readonly<{path:string;sha256:string}>[]{
 const root=resolve(input.workspace??input.cwd),rows=new Map<string,string>();
 for(const row of input.dependencies){
  if(row.sha256===null||row.path.includes("@@"))continue;
  const path=relative(root,isAbsolute(row.path)?row.path:resolve(input.cwd,row.path));
  if(path===""||path.startsWith("..")||isAbsolute(path))continue;
  const portable=path.split(sep).join("/");
  if(input.generatedRoots.includes(portable.split("/")[0]!))continue;
  rows.set(portable,row.sha256);
 }
 return [...rows].sort(([left],[right])=>left<right?-1:left>right?1:0).map(([path,sha256])=>({path,sha256}));
}

/** 🧬️ Builds the declaration of one published entry and checks it against the slot schema. */
export function declareV1(input:Readonly<{kind:DeclarationV1["kind"];toolchain:string;sources:DeclarationV1["sources"];externs:readonly string[];self?:string|undefined;units?:readonly string[]|undefined}>):DeclarationV1{
 const hex=(values:readonly string[]):string[]=>[...new Set(values.filter(hash=>/^[0-9a-f]{64}$/u.test(hash)))].sort(),units=hex(input.units??[]).filter(name=>name!==input.self);
 const declaration:DeclarationV1={version:2,kind:input.kind,...input.self!==undefined&&/^[0-9a-f]{64}$/u.test(input.self)?{self:input.self}:{},toolchain:/^[0-9a-f]{64}$/u.test(input.toolchain)?input.toolchain:createHash("sha256").update(input.toolchain).digest("hex"),sources:input.sources,externs:hex(input.externs),...units.length>0?{units}:{}};
 requireSlotShapeV1("Declaration",declaration,"declaration");return declaration;
}

/** 🌳️ The digests of the files of the synchronized tree: a regular file below the root is read once and remembered by its size, modification time and inode, so an unchanged file costs one `stat`; the memory is persisted beside the store, keeps at most its bound of paths (the least recently asked leave first) and drops a path whose file is gone. @see ./🧬️schema/🔣️.json */
export interface TreeDigestsV1{digest(path:string):Promise<string|null>;flush():Promise<void>;readonly hashed:number}

/** 🌳️ Opens the digests of a tree. A path that leaves the root, a directory or an unreadable file has no digest (`null`). */
export async function openTreeDigestsV1(root:string,memoPath?:string,rows:number=schema.definitions.TreeDigestMemo.const.rows):Promise<TreeDigestsV1>{
 const memo=new Map<string,Readonly<{size:number;mtimeMs:number;ino:number;sha256:string}>>();let dirty=false,hashed=0;
 type Row=Readonly<{size:number;mtimeMs:number;ino:number;sha256:string}>;
 const keep=(path:string,row:Row):void=>{memo.delete(path);memo.set(path,row);while(memo.size>rows){memo.delete(memo.keys().next().value!);dirty=true;}};
 const gone=(path:string):null=>{if(memo.delete(path))dirty=true;return null;};
 if(memoPath!==undefined){try{for(const line of (await readFile(memoPath,"utf8")).split("\n")){if(line==="")continue;const [path,size,mtimeMs,ino,sha256]=JSON.parse(line) as [string,number,number,number,string];keep(path,{size,mtimeMs,ino,sha256});}}catch{}}
 const absolute=resolve(root),running=new Map<string,Promise<string|null>>();
 const compute=async(path:string):Promise<string|null>=>{
  const full=resolve(absolute,...path.split("/"));if(relative(absolute,full).startsWith("..")||isAbsolute(path))return null;
  let info;try{info=await stat(full);}catch{return gone(path);}
  if(!info.isFile())return gone(path);
  const known=memo.get(path);if(known&&known.size===info.size&&known.mtimeMs===info.mtimeMs&&known.ino===info.ino){keep(path,known);return known.sha256;}
  let bytes;try{bytes=await readFile(full);}catch{return null;}
  const sha256=createHash("sha256").update(bytes).digest("hex");hashed++;
  dirty=true;keep(path,{size:info.size,mtimeMs:info.mtimeMs,ino:info.ino,sha256});return sha256;
 };
 return {
  get hashed(){return hashed;},
  digest:path=>{let job=running.get(path);if(!job){job=compute(path).finally(()=>{running.delete(path);});running.set(path,job);}return job;},
  async flush(){
   if(memoPath===undefined||!dirty)return;dirty=false;
   const temporary=memoPath+"."+process.pid+".tmp";await mkdir(dirname(memoPath),{recursive:true});
   await writeFile(temporary,[...memo].map(([path,row])=>JSON.stringify([path,row.size,row.mtimeMs,row.ino,row.sha256])).join("\n")+"\n");await rename(temporary,memoPath);
  }
 };
}

/** 📋️ What one staleness sweep found, ready for the status endpoint and the log (`StalenessReport` of the slot schema): counts per state and per reason, how many entries a run in enforce mode retired, the refusals of the publish gate and the first examples. */
export function stalenessReportV1(input:Readonly<{mode:StalenessModeV1;now:number;verdicts:Iterable<readonly [string,StalenessVerdictV1]>;retired:number;refused:Readonly<Record<string,number>>;examples:number}>):Readonly<{version:1;mode:StalenessModeV1;sweptAt:number;entries:number;declared:number;live:number;grace:number;stale:Record<string,number>;unreached:number;retired:number;refused:Record<string,number>;examples:string[]}>{
 const stale:Record<string,number>={},examples:string[]=[];let entries=0,declared=0,live=0,grace=0,unreached=0;
 for(const [key,verdict] of input.verdicts){
  entries++;
  if(verdict.state!=="undeclared")declared++;
  if(verdict.state==="live")live++;else if(verdict.state==="grace")grace++;
  else if(verdict.state==="unreached"){unreached++;if(examples.length<input.examples)examples.push(`unreached ${key} (${verdict.detail})`);}
  else if(verdict.state==="stale"){stale[verdict.reason!]=(stale[verdict.reason!]??0)+1;if(examples.length<input.examples)examples.push(`${verdict.reason} ${key} (${verdict.detail})`);}
 }
 const report={version:1 as const,mode:input.mode,sweptAt:input.now,entries,declared,live,grace,stale,unreached,retired:input.retired,refused:{...input.refused},examples};
 requireSlotShapeV1("StalenessReport",report,"staleness report");return report;
}

/** 🚪️ The publish gate: whether a declaration still matches the tree. Answers the first source that differs (`edited` or `deleted`) or `undefined` when every digest matches or the file is one the tree cannot judge. A difference is looked at again after `recheckMilliseconds` (the replica of the tree may lag by about a second) before it counts. */
export async function stalenessOnArrivalV1(declaration:DeclarationV1,input:Readonly<{digest:(path:string)=>Promise<string|null>;recheckMilliseconds:number;toolchains?:ReadonlySet<string>|undefined;wait?:(milliseconds:number)=>Promise<void>}>):Promise<Readonly<{reason:StalenessReasonV1;detail:string}>|undefined>{
 if(input.toolchains!==undefined&&!input.toolchains.has(declaration.toolchain))return {reason:"toolchain",detail:declaration.toolchain.slice(0,12)};
 const differing=async():Promise<Readonly<{reason:StalenessReasonV1;detail:string}>|undefined>=>{
  for(const row of declaration.sources){const current=await input.digest(row.path);if(current===null)return {reason:"deleted",detail:row.path};if(declaration.kind!=="input-manifest"&&current!==row.sha256)return {reason:"edited",detail:row.path};}
  return undefined;
 };
 const first=await differing();if(first===undefined)return undefined;
 await (input.wait??(milliseconds=>new Promise<void>(done=>{setTimeout(done,milliseconds);})))(input.recheckMilliseconds);
 return differing();
}
