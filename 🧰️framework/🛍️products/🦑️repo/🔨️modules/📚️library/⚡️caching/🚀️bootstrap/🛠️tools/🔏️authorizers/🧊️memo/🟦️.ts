import{createHash}from"node:crypto";
import{constants,readFileSync}from"node:fs";
import{lstat,mkdir,open,readdir,rename,rm,writeFile}from"node:fs/promises";
import{homedir}from"node:os";
import{dirname,isAbsolute,join,resolve}from"node:path";
import{runtimeKeyV1}from"../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import authorizerSchema from"../🧬️schema/🔣️.json"with{type:"json"};
import{currentNxAuthorizerReadSessionV1}from"../🔒️read-session/🟦️.ts";
import{buildSourceCapacityV1}from"../../../../../🏗️build/📥️source/🔏️closure/📏️capacity/🟦️.ts";
import closureSchema from"../../../../../🏗️build/📥️source/🔏️closure/🧬️schema/🔣️.json"with{type:"json"};

/** 👁️ One filesystem fact a capture depended on beyond the bytes of its files: a path that was absent, the entries of a data directory it listed, or a package it resolved. */
export type NxAuthorizerObservationV1=
 |Readonly<{kind:"absent";path:string}>
 |Readonly<{kind:"directory";path:string;entries:readonly(readonly[string,"d"|"f"])[]}>
 |Readonly<{kind:"package";specifier:string;from:string;candidate:string|null;mark:string|null}>;

/** 🧊️ Everything a later process needs to prove that a finished capture is still the capture of the present tree. */
export interface NxAuthorizerMemoV1{
 readonly version:1;
 readonly installed:boolean;
 readonly implementation:string;
 readonly root:string;
 readonly entry:string;
 readonly directories:readonly Readonly<{path:string;dev:string;ino:string}>[];
 readonly observations:readonly NxAuthorizerObservationV1[];
 readonly manifest:Readonly<{version:1;mode:"release";entry:string;resolutions:readonly Readonly<{specifier:string;path:string}>[];sources:readonly Readonly<{path:string;sha256:string}>[]}>;
 readonly marks:Readonly<Record<string,string>>;
 readonly imports:Readonly<Record<string,Readonly<Record<string,string>>>>;
 readonly shapes?:Readonly<Record<string,string>>;
}

/** 🎛️ The environment variable that switches the source memo: `on` (default) or `off`; anything else is refused in both languages. */
export const NX_AUTHORIZER_MEMO_VARIABLE_V1="SEMIO_REPO_SOURCE_MEMO";
const MEMO_POLICY=authorizerSchema.$defs.MemoPolicy.const,MAXIMUM_MEMO_BYTES=BigInt(MEMO_POLICY.maximumFileBytes),MAXIMUM_SOURCE_FILE_BYTES=BigInt(closureSchema.definitions.Policy.const.maximumFileBytes),CONCURRENCY=MEMO_POLICY.concurrency;
/** 🪪️ The files, relative to this module, whose bytes decide what a capture contains. */
export const NX_AUTHORIZER_MEMO_IMPLEMENTATION_FILES_V1=Object.freeze(["../🟦️.ts","../🧬️schema/🔣️.json","../🧭️sites/🟦️.ts","../🧭️sites/🧬️schema/🔣️.json","../../../../../🏗️build/📥️source/🔏️closure/🟢️node/🟨️jsx.mjs","../📦️workspace/🟦️.ts","../🔒️read-session/🟦️.ts","./🟦️.ts"] as const);
let implementation:string|undefined;

/** 🧬️ Identifies the code that decides what a capture contains - the capture, its import-site reader, its workspace resolver, this memo - and the runtime that scans imports, so a memo is never served by an implementation other than the one that wrote it. */
export function nxAuthorizerMemoImplementationV1():string{
 if(implementation===undefined){
  const digest=createHash("sha256").update(runtimeKeyV1()+"\0").update(JSON.stringify(closureSchema.definitions.JsxCompiler.const)+"\0");
  for(const name of NX_AUTHORIZER_MEMO_IMPLEMENTATION_FILES_V1)digest.update(name+"\0").update(readFileSync(new URL(name,import.meta.url)));
  implementation=digest.digest("hex");
 }
 return implementation;
}

