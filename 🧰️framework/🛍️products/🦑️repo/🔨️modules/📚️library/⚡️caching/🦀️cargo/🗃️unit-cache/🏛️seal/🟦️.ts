import {spawnSync} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {appendFileSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,renameSync,rmdirSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {allocatedCargoBytesV1,assertCargoGcRemovalV1,removeCargoGcTreeV1,type CargoGcControlV1} from "../🧹️gc/📏️tree/🟦️.ts";
import {dirname,extname,isAbsolute,join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {TranspilerV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../🔏️key/🟦️.ts";
import {requireNativeStorageRootCapabilityV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";
import { errorTextsV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1.seal,digestPattern=new RegExp(`^[0-9a-f]{${policy.digestCharacters}}$`,"u");
const loaders:Readonly<Record<string,"ts"|"tsx"|"js"|"jsx">>=Object.freeze({".ts":"ts",".mts":"ts",".cts":"ts",".tsx":"tsx",".js":"js",".mjs":"js",".cjs":"js",".jsx":"jsx"});
const fileLiterals=/(["'])(\.{1,2}\/[^"'\\\r\n]+\.(?:[cm]?[jt]sx?|json))\1/gu;

/** 🚧️ One place that keeps a module set from being sealed: a file that does not parse, does not load or changed while it was read (`line` and `column` are 0 when the whole file or set is meant). */
export type SealBlockV1=Readonly<{path:string;line:number;column:number;message:string}>;

/** 🏛️ A content-addressed, read-only copy of a module set: `directory` holds the files below their common ancestor, `entries` name the sealed copies of the requested entry files in order, and `stale` lists what blocked a newer capture when the last good snapshot was served instead. */
export type SealedModulesV1=Readonly<{digest:string;directory:string;entries:readonly string[];files:number;fresh:boolean;stale:readonly SealBlockV1[];removed:readonly string[]}>;

/** ⚙️ Seams of one seal: the pause between attempts, the syntax check over a capture and the load check over a staged copy (the failure text or `undefined`). */
export type SealOptionsV1=Readonly<{lease?:Readonly<{pid?:number}>;alive?:(pid:number)=>boolean;attempts?:number;settleMilliseconds?:number;checked?:readonly string[];runtime?:string;nowMs?:number;sleep?:(milliseconds:number)=>void;parse?:(files:ReadonlyMap<string,Buffer>)=>readonly SealBlockV1[];boot?:(runtime:string,entry:string)=>string|undefined}>;

const hash=(value:string|Uint8Array):string=>createHash("sha256").update(value).digest("hex");
const slashed=(path:string):string=>path.replaceAll("\\","/");
const sleepSyncV1=(milliseconds:number):void=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};

class SealScanErrorV1 extends Error {
 readonly rows: readonly SealBlockV1[];
 constructor(rows:readonly SealBlockV1[]){super(rows[0]?.message); this.rows=rows;}
}

/** 📥️ Reads every file the entries can run: static imports and quoted file literals (lazy `require`, `new URL`, `with {type:"json"}`) of every code file, transitively. A file a static import names that cannot be read fails the capture. */
function captureV1(entries:readonly string[]):Map<string,Buffer>{
 const scanners=new Map<string,TranspilerV1>(),files=new Map<string,Buffer>(),pending=[...entries];let bytes=0;
 while(pending.length){
  const path=pending.pop()!;if(files.has(path))continue;
  const data=readFileSync(path);files.set(path,data);bytes+=data.length;
  if(files.size>policy.maximumFiles||bytes>policy.maximumBytes)throw refuseCachingV1("invalid","cargo.the-module-set-exceeds-files-or-bytes",{maximumFiles:String(policy.maximumFiles),maximumBytes:String(policy.maximumBytes)});
  const loader=loaders[extname(path)];if(!loader)continue;
  const text=data.toString("utf8");
  let scanner=scanners.get(loader);
  if(!scanner){scanner=new TranspilerV1({loader,target:"runtime"});scanners.set(loader,scanner);}
  let imports:ReturnType<TranspilerV1["scanImports"]>;
  try{imports=scanner.scanImports(text.replace(/^#![^\r\n]*/u,""));}
  catch(error){
   const rows=sealSyntaxRowsV1(new Map([[path,data]]));
   throw new SealScanErrorV1(rows.length?rows:[{path,line:0,column:0,message:errorTextsV1(error)}]);
  }
  for(const record of imports){
   if(record.kind==="import-statement"&&(record.path.startsWith("./")||record.path.startsWith("../")))pending.push(resolve(dirname(path),record.path));
  }
  for(const match of text.matchAll(fileLiterals)){const target=resolve(dirname(path),match[2]!);if(!/\.d\.[cm]?ts$/u.test(target)&&!files.has(target)&&existsSync(target))pending.push(target);}
 }
 return files;
}

/** 🔬️ Parses every code file with the runtime's own transpiler and every JSON file with the JSON parser, and answers every place that does not parse (bounded). */
export function sealSyntaxRowsV1(files:ReadonlyMap<string,Buffer>):readonly SealBlockV1[]{
 const rows:SealBlockV1[]=[],compilers=new Map<string,TranspilerV1>(),add=(path:string,line:number,column:number,message:string)=>{if(rows.length<policy.maximumBlockedRows)rows.push({path,line,column,message:message.replace(/\s+/gu," ").trim().slice(0,300)||"syntax error"});};
 for(const [path,bytes] of files){
  const text=bytes.toString("utf8");
  if(extname(path)===".json"){try{JSON.parse(text);}catch(error){add(path,0,0,String((error as Error).message));}continue;}
  const loader=loaders[extname(path)];if(!loader)continue;
  let compiler=compilers.get(loader);if(!compiler){compiler=new TranspilerV1({loader,target:"runtime"});compilers.set(loader,compiler);}
  try{compiler.transformSync(text.replace(/^#![^\r\n]*/u,""));}catch(error){
   const list=(error as{errors?:readonly unknown[]}).errors?.length?(error as{errors:readonly unknown[]}).errors!:[error];
   for(const item of list){const position=(item as{position?:{line?:number;column?:number}}).position;add(path,position?.line??0,position?.column??0,String((item as Error).message));}
  }
 }
 return rows;
}

/** 🥾️ Imports one sealed entry in a child of the runtime: a renamed export, a missing file or a throwing top level of a half-finished edit fails here, before any compiler call runs it. */
function bootV1(runtime:string,entry:string):string|undefined{
 const run=spawnSync(runtime,["--eval","import(process.env.SEMIO_SEAL_BOOT).then(()=>process.exit(0),error=>{process.stderr.write(String(error&&error.message||error).slice(0,400));process.exit(1);})"],{env:{...process.env,SEMIO_SEAL_BOOT:pathToFileURL(entry).href},encoding:"utf8",timeout:60000,windowsHide:true});
 return run.status===0?undefined:String(run.error?.message??run.stderr??"does not load").replace(/\s+/gu," ").trim()||"does not load";
}

const same=(left:ReadonlyMap<string,Buffer>,right:ReadonlyMap<string,Buffer>):boolean=>left.size===right.size&&[...left].every(([path,bytes])=>right.get(path)?.equals(bytes)===true);
const touch=(path:string,nowMs:number):void=>{try{utimesSync(path,nowMs/1000,nowMs/1000);}catch{}};
const completeV1=(directory:string):boolean=>existsSync(join(directory,policy.marker));

const iso=(ms:number):string=>new Date(ms).toISOString();
const say=(template:Readonly<{en:string;de:string}>,fields:Readonly<Record<string,string|number>>):string=>(["en","de"] as const).map(language=>template[language].replace(/\{(\w+)\}/gu,(_all,name:string)=>String(fields[name]??""))).join(" / ");
const processAliveV1=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return(error as NodeJS.ErrnoException).code==="EPERM";}};
const leasesOf=(store:string)=>join(store,policy.leaseDirectory);
type LeaseRowV1=Readonly<{pid:number;atMs:number;file:string}>;
function readLeasesV1(store:string,digest:string):LeaseRowV1[]{
 const directory=join(leasesOf(store),digest),rows:LeaseRowV1[]=[];
 let names:string[];try{names=readdirSync(directory);}catch{return rows;}
 for(const name of names){
  const file=join(directory,name);
  try{const value=JSON.parse(readFileSync(file,"utf8")) as{pid?:unknown;atMs?:unknown};if(Number.isSafeInteger(value.pid)&&typeof value.atMs==="number")rows.push({pid:value.pid as number,atMs:value.atMs,file});else rmSync(file,{force:true});}catch{rmSync(file,{force:true});}
 }
 return rows;
}
/** 🧷️ The store of sealed snapshots below a cache root. A root that is relative (it would resolve against whatever the working directory is) or a source checkout (marked by `.git` or `.cargo/config.toml`) is a programming error and throws, so a launcher with an empty or unset cache root never litters the shared source tree with `units/sealed`. */
export function sealStoreV1(root:string):string{
 const refusal=!isAbsolute(root)?"relative":existsSync(join(root,".git"))||existsSync(join(root,".cargo","config.toml"))?"checkout":undefined;
 if(refusal!==undefined)throw refuseCachingV1("failed","cargo.seal-root-is-no-cache-directory",{root:JSON.stringify(root),refusal});
 return join(root,policy.directory);
}
/** 🔒️ A sealed snapshot a running build uses: a lease file of the process (`<store>/.leases/<digest>/<pid>.json`) that {@link sealModulesV1} never lets the collector retire while the process lives and the lease is younger than `leaseMaximumMilliseconds`. A process keeps the newest `leasesPerOwner` of its leases (a resident launcher starts many builds over days). Answers the release. */
export function leaseSealedV1(root:string,digest:string,options:Readonly<{pid?:number;nowMs?:number}>={}):Readonly<{digest:string;release:()=>void}>{
 const store=sealStoreV1(root),pid=options.pid??process.pid,nowMs=options.nowMs??Date.now(),directory=join(leasesOf(store),digest),file=join(directory,`${pid}.json`);
 mkdirSync(directory,{recursive:true});
 const temporary=file+"."+randomBytes(4).toString("hex");writeFileSync(temporary,JSON.stringify({version:1,pid,atMs:nowMs}));renameSync(temporary,file);
 try{
  const mine:{digest:string;atMs:number;file:string}[]=[];
  for(const name of readdirSync(leasesOf(store)))for(const row of readLeasesV1(store,name))if(row.pid===pid)mine.push({digest:name,atMs:row.atMs,file:row.file});
  mine.sort((a,b)=>b.atMs-a.atMs).slice(policy.leasesPerOwner).forEach(row=>rmSync(row.file,{force:true}));
 }catch{}
 return Object.freeze({digest,release:()=>{rmSync(file,{force:true});try{rmSync(directory);}catch{}}});
}
/** 🔎️ The leases of a snapshot that still hold it: the process lives and the lease is younger than `leaseMaximumMilliseconds`; the others are dropped from disk and counted in `dropped`. */
function liveLeasesV1(store:string,digest:string,nowMs:number,alive:(pid:number)=>boolean):Readonly<{live:number;dropped:number}>{
 let live=0,dropped=0;
 for(const row of readLeasesV1(store,digest)){if(nowMs-row.atMs<policy.leaseMaximumMilliseconds&&alive(row.pid))live++;else{rmSync(row.file,{force:true});dropped++;}}
 return{live,dropped};
}
function noteV1(store:string,text:string):void{
 try{
  const file=join(store,policy.retiredLog);let size=0;try{size=statSync(file).size;}catch{}
  if(size>policy.retiredLogBytes)writeFileSync(file,readFileSync(file,"utf8").slice(-Math.floor(policy.retiredLogBytes/2)));
  appendFileSync(file,text+"\n");
 }catch{}
}

/** 🧹️ Removes snapshots that are neither current, among the newest `keepSnapshots`, used within `retainMilliseconds`, nor leased by a running build ({@link leaseSealedV1}), and stale stages; each retirement is named in `retired.txt` (digest, idle since, bilingual); answers the removed digests. The removal needs the root capability of the storage (never a live root under a test runner). */
function collectV1(store:string,current:string,nowMs:number,alive:(pid:number)=>boolean):string[]{
 const removed:string[]=[];
 try{
  const rows=readdirSync(store).filter(name=>digestPattern.test(name)).map(name=>({name,at:(()=>{try{return statSync(join(store,name)).mtimeMs;}catch{return 0;}})()})).sort((a,b)=>b.at-a.at);
  rows.forEach((row,index)=>{
   if(row.name===current||index<policy.keepSnapshots||nowMs-row.at<policy.retainMilliseconds)return;
   const leases=liveLeasesV1(store,row.name,nowMs,alive);
   if(leases.live>0){noteV1(store,say(policy.leasedLine,{at:iso(nowMs),digest:row.name,owners:leases.live}));return;}
   try{requireNativeStorageRootCapabilityV1(store,"retire-sealed-snapshot");rmSync(join(store,row.name),{recursive:true,force:true});rmSync(join(leasesOf(store),row.name),{recursive:true,force:true});removed.push(row.name);noteV1(store,say(policy.retiredLine,{at:iso(nowMs),digest:row.name,since:iso(row.at),keep:policy.keepSnapshots,leases:leases.dropped}));}catch{}
  });
  for(const name of readdirSync(store))if(name.startsWith(".stage-")){try{if(nowMs-statSync(join(store,name)).mtimeMs>3600000)rmSync(join(store,name),{recursive:true,force:true});}catch{}}
 }catch{}
 return removed;
}

function pressurePinnedSealsV1(store:string):ReadonlySet<string>{
 const pinned=new Set<string>();
 for(const name of readdirSync(store)){
  if(!name.startsWith(policy.pointerPrefix)||!name.endsWith(".json"))continue;
  const file=join(store,name),stat=lstatSync(file),pointer=stat.isFile()&&stat.size<=policy.pressure.maximumMetadataBytes?JSON.parse(readFileSync(file,"utf8")):null;
  if(pointer?.version!==1||typeof pointer.digest!=="string"||!digestPattern.test(pointer.digest))throw Error("Unverified sealed compiler wrapper pointer");
  pinned.add(pointer.digest);
 }
 return pinned;
}

function pressureSealUnleasedV1(store:string,digest:string,now:number):boolean{
 const path=join(leasesOf(store),digest);
 try{
  return readdirSync(path).every(name=>{
   const file=join(path,name),stat=lstatSync(file),lease=stat.isFile()&&stat.size<=1024?JSON.parse(readFileSync(file,"utf8")):null;
   return lease?.version===1&&Number.isSafeInteger(lease.pid)&&lease.pid>0&&Number.isSafeInteger(lease.atMs)&&lease.atMs>0&&(now-lease.atMs>=policy.leaseMaximumMilliseconds||!processAliveV1(lease.pid));
  });
 }catch(error){return (error as NodeJS.ErrnoException)?.code==="ENOENT"&&!existsSync(path);}
}

/** 🪶️ Reclaims old, unselected, unleased compiler wrapper snapshots under measured cache pressure. */
export async function reclaimSealedModulesV1(root:string,options:Readonly<{dryRun:boolean;needBytes:number;language?:"en"|"de";write?:(line:string)=>void}&CargoGcControlV1>):Promise<Readonly<{digestIds:readonly string[];freedBytes:number}>>{
 const store=sealStoreV1(root),digestIds:string[]=[],now=Date.now();let freedBytes=0;
 options.signal?.throwIfAborted();
 if(!Number.isSafeInteger(options.needBytes)||options.needBytes<=0||!lstatSync(store,{throwIfNoEntry:false})?.isDirectory())return {digestIds,freedBytes};
 let pinned:ReadonlySet<string>;
 try{pinned=pressurePinnedSealsV1(store);}catch{return {digestIds,freedBytes};}
 const rows=readdirSync(store).filter(name=>digestPattern.test(name)).flatMap(digest=>{
  const directory=join(store,digest),stamp=lstatSync(directory,{throwIfNoEntry:false});
  return stamp?.isDirectory()?[{digest,directory,stamp}]:[];
 }).sort((a,b)=>b.stamp.mtimeMs-a.stamp.mtimeMs||a.digest.localeCompare(b.digest));
 for(const {digest,directory,stamp} of rows.slice(policy.keepSnapshots).reverse().slice(0,policy.pressure.maximumCandidates)){
  if(freedBytes>=options.needBytes)break;
  options.signal?.throwIfAborted();
  if(now-stamp.mtimeMs<policy.pressure.minimumIdleMilliseconds||pinned.has(digest)||!pressureSealUnleasedV1(store,digest,now))continue;
  const marker=join(directory,policy.marker),markerStamp=lstatSync(marker,{throwIfNoEntry:false});
  try{
   const value=markerStamp?.isFile()&&markerStamp.size<=policy.pressure.maximumMetadataBytes?JSON.parse(readFileSync(marker,"utf8")):null;
   if(value?.version!==1||value.digest!==digest||!Number.isSafeInteger(value.files)||value.files<1||value.files>policy.maximumFiles)continue;
  }catch{continue;}
  const bytes=await allocatedCargoBytesV1(directory,policy.maximumFiles*4,options);
  if(!bytes)continue;
  const unchanged=(path:string)=>{const actual=lstatSync(path,{throwIfNoEntry:false});return actual?.isDirectory()&&actual.dev===stamp.dev&&actual.ino===stamp.ino&&actual.mtimeMs===stamp.mtimeMs;};
  let staging:string|undefined,retired:string|undefined;
  const restore=()=>{
   if(retired&&existsSync(retired)&&!existsSync(directory))renameSync(retired,directory);
   if(staging&&readdirSync(staging).length===0)rmdirSync(staging);
  };
  try{
   if(!unchanged(directory)||pressurePinnedSealsV1(store).has(digest)||!pressureSealUnleasedV1(store,digest,now))continue;
   if(!options.dryRun){
    const authority=requireNativeStorageRootCapabilityV1(store,"retire-sealed-snapshot");
    if(authority.kind==="production")assertCargoGcRemovalV1(directory,store);
    staging=mkdtempSync(join(store,".stage-retired-"));
    retired=join(staging,digest);
    renameSync(directory,retired);
    if(!unchanged(retired)||pressurePinnedSealsV1(store).has(digest)||!pressureSealUnleasedV1(store,digest,now)){
     restore();
     continue;
    }
   }
  }catch{
   restore();
   continue;
  }
  if(staging){
   await removeCargoGcTreeV1(staging,options);
   noteV1(store,say(policy.retiredLine,{at:iso(now),digest,since:iso(stamp.mtimeMs),keep:policy.keepSnapshots,leases:0}));
  }
  digestIds.push(digest);
  freedBytes+=bytes;
 }
 if(digestIds.length&&options.write){
  const line=policy.pressure[options.dryRun?"previewLine":"appliedLine"];
  options.write(line[options.language??"en"].replace("{count}",String(digestIds.length)).replace("{bytes}",String(freedBytes)));
 }
 return {digestIds,freedBytes};
}

function publishV1(store:string,pointer:string,files:ReadonlyMap<string,Buffer>,entries:readonly string[],options:SealOptionsV1,nowMs:number):SealedModulesV1{
 let root=dirname(entries[0]!);for(const path of files.keys())while(relative(root,path).startsWith(".."))root=dirname(root);
 const rows=[...files].map(([path,bytes])=>({path:slashed(relative(root,path)),bytes})).sort((a,b)=>a.path<b.path?-1:1);
 const digest=hash(rows.map(row=>`${row.path}\0${hash(row.bytes)}\n`).join("")).slice(0,policy.digestCharacters),directory=join(store,digest),relativeEntries=entries.map(entry=>slashed(relative(root,entry)));
 let fresh=false;
 if(!completeV1(directory)){
  rmSync(directory,{recursive:true,force:true});
  const stage=join(store,".stage-"+randomBytes(6).toString("hex"));
  try{
   for(const row of rows){const target=join(stage,...row.path.split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,row.bytes,{mode:0o444});}
   writeFileSync(join(stage,policy.marker),JSON.stringify({version:1,digest,entries:relativeEntries,files:rows.length}));
   for(const entry of options.checked??[]){const failure=(options.boot??bootV1)(options.runtime??process.execPath,join(stage,...slashed(relative(root,entry)).split("/")));if(failure!==undefined)throw refuseCachingV1("invalid","cargo.does-not-load",{relative:String(relative(root,entry)),failure:String(failure)});}
   try{renameSync(stage,directory);fresh=true;}catch(error){if(!completeV1(directory))throw error;}
  }finally{rmSync(stage,{recursive:true,force:true});}
 }
 touch(directory,nowMs);
 const temporary=pointer+"."+randomBytes(4).toString("hex");writeFileSync(temporary,JSON.stringify({version:1,digest,entries:relativeEntries}));renameSync(temporary,pointer);
 return Object.freeze({digest,directory,entries:Object.freeze(relativeEntries.map(entry=>join(directory,...entry.split("/")))),files:rows.length,fresh,stale:Object.freeze([]),removed:Object.freeze(collectV1(store,digest,nowMs,options.alive??processAliveV1))});
}

/** 🕰️ The last good snapshot serves a half-finished edit only while it was sealed within `lastGoodMaximumMilliseconds` (judged by its marker, which no later use touches): an older one would pin every build, and the compiler wrapper and target recipe named after it, to tooling that a long-finished edit has replaced. */
function lastGoodV1(store:string,pointer:string,stale:readonly SealBlockV1[],nowMs:number):SealedModulesV1|undefined{
 try{
  const value=JSON.parse(readFileSync(pointer,"utf8")) as{digest?:unknown;entries?:unknown};
  if(typeof value.digest!=="string"||!digestPattern.test(value.digest)||!Array.isArray(value.entries)||!value.entries.every(entry=>typeof entry==="string"))return undefined;
  const directory=join(store,value.digest);if(!completeV1(directory)||nowMs-statSync(join(directory,policy.marker)).mtimeMs>policy.lastGoodMaximumMilliseconds)return undefined;
  touch(directory,nowMs);
  return Object.freeze({digest:value.digest,directory,entries:Object.freeze((value.entries as string[]).map(entry=>join(directory,...entry.split("/")))),files:0,fresh:false,stale:Object.freeze([...stale]),removed:Object.freeze([])});
 }catch{return undefined;}
}

/** 🏛️ Seals the module set the entries can run into `<root>/sealed/<digest>` and answers the sealed copies of the entries: a session that runs them never sees a later edit of the live files. A capture is accepted only when every file parses, the entries named by `checked` load from the staged copy and a second read finds the same bytes, so a half-finished edit is retried after `settleMilliseconds` (up to `attempts`) and never sealed; when no attempt succeeds the last good snapshot of these entries is served (`stale` names what blocked), and without one this throws with the first blocking place. Snapshots are published by one atomic rename; peers sealing the same bytes share one directory. @see ../🧬️schema/🔣️.json */
function sealUnleasedV1(root:string,entries:readonly string[],options:SealOptionsV1):SealedModulesV1{
 const store=sealStoreV1(root),live=entries.map(entry=>resolve(entry)),pointer=join(store,policy.pointerPrefix+hash(live.join("\n")).slice(0,policy.digestCharacters)+".json"),nowMs=options.nowMs??Date.now();
 const attempts=options.attempts??policy.attempts,sleep=options.sleep??sleepSyncV1,parse=options.parse??sealSyntaxRowsV1;
 let blocked:readonly SealBlockV1[]=[];
 mkdirSync(store,{recursive:true});
 for(let attempt=0;attempt<attempts;attempt++){
  if(attempt)sleep(options.settleMilliseconds??policy.settleMilliseconds);
  try{
   const first=captureV1(live),rows=parse(first);
   if(rows.length){blocked=rows;continue;}
   if(!same(first,captureV1(live))){blocked=[{path:"",line:0,column:0,message:"the files changed while they were read"}];continue;}
   return publishV1(store,pointer,first,live,options,nowMs);
  }catch(error){blocked=error instanceof SealScanErrorV1?error.rows:[{path:"",line:0,column:0,message:errorTextsV1(error).replace(/\s+/gu," ").trim().slice(0,300)}];}
 }
 const last=lastGoodV1(store,pointer,blocked,nowMs);if(last)return last;
 const first=blocked[0]!;throw refuseCachingV1("failed","cargo.no-sealed-snapshot-of-the-tooling-could",{attempts:String(attempts),value:String(first.path?`${first.path}:${first.line}:${first.column} `:""),message:String(first.message)});
}

/** 🪢️ The digest that has replaced the sealed snapshot `own` for the same entries, or `undefined` while `own` is still the newest: a long-lived process that runs from a snapshot (the garbage-collection watcher) ends when this answers, so a fresh process starts on the current tooling and no old code keeps serving beside it. */
export function supersedingSealV1(root:string,own:string):string|undefined{
 const store=sealStoreV1(root);
 try{
  const read=(digest:string)=>{const marker=join(store,digest,policy.marker);return{entries:JSON.stringify((JSON.parse(readFileSync(marker,"utf8")) as{entries:unknown}).entries),at:statSync(marker).mtimeMs};};
  const mine=read(own);let best:{digest:string;at:number}|undefined;
  for(const name of readdirSync(store)){
   if(name===own||!digestPattern.test(name))continue;
   try{const row=read(name);if(row.entries===mine.entries&&row.at>mine.at&&(!best||row.at>best.at))best={digest:name,at:row.at};}catch{}
  }
  return best?.digest;
 }catch{return undefined;}
}

/** 🏛️ {@link sealUnleasedV1} plus the lease of a build that uses the snapshot: with `options.lease` the sealed directory is leased for that process (default: this one) before it is returned, so the collector of a peer never retires it while the build runs, and a directory a peer retired between the publish and the lease is sealed once more. */
export function sealModulesV1(root:string,entries:readonly string[],options:SealOptionsV1={}):SealedModulesV1{
 let sealed=sealUnleasedV1(root,entries,options);
 if(options.lease===undefined)return sealed;
 const leaseOf=(digest:string)=>leaseSealedV1(root,digest,{...options.lease!.pid===undefined?{}:{pid:options.lease!.pid},...options.nowMs===undefined?{}:{nowMs:options.nowMs}});
 leaseOf(sealed.digest);
 if(!completeV1(sealed.directory)){sealed=sealUnleasedV1(root,entries,options);leaseOf(sealed.digest);}
 return sealed;
}