/** 🔎️ Reads the memo switch; an unknown value is a refusal, never a silent default. */
export function readNxAuthorizerMemoSwitchV1(environment:Readonly<Record<string,string|undefined>>=process.env):boolean{
 const raw=environment[NX_AUTHORIZER_MEMO_VARIABLE_V1]??"on",value=raw.toLowerCase();
 if(value==="on")return true;
 if(value==="off")return false;
 throw Error(`Expected ${NX_AUTHORIZER_MEMO_VARIABLE_V1}=on|off, got "${raw}" / Erwartet ${NX_AUTHORIZER_MEMO_VARIABLE_V1}=on|off, erhalten "${raw}"`);
}

/** 🏠️ The per-user cache directory of this host, outside every checkout and every managed partition so that nested processes with another TMPDIR find the same memo. */
export function nxAuthorizerMemoBaseV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform,home:string=homedir()):string{
 if(platform==="darwin")return join(home,"Library","Caches","semio-repo");
 if(platform==="win32")return join(environment.LOCALAPPDATA||join(home,"AppData","Local"),"semio-repo","cache");
 return join(isAbsolute(environment.XDG_CACHE_HOME??"")?environment.XDG_CACHE_HOME!:join(home,".cache"),"semio-repo");
}

/** 🗂️ The memo file of one workspace and one capture entry. */
export function nxAuthorizerMemoFileV1(base:string,root:string,entry:string,installed:boolean,catalogueData=false):string{
 const digest=(value:string)=>createHash("sha256").update(value).digest("hex").slice(0,20);
 return join(base,"source-memo",digest(resolve(root)),digest(entry+(installed?"\0installed":"")+(catalogueData?"\0catalogue-data":""))+".json");
}

const stamp=(row:{dev:bigint;ino:bigint;size:bigint;nlink:bigint;mtimeNs:bigint;ctimeNs:bigint})=>[row.dev,row.ino,row.size,row.nlink,row.mtimeNs,row.ctimeNs].join(":");
const digestOf=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

async function pool<T>(items:readonly T[],work:(item:T)=>Promise<boolean>,signal:AbortSignal):Promise<boolean>{
 let next=0,ok=true;
 const lane=async()=>{while(ok&&next<items.length){signal.throwIfAborted();const item=items[next++]!;if(!await work(item))ok=false;}};
 await Promise.all(Array.from({length:Math.min(CONCURRENCY,items.length)},lane));
 signal.throwIfAborted();
 return ok;
}

type MemoSourceBudgetV1=Readonly<{take:(bytes:number)=>boolean;release:(bytes:number)=>void;exceeded:()=>boolean}>;

/** 📏️ Charges retained and in-flight source bodies before allocating their buffers. */
function memoSourceBudgetV1(files:number):MemoSourceBudgetV1{
 let retained=0,exceeded=false;
 return{take:bytes=>{if(exceeded||!buildSourceCapacityV1(files,retained+bytes)){exceeded=true;return false;}retained+=bytes;return true;},release:bytes=>{retained-=bytes;},exceeded:()=>exceeded};
}

/** 📖️ Reads one original regular source and answers only the remembered bytes. */
async function readRememberedV1(absolute:string,sha256:string,budget:MemoSourceBudgetV1):Promise<Uint8Array|undefined>{
 const session=currentNxAuthorizerReadSessionV1(),held=session?.files.get(absolute);
 if(held!==undefined){try{const bytes=await held;return bytes.byteLength<=Number(MAXIMUM_SOURCE_FILE_BYTES)&&digestOf(bytes)===sha256&&budget.take(bytes.byteLength)?bytes:undefined;}catch{return undefined;}}
 const bytes=await readStableV1(absolute,MAXIMUM_SOURCE_FILE_BYTES,sha256,budget);
 if(bytes!==undefined&&session!==undefined){const chosen=session.files.get(absolute);if(chosen!==undefined){const first=await chosen;return digestOf(first)===sha256?first:undefined;}session.charge(bytes.byteLength);session.files.set(absolute,Promise.resolve(bytes));}
 return bytes;
}

async function readStableV1(absolute:string,maximum:bigint,sha256?:string,budget?:MemoSourceBudgetV1):Promise<Uint8Array|undefined>{
 let handle;
 try{handle=await open(absolute,constants.O_RDONLY|(constants.O_NOFOLLOW??0));}catch{return undefined;}
 let charged=0,kept=false;
 try{
  const before=await handle.stat({bigint:true});
  if(!before.isFile()||before.nlink!==1n||before.size>maximum)return undefined;
  const length=Number(before.size);
  if(budget&&!budget.take(length))return undefined;
  charged=length;
  const bytes=Buffer.alloc(length);
  for(let offset=0;offset<bytes.length;){const row=await handle.read(bytes,offset,bytes.length-offset,offset);if(!row.bytesRead)return undefined;offset+=row.bytesRead;}
  const tail=await handle.read(Buffer.alloc(1),0,1,bytes.length),after=await handle.stat({bigint:true}),named=await lstat(absolute,{bigint:true});
  if(tail.bytesRead||named.isSymbolicLink()||stamp(before)!==stamp(after)||stamp(before)!==stamp(named)||sha256!==undefined&&digestOf(bytes)!==sha256)return undefined;
  kept=true;return bytes;
 }catch{return undefined;}finally{if(!kept)budget?.release(charged);try{await handle.close();}catch{}}
}

async function absentV1(absolute:string):Promise<boolean>{
 const session=currentNxAuthorizerReadSessionV1(),known=session?.kinds.get(absolute)??(session?.listings.get(absolute)?.absent===true?"absent":undefined);
 if(known!==undefined)return known==="absent";
 try{await lstat(absolute);return false;}catch(error){const code=(error as NodeJS.ErrnoException).code;const absent=code==="ENOENT"||code==="ENOTDIR";if(absent&&session!==undefined&&!session.kinds.has(absolute))session.kinds.set(absolute,"absent");return absent;}
}

async function listedV1(absolute:string,entries:readonly(readonly[string,"d"|"f"])[]):Promise<boolean>{
 const session=currentNxAuthorizerReadSessionV1(),held=session?.listings.get(absolute);
 if(held!==undefined)return held.absent!==true&&held.rows.length===entries.length&&[...held.rows].sort((a,b)=>Buffer.compare(Buffer.from(a.name),Buffer.from(b.name))).every((row,index)=>row.name===entries[index]![0]&&(row.directory?"d":"f")===entries[index]![1]);
 try{
  const facts=await lstat(absolute);
  if(!facts.isDirectory()||facts.isSymbolicLink())return false;
  const rows=await readdir(absolute,{withFileTypes:true}),seen:(readonly[string,"d"|"f"])[]=[];
  for(const row of rows){if(row.isSymbolicLink())return false;if(row.isDirectory())seen.push([row.name,"d"]);else if(row.isFile())seen.push([row.name,"f"]);else return false;}
  seen.sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0])));
  const holds=seen.length===entries.length&&seen.every((row,index)=>row[0]===entries[index]![0]&&row[1]===entries[index]![1]);
  if(holds&&session!==undefined&&!session.listings.has(absolute)){const kept:{name:string;directory:boolean;size:bigint}[]=[];for(const[name,kind] of seen)kept.push({name,directory:kind==="d",size:kind==="f"&&name.endsWith(".json")?(await lstat(join(absolute,name),{bigint:true})).size:0n});if(!session.listings.has(absolute))session.listings.set(absolute,{rows:kept});}
  return holds;
 }catch{return false;}
}

async function directoryHoldsV1(row:Readonly<{path:string;dev:string;ino:string}>,root:string):Promise<boolean>{
 try{const facts=await lstat(join(root,row.path||"."),{bigint:true});return facts.isDirectory()&&!facts.isSymbolicLink()&&String(facts.dev)===row.dev&&String(facts.ino)===row.ino;}catch{return false;}
}

/** 🔁️ Proves the memo against the present tree: every remembered file reads back with its remembered digest, every ancestor directory is the same directory, every remembered absence and listing is unchanged; answers the file bytes, or nothing when anything differs. Package observations are proven by the caller, which owns resolution. */
export async function replayNxAuthorizerMemoV1(root:string,memo:NxAuthorizerMemoV1,signal:AbortSignal):Promise<ReadonlyMap<string,Uint8Array>|undefined>{
 const base=resolve(root),contents=new Map<string,Uint8Array>();
 if(memo.version!==1||memo.root!==base||memo.implementation!==nxAuthorizerMemoImplementationV1()||!nxAuthorizerMemoObservationsSafeV1(memo.observations)||!buildSourceCapacityV1(memo.manifest.sources.length,0))return undefined;
 const directories=await verifyNxAuthorizerMemoDirectoriesV1(base,memo,signal);
 if(!directories)return undefined;
 const observed=await pool(memo.observations.filter(row=>row.kind!=="package"),async row=>row.kind==="absent"?absentV1(join(base,row.path)):row.kind==="directory"?listedV1(join(base,row.path),row.entries):true,signal);
 if(!observed)return undefined;
 const budget=memoSourceBudgetV1(memo.manifest.sources.length);
 const files=await pool(memo.manifest.sources,async row=>{const bytes=await readRememberedV1(join(base,row.path),row.sha256,budget);if(!bytes)return false;contents.set(row.path,bytes);return true;},signal);
 return files?contents:undefined;
}

/** 🩹️ Like {@link replayNxAuthorizerMemoV1}, but a file whose bytes differ (or that vanished) does not end the replay: every other fact still has to hold, and the paths whose bytes differ are answered beside the bytes of the unchanged files, so a caller re-reads only those and keeps the rest of the memo when their import shape is unchanged. */
export async function replayNxAuthorizerMemoPartialV1(root:string,memo:NxAuthorizerMemoV1,signal:AbortSignal):Promise<Readonly<{contents:ReadonlyMap<string,Uint8Array>;changed:readonly string[]}>|undefined>{
 const base=resolve(root),contents=new Map<string,Uint8Array>(),changed:string[]=[];
 if(memo.version!==1||memo.root!==base||memo.implementation!==nxAuthorizerMemoImplementationV1()||memo.shapes===undefined||!nxAuthorizerMemoObservationsSafeV1(memo.observations)||!buildSourceCapacityV1(memo.manifest.sources.length,0))return undefined;
 if(!await verifyNxAuthorizerMemoDirectoriesV1(base,memo,signal))return undefined;
 if(!await pool(memo.observations.filter(row=>row.kind!=="package"),async row=>row.kind==="absent"?absentV1(join(base,row.path)):row.kind==="directory"?listedV1(join(base,row.path),row.entries):true,signal))return undefined;
 const budget=memoSourceBudgetV1(memo.manifest.sources.length);
 await pool(memo.manifest.sources,async row=>{const bytes=await readRememberedV1(join(base,row.path),row.sha256,budget);if(bytes)contents.set(row.path,bytes);else changed.push(row.path);return !budget.exceeded();},signal);
 return budget.exceeded()?undefined:{contents,changed};
}

function nxAuthorizerMemoPathSafeV1(path:unknown):path is string{return typeof path==="string"&&!isAbsolute(path)&&!/^[A-Za-z]:/u.test(path)&&!path.includes("\\")&&!path.split("/").includes("..");}

function nxAuthorizerMemoObservationsSafeV1(rows:readonly NxAuthorizerObservationV1[]):boolean{return Array.isArray(rows)&&rows.every(row=>row!==null&&typeof row==="object"&&(row.kind==="package"?nxAuthorizerMemoPathSafeV1(row.from):(row.kind==="absent"||row.kind==="directory")&&nxAuthorizerMemoPathSafeV1(row.path)));}

/** 🧭️ Computes the exact ancestor coordinates for the captured file roster. */
export function nxAuthorizerMemoDirectoryPathsV1(paths:readonly string[]):readonly string[]{
 const names=new Set<string>([""]);
 for(const path of paths){let current=dirname(path);while(current!=="."&&!names.has(current)){names.add(current);current=dirname(current);}}
 return [...names].sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
}

/** 📚️ Lists the distinct directories a set of captured files lives in, from the root down, with their identity at this moment. */
export async function nxAuthorizerMemoDirectoriesV1(root:string,paths:readonly string[]):Promise<readonly Readonly<{path:string;dev:string;ino:string}>[]|undefined>{
 if(paths.some(path=>!nxAuthorizerMemoPathSafeV1(path)))return undefined;
 const names=nxAuthorizerMemoDirectoryPathsV1(paths);
 const rows:{path:string;dev:string;ino:string}[]=[];
 try{
  for(const path of names){
   const facts=await lstat(join(root,path||"."),{bigint:true});
   if(!facts.isDirectory()||facts.isSymbolicLink())return undefined;
   rows.push({path,dev:String(facts.dev),ino:String(facts.ino)});
  }
 }catch{return undefined;}
 return rows;
}

export async function verifyNxAuthorizerMemoDirectoriesV1(root:string,memo:NxAuthorizerMemoV1,signal:AbortSignal):Promise<boolean>{
 const sources=memo.manifest.sources.map(row=>row.path);
 if(sources.some(path=>!nxAuthorizerMemoPathSafeV1(path)))return false;
 const paths=nxAuthorizerMemoDirectoryPathsV1(sources);
 return memo.directories.length===paths.length&&memo.directories.every((row,index)=>row.path===paths[index])&&
  await pool(memo.directories,row=>directoryHoldsV1(row,root),signal);
}

/** 📥️ Loads a memo file; a missing, torn or foreign file is no memo. */
export async function readNxAuthorizerMemoV1(file:string):Promise<NxAuthorizerMemoV1|undefined>{
 try{
  const bytes=await readStableV1(file,MAXIMUM_MEMO_BYTES);if(!bytes)return undefined;
  const value=JSON.parse(Buffer.from(bytes.buffer,bytes.byteOffset,bytes.byteLength).toString("utf8")) as Partial<NxAuthorizerMemoV1>;
  return value&&value.version===1&&typeof value.root==="string"&&typeof value.entry==="string"&&Array.isArray(value.directories)&&Array.isArray(value.observations)&&value.manifest&&Array.isArray(value.manifest.sources)&&value.marks&&value.imports?value as NxAuthorizerMemoV1:undefined;
 }catch{return undefined;}
}

/** 📤️ Stores a memo atomically (written and flushed to a temporary file, then renamed, so a crash leaves the old memo or none, never a torn one) with owner-only permissions; a failure to store costs only the next capture and is never an error. */
export async function writeNxAuthorizerMemoV1(file:string,memo:NxAuthorizerMemoV1):Promise<void>{
 const temporary=file+"."+process.pid+"."+Date.now()+".tmp";
 try{
  await mkdir(dirname(file),{recursive:true,mode:0o700});
  const handle=await open(temporary,"w",0o600);
  try{await handle.writeFile(JSON.stringify(memo));await handle.sync();}finally{await handle.close();}
  await rename(temporary,file);
 }catch{try{await rm(temporary,{force:true});}catch{}}
}
