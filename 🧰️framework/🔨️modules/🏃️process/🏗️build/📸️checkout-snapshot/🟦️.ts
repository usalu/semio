import {createHash,randomBytes} from "node:crypto";
import {CheckoutRowTableV1,compareUtf8PathsV1} from "./📦️row-table/🟦️.ts";
import {constants,createReadStream,type BigIntStats} from "node:fs";
import {chmod,copyFile,lstat,mkdir,open,opendir,readFile,readdir,readlink,realpath,rename,rm,stat,symlink,utimes,writeFile} from "node:fs/promises";
import {lstatSync,readdirSync,readFileSync,readlinkSync,realpathSync} from "node:fs";
import {nativeStatfsSyncV1} from "../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {churnLanguagesV1,concurrentEditV1} from "../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {inspectStableTreePairV1,observeChurningTreeV1,observeStableTreeV1,type StableTreeEntryV1,type StableTreeOptionsV1} from "../../../📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts";
import {machinePathV1} from "../🏠️machine-state/🟦️.ts";
import {checkoutSnapshotShortBaseV1} from "./🏠️short-base/🟦️.ts";
import {ownProcessIdentityV1,processIdentityOfV1,processPidExistsV1,type ProcessIdentityV1} from "../../🔖️identity/🟦️.ts";
import {processPidLivenessV1} from "../../🔖️identity/🫀️pid-existence/🟦️.ts";
import {acquireResourceLease,ResourceLeaseTimeoutErrorV1} from "../../🔒️leases/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import extentSchema from "./🧬️schema/extent.json" with {type:"json"};
import {compileJsonSchemaSubset} from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {ensureHotVolumeSilenceV1,type HotVolumePortsV1} from "../🤫️hot-volume/🟦️.ts";
import {settleSnapshotCargoLocksV1,type CheckoutSettlerV1} from "./🔒️lock-settle/🟦️.ts";
import {generatedOutputDirectoryV1} from "./🚫️generated-output/🟦️.ts";
import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";
export type {CheckoutSettlerV1} from "./🔒️lock-settle/🟦️.ts";

const protocol=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Protocol.const)) as Readonly<{version:1;stateDirectory:string;directory:string;retiredDirectories:readonly string[];idCharacters:number;maximumRootCharacters:number;maximumFiles:number;retained:number;minimumFreeBytes:number;holdersName:string;scopedHolderTokenBytes:number;stepPrefix:string;closureRootEntries:readonly string[];maximumTotalBytes:number;receiptName:string;rowsName:string;progressEvery:number;hashInMemoryBytes:number;generatedOutputLinkDirectories:readonly string[];generatedOutputDirectories:readonly(readonly string[])[];environment:Readonly<{root:string;state:string;digest:string;origin:string}>;excludeRootEntries:readonly string[];excludeEverywhere:readonly string[];linkEverywhere:readonly string[];texts:Readonly<Record<string,Readonly<Record<"created"|"reused"|"progress"|"pruned"|"tooLong"|"notSnapshot",string>>>>}>);

/** 📸️ The closed numbers, names and EN/DE texts of the checkout snapshot, exactly as the schema declares them.
 * @see ./🧬️schema/🔣️.json */
export function checkoutSnapshotProtocolV1():typeof protocol{return protocol;}

/** 🧾️ One captured entry: a file with the SHA-256 of its bytes, or a symbolic link with its literal target. Paths are relative to the workspace and use `/`. */
export type CheckoutRowV1=Readonly<{kind:"file";path:string;sha256:string;bytes:number;executable:boolean}|{kind:"link";path:string;target:string}>;
/** 📸️ One immutable source generation: where it lives, which live workspace it copies, the digest of its rows and what the capture cost. */
export type CheckoutSnapshotV1=Readonly<{version:1;origin:string;state:string;root:string;id:string;digest:string;files:number;links:number;bytes:number;reused:boolean;attempts:number}>;
/** 📣️ One progress report of a capture. */
export type CheckoutProgressV1=Readonly<{phase:"copy"|"seal"|"reuse";files:number;bytes:number;text:string}>;
/** 🎛️ The ports of one capture: the live workspace, the state directory (default: the machine state of the workspace), an allow-list of root entries, the progress report, the cancellation signal and the options of the stable tree observation. `afterCopy` is a test seam called after each consumed file. `expectedDigest` (64 lowercase hex) makes the capture exact: it publishes the generation only when it seals exactly that digest and then refuses with `build.exact-checkout-generation-required`, prunes nothing before it succeeded and never repairs a retained generation of that digest that no longer verifies. */
/** 🧹️ The retention a capture applies before and after it; every field defaults to the protocol. */
export type CheckoutRetentionV1=Readonly<{retained?:number;maximumTotalBytes?:number;minimumFreeBytes?:number;free?:(path:string)=>number}>;
/** 🎛️ The ports of one capture (see above); `retention` overrides the pruning numbers, `step` names the queue step whose attempts share one snapshot and `fresh` demands a new capture for it. */
export type CheckoutSnapshotRequestV1=Readonly<{retention?:CheckoutRetentionV1;workspace:string;state?:string;entries?:readonly string[];omitGeneratedOutputs?:boolean;omitGeneratedDependencyBindingLink?:(path:string)=>boolean;portableDependencyBindings?:ReadonlyMap<string,string>;signal?:AbortSignal;onProgress?:(event:CheckoutProgressV1)=>void;onEvent?:(text:string)=>void;onReuseTiming?:(stage:"inventory"|"bytes"|"confirmation",milliseconds:number)=>void;environment?:Readonly<Record<string,string|undefined>>;observation?:StableTreeOptionsV1;readOnly?:boolean;step?:string;owner?:number;fresh?:boolean;now?:()=>number;afterCopy?:(path:string)=>void|Promise<void>;settle?:CheckoutSettlerV1|false;churn?:"tolerant"|"stable";closure?:readonly string[];fileObserver?:(root:string)=>CheckoutSnapshotFileObserverV1;guardWrite?:(copiedBytes:number,pendingBytes:number)=>void;expectedDigest?:string}>;
type CheckoutStageScopeV1=Readonly<{workspace:string;stage:string;files:readonly string[];signal:AbortSignal;dev:bigint;ino:bigint;physical:string;cargo:ReadonlySet<string>}>;
const checkoutStagesV1=new WeakMap<object,CheckoutStageScopeV1>();
/** 🪪️ Requires the exact live stage, captured roster and optionally one physical Cargo workspace pair. */
export function requireCheckoutStageV1(value:unknown,expected:Readonly<{workspace:string;stage:string;files:readonly string[];signal:AbortSignal;manifest?:string}>):void{
 const scope=value&&typeof value==="object"?checkoutStagesV1.get(value):undefined;if(!scope)throw Error("Live checkout stage required");scope.signal.throwIfAborted();
 if(scope.workspace!==resolve(expected.workspace)||scope.stage!==resolve(expected.stage)||scope.files!==expected.files||scope.signal!==expected.signal)throw Error("Exact checkout stage required");
 const facts=lstatSync(scope.stage,{bigint:true});if(!facts.isDirectory()||facts.isSymbolicLink()||facts.dev!==scope.dev||facts.ino!==scope.ino||realpathSync(scope.stage)!==scope.physical)throw Error("Physical checkout stage changed");
 if(expected.manifest!==undefined){const manifest=expected.manifest,tail=relative(scope.stage,manifest),name=tail.split(sep).join("/");if(!isAbsolute(manifest)||resolve(manifest)!==manifest||!tail||tail===".."||tail.startsWith(".."+sep)||isAbsolute(tail)||!name.endsWith("Cargo.toml")||!scope.cargo.has(name)||!scope.cargo.has((name.includes("/")?name.slice(0,name.lastIndexOf("/")+1):"")+"Cargo.lock"))throw Error("Captured Cargo workspace required");for(const path of [manifest,join(dirname(manifest),"Cargo.lock")]){const file=lstatSync(path);if(!file.isFile()||file.isSymbolicLink()||realpathSync(path)!==join(scope.physical,relative(scope.stage,path)))throw Error("Physical captured Cargo source required");}}
}
/** 🔐️ Lends stage evidence only while its checkout settlement callback runs. */
async function withCheckoutStageV1<T>(workspace:string,stage:string,files:readonly string[],signal:AbortSignal,body:(proof:object)=>Promise<T>):Promise<T>{
 signal.throwIfAborted();const facts=lstatSync(stage,{bigint:true});if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Physical checkout stage required");const proof=Object.freeze({}) as object,scope=Object.freeze({workspace:resolve(workspace),stage:resolve(stage),files,signal,dev:facts.dev,ino:facts.ino,physical:realpathSync(stage),cargo:new Set(files.filter(file=>file==="Cargo.toml"||file.endsWith("/Cargo.toml")||file==="Cargo.lock"||file.endsWith("/Cargo.lock")))});checkoutStagesV1.set(proof,scope);
 try{const result=await body(proof);requireCheckoutStageV1(proof,{workspace,stage,files,signal});return result;}finally{checkoutStagesV1.delete(proof);}
}

type SelectionV1=Readonly<{entries:readonly string[];omitGeneratedOutputs:boolean;portableDependencyBindings?:true}>;
type ReceiptV1=Readonly<{version:1;origin:string;digest:string;files:number;links:number;bytes:number;selection?:SelectionV1}>;
const reusePolicy=schema.definitions.ReusePolicy.const;
const snapshotIdPattern=new RegExp("^[a-f0-9]{"+protocol.idCharacters+"}$","u");
const idleSignal=new AbortController().signal;

type ConsumedV1=Readonly<{kind:"file";sha256:string;bytes:number;executable:boolean}|{kind:"link";target:string}>;

function alive(pid:number):boolean{
 return Number.isSafeInteger(pid)&&pid>0&&processPidExistsV1(pid);
}

type CheckoutStepV1=Readonly<{id:string;owner:number;ownerStartMs:number}>;

async function recordedStepV1(record:string,owner:ProcessIdentityV1):Promise<string>{
 try{
  const row=JSON.parse(await readFile(record,"utf8")) as Partial<CheckoutStepV1>;
  if(row.owner===owner.pid&&row.ownerStartMs===owner.startMs&&typeof row.id==="string"&&
     row.id.length===protocol.idCharacters&&/^[0-9a-f]+$/u.test(row.id))return row.id;
 }catch{}
 return "";
}

async function writeCheckoutRecordV1(path:string,record:CheckoutStepV1|ReceiptV1):Promise<void>{
 const staged=join(dirname(path),".record-"+process.pid+"-"+randomBytes(8).toString("hex"));
 try{
  await writeFile(staged,JSON.stringify(record),{flag:"wx"});
  await rename(staged,path);
 }finally{await rm(staged,{force:true});}
}

const posix=(path:string):string=>path.split(sep).join("/");
const sha256Of=(text:string|Uint8Array):string=>createHash("sha256").update(text).digest("hex");
const executableMode=(mode:number)=>process.platform!=="win32"&&(mode&0o111)!==0;

function say(key:keyof typeof protocol.texts[string],values:Readonly<Record<string,string|number>>,environment:Readonly<Record<string,string|undefined>>):string{
 return churnLanguagesV1(environment).map(language=>protocol.texts[language]![key].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]))).join("\n");
}

/** 📜️ The canonical text of rows: one line per entry sorted by the UTF-8 bytes of its path, `f<TAB>path<TAB>sha256<TAB>x|-` for a file and `l<TAB>path<TAB>target` for a link. Any language reproduces it from the tree.
 * @see ./🧪️tests/🧫️fixtures/🔣️.json */
export function checkoutRowsTextV1(rows:readonly CheckoutRowV1[]):string{
 return encodeCheckoutRows(sortCheckoutRows(rows));
}

export {compareUtf8PathsV1};

function sortCheckoutRows(rows:readonly CheckoutRowV1[]):CheckoutRowV1[]{
 return [...rows].sort((left,right)=>compareUtf8PathsV1(left.path,right.path));
}

function encodeCheckoutRowV1(row:CheckoutRowV1):string{
 if(/[\t\n]/u.test(row.path))throw refuseProcessV1("invalid","build.snapshot-paths-must-not-contain-tabs-or",{detail:JSON.stringify(row.path)});
 return row.kind==="file"?"f\t"+row.path+"\t"+row.sha256+"\t"+(row.executable?"x":"-")+"\n":"l\t"+row.path+"\t"+row.target+"\n";
}

function encodeCheckoutRows(rows:readonly CheckoutRowV1[]):string{
 return rows.map(encodeCheckoutRowV1).join("");
}

function hashCheckoutRowsV1(rows:readonly CheckoutRowV1[],signal?:AbortSignal):string{
 const hash=createHash("sha256");
 for(const row of rows){signal?.throwIfAborted();hash.update(encodeCheckoutRowV1(row));}
 return hash.digest("hex");
}

/** 🔏️ The digest of rows: the SHA-256 of their canonical text. @see https://csrc.nist.gov/pubs/fips/180-4/upd1/final */
export const checkoutRowsDigestV1=(rows:readonly CheckoutRowV1[]):string=>hashCheckoutRowsV1(sortCheckoutRows(rows));

/** 🆔️ The directory name of a snapshot: the leading characters of its digest. */
export const checkoutSnapshotIdV1=(digest:string):string=>digest.slice(0,protocol.idCharacters);

/** 🗂️ The directory below which snapshots of `workspace` live: `<machine state>/s`, so a short root that the replica never copies. */
export const checkoutSnapshotBaseV1=(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env):string=>checkoutSnapshotShortBaseV1(workspace,environment);

async function hashFileV1(path:string,bytes?:number,signal?:AbortSignal):Promise<string>{
 signal?.throwIfAborted();
 if(bytes!==undefined&&bytes<=protocol.hashInMemoryBytes)return sha256Of(await readFile(path,signal?{signal}:undefined));
 const hash=createHash("sha256");
 for await(const chunk of createReadStream(path,signal?{signal}:undefined)){signal?.throwIfAborted();hash.update(chunk);}
 return hash.digest("hex");
}

async function writeCheckoutRowLedgerV1(path:string,table:CheckoutRowTableV1,signal:AbortSignal):Promise<string>{
 signal.throwIfAborted();
 const hash=createHash("sha256"),file=await open(path,"w");
 try{
  for(const chunk of table.textChunks()){
   signal.throwIfAborted();
   const bytes=Buffer.from(chunk);
   hash.update(bytes);
   await file.writeFile(bytes,{signal});
  }
  return hash.digest("hex");
 }finally{await file.close();}
}

async function linkTypeV1(target:string,from:string):Promise<"junction"|"file"|undefined>{
 if(process.platform!=="win32")return undefined;
 return(await stat(resolve(dirname(from),target)).catch(()=>undefined))?.isDirectory()?"junction":"file";
}

async function removeTreeV1(path:string):Promise<void>{
 try{await rm(path,{recursive:true,force:true,maxRetries:3});return;}catch{}
 const open=async(directory:string):Promise<void>=>{
  await chmod(directory,0o700).catch(()=>{});
  for(const entry of await readdir(directory,{withFileTypes:true}).catch(()=>[])){
   const child=join(directory,entry.name);
   if(entry.isDirectory())await open(child);
   else if(entry.isFile()&&(await lstat(child).catch(()=>undefined))?.nlink===1)await chmod(child,0o600).catch(()=>{});
  }
 };
 await open(path);
 await rm(path,{recursive:true,force:true,maxRetries:3});
}

async function pool<T>(items:readonly T[],width:number,body:(item:T)=>Promise<void>):Promise<void>{
 let next=0,stopped=false;
 const workers=Array.from({length:Math.min(width,items.length)},async()=>{
  while(!stopped&&next<items.length){
   try{await body(items[next++]!);}
   catch(error){stopped=true;throw error;}
  }
 });
 try{await Promise.all(workers);}
 catch(error){await Promise.allSettled(workers);throw error;}
}

async function validReceiptV1(root:string,digest:string):Promise<boolean>{
 try{const receipt=JSON.parse(await readFile(join(root,protocol.receiptName),"utf8")) as {digest?:string};return receipt.digest===digest;}catch{return false;}
}

async function withGenerationV1<T>(base:string,id:string,mode:"shared"|"exclusive",signal:AbortSignal,body:()=>Promise<T>,wait=reusePolicy.lockWaitMilliseconds):Promise<T>{
 const lease=await acquireResourceLease({directory:join(base,reusePolicy.lockDirectory),resource:"checkout-snapshot:"+id,mode,signal,timeoutMs:wait});
 try{signal.throwIfAborted();return await body();}finally{lease.release();}
}

async function readWarmReceipt(root:string,origin:string,id:string,signal:AbortSignal):Promise<ReceiptV1|undefined>{
 try{
  const member=await readCheckoutMetadata(join(root,protocol.receiptName),reusePolicy.maximumReceiptBytes,signal);
  if(!member)return;
  const row=JSON.parse(member.bytes.toString("utf8")) as ReceiptV1;
  if(row.version===1&&row.origin===origin&&typeof row.digest==="string"&&row.digest.length===64&&sha256Pattern.test(row.digest)
   &&checkoutSnapshotIdV1(row.digest)===id&&[row.files,row.links,row.bytes].every(value=>Number.isSafeInteger(value)&&value>=0)
   &&row.files+row.links<=protocol.maximumFiles&&Object.keys(row).every(key=>["version","origin","digest","files","links","bytes","selection"].includes(key)))return row;
 }catch{signal.throwIfAborted();}
}

async function readPhysicalCheckoutMetadataV1<T>(path:string,maximum:number,signal:AbortSignal,consume:(chunks:AsyncIterable<Uint8Array>,length:number)=>Promise<T>){
 signal.throwIfAborted();
 const info=await lstat(path,{bigint:true});
 if(!info.isFile()||info.nlink!==1n||info.size>BigInt(maximum))return;
 const handle=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 const length=Number(info.size);
 let offset=0;
 async function* chunks(){
  const buffer=Buffer.allocUnsafe(Math.min(64*1024,length));
  while(offset<length){
   signal.throwIfAborted();
   const {bytesRead}=await handle.read(buffer,0,Math.min(buffer.length,length-offset),null);
   if(bytesRead===0)return;
   offset+=bytesRead;
   yield buffer.subarray(0,bytesRead);
  }
 }
 try{
  if(!sameFile(info,await handle.stat({bigint:true})))return;
  const value=await consume(chunks(),length);
  if(offset!==length||!sameFile(info,await handle.stat({bigint:true}))||!sameFile(info,await lstat(path,{bigint:true})))return;
  return {value,info};
 }finally{await handle.close();}
}

async function readCheckoutMetadata(path:string,maximum:number,signal:AbortSignal){
 const member=await readPhysicalCheckoutMetadataV1(path,maximum,signal,async(chunks,length)=>{
  const bytes=Buffer.alloc(length);
  let offset=0;
  for await(const chunk of chunks){bytes.set(chunk,offset);offset+=chunk.length;}
  return bytes;
 });
 return member&&{bytes:member.value,info:member.info};
}

function sameSelection(actual:SelectionV1|undefined,expected:SelectionV1):boolean{
 return !!actual&&actual.portableDependencyBindings===expected.portableDependencyBindings&&Object.keys(actual).length===(expected.portableDependencyBindings===true?3:2)&&actual.omitGeneratedOutputs===expected.omitGeneratedOutputs
  &&Array.isArray(actual.entries)&&actual.entries.length===expected.entries.length&&actual.entries.every((entry,index)=>entry===expected.entries[index]);
}

async function reusedCheckoutV1(receipt:ReceiptV1,root:string,state:string,id:string,clock:()=>number,environment:Readonly<Record<string,string|undefined>>,onEvent?:CheckoutSnapshotRequestV1["onEvent"]):Promise<CheckoutSnapshotV1>{
 const now=new Date(clock());
 await utimes(join(root,protocol.receiptName),now,now).catch(()=>{});
 const {origin,digest,files,links,bytes}=receipt;
 onEvent?.(say("reused",{id,files,root},environment));
 return Object.freeze({version:1,origin,state,root,id,digest,files,links,bytes,reused:true,attempts:0});
}

type ReuseV1=Readonly<{base:string;origin:string;state:string;selection:SelectionV1;selected:(path:string)=>boolean;link:(path:string)=>boolean;signal:AbortSignal;clock:()=>number;environment:Readonly<Record<string,string|undefined>>;request:CheckoutSnapshotRequestV1;holder:string;registered:(id:string)=>void;observer:(root:string)=>CheckoutSnapshotFileObserverV1}>;

async function reuseCheckoutV1(input:ReuseV1):Promise<CheckoutSnapshotV1|undefined>{
 const {base,origin,state,selection,selected,link,signal,clock,environment,request,holder,registered,observer}=input;
 const ids=(await readdir(base,{withFileTypes:true})).filter(entry=>entry.isDirectory()&&snapshotIdPattern.test(entry.name)).map(entry=>entry.name);
 if(ids.length===0||ids.length>reusePolicy.candidateLimit)return;
 const candidates=await Promise.all(ids.map(async id=>({id,used:(await lstat(join(base,id,protocol.receiptName)).catch(()=>undefined))?.mtimeMs??0})));
 candidates.sort((left,right)=>right.used-left.used||(left.id<right.id?-1:1));
 const {id}=candidates[0]!,root=join(base,id);
 try{
  return await withGenerationV1(base,id,"shared",signal,async()=>{
   if(!(await lstat(root)).isDirectory())return;
   const receipt=await readWarmReceipt(root,origin,id,signal);
   if(!receipt||!sameSelection(receipt.selection,selection))return;
   const rowsPath=join(root,protocol.rowsName),document=await readPhysicalCheckoutMetadataV1(rowsPath,reusePolicy.maximumRowsBytes,signal,readCheckoutRowObservationsV1);
   if(!document||document.value.digest!==receipt.digest)return;
   const expected=document.value;
   if(expected.files.size!==receipt.files||expected.links.size!==receipt.links)return;
   let processed=0,bytes=0;
   const advance=(size:number)=>{
    bytes+=size;
    if(++processed%protocol.progressEvery===0||processed===1)request.onProgress?.(Object.freeze({phase:"reuse",files:processed,bytes,text:say("progress",{phase:"reuse",files:processed,mebibytes:Math.round(bytes/1048576)},environment)}));
   };
   const options={...request.observation,environment,signal};
   const live=await inspectStableTreePairV1(
    {root:origin,options:{...options,include:selected},leaf:link},
    {root,options:{...options,include:path=>path!==rowsPath&&path!==join(root,protocol.receiptName)}},
    async(source,retained)=>{
     const liveDirectories=new Set([...source.directories].map(path=>posix(relative(origin,path))));
     if(retained.directories.size!==liveDirectories.size||[...retained.directories].some(path=>!liveDirectories.has(posix(relative(root,path)))))return;
     const stop=new AbortController(),batchSignal=AbortSignal.any([signal,stop.signal]);
     const check=async(tree:string,entries:ReadonlyMap<string,StableTreeEntryV1>,linked?:typeof link)=>{
      try{
       const result=await attestCheckoutRoster(tree,entries,expected,observer(tree),batchSignal,advance,linked);
       if(result?.total===receipt.bytes)return result;
       stop.abort();
      }catch(error){stop.abort(error);throw error;}
     };
     const results=await Promise.allSettled([check(origin,source.entries,link),check(root,retained.entries)]);
     if(results[0].status==="fulfilled"&&results[1].status==="fulfilled"&&results[1].value)return results[0].value?.rows;
    },request.onReuseTiming);
   if(!live||!sameFile(document.info,await lstat(rowsPath,{bigint:true})))return;
   const rows=sortCheckoutRows(live);
   if(hashCheckoutRowsV1(rows,signal)!==receipt.digest)return;
   signal.throwIfAborted();
   await recordHolderV1(base,id,holder);registered(id);
   return reusedCheckoutV1(receipt,root,state,id,clock,environment,request.onEvent);
  });
 }catch{signal.throwIfAborted();return;}
}

async function attestCheckoutRoster(root:string,entries:ReadonlyMap<string,StableTreeEntryV1>,expected:Pick<ReturnType<typeof checkoutRowsCollectorV1<CheckoutSnapshotFileObservationV1>>,"files"|"links">,observer:CheckoutSnapshotFileObserverV1,signal:AbortSignal,advance:(size:number)=>void,linked?: (path:string)=>boolean){
 if(entries.size!==expected.files.size+expected.links.size)return;
 const observed:CheckoutRowV1[]=[],files:{path:string;name:string;bytes:number}[]=[];
 let total=0;
 for(const [path,fact] of entries){
  signal.throwIfAborted();
  const name=posix(relative(root,path));
  if(fact.kind==="link"||linked?.(path)){
   const target=expected.links.get(name);
   if(!target||target!==(fact.kind==="link"?await readlink(path):path))return;
   if(linked)observed.push({kind:"link",path:name,target});
  }else{
   if(fact.kind!=="file"||!expected.files.has(name)||(!linked&&(fact.links!==1||(process.platform!=="win32"&&(fact.mode&0o222)!==0))))return;
   total+=fact.bytes;
   files.push({path,name,bytes:fact.bytes});
  }
 }
 const policy=schema.definitions.VerificationPolicy.const,{maximumFiles}=observer;
 if(!Number.isSafeInteger(maximumFiles)||maximumFiles<1||maximumFiles>policy.maximumBatchFiles)return;
 const physical=await realpath(root),buffer=Buffer.allocUnsafe(64*1024);
 for(let offset=0;offset<files.length;offset+=maximumFiles){
  signal.throwIfAborted();
  const batch=files.slice(offset,offset+maximumFiles),result=await observer.read(batch.map(file=>file.name),signal);
  if(result&&result.length!==batch.length)return;
  for(const [index,file] of batch.entries()){
   const actual=result?.[index]??await observeCheckoutFile(file.path,join(physical,file.name),buffer,signal),recorded=expected.files.get(file.name)!;
   if(!actual||actual.sha256!==recorded.sha256||actual.executable!==recorded.executable)return;
   if(linked)observed.push({kind:"file",path:file.name,bytes:file.bytes,...recorded});
   advance(file.bytes);
  }
 }
 return {rows:observed,total};
}

/** 🎯️ Whether a workspace-relative path lies on, below or above one of the closure entries; anything else is never observed. */
export const closureReaches=(closure:readonly string[],path:string):boolean=>path===""||closure.some(part=>part===path||path.startsWith(part+"/")||part.startsWith(path+"/"));

/** 📸️ Captures the live `workspace` as ONE stable generation into `<state>/s/<id>` and returns it. Every file is cloned (copy-on-write where the filesystem offers it, a plain copy elsewhere) and hashed from the copy exactly once; two listings of the live tree must agree to the byte of every stamp and an entry edited within the settle window is waited out, otherwise the churn policy of the `snapshot` layer repeats only what changed. The directory is named after the digest of its rows, so an unchanged tree reuses the earlier snapshot; files are made read-only; `node_modules` links are kept as links (their target stays the live installed packages) and `.git`, build outputs and the machine state are left out. Concurrent captures of one digest race by atomic rename and the loser reuses the winner's directory.
 * @see https://nodejs.org/api/fs.html#fscopyfilesrc-dest-mode
 * @see ../../../📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts */
export function captureCheckoutSnapshotV1(request:CheckoutSnapshotRequestV1):Promise<CheckoutSnapshotV1>{return captureCheckoutSnapshotOwnedV1(request,String(process.pid),()=>{});}

/** 🔭️ The digest a capture of the same request would seal, observed by hashing the live files in place. Declared regular output files can be excluded from a post-run observation. A capture with `expectedDigest` seals a generation. */
export async function observeCheckoutSourceDigestV1(request:CheckoutSnapshotRequestV1,outputFiles:readonly string[]=[]):Promise<string>{
 request.signal?.throwIfAborted();
 const input=resolve(request.workspace),environment=request.environment??process.env,base=checkoutSnapshotBaseV1(input,environment),signal=request.signal??idleSignal;
 const outputs=new Set(outputFiles);
 if(outputs.size!==outputFiles.length||outputFiles.some(path=>!extentCoordinate(path)))throw refuseProcessV1("invalid","build.invalid-checkout-row");
 const scope=checkoutSelectorV1(request,input,base,new Set(request.entries??protocol.closureRootEntries),false),{link}=scope;
 const selected=outputs.size===0?scope.selected:(path:string)=>{
  if(!scope.selected(path))return false;
  if(!outputs.has(posix(relative(input,path))))return true;
  const facts=lstatSync(path,{throwIfNoEntry:false});
  if(facts&&!facts.isFile())throw refuseProcessV1("invalid","build.invalid-checkout-row");
  return false;
 };
 const consume=async(path:string):Promise<ConsumedV1>=>{
  signal.throwIfAborted();
  const row=await lstat(path);
  if(row.isSymbolicLink()||link(path))return {kind:"link",target:row.isSymbolicLink()?await readlink(path):path};
  return {kind:"file",sha256:await hashFileV1(path,row.size,signal),bytes:row.size,executable:executableMode(row.mode)};
 };
 const seen=await(request.churn!=="stable"?observeChurningTreeV1:observeStableTreeV1)(async()=>(await readdir(input)).sort().map(name=>join(input,name)).filter(selected),consume,{...request.observation,signal,environment,include:selected,leaf:link});
 if(seen.files.size>protocol.maximumFiles)throw refuseProcessV1("invalid","build.bounded-checkout-snapshot-file-count-required");
 const table=new CheckoutRowTableV1();
 for(const [path,value] of seen.files){const name=posix(relative(input,path));if(value.kind==="file")table.addFile(name,value.sha256,value.bytes,value.executable);else table.addLink(name,value.target);}
 table.sort();
 const hash=createHash("sha256");
 for(const chunk of table.textChunks())hash.update(chunk);
 return hash.digest("hex");
}

const silencedBases=new Set<string>();
/** 🤫️ Keeps the event daemon and Spotlight off the mounted volume that receives a snapshot capture: when the base folder lies on a mount of its own (a cache image or the overlay volume), that volume gets the declared markers (`.fseventsd/no_log`, `.metadata_never_index`) once per process; the system data volume is never touched and a refusal never fails the capture.
 * @see ../🤫️hot-volume/🟦️.ts */
export async function silenceSnapshotVolumeV1(base:string,signal:AbortSignal,ports?:HotVolumePortsV1):Promise<void>{
 if(silencedBases.has(base))return;
 silencedBases.add(base);
 try{await ensureHotVolumeSilenceV1(base,{check:()=>signal.throwIfAborted()},ports===undefined?{}:{ports});}catch(error){if(signal.aborted)throw error;}
}
/** 🗃️ Whether a real dependency directory holds nothing but the generated cache the schema declares, which no build reads as source and which therefore never takes part in the cut identity. */
function generatedDependencyCacheV1(path:string):boolean{
 try{const facts=lstatSync(path),names=facts.isDirectory()&&!facts.isSymbolicLink()?readdirSync(path):[];return names.length>0&&names.every(name=>name===schema.definitions.GeneratedDependencyCache.const);}catch{return false;}
}

/** 🔗️ Whether a workspace dependency link resolves to exactly the local store a caller proved it is bound to, so the cut may omit it and stay portable. */
function provedPortableBindingV1(path:string,bound:string):boolean{
 try{return lstatSync(path).isSymbolicLink()&&realpathSync(path)===realpathSync(bound);}catch{return false;}
}
function checkoutGeneratedSelectionV1(root:string,path:string):boolean{
 const name=basename(path);
 if(protocol.linkEverywhere.includes(name))return true;
 const relativePath=posix(relative(root,path));
 if(generatedOutputDirectoryV1(relativePath,protocol.generatedOutputDirectories)&&lstatSync(path).isDirectory())return false;
 if(relativePath.split("/").some(part=>protocol.generatedOutputLinkDirectories.includes(part))&&lstatSync(path).isSymbolicLink())return false;
 return true;
}

/** 🧭️ Which workspace paths a capture selects and which of them it keeps as links: the one rule shared by the capture and the source digest observation. */
function checkoutSelectorV1(request:CheckoutSnapshotRequestV1,input:string,base:string,allow:ReadonlySet<string>,projected:boolean):Readonly<{link:(path:string)=>boolean;selected:(path:string)=>boolean}>{
 const link=(path:string)=>protocol.linkEverywhere.includes(basename(path)),closure=request.closure?.map(part=>part.split(sep).join("/").replace(/\/+$/u,""));
 const selected=(path:string):boolean=>{
  const name=basename(path);
  if(!projected&&(path===base||path.startsWith(base+sep)))return false;
  if(projected&&dirname(path)===input&&(name===protocol.receiptName||name===protocol.rowsName))return false;
  if(request.portableDependencyBindings?.has(path)&&provedPortableBindingV1(path,request.portableDependencyBindings.get(path)!))return false;
  if(link(path))return !generatedDependencyCacheV1(path);
  if(request.omitGeneratedOutputs&&!checkoutGeneratedSelectionV1(input,path))return false;
  if(request.omitGeneratedOutputs&&request.omitGeneratedDependencyBindingLink?.(path)&&lstatSync(path,{throwIfNoEntry:false})?.isSymbolicLink())return false;
  if(protocol.excludeEverywhere.includes(name))return false;
  if(closure&&!closureReaches(closure,posix(relative(input,path))))return false;
  if(dirname(path)===input&&(protocol.excludeRootEntries.includes(name)||!allow.has(name)))return false;
  return true;
 };
 return {link,selected};
}

type CheckoutInputProjectionV1=Readonly<{input:string;expectedDigest:string;additions?:ReadonlyMap<string,Uint8Array>}>;

async function captureCheckoutSnapshotOwnedV1(request:CheckoutSnapshotRequestV1,holder:string,registered:(id:string)=>void,projection?:CheckoutInputProjectionV1):Promise<CheckoutSnapshotV1>{
 request.signal?.throwIfAborted();
 const origin=resolve(request.workspace),state=request.state?resolve(request.state):machinePathV1(origin,protocol.stateDirectory),environment=request.environment??process.env,base=checkoutSnapshotBaseV1(origin,environment),clock=request.now??Date.now,started=clock();
 const signal=request.signal??idleSignal;
 const input=projection?.input??origin;
 const allow=new Set(request.entries??protocol.closureRootEntries),stage=join(base,checkoutStageNameV1(process.pid,randomBytes(4).toString("hex"),checkoutPidNamespaceV1(),process.platform));
 const selection:SelectionV1={entries:[...allow].sort(),omitGeneratedOutputs:request.omitGeneratedOutputs===true,...request.portableDependencyBindings===undefined?{}:{portableDependencyBindings:true as const}};
 const longest=join(base,"0".repeat(protocol.idCharacters));
 if(longest.length>protocol.maximumRootCharacters)throw Error(say("tooLong",{root:longest,length:longest.length,maximum:protocol.maximumRootCharacters},environment));
 const {link,selected}=checkoutSelectorV1(request,input,base,allow,projection!==undefined);
 if(request.expectedDigest!==undefined&&!/^[a-f0-9]{64}$/u.test(request.expectedDigest))throw refuseProcessV1("invalid","build.a-sha-256-digest-of-64-lowercase");
 request.guardWrite?.(0,0);
 await mkdir(base,{recursive:true});
 await silenceSnapshotVolumeV1(base,signal);
 const step=request.step,owner=request.owner;
 const identity=!request.omitGeneratedOutputs&&step!==undefined&&owner!==undefined&&alive(owner)
  ? owner===process.pid?ownProcessIdentityV1():processIdentityOfV1(owner)
  : undefined;
 const record=identity===undefined||step===undefined?undefined:
  {file:join(base,protocol.stepPrefix+step.replace(/[^A-Za-z0-9._-]/gu,"_")),identity};
 if(record!==undefined&&request.fresh!==true){
  const id=await recordedStepV1(record.file,record.identity);
  if(id){
   const root=join(base,id),snapshot=await withGenerationV1(base,id,"shared",signal,async()=>{
    const receipt=await readWarmReceipt(root,origin,id,signal);
    if(!receipt)return;
    await recordHolderV1(base,id,holder);registered(id);
    return reusedCheckoutV1(receipt,root,state,id,clock,environment,request.onEvent);
   });
   if(snapshot)return snapshot;
  }
 }
 const settler=request.settle===false?undefined:request.settle??settleSnapshotCargoLocksV1;
 if(request.fileObserver&&request.fresh!==true&&!request.afterCopy&&!settler&&request.readOnly!==false){
  const previous=await reuseCheckoutV1({base,origin,state,selection,selected,link,signal,clock,environment,request,holder,registered,observer:request.fileObserver});
  if(previous)return previous;
 }
 if(request.expectedDigest===undefined)await pruneCheckoutSnapshotsV1({...request.retention,workspace:origin,state,environment,...request.onEvent?{onEvent:request.onEvent}:{}}).catch(()=>[]);
 signal.throwIfAborted();
 await mkdir(stage,{recursive:true});
 let files=0,bytes=0,pendingBytes=0;
 const progress=(phase:"copy"|"seal"):void=>{
  const text=say("progress",{phase,files,mebibytes:Math.round(bytes/1048576)},environment);
  request.onProgress?.(Object.freeze({phase,files,bytes,text}));
 };
 try{
  const roots=async()=>(await readdir(input)).sort().map(name=>join(input,name)).filter(selected);
  const stagedLeaves=new Set<string>(),stagedDirectories=new Set<string>(),createdDirectories=new Map<string,Promise<void>>();
  const ensureDirectory=(directory:string):Promise<void>=>{
   let pending=createdDirectories.get(directory);
   if(!pending){pending=mkdir(directory,{recursive:true}).then(()=>{});createdDirectories.set(directory,pending);}
   return pending;
  };
  const consume=async(path:string):Promise<ConsumedV1>=>{
   signal.throwIfAborted();
   const destination=join(stage,relative(input,path)),row=await lstat(path);
   const previouslyStaged=stagedLeaves.has(path);
   stagedLeaves.add(path);
   for(let parent=dirname(path);parent!==input&&!stagedDirectories.has(parent);parent=dirname(parent))stagedDirectories.add(parent);
   await ensureDirectory(dirname(destination));
   if(previouslyStaged)await rm(destination,{force:true});
   let value:ConsumedV1;
   if(row.isSymbolicLink()||link(path)){
    const target=row.isSymbolicLink()?await readlink(path):path;
    await symlink(target,destination,await linkTypeV1(target,destination));
    value={kind:"link",target};
   }else{
    request.guardWrite?.(bytes,pendingBytes+row.size);
    pendingBytes+=row.size;
    try{
     await copyFile(path,destination,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);
     const copied=await lstat(destination);
     if(copied.size>row.size)request.guardWrite?.(bytes,pendingBytes-row.size+copied.size);
     bytes+=copied.size;
     value={kind:"file",sha256:await hashFileV1(destination,copied.size,signal),bytes:copied.size,executable:executableMode(row.mode)};
    }finally{pendingBytes-=row.size;}
   }
   signal.throwIfAborted();
   if(++files%protocol.progressEvery===0)progress("copy");
   await request.afterCopy?.(path);
   return value;
  };
  const {table,seenDirectories,attempts}=await(async()=>{
  const seen=await(request.churn!=="stable"?observeChurningTreeV1:observeStableTreeV1)(roots,consume,{...request.observation,signal,environment,include:selected,leaf:link,
   prepareRetry:async roster=>{
    const obsolete:string[]=[],discard:Array<readonly [Set<string>,string]>=[];
    for(const [staged,current] of [[stagedDirectories,roster.directories],[stagedLeaves,roster.entries]] as const){
     for(const path of staged){
      if(current.has(path))continue;
      discard.push([staged,path]);
      if(dirname(path)===input||roster.directories.has(dirname(path)))obsolete.push(path);
     }
    }
    await pool(obsolete,64,async path=>{
     signal.throwIfAborted();
     await rm(join(stage,relative(input,path)),{recursive:true,force:true});
    });
    for(const [staged,path] of discard)staged.delete(path);
    createdDirectories.clear();
   },
  });
  if(seen.files.size>protocol.maximumFiles)throw refuseProcessV1("invalid","build.bounded-checkout-snapshot-file-count-required");
  const table=new CheckoutRowTableV1();
  for(const [path,value] of seen.files){const name=posix(relative(input,path));if(value.kind==='file')table.addFile(name,value.sha256,value.bytes,value.executable);else table.addLink(name,value.target);}
  return{table,seenDirectories:seen.directories,attempts:seen.attempts};
  })();
  stagedLeaves.clear();stagedDirectories.clear();createdDirectories.clear();
  if(settler){
   const files:string[]=[];
   for(let index=0;index<table.length;index++)if(table.isFile(index))files.push(table.pathAt(index));
   const rewritten=new Set(await withCheckoutStageV1(origin,stage,files,signal,stageProof=>{const input={stage,files,signal,stageProof,...request.onEvent?{onEvent:request.onEvent}:{}};return settler(input);}));
   for(let index=0;index<table.length&&rewritten.size>0;index++){
    const path=table.pathAt(index);
    if(!rewritten.delete(path))continue;
    if(!table.isFile(index))throw refuseProcessV1("invalid","build.settled-checkout-snapshot-entry-must-be-a",{path:String(path)});
    const staged=join(stage,...path.split("/")),size=(await lstat(staged)).size;
    table.setFile(index,await hashFileV1(staged,size,signal),size);
   }
   if(rewritten.size)throw refuseProcessV1("invalid","build.settled-checkout-snapshot-entry-is-not-a",{value:[...rewritten].sort().join(", ")});
  }
  const leafDirectories=new Set(seenDirectories);
  for(const [name,content] of projection?.additions??[]){
   signal.throwIfAborted();
   const directory=dirname(join(input,name));
   if(directory!==input&&!leafDirectories.has(directory))throw Error("Checkout additions require a retained directory");
   const path=join(stage,name);
   await mkdir(dirname(path),{recursive:true});
   await writeFile(path,content,{flag:"wx"});
   table.addFile(name,sha256Of(content),content.byteLength,false);
  }
  if(projection?.additions?.size&&(table.length>protocol.maximumFiles||table.totals().bytes>protocol.maximumTotalBytes))throw Error("Checkout source exceeds its capture limit");
  for(const directory of seenDirectories)leafDirectories.delete(dirname(directory));
  await pool([...leafDirectories],64,async directory=>{
   signal.throwIfAborted();
   await mkdir(join(stage,relative(input,directory)),{recursive:true});
  });
  table.sort();
  progress("seal");
  request.signal?.throwIfAborted();
  const digest=await writeCheckoutRowLedgerV1(join(stage,protocol.rowsName),table,signal);
  if(projection&&digest!==projection.expectedDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  if(request.expectedDigest!==undefined&&digest!==request.expectedDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-required");
  const id=checkoutSnapshotIdV1(digest),root=join(base,id);
  const {files:fileCount,bytes:total}=table.totals();
  const receipt:ReceiptV1={version:1,origin,digest,files:fileCount,links:table.length-fileCount,bytes:total,selection};
  let displaced:string|undefined;
  const reusable=request.readOnly!==false&&await withGenerationV1(base,id,"shared",signal,async()=>{
   if(!(await lstat(root).catch(()=>undefined))?.isDirectory())return false;
   const retained=await readWarmReceipt(root,origin,id,signal);
   if(!retained||retained.digest!==digest||!sameSelection(retained.selection,selection))return false;
   const verified=await verifyCheckoutSnapshotV1(root,{strictLinks:true,immutableFiles:true,signal,...request.fileObserver?{fileObserver:request.fileObserver(root)}:{}}).catch(()=>{signal.throwIfAborted();return;});
   const directories=new Set(seenDirectories.map(path=>posix(relative(input,path))));
   if(!verified?.ok||verified.extra.length!==0||verified.digest!==digest||!await matchesCheckoutDirectories(root,directories,signal))return false;
   await recordHolderV1(base,id,holder);registered(id);
   return true;
  });
  const reused=reusable||await withGenerationV1(base,id,"exclusive",signal,async()=>{
   const current=await lstat(root).catch(error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;});
   let valid=current?.isDirectory()===true&&await validReceiptV1(root,digest);
   if(valid&&request.expectedDigest!==undefined&&!request.fileObserver){
    const checked=await verifyCheckoutSnapshotV1(root,{strictLinks:true,immutableFiles:true,signal}).catch(()=>{signal.throwIfAborted();return;});
    if(!checked?.ok||checked.extra.length!==0||checked.digest!==digest)throw refuseProcessV1("invalid","build.exact-checkout-generation-required");
   }
   if(valid){
    if(request.fileObserver){
     const retained=await readWarmReceipt(root,origin,id,signal);
     const verified=await verifyCheckoutSnapshotV1(root,{strictLinks:true,immutableFiles:true,signal,fileObserver:request.fileObserver(root)}).catch(()=>{signal.throwIfAborted();return;});
     const directories=new Set(seenDirectories.map(path=>posix(relative(input,path))));
     valid=!!retained&&!!verified?.ok&&verified.extra.length===0&&verified.digest===digest&&await matchesCheckoutDirectories(root,directories,signal);
     if(valid&&!sameSelection(retained?.selection,selection))await writeCheckoutRecordV1(join(root,protocol.receiptName),receipt);
    }
    if(valid){
     await recordHolderV1(base,id,holder);registered(id);
     return true;
    }
   }
   if(current){
    const retained=await readWarmReceipt(root,origin,id,signal);
    if(!request.fileObserver||!current.isDirectory()||retained&&retained.digest!==digest||await liveHoldersV1(base,id)>0)throw Error(say("notSnapshot",{root,origin},environment));
   }
   await writeFile(join(stage,protocol.receiptName),JSON.stringify(receipt)+"\n");
   if(request.readOnly!==false)await pool(Array.from({length:table.length},(_,index)=>index).filter(index=>table.isFile(index)),64,index=>{
    request.signal?.throwIfAborted();
    return chmod(join(stage,...table.pathAt(index).split("/")),table.isExecutable(index)?0o555:0o444);
   });
   request.signal?.throwIfAborted();
   if(current){
    const retired=join(base,checkoutStageNameV1(process.pid,randomBytes(4).toString("hex"),checkoutPidNamespaceV1(),process.platform));
    await rename(root,retired);
    try{await rename(stage,root);}
    catch(error){await rename(retired,root);throw error;}
    displaced=retired;
   }else await rename(stage,root);
   await recordHolderV1(base,id,holder);registered(id);
   return false;
  });
  if(displaced)await removeTreeV1(displaced);
  if(reused&&!reusable){const now=new Date(clock());await utimes(join(root,protocol.receiptName),now,now).catch(()=>{});}
  if(record!==undefined)await writeCheckoutRecordV1(record.file,{id,owner:record.identity.pid,ownerStartMs:record.identity.startMs});
  const snapshot:CheckoutSnapshotV1=Object.freeze({version:1,origin,state,root,id,digest,files:fileCount,links:table.length-fileCount,bytes:total,reused,attempts});
  request.onEvent?.(say(reused?"reused":"created",{id,files:snapshot.files,mebibytes:Math.round(total/1048576),seconds:Math.round((clock()-started)/1000),attempts,root},environment));
  await pruneCheckoutSnapshotsV1({...request.retention,workspace:origin,state,keep:[id],environment,...request.onEvent?{onEvent:request.onEvent}:{}}).catch(()=>[]);
  return snapshot;
 }finally{
  await removeTreeV1(stage).catch(()=>{});
 }
}

async function matchesCheckoutDirectories(root:string,expected:Set<string>,signal:AbortSignal):Promise<boolean>{
 const walk=async(path:string):Promise<boolean>=>{
  signal.throwIfAborted();
  for(const entry of await readdir(path,{withFileTypes:true})){
   if(!entry.isDirectory())continue;
   if(protocol.excludeEverywhere.includes(entry.name)||path===root&&protocol.excludeRootEntries.includes(entry.name))continue;
   const directory=join(path,entry.name);
   if(!expected.delete(posix(relative(root,directory)))||!await walk(directory))return false;
  }
  return true;
 };
 return await walk(root)&&expected.size===0;
}

/** 🌍️ The environment under which a build sees the snapshot as its workspace root and the live machine state as its state: the declared state directory is the live `.cache`, so unit caches, leases and published modules stay shared. */
export function checkoutSnapshotEnvironmentV1(snapshot:Pick<CheckoutSnapshotV1,"root"|"state"|"digest"|"origin">):Readonly<Record<string,string>>{
 const names=protocol.environment;
 return Object.freeze({[names.root]:snapshot.root,[names.state]:snapshot.state,[names.digest]:snapshot.digest,[names.origin]:snapshot.origin});
}

/** 🪞️ Rewrites the snapshot root in diagnostics back to the live workspace, so messages and logs name the paths a developer edits. */
export function checkoutSnapshotLiveTextV1(text:string,snapshot:Pick<CheckoutSnapshotV1,"root"|"origin">):string{
 let result=text;
 for(const form of new Set([snapshot.root,snapshot.root.replaceAll("\\","/"),snapshot.root.replaceAll("\\","\\\\")]))result=result.split(form).join(snapshot.origin);
 return result;
}

/** 🗃️ Reads the sealed rows of a snapshot into a compact row table; the sealed rows record no byte counts, so every file row reports 0 bytes. */
export async function readCheckoutSnapshotTableV1(root:string):Promise<CheckoutRowTableV1>{
 const table=new CheckoutRowTableV1(),paths=new Set<string>();
 const hasPath=(path:string)=>paths.has(path);
 await readCheckoutRowLinesV1(createReadStream(join(root,protocol.rowsName)),line=>{
  const row=checkoutRowFromLineV1(line,hasPath);
  paths.add(row.path);
  if(row.kind==="file")table.addFile(row.path,row.sha256,0,row.executable);
  else table.addLink(row.path,row.target);
 });
 return table.sort();
}

/** 📖️ Reads the rows a snapshot recorded when it was captured, as `path` to `sha256` for files. */
export async function readCheckoutSnapshotRowsV1(root:string):Promise<ReadonlyMap<string,string>>{
 const parsed=checkoutRowsCollectorV1(sha256=>sha256);
 await readCheckoutRowLinesV1(createReadStream(join(root,protocol.rowsName)),parsed.collect);
 return parsed.files;
}

const sha256Pattern=/^[a-f0-9]{64}$/u;
const checkoutFileObservationV1=(sha256:string,executable:boolean):CheckoutSnapshotFileObservationV1=>({sha256,executable});
const checkoutRowsDecoderV1=()=>new TextDecoder("utf-8",{fatal:true,ignoreBOM:true});

function checkoutRowFromLineV1(line:string,hasPath:(path:string)=>boolean):CheckoutRowV1{
 const fields=line.split("\t"),[kind,path,value,mode]=fields;
 if(!path||path.includes("\0")||path.split("/").some(part=>part===""||part==="."||part==="..")||hasPath(path))throw refuseProcessV1("invalid","build.unambiguous-checkout-rows-required");
 if(kind==="f"&&fields.length===4&&value!==undefined&&sha256Pattern.test(value)&&(mode==="x"||mode==="-"))return {kind:"file",path,sha256:value,bytes:0,executable:mode==="x"};
 if(kind==="l"&&fields.length===3&&value&&!value.includes("\0"))return {kind:"link",path,target:value};
 throw refuseProcessV1("invalid","build.invalid-checkout-row");
}

function checkoutRowsCollectorV1<FileValue>(fileValue:(sha256:string,executable:boolean)=>FileValue){
 const files=new Map<string,FileValue>(),links=new Map<string,string>();
 const hasPath=(path:string)=>files.has(path)||links.has(path);
 return {files,links,collect(line:string){
  const row=checkoutRowFromLineV1(line,hasPath);
  if(row.kind==="file")files.set(row.path,fileValue(row.sha256,row.executable));
  else links.set(row.path,row.target);
 }};
}

async function readCheckoutRowLinesV1(chunks:AsyncIterable<Uint8Array>,collect:(line:string)=>void|Promise<void>,hash?:ReturnType<typeof createHash>,maximumLineUnits=Infinity):Promise<void>{
 const decoder=checkoutRowsDecoderV1();
 let partial="";
 for await(const chunk of chunks){
  hash?.update(chunk);
  const lines=(partial+decoder.decode(chunk,{stream:true})).split("\n");
  partial=lines.pop()!;
  if(partial.length>maximumLineUnits||lines.some(line=>line.length>maximumLineUnits))throw refuseProcessV1("invalid","build.invalid-checkout-row");
  for(const line of lines){const pending=collect(line);if(pending)await pending;}
 }
 if(partial+decoder.decode()!=="")throw refuseProcessV1("invalid","build.terminated-checkout-rows-required");
}

/** 🌊️ Visits bounded checkout row lines while hashing their exact bytes and honoring cancellation. */
export async function visitCheckoutSnapshotRowLinesV1(root:string,maximumBytes:number,signal:AbortSignal,visit:(line:string)=>void|Promise<void>):Promise<Readonly<{bytes:number;digest:string}>>{
 if(!Number.isSafeInteger(maximumBytes)||maximumBytes<0)throw refuseProcessV1("invalid","build.bounded-checkout-byte-observation-required");
 signal.throwIfAborted();const hash=createHash("sha256"),stream=createReadStream(join(root,protocol.rowsName),{signal});let bytes=0;
 async function* bounded():AsyncIterable<Uint8Array>{for await(const chunk of stream){signal.throwIfAborted();bytes+=chunk.length;if(bytes>maximumBytes)throw refuseProcessV1("invalid","build.bounded-checkout-byte-observation-required");yield chunk;}}
 await readCheckoutRowLinesV1(bounded(),visit,hash,maximumBytes);signal.throwIfAborted();return{bytes,digest:hash.digest("hex")};
}

async function readCheckoutRowObservationsV1(chunks:AsyncIterable<Uint8Array>){
 const hash=createHash("sha256"),{files,links,collect}=checkoutRowsCollectorV1(checkoutFileObservationV1);
 await readCheckoutRowLinesV1(chunks,collect,hash);
 return {files,links,digest:hash.digest("hex")};
}

/** 🧪️ Whether every `[path, sha256]` pair (the sources a compilation consumed, relative to the workspace root as the receipts name them) is exactly what the snapshot holds: the proof that a receipt describes the compiled generation. */
export async function checkoutSnapshotProvesV1(root:string,sources:Iterable<readonly [string,string]>):Promise<Readonly<{proved:number;missing:readonly string[];differing:readonly string[]}>>{
 const rows=await readCheckoutSnapshotRowsV1(root),missing:string[]=[],differing:string[]=[];
 let proved=0;
 for(const [path,sha256] of sources){const held=rows.get(path);if(held===undefined)missing.push(path);else if(held!==sha256)differing.push(path);else proved++;}
 return Object.freeze({proved,missing:Object.freeze(missing),differing:Object.freeze(differing)});
}

/** 💠 A digest and executable classification observed together from one physical regular file. */
export type CheckoutSnapshotFileObservationV1=Readonly<{sha256:string;executable:boolean}>;
type FileBatch=readonly (CheckoutSnapshotFileObservationV1|null)[]|undefined;
/** 🔍 Supplies bounded physical observations for already enumerated regular files. */
export type CheckoutSnapshotFileObserverV1=Readonly<{maximumFiles:number;pendingBatches?:number;read:(paths:readonly string[],signal:AbortSignal)=>Promise<FileBatch>}>;

const sameEntry=(before:BigIntStats,after:BigIntStats)=>before.dev===after.dev&&before.ino===after.ino
 &&before.mode===after.mode&&before.size===after.size&&before.nlink===after.nlink&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs;
const sameFile=(before:BigIntStats,after:BigIntStats)=>after.isFile()&&sameEntry(before,after);

async function observeCheckoutFile(path:string,canonical:string,buffer:Buffer,signal:AbortSignal,maximumBytes?:bigint):Promise<CheckoutSnapshotFileObservationV1|undefined>{
 try{
  signal.throwIfAborted();
  const original=await lstat(path,{bigint:true});
  if(!original.isFile()||maximumBytes!==undefined&&original.size>maximumBytes||await realpath(path)!==canonical)return;
  const handle=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
  try{
   const before=await handle.stat({bigint:true});
   if(!sameFile(original,before))return;
   const hash=createHash("sha256");
   for(let remaining=before.size;remaining>0n;){
    signal.throwIfAborted();
    const {bytesRead}=await handle.read(buffer,0,Math.min(buffer.length,Number(remaining)),null);
    if(bytesRead===0)return;
    hash.update(buffer.subarray(0,bytesRead));
    remaining-=BigInt(bytesRead);
   }
   if(!sameFile(before,await handle.stat({bigint:true}))||await realpath(path)!==canonical||!sameFile(before,await lstat(path,{bigint:true})))return;
   signal.throwIfAborted();
   return {sha256:hash.digest("hex"),executable:executableMode(Number(before.mode))};
  }finally{await handle.close();}
 }catch(error){
  signal.throwIfAborted();
  if(!["ENOENT","ENOTDIR","ELOOP"].includes((error as NodeJS.ErrnoException).code??""))throw error;
 }
}

/** 🔗️ One exact link or directory change issued by the runtime binding owner. */
export type CheckoutSnapshotBindingV1=Readonly<{kind:"directory"|"removed";path:string}|{kind:"link";path:string;target:string}>;
const bindingProjectionValidator=compileJsonSchemaSubset(schema.definitions.BindingProjection);

type VerifyCheckoutOptions=Readonly<{signal?:AbortSignal;strictLinks?:boolean;immutableFiles?:boolean;bindingProjection?:readonly CheckoutSnapshotBindingV1[];onProgress?:(files:number)=>void|Promise<void>;fileObserver?:CheckoutSnapshotFileObserverV1}>;

/** 🔬️ Hashes the files on disk again and compares them with the captured rows, keeping changed and extra paths separate; entries the capture never selects (the declared root entries and names excluded everywhere, such as the runtime `.cache` and its fixed-image mounts) are outside the closure and never count as extra.
 * @see ./🧬️schema/🔣️.json `excludeRootEntries`, `excludeEverywhere` */
export function verifyCheckoutSnapshotV1(root:string,options:VerifyCheckoutOptions={}){
 return verifyCheckoutViewV1(root,root,options,[]);
}

/** 🪞 Verifies a leased execution tree directly against the physical ledger of its separately held checkout. */
export async function verifyCheckoutProjectionV1(source:string,root:string,options:Readonly<{bindingProjection:readonly CheckoutSnapshotBindingV1[];outputFiles?:readonly string[];signal?:AbortSignal;onProgress?:VerifyCheckoutOptions["onProgress"]}>){
 options.signal?.throwIfAborted();
 const observed=resolve(root),reference=resolve(source);
 if(observed===reference||await realpath(observed)!==observed||await realpath(reference)!==reference)throw Error("Distinct physical checkout projection roots required");
 return verifyCheckoutViewV1(observed,reference,{strictLinks:true,bindingProjection:options.bindingProjection,signal:options.signal,onProgress:options.onProgress},options.outputFiles??[]);
}

async function verifyCheckoutViewV1(root:string,reference:string,options:VerifyCheckoutOptions,outputFiles:readonly string[]):Promise<Readonly<{ok:boolean;digest:string;changed:readonly string[];extra:readonly string[]}>>{
 const {strictLinks,immutableFiles,onProgress,fileObserver,bindingProjection}=options;
 if(bindingProjection!==undefined&&!strictLinks)throw Error("Bound dependencies require strict link verification");
 const bindings=new Map<string,CheckoutSnapshotBindingV1>();
 if(bindingProjection!==undefined){
  if(bindingProjectionValidator.validate(bindingProjection).length)throw Error("Exact checkout binding projection required");
  for(const entry of bindingProjection){
   if(!extentCoordinate(entry.path)||bindings.has(entry.path))throw Error("Exact checkout binding path required");
   bindings.set(entry.path,Object.freeze({...entry}));
  }
 }
 const stop=new AbortController(),signal=options.signal?AbortSignal.any([options.signal,stop.signal]):stop.signal;
 signal.throwIfAborted();
 const policy=schema.definitions.VerificationPolicy.const,pendingBatches=fileObserver?.pendingBatches??1;
 if(fileObserver&&(!Number.isSafeInteger(fileObserver.maximumFiles)||fileObserver.maximumFiles<1||fileObserver.maximumFiles>policy.maximumBatchFiles||!Number.isSafeInteger(pendingBatches)||pendingBatches<1||pendingBatches>policy.maximumPendingBatches))throw refuseProcessV1("invalid","build.bounded-checkout-byte-observation-required");
 const physicalLedger=immutableFiles||reference!==root,outputs=new Set(outputFiles);
 if(outputs.size!==outputFiles.length||outputFiles.some(path=>!extentCoordinate(path)))throw Error("Exact checkout projection output paths required");
 const readOptions={signal},receiptPath=join(reference,protocol.receiptName),rowsPath=join(reference,protocol.rowsName);
 const receiptDocument=physicalLedger?await readCheckoutMetadata(receiptPath,reusePolicy.maximumReceiptBytes,signal):undefined;
 const rowsDocument=physicalLedger?await readPhysicalCheckoutMetadataV1(rowsPath,reusePolicy.maximumRowsBytes,signal,readCheckoutRowObservationsV1):undefined;
 if(physicalLedger&&(!receiptDocument||!rowsDocument))throw refuseProcessV1("invalid","build.physical-checkout-metadata-required");
 const receipt=JSON.parse(receiptDocument?.bytes.toString("utf8")??await readFile(receiptPath,{encoding:"utf8",signal})) as {digest:string};
 const {files:rows,links,digest:observedDigest}=rowsDocument?.value??await readCheckoutRowObservationsV1(createReadStream(rowsPath,readOptions));
 const changed:string[]=[],extra:string[]=[],seen=new Set<string>(),seenLinks=new Set<string>(),seenBindings=new Set<string>();
 for(const name of bindings.keys())if(rows.has(name))throw Error("A checkout binding cannot replace a captured file");
 for(const name of outputs){
  const parts=name.split("/");
  for(let i=1;i<=parts.length;i++){
   const path=parts.slice(0,i).join("/");
   if(rows.has(path)||links.has(path)||bindings.has(path)||path===protocol.receiptName||path===protocol.rowsName)throw Error("Checkout projection output overlaps authenticated source or bindings");
  }
 }
 let files=0;
 const advance=async()=>{if(onProgress)await onProgress(++files);signal.throwIfAborted();};
 const pending:string[]=[],buffers:Buffer[]=[];
 const batchFiles=fileObserver?.maximumFiles??policy.maximumLocalBatchFiles;
 let physicalRoot:Promise<string>|undefined;
 const readPhysical=async(name:string,index:number)=>{
  const physical=await(physicalRoot??=realpath(root));
  return await observeCheckoutFile(join(root,name),join(physical,name),buffers[index]??=Buffer.allocUnsafe(64*1024),signal)??null;
 };
 const readLocalBatch=async(paths:readonly string[])=>{
  const results=await Promise.allSettled(paths.map(readPhysical));
  return results.map(result=>{if(result.status==="rejected")throw result.reason;return result.value;});
 };
 const compare=async(name:string,observation:CheckoutSnapshotFileObservationV1|null)=>{
  const expected=rows.get(name)!;
  if(!observation||observation.sha256!==expected.sha256||observation.executable!==expected.executable)changed.push(name);
  await advance();
 };
 const batches:{paths:string[];result:Promise<{observations:FileBatch}|{error:unknown}>}[]=[];
 const enqueue=()=>{
  if(pending.length===0)return;
  signal.throwIfAborted();
  const paths=pending.splice(0),read=fileObserver?fileObserver.read(paths,signal):readLocalBatch(paths);
  const result=read.then(observations=>({observations}),error=>({error}));
  batches.push({paths,result});
 };
 const flush=async()=>{
  const {paths,result}=batches.shift()!;
  const outcome=await result;
  signal.throwIfAborted();
  if("error" in outcome)throw outcome.error;
  const {observations}=outcome;
  if(fileObserver&&observations!==undefined&&(observations.length!==paths.length||observations.some(value=>value!==null&&(!value
    ||typeof value.executable!=="boolean"||typeof value.sha256!=="string"||value.sha256.length!==64||!sha256Pattern.test(value.sha256)))))throw refuseProcessV1("invalid","build.invalid-checkout-byte-observation");
  for(const [index,name] of paths.entries()){
   const observed=observations?.[index]??null;
   await compare(name,observed??(fileObserver?await readPhysical(name,0):null));
  }
 };
 const walk=async(directory:string,boundDirectory=false):Promise<void>=>{
  signal.throwIfAborted();
  for(const entry of await readdir(directory,{withFileTypes:true})){
   signal.throwIfAborted();
   const path=join(directory,entry.name),name=posix(relative(root,path));
   if(name===protocol.receiptName||name===protocol.rowsName)continue;
   if(!boundDirectory&&(protocol.excludeEverywhere.includes(entry.name)||directory===root&&protocol.excludeRootEntries.includes(entry.name)))continue;
   if(outputs.has(name)){
    if(!entry.isFile()||!(await lstat(path)).isFile())changed.push(name);
    continue;
   }
   const binding=bindings.get(name);
   if(binding){
    seenBindings.add(name);seenLinks.add(name);
    if(binding.kind==="directory"&&entry.isDirectory()&&!entry.isSymbolicLink()){
     const physical=await(physicalRoot??=realpath(root));
     const facts=await lstat(path,{bigint:true});
     if(!facts.isDirectory()||facts.isSymbolicLink()||await realpath(path)!==join(physical,name))changed.push(name);
     else{await walk(path,true);if(!sameEntry(facts,await lstat(path,{bigint:true})))changed.push(name);}
    }else if(binding.kind==="link"&&entry.isSymbolicLink()){
     const facts=await lstat(path,{bigint:true});
     if(!facts.isSymbolicLink()||await readlink(path)!==binding.target||!sameEntry(facts,await lstat(path,{bigint:true})))changed.push(name);
    }else changed.push(name);
    continue;
   }
   if(entry.isDirectory()){
    if(boundDirectory)extra.push(name);
    else await walk(path);
   }else if(entry.isSymbolicLink()){if(strictLinks){seenLinks.add(name);const target=links.get(name);if(target===undefined)extra.push(name);else if(await readlink(path)!==target)changed.push(name);}continue;}
   else{
    seen.add(name);
    if(!rows.has(name)){extra.push(name);await advance();}
    else if(immutableFiles&&!await lstat(path).then(row=>row.isFile()&&row.nlink===1&&(process.platform==="win32"||(row.mode&0o222)===0))){changed.push(name);await advance();}
    else if(!entry.isFile())await compare(name,await readPhysical(name,0));
    else {
     pending.push(name);
     if(pending.length===batchFiles){enqueue();if(batches.length===pendingBatches)await flush();}
    }
   }
  }
 };
 try{
  await walk(root);
  enqueue();
  while(batches.length)await flush();
 }catch(error){
  stop.abort(error);
  await Promise.all(batches.map(batch=>batch.result));
  throw error;
 }
 for(const name of rows.keys()){signal.throwIfAborted();if(!seen.has(name))changed.push(name);}
 for(const [name,binding] of bindings){
  signal.throwIfAborted();
  if(seenBindings.has(name))continue;
  if(binding.kind==="removed")seenLinks.add(name);
  else changed.push(name);
 }
 if(strictLinks)for(const name of links.keys()){signal.throwIfAborted();if(!seenLinks.has(name))changed.push(name);}
 const receiptStable=receiptDocument===undefined||sameFile(receiptDocument.info,await lstat(receiptPath,{bigint:true}));
 const recorded=rowsDocument?(receiptStable&&sameFile(rowsDocument.info,await lstat(rowsPath,{bigint:true}))?observedDigest:"")
  :await hashFileV1(rowsPath,undefined,signal);
 signal.throwIfAborted();
 return Object.freeze({ok:recorded===receipt.digest&&recorded===observedDigest&&changed.length===0,digest:recorded,changed:Object.freeze(changed.sort()),extra:Object.freeze(extra.sort())});
}

/** 🔒️ Registers the calling process as a holder of snapshot `id`: `<base>/.holders/<id>/<pid>`. A snapshot with a live holder is never removed; a holder is live while its process exists. */
export async function holdCheckoutSnapshotV1(workspace:string,id:string,environment:Readonly<Record<string,string|undefined>>=process.env,pid:number=process.pid):Promise<void>{
 const base=checkoutSnapshotBaseV1(workspace,environment);
 if(!snapshotIdPattern.test(id))throw refuseProcessV1("invalid","build.exact-checkout-generation-required");
 await withGenerationV1(base,id,"shared",idleSignal,async()=>{
  if(!(await lstat(join(base,id))).isDirectory())throw refuseProcessV1("invalid","build.exact-checkout-generation-required");
  await recordHolderV1(base,id,String(pid));
 });
}

async function recordHolderV1(base:string,id:string,holder:string):Promise<void>{
 const directory=join(base,protocol.holdersName,id);
 await mkdir(directory,{recursive:true});
 await writeFile(join(directory,holder),"");
}

/** 🧷️ Holds each captured generation for exactly the body lifetime, independently of other users in this process. */
export type CheckoutBindingScopeV1=<R>(capture:(bindings:ReadonlyMap<string,string>,signal:AbortSignal)=>Promise<R>)=>Promise<R>;

export async function withCheckoutSnapshotV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>,scope?:CheckoutBindingScopeV1):Promise<T>{return withCheckoutSnapshotOwnedV1(request,body,undefined,scope);}

async function withCheckoutSnapshotOwnedV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>,projection?:CheckoutInputProjectionV1,scope?:CheckoutBindingScopeV1):Promise<T>{
 const holder=String(process.pid)+"-"+randomBytes(protocol.scopedHolderTokenBytes).toString("hex"),ids=new Map<string,Readonly<{dev:bigint;ino:bigint}>>(),base=checkoutSnapshotBaseV1(request.workspace,request.environment);
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>|undefined,held:string|undefined;
 try{
  const register=(id:string)=>{ids.set(id,{dev:0n,ino:0n});const facts=lstatSync(join(base,id),{bigint:true});ids.set(id,{dev:facts.dev,ino:facts.ino});};
  const snapshot=scope===undefined?await captureCheckoutSnapshotOwnedV1(request,holder,register,projection):await scope((bindings,signal)=>captureCheckoutSnapshotOwnedV1({...request,portableDependencyBindings:bindings,signal:request.signal===undefined?signal:AbortSignal.any([request.signal,signal])},holder,register,projection));
  lease=await acquireResourceLease({directory:join(base,reusePolicy.lockDirectory),resource:"checkout-snapshot:"+snapshot.id,mode:"shared",signal:request.signal??idleSignal,timeoutMs:reusePolicy.lockWaitMilliseconds});held=snapshot.id;
  request.signal?.throwIfAborted();
  const expected=ids.get(snapshot.id);
  let exact=false;
  try{const actual=lstatSync(snapshot.root,{bigint:true});exact=!!expected&&actual.isDirectory()&&!actual.isSymbolicLink()&&actual.dev===expected.dev&&actual.ino===expected.ino&&(await requireCheckoutSnapshotRootV1(snapshot.root,snapshot.origin)).digest===snapshot.digest;}catch{}
  request.signal?.throwIfAborted();
  if(!exact)throw concurrentEditV1("generation",snapshot.root,"Scoped checkout generation changed before custody","build");
  return await body(snapshot);
 }finally{
  try{for(const id of ids.keys()){const remove=()=>rm(join(base,protocol.holdersName,id,holder),{force:true});if(id===held)await remove();else await withGenerationV1(base,id,"shared",idleSignal,remove);}}
  finally{lease?.release();}
 }
}


type RetainedCheckoutV1=Readonly<{root:string;origin:string;id:string;digest:string;files:number;bytes:number;portableDependencyBindings?:true}>;

/** 🧭️ Locates a claimed checkout generation in the exact store for its origin. */
function retainedCheckoutLocation(workspace:string,sourceRoot:string){
 const origin=resolve(workspace),root=resolve(sourceRoot),directory=dirname(root),id=basename(root);
 if(basename(directory)!==protocol.directory)return;
 const base=checkoutSnapshotBaseV1(origin);
 if(!snapshotIdPattern.test(id)||directory!==base)throw refuseProcessV1("invalid","build.exact-managed-checkout-generation-required");
 return {origin,root,id,base};
}

async function withRetainedCheckoutLedgerV1<T,V>({origin,root,id,base}:NonNullable<ReturnType<typeof retainedCheckoutLocation>>,signal:AbortSignal,readLedger:(chunks:AsyncIterable<Uint8Array>)=>Promise<Readonly<{digest:string;value:V}>>,body:(snapshot:RetainedCheckoutV1,ledger:V,ledgerInfo:BigIntStats,physical:string,facts:BigIntStats,holder:string)=>Promise<T>):Promise<T>{
 return withGenerationV1(base,id,"shared",signal,async()=>{
  const facts=await lstat(root,{bigint:true}),physical=join(await realpath(base),id);
  if(!facts.isDirectory()||facts.isSymbolicLink()||await realpath(root)!==physical)throw refuseProcessV1("invalid","build.physical-checkout-generation-required");
  const receipt=await readWarmReceipt(root,origin,id,signal);
  const rows=receipt&&await readPhysicalCheckoutMetadataV1(join(root,protocol.rowsName),reusePolicy.maximumRowsBytes,signal,readLedger);
  if(!receipt||!rows||rows.value.digest!==receipt.digest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const holder=String(process.pid)+"-"+randomBytes(protocol.scopedHolderTokenBytes).toString("hex");
  await recordHolderV1(base,id,holder);
  try{
   signal.throwIfAborted();
   return await body(Object.freeze({root,origin,id,digest:receipt.digest,files:receipt.files,bytes:receipt.bytes,...receipt.selection?.portableDependencyBindings===true?{portableDependencyBindings:true as const}:{}}),rows.value.value,rows.info,physical,facts,holder);
  }finally{await rm(join(base,protocol.holdersName,id,holder),{force:true});}
 });
}

async function hashRetainedCheckoutLedgerV1(chunks:AsyncIterable<Uint8Array>){
 const hash=createHash("sha256");
 for await(const chunk of chunks)hash.update(chunk);
 return {digest:hash.digest("hex"),value:undefined};
}

/** 🧷️ Retains an existing managed generation for the exact body lifetime. */
export async function withExistingCheckoutSnapshotV1<T>(workspace:string,sourceRoot:string,signal:AbortSignal,body:(snapshot:RetainedCheckoutV1)=>Promise<T>):Promise<T>{
 const location=retainedCheckoutLocation(workspace,sourceRoot);
 if(!location||typeof body!=="function")throw refuseProcessV1("invalid","build.exact-managed-checkout-generation-required");
 return withRetainedCheckoutLedgerV1(location,signal,hashRetainedCheckoutLedgerV1,body);
}

type VerifiedRetainedCheckoutV1=RetainedCheckoutV1&Readonly<{physicalRoot:string;requireFiles:(paths:readonly string[])=>Promise<void>}>;

/** 🔏️ Byte-verifies the issued physical checkout before and after the callback while retaining its generation and ledger. */
export async function withVerifiedCheckoutSnapshotV1<T>(request:Readonly<{workspace:string;digest:string;signal:AbortSignal;immutableFiles?:boolean}>,body:(scope:VerifiedRetainedCheckoutV1)=>Promise<T>,checkPolicy?:(scope:RetainedCheckoutV1)=>Promise<void>):Promise<T>{
 const {workspace,digest,signal,immutableFiles}=request;
 signal.throwIfAborted();
 const refuse=()=>refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
 if(digest.length!==64||!sha256Pattern.test(digest)||typeof body!=="function")throw refuse();
 const location=retainedCheckoutLocation(workspace,join(checkoutSnapshotBaseV1(workspace),checkoutSnapshotIdV1(digest)));
 if(!location)throw refuse();
 return withRetainedCheckoutLedgerV1(location,signal,hashRetainedCheckoutLedgerV1,async(held,_ledger,ledgerInfo,physical,facts)=>{
  if(held.digest!==digest)throw refuse();
  const ledgerPath=join(held.root,protocol.rowsName);
  let active=true;
  const requireCurrent=async()=>{
   signal.throwIfAborted();
   if(!active||!sameDirectoryIdentity(facts,await lstat(held.root,{bigint:true}))||await realpath(held.root)!==physical||!sameFile(ledgerInfo,await lstat(ledgerPath,{bigint:true})))throw refuse();
   signal.throwIfAborted();
  };
  const requireFiles=async(paths:readonly string[])=>{
   await requireCurrent();
   const remaining=new Set(paths);
   if(remaining.size===0)return;
   const rows=await readPhysicalCheckoutMetadataV1(ledgerPath,reusePolicy.maximumRowsBytes,signal,async chunks=>{
    const hash=createHash("sha256");
    await readCheckoutRowLinesV1(chunks,line=>{
     signal.throwIfAborted();
     const row=checkoutRowFromLineV1(line,()=>false);
     if(row.kind==="file")remaining.delete(row.path);
    },hash);
    return hash.digest("hex");
   });
   if(!rows||!sameFile(ledgerInfo,rows.info)||rows.value!==digest||remaining.size!==0)throw refuse();
   await requireCurrent();
  };
  const verify=async()=>{
   await requireCurrent();
   const bytes=await verifyCheckoutSnapshotV1(held.root,{signal,strictLinks:true,...immutableFiles===undefined?{}:{immutableFiles}});
   if(!bytes.ok||bytes.digest!==digest)throw refuse();
   await checkPolicy?.(held);
   await requireCurrent();
  };
  try{
   await verify();
   const result=await body(Object.freeze({...held,physicalRoot:physical,requireFiles}));
   await verify();
   return result;
  }finally{active=false;}
 });
}

/** 📸️ Projects generated outputs out of an authenticated held checkout without changing its original workspace identity. */
export async function withProjectedCheckoutSnapshotV1<T>(request:Readonly<{workspace:string;sourceDigest:string;signal:AbortSignal;onProgress?:(event:CheckoutProgressV1)=>void}>,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>):Promise<T>{
 const {workspace,sourceDigest,signal}=request;
 if(!/^[a-f0-9]{64}$/u.test(sourceDigest)||typeof body!=="function")throw refuseProcessV1("invalid","build.exact-checkout-generation-required");
 const origin=resolve(workspace),base=checkoutSnapshotBaseV1(origin),id=checkoutSnapshotIdV1(sourceDigest),sourceRoot=join(base,id);
 return withExistingCheckoutSnapshotV1(origin,sourceRoot,signal,async held=>{
  if(held.digest!==sourceDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const verified=await verifyCheckoutSnapshotV1(held.root,{strictLinks:true,immutableFiles:true,signal});
  if(!verified.ok||verified.extra.length||verified.digest!==sourceDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const hash=createHash("sha256"),selectedDirectories=new Map<string,boolean>();
  const directorySelected=(directory:string):boolean=>{
   if(directory===held.root)return true;
   const cached=selectedDirectories.get(directory);if(cached!==undefined)return cached;
   const result=directorySelected(dirname(directory))&&checkoutGeneratedSelectionV1(held.root,directory);
   selectedDirectories.set(directory,result);return result;
  };
  const ledger=await visitCheckoutSnapshotRowLinesV1(held.root,reusePolicy.maximumRowsBytes,signal,line=>{
   const fields=line.split("\t"),kind=fields[0],name=fields[1];
   if(!name||(kind!=="f"&&kind!=="l"))throw refuseProcessV1("invalid","build.invalid-checkout-row");
   const path=join(held.root,...name.split("/"));
   if(directorySelected(dirname(path))&&checkoutGeneratedSelectionV1(held.root,path))hash.update(line+"\n");
  });
  if(ledger.digest!==sourceDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const expectedDigest=hash.digest("hex");
  if(expectedDigest===sourceDigest){
   const receipt=await readWarmReceipt(held.root,origin,id,signal);
   if(!receipt)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
   return body(Object.freeze({version:1 as const,origin,state:machinePathV1(origin,protocol.stateDirectory),root:held.root,id,digest:held.digest,files:receipt.files,links:receipt.links,bytes:receipt.bytes,reused:true,attempts:0}));
  }
  if(checkoutSnapshotIdV1(expectedDigest)===id)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const entries=(await readdir(held.root)).filter(name=>name!==protocol.rowsName&&name!==protocol.receiptName);
  return withCheckoutSnapshotOwnedV1({workspace:origin,entries,omitGeneratedOutputs:true,settle:false,expectedDigest,signal,...request.onProgress?{onProgress:request.onProgress}:{}},async projected=>{
   const checked=await verifyCheckoutSnapshotV1(projected.root,{strictLinks:true,immutableFiles:true,signal,onProgress:files=>{if(files%protocol.progressEvery===0)request.onProgress?.(Object.freeze({phase:"seal",files,bytes:projected.bytes,text:say("progress",{phase:"seal",files,mebibytes:Math.round(projected.bytes/1048576)},process.env)}));}});
   if(!checked.ok||checked.extra.length||checked.digest!==expectedDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
   return body(projected);
  },{input:held.root,expectedDigest});
 });
}

/** 🧾️ One explicit replacement of an existing source file or insertion into an existing source directory. */
export type CheckoutSourceChangeV1=Readonly<{path:string;beforeSha256:string|null;content:Uint8Array}>;

/** 🧊️ Seals an authenticated held checkout with only the declared source edits. */
export async function withRevisedCheckoutSnapshotV1<T>(
 request:Readonly<{workspace:string;sourceDigest:string;changes:readonly CheckoutSourceChangeV1[];signal:AbortSignal;onProgress?:(event:CheckoutProgressV1)=>void}>,
 body:(snapshot:CheckoutSnapshotV1)=>Promise<T>,
):Promise<T>{
 const {workspace,sourceDigest,signal}=request,origin=resolve(workspace);
 if(!/^[a-f0-9]{64}$/u.test(sourceDigest)||!request.changes.length)throw Error("Exact source digest and changes required");
 const sourceRoot=join(checkoutSnapshotBaseV1(origin),checkoutSnapshotIdV1(sourceDigest));
 const replacements=new Map<string,Readonly<{beforeSha256:string;content:Uint8Array}>>();
 const additions=new Map<string,Uint8Array>();
 for(const {path,beforeSha256,content} of request.changes){
  if(path===protocol.receiptName||path===protocol.rowsName||path.split("/").some(part=>!part||part==="."||part===".."||/[\\:\p{Cc}]/u.test(part))||replacements.has(path)||additions.has(path))throw Error("Distinct physical checkout paths required");
  if(beforeSha256===null)additions.set(path,Buffer.from(content));
  else{
   if(!/^[a-f0-9]{64}$/u.test(beforeSha256))throw Error("Exact previous source digest required");
   replacements.set(path,{beforeSha256,content:Buffer.from(content)});
  }
 }
 return withExistingCheckoutSnapshotV1(origin,sourceRoot,signal,async held=>{
  const verified=await verifyCheckoutSnapshotV1(held.root,{strictLinks:true,immutableFiles:true,signal});
  if(held.digest!==sourceDigest||!verified.ok||verified.extra.length||verified.digest!==sourceDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const hash=createHash("sha256"),pending=new Set(replacements.keys()),insertions=[...additions.keys()].sort(compareUtf8PathsV1);
  let next=0;
  const insert=()=>{const name=insertions[next++]!;hash.update("f\t"+name+"\t"+sha256Of(additions.get(name)!)+"\t-\n");};
  const ledger=await visitCheckoutSnapshotRowLinesV1(held.root,reusePolicy.maximumRowsBytes,signal,line=>{
   const [kind,name="",digest,executable]=line.split("\t");
   while(next<insertions.length&&compareUtf8PathsV1(insertions[next]!,name)<0)insert();
   if(additions.has(name))throw Error("Checkout addition overwrites a retained source");
   const replacement=replacements.get(name);
   if(!replacement){hash.update(line+"\n");return;}
   if(kind!=="f"||digest!==replacement.beforeSha256)throw Error("Checkout replacement source differs from its declared digest");
   pending.delete(name);
   hash.update("f\t"+name+"\t"+sha256Of(replacement.content)+"\t"+executable+"\n");
  });
  while(next<insertions.length)insert();
  if(pending.size||ledger.digest!==sourceDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
  const expectedDigest=hash.digest("hex");
  if(expectedDigest===sourceDigest)throw Error("Checkout revision must change its source digest");
  const entries=(await readdir(held.root)).filter(name=>name!==protocol.rowsName&&name!==protocol.receiptName);
  return withCheckoutSnapshotOwnedV1({workspace:origin,entries,expectedDigest,signal,...request.onProgress?{onProgress:request.onProgress}:{},settle:async ({stage})=>{
   for(const [name,{content}] of replacements){
    signal.throwIfAborted();
    const path=join(stage,name);
    await chmod(path,0o644);
    await writeFile(path,content);
   }
   return [...replacements.keys()];
  }},async revised=>{
   const result=await verifyCheckoutSnapshotV1(revised.root,{strictLinks:true,immutableFiles:true,signal});
   if(!result.ok||result.extra.length||result.digest!==expectedDigest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
   return body(revised);
  },{input:held.root,expectedDigest,additions});
 });
}

type CheckoutExtentEntryV1=Readonly<{path:string;kind:"file"|"directory";required:boolean}>;
type CheckoutExtentSelectionV1=Readonly<{version:1;entries:readonly CheckoutExtentEntryV1[]}>;
type CheckoutExtentV1=RetainedCheckoutV1&Readonly<{entries:readonly CheckoutExtentEntryV1[];holder:string}>;
type ExtentMember=CheckoutSnapshotFileObservationV1|"directory";
type ExtentScope={check:()=>Promise<boolean>;pending?:Promise<boolean>};
const extentPolicy=extentSchema.definitions.Policy.const,extentScopes=new WeakMap<object,ExtentScope>();
const extentValidator=compileJsonSchemaSubset(extentSchema);
const extentInside=(name:string,root:string)=>name.startsWith(root+"/");
const extentCoordinate=(name:string)=>name.length<=extentPolicy.maximumPathUnits&&name.split("/").every(part=>part!==""&&part!=="."&&!part.endsWith(".")&&!part.endsWith(" ")&&!/[\x00-\x1f\x7f\\:<>|"*?]/u.test(part));
const extentRefusal=()=>refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");

async function readExtentLedger(chunks:AsyncIterable<Uint8Array>,entries:readonly CheckoutExtentEntryV1[],signal:AbortSignal){
 const hash=createHash("sha256"),members=new Map<string,ExtentMember>();
 let previous:string|undefined,eligible=true;
 await readCheckoutRowLinesV1(chunks,line=>{
  signal.throwIfAborted();
  const row=checkoutRowFromLineV1(line,()=>false);
  if(previous!==undefined&&compareUtf8PathsV1(previous,row.path)>=0)throw extentRefusal();
  previous=row.path;
  if(!eligible)return;
  const entry=entries.find(entry=>entry.path===row.path||extentInside(row.path,entry.path));
  if(!entry)return;
  if(!extentCoordinate(row.path)||row.kind==="link"||(row.path===entry.path)===(entry.kind==="directory")){eligible=false;return;}
  members.set(row.path,checkoutFileObservationV1(row.sha256,row.executable));
  for(let parent=posix(dirname(row.path));entry.kind==="directory"&&(parent===entry.path||extentInside(parent,entry.path));parent=posix(dirname(parent))){
   const present=members.get(parent);
   if(present&&present!=="directory"){eligible=false;return;}
   if(present)break;
   members.set(parent,"directory");
  }
  if(members.size>extentPolicy.maximumMembers)eligible=false;
 },hash,extentPolicy.maximumLineUnits);
 return {digest:hash.digest("hex"),value:eligible?members:undefined};
}

const sameDirectoryIdentity=(before:BigIntStats,after:BigIntStats)=>after.isDirectory()&&before.dev===after.dev&&before.ino===after.ino;
const sameDirectory=(before:BigIntStats,after:BigIntStats)=>sameDirectoryIdentity(before,after)&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs;

async function verifyExtent(root:string,physical:string,facts:BigIntStats,entries:readonly CheckoutExtentEntryV1[],members:ReadonlyMap<string,ExtentMember>,signal:AbortSignal,immutableFiles:boolean,ownerMatches:()=>boolean|Promise<boolean>):Promise<boolean>{
 let bytes=BigInt(extentPolicy.maximumBytes),seen=0;
 const buffer=Buffer.allocUnsafe(64*1024),directories=new Map<string,BigIntStats>(),files=new Map<string,BigIntStats>(),absences=new Set<string>();
 const at=async(path:string)=>lstat(path,{bigint:true}).catch(error=>{signal.throwIfAborted();if(error.code!=="ENOENT")throw error;});
 const rootMatches=async()=>sameDirectoryIdentity(facts,await lstat(root,{bigint:true}))&&await realpath(root)===physical&&await ownerMatches();
 const visit=async(name:string,known?:BigIntStats):Promise<boolean>=>{
  signal.throwIfAborted();
  const path=join(root,...name.split("/")),expected=members.get(name),info=known??await at(path);
  if(!info||!expected||!extentCoordinate(name)||path.length>extentPolicy.maximumPathUnits||await realpath(path)!==join(physical,...name.split("/")))return false;
  seen++;
  if(expected==="directory"){
   if(!info.isDirectory())return false;
   directories.set(path,info);
   for await(const entry of await opendir(path))if(!await visit(name+"/"+entry.name))return false;
   return true;
  }
  if(!info.isFile()||info.nlink!==1n||immutableFiles&&process.platform!=="win32"&&(info.mode&0o222n)!==0n||info.size>bytes||info.size>BigInt(extentPolicy.maximumFileBytes))return false;
  bytes-=info.size;
  files.set(path,info);
  const observed=await observeCheckoutFile(path,join(physical,...name.split("/")),buffer,signal,info.size);
  return observed?.sha256===expected.sha256&&observed.executable===expected.executable;
 };
 try{
  if(!await rootMatches())return false;
  for(const entry of entries){
   signal.throwIfAborted();
   const parts=entry.path.split("/"),leaf=parts.pop()!;
   if(join(root,...parts,leaf).length>extentPolicy.maximumPathUnits)return false;
   let parent=root,absent=false;
   for(const part of parts){
    parent=join(parent,part);
    const info=await at(parent);
    if(!info){absences.add(parent);absent=true;break;}
    if(!info.isDirectory()||await realpath(parent)!==join(physical,relative(root,parent)))return false;
    const previous=directories.get(parent);
    if(previous&&!sameDirectory(previous,info))return false;
    directories.set(parent,info);
   }
   const path=join(parent,leaf),info=absent?undefined:await at(path);
   if(info===undefined){if(entry.required||members.has(entry.path))return false;if(!absent)absences.add(path);}
   else if(!await visit(entry.path,info))return false;
  }
  if(seen!==members.size)return false;
  for(const [path,before] of files){signal.throwIfAborted();if(!sameFile(before,await lstat(path,{bigint:true})))return false;}
  for(const [path,before] of directories){signal.throwIfAborted();if(!sameDirectory(before,await lstat(path,{bigint:true})))return false;}
  for(const path of absences){signal.throwIfAborted();if(await at(path))return false;}
  const stillHeld=await rootMatches();
  signal.throwIfAborted();
  return stillHeld;
 }catch(error){
  signal.throwIfAborted();
  if(!["ENOENT","ENOTDIR","ELOOP"].includes((error as NodeJS.ErrnoException).code??""))throw error;
  return false;
 }
}

type PhysicalExtentEntryV1=Readonly<{path:string;kind:CheckoutExtentEntryV1["kind"];present:boolean;files:readonly (CheckoutSnapshotFileObservationV1&Readonly<{path:string}>)[]}>;

/** 🔬️ Compares bounded physical members with an independently authenticated manifest projection. */
export async function comparePhysicalSourceExtentV1(root:string,physical:string,projection:readonly PhysicalExtentEntryV1[],signal:AbortSignal,requireOwner:()=>void):Promise<boolean>{
 signal.throwIfAborted();requireOwner();
 const facts=lstatSync(root,{bigint:true,throwIfNoEntry:false});
 if(!facts?.isDirectory()||!projection.length||projection.length>extentSchema.properties.entries.maxItems)return false;
 const entries=projection.map(({path,kind,present})=>({path,kind,required:present})),members=new Map<string,ExtentMember>();
 for(const entry of projection){
  if(!extentCoordinate(entry.path)||entry.present!==(entry.files.length>0))return false;
  for(const file of entry.files){
   signal.throwIfAborted();
   if(!extentCoordinate(file.path)||members.has(file.path)||!sha256Pattern.test(file.sha256)
    ||(entry.kind==="file"?file.path!==entry.path:!extentInside(file.path,entry.path)))return false;
   members.set(file.path,checkoutFileObservationV1(file.sha256,file.executable));
   for(let parent=posix(dirname(file.path));entry.kind==="directory"&&(parent===entry.path||extentInside(parent,entry.path));parent=posix(dirname(parent))){
    const present=members.get(parent);
    if(present&&present!=="directory")return false;
    if(present)break;
    members.set(parent,"directory");
   }
   if(members.size>extentPolicy.maximumMembers)return false;
  }
 }
 return verifyExtent(root,physical,facts,entries,members,signal,false,()=>{requireOwner();return true;});
}

/** 🗺️ Verifies selected checkout members under one retained physical ledger and declines an unsupported extent. */
export async function withExistingCheckoutExtentV1<T>(workspace:string,sourceRoot:string,digest:string,selection:CheckoutExtentSelectionV1,signal:AbortSignal,body:(extent:CheckoutExtentV1)=>Promise<T>):Promise<T|undefined>{
 signal.throwIfAborted();
 if(typeof body!=="function"||!sha256Pattern.test(digest)||extentValidator.validate(selection).length)return;
 const entries=Object.freeze(selection.entries.map(entry=>Object.freeze({...entry}))),keys=entries.map(({path})=>path.normalize("NFC").toLowerCase());
 if(entries.some(({path},index)=>!extentCoordinate(path)||keys.some((other,i)=>i!==index&&(keys[index]===other||extentInside(keys[index]!,other)))))return;
 const location=retainedCheckoutLocation(workspace,sourceRoot);
 if(!location)return;
 return withRetainedCheckoutLedgerV1(location,signal,chunks=>readExtentLedger(chunks,entries,signal),async(snapshot,members,ledgerInfo,physical,facts,holder)=>{
  if(snapshot.digest!==digest)throw extentRefusal();
  if(!members)return;
  const check=()=>verifyExtent(snapshot.root,physical,facts,entries,members,signal,true,async()=>sameFile(ledgerInfo,await lstat(join(snapshot.root,protocol.rowsName),{bigint:true})));
  if(!await check())return;
  signal.throwIfAborted();
  const extent=Object.freeze({...snapshot,entries,holder}),scope:ExtentScope={check};
  extentScopes.set(extent,scope);
  try{const result=await body(extent);signal.throwIfAborted();return result;}
  finally{extentScopes.delete(extent);await scope.pending?.catch(()=>{});}
 });
}

/** 🔏️ Rechecks an issued extent while its exact checkout holder is still live. */
export async function requireCheckoutExtentV1(value:unknown):Promise<CheckoutExtentV1>{
 const scope=value&&typeof value==="object"?extentScopes.get(value):undefined;
 if(!scope)throw extentRefusal();
 const pending=scope.pending??=scope.check();
 try{
  if(!await pending||extentScopes.get(value as object)!==scope)throw extentRefusal();
  return value as CheckoutExtentV1;
 }finally{if(scope.pending===pending)delete scope.pending;}
}

/** 🪪️ Whether the process now running under a recorded holder pid is the process that recorded it: the holder file was written after the process started (a start time later than the record means the pid was reused); an unreadable start time keeps the holder, because refusing to remove is the safe side. Pure and language-agnostic. */
export const checkoutHolderSameProcessV1=(startMs:number|undefined,recordedMs:number,slackMs:number=2000):boolean=>startMs===undefined||startMs<=recordedMs+slackMs;

async function liveHoldersV1(base:string,id:string,keepRecords:boolean=false):Promise<number>{
 const directory=join(base,protocol.holdersName,id);let live=0;
 for(const name of await readdir(directory).catch(()=>[])){
  const match=new RegExp("^([1-9][0-9]*)(?:-[a-f0-9]{"+(protocol.scopedHolderTokenBytes*2)+"})?$","u").exec(name),pid=match?Number(match[1]):0,recorded=(await lstat(join(directory,name)).catch(()=>undefined))?.mtimeMs;
  if(Number.isSafeInteger(pid)&&pid>0&&alive(pid)&&recorded!==undefined&&checkoutHolderSameProcessV1(processIdentityOfV1(pid)?.startMs,recorded))live++;else if(!keepRecords)await rm(join(directory,name),{force:true});
 }
 return live;
}

/** 🧹️ Retires one unheld checkout generation under its exclusive lease. */
export async function retireCheckoutSnapshotV1(request:Readonly<{workspace:string;environment?:Readonly<Record<string,string|undefined>>;id:string}>):Promise<boolean>{
 return retireCheckoutSnapshotInV1(checkoutSnapshotBaseV1(request.workspace,request.environment),request.id);
}

async function retireCheckoutSnapshotInV1(base:string,id:string):Promise<boolean>{
 if(!snapshotIdPattern.test(id))throw refuseProcessV1("invalid","build.valid-checkout-generation-required");
 const retiring=join(base,checkoutStageNameV1(process.pid,randomBytes(4).toString("hex"),checkoutPidNamespaceV1(),process.platform));
 const moved=await withGenerationV1(base,id,"exclusive",idleSignal,async()=>{
  if(await liveHoldersV1(base,id)>0)return false;
  try{await rename(join(base,id),retiring);}
  catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return false;throw error;}
  await rm(join(base,protocol.holdersName,id),{recursive:true,force:true});
  return true;
 },0).catch(error=>{if(error instanceof ResourceLeaseTimeoutErrorV1)return false;throw error;});
 if(moved)await removeTreeV1(retiring);
 return moved;
}

/** 🧹️ Removes abandoned checkout stages from the current managed base while the caller's backing observation still holds. */
export async function pruneAbandonedCheckoutStagesV1(workspace:string,environment:Readonly<Record<string,string|undefined>>,matchesBacking:(base:string)=>boolean,signal?:AbortSignal):Promise<readonly string[]>{
 const base=checkoutSnapshotBaseV1(workspace,environment),removed:string[]=[];
 signal?.throwIfAborted();
 if(!lstatSync(base,{throwIfNoEntry:false})?.isDirectory()||!matchesBacking(base))return removed;
 for(const entry of await readdir(base,{withFileTypes:true}).catch(()=>[])){
  signal?.throwIfAborted();
  if(entry.isDirectory()&&entry.name.startsWith(".t")){
   if(!matchesBacking(base))break;
   if(await removeAbandonedCheckoutStageV1(base,entry.name))removed.push(entry.name);
  }
 }
 signal?.throwIfAborted();
 return removed;
}

/** 🐧️ The kernel PID namespace of this process, or no proof when unavailable. */
export function checkoutPidNamespaceV1():string|undefined{
 if(process.platform!=="linux")return undefined;
 try{return /^pid:\[([1-9][0-9]*)\]$/u.exec(readlinkSync("/proc/self/ns/pid"))?.[1];}catch{return undefined;}
}

/** 🏷️ Binds Linux stage names to the PID namespace at creation. */
export function checkoutStageNameV1(pid:number,nonce:string,namespace:string|undefined,platform:string):string{
 return `.t${pid}-${nonce}`+(platform==="linux"&&namespace!==undefined&&/^[1-9][0-9]*$/u.test(namespace)?`-n${namespace}`:"");
}

/** 🔒️ Never infers owner death from a PID in a different or unknown namespace. */
export function checkoutStageAbandonedV1(name:string,platform:string,namespace:string|undefined,liveness:(pid:number)=>"present"|"absent"|"unknown"):boolean{
 const owner=/^\.t([1-9][0-9]*)-[0-9a-f]{8}(?:-n([1-9][0-9]*))?$/u.exec(name),pid=Number(owner?.[1]);
 if(!owner||!Number.isSafeInteger(pid)||pid>2_147_483_647)return false;
 if(platform==="linux"&&(!namespace||owner[2]!==namespace))return false;
 if(platform!=="linux"&&owner[2]!==undefined)return false;
 return liveness(pid)==="absent";
}

async function removeAbandonedCheckoutStageV1(base:string,name:string):Promise<boolean>{
 if(!checkoutStageAbandonedV1(name,process.platform,checkoutPidNamespaceV1(),processPidLivenessV1))return false;
 return removeTreeV1(join(base,name)).then(()=>true,()=>false);
}

/** 🧲️ Why the retention keeps a checkout snapshot. */
export type CheckoutKeptV1="named"|"young"|"lease"|"newest";

/** 🧹️ Removes snapshots, oldest use first, while there are more than `retained`, their recorded bytes exceed `maximumTotalBytes` or the free space of the volume is below `minimumFreeBytes`. Only a snapshot a live process holds (see {@link holdCheckoutSnapshotV1}; the holder must still be the process that recorded it, pid and start time), one named in `keep` or one used within `quietMs` is protected: age protects nothing. With `quietMs` given (pressure retirement) the `retained` most recently used snapshots are protected as well, held or not, so a held old one never costs a newer one its place. Abandoned stage directories of dead captures are removed too. Returns the ids removed. */
export async function pruneCheckoutSnapshotsV1(request:Readonly<{workspace:string;state?:string;keep?:readonly string[];retained?:number;maximumTotalBytes?:number;minimumFreeBytes?:number;quietMs?:number;free?:(path:string)=>number;onEvent?:(text:string)=>void;environment?:Readonly<Record<string,string|undefined>>;dryRun?:boolean;onKept?:(id:string,reason:CheckoutKeptV1)=>void}>):Promise<readonly string[]>{
 const environment=request.environment??process.env,state=request.state?resolve(request.state):machinePathV1(resolve(request.workspace),protocol.stateDirectory),removed=[...await pruneCheckoutBaseV1(checkoutSnapshotBaseV1(request.workspace,environment),request,environment)];
 for(const name of protocol.retiredDirectories)removed.push(...await pruneCheckoutBaseV1(join(state,name),{...request,retained:0,keep:[]},environment));
 return Object.freeze(removed);
}

async function pruneCheckoutBaseV1(base:string,request:Readonly<{keep?:readonly string[];retained?:number;maximumTotalBytes?:number;minimumFreeBytes?:number;quietMs?:number;free?:(path:string)=>number;onEvent?:(text:string)=>void;dryRun?:boolean;onKept?:(id:string,reason:CheckoutKeptV1)=>void}>,environment:Readonly<Record<string,string|undefined>>):Promise<readonly string[]>{
 const kept=new Set(request.keep??[]),rows:{id:string;used:number;bytes:number;held:boolean}[]=[];
 const free=request.free??((path:string):number=>{const row=nativeStatfsSyncV1(path);return Number(row.bavail)*Number(row.bsize);});
 for(const entry of await readdir(base,{withFileTypes:true}).catch(()=>[])){
  if(entry.isFile()&&entry.name.startsWith(protocol.stepPrefix)){
   const row=(()=>{try{return JSON.parse(readFileSync(join(base,entry.name),"utf8")) as {owner?:unknown};}catch{return {} as {owner?:unknown};}})();
   if(!request.dryRun&&(typeof row.owner!=="number"||!alive(row.owner)))await rm(join(base,entry.name),{force:true});
   continue;
  }
  if(!entry.isDirectory())continue;
  if(entry.name.startsWith(".t")){
   if(!request.dryRun)await removeAbandonedCheckoutStageV1(base,entry.name);
   continue;
  }
  if(!snapshotIdPattern.test(entry.name))continue;
  const receiptPath=join(base,entry.name,protocol.receiptName),info=await lstat(receiptPath).catch(()=>undefined),receipt=JSON.parse(await readFile(receiptPath,"utf8").catch(()=>"{}")) as {bytes?:number};
  const reason:CheckoutKeptV1|undefined=kept.has(entry.name)?"named":info!==undefined&&Date.now()-info.mtimeMs<(request.quietMs??0)?"young":await liveHoldersV1(base,entry.name,request.dryRun)>0?"lease":undefined;
  if(reason)request.onKept?.(entry.name,reason);
  rows.push({id:entry.name,used:info===undefined?0:info.mtimeMs,bytes:receipt.bytes??0,held:reason!==undefined});
 }
 rows.sort((left,right)=>left.used-right.used||(left.id<right.id?-1:1));
 const retained=request.retained??protocol.retained,budget=request.maximumTotalBytes??protocol.maximumTotalBytes,floor=request.minimumFreeBytes??protocol.minimumFreeBytes,removed:string[]=[];
 let count=rows.length,total=rows.reduce((sum,row)=>sum+row.bytes,0);
 const measure=():number=>{try{return free(base);}catch{return Number.POSITIVE_INFINITY;}};
 const newest=request.quietMs===undefined?new Set<string>():new Set(rows.slice(Math.max(0,rows.length-retained)).map(row=>row.id));
 for(const row of rows){
  if(row.held)continue;
  if(newest.has(row.id)||!(count>retained||total>budget||measure()<floor)){request.onKept?.(row.id,"newest");continue;}
  if(!request.dryRun&&!await retireCheckoutSnapshotInV1(base,row.id)){request.onKept?.(row.id,"lease");continue;}
  count--;total-=row.bytes;removed.push(row.id);
  if(!request.dryRun)request.onEvent?.(say("pruned",{id:row.id},environment));
 }
 return Object.freeze(removed);
}

/** 🛂️ Requires `root` to be a checkout snapshot of the live workspace `origin` (its receipt names that origin and the digest of its rows) and returns its receipt; a build refuses any other directory as a source root.
 * @see ./🧬️schema/🔣️.json */
export async function requireCheckoutSnapshotRootV1(root:string,origin:string,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<Readonly<{digest:string;files:number;bytes:number}>>{
 try{
  const receipt=JSON.parse(await readFile(join(root,protocol.receiptName),"utf8")) as {origin?:string;digest?:string;files:number;bytes:number},digest=await hashFileV1(join(root,protocol.rowsName));
  if(receipt.origin===resolve(origin)&&receipt.digest===digest&&basename(root)===checkoutSnapshotIdV1(digest))return Object.freeze({digest,files:receipt.files,bytes:receipt.bytes});
 }catch{}
 throw Error(say("notSnapshot",{root,origin},environment));
}

/** 🔁️ Rebases an absolute path of the live workspace onto the snapshot root; any other path is returned unchanged. */
export function checkoutSnapshotPathV1(snapshot:Pick<CheckoutSnapshotV1,"root"|"origin">,path:string):string{
 const distance=relative(snapshot.origin,path);
 return distance===""?snapshot.root:distance.startsWith("..")||distance.split(sep)[0]===".."||resolve(distance)===distance?path:join(snapshot.root,distance);
}

/** 🔙️ The inverse of {@link checkoutSnapshotPathV1}: a path below the snapshot root is returned below the live workspace. */
export function checkoutSnapshotOriginPathV1(snapshot:Pick<CheckoutSnapshotV1,"root"|"origin">,path:string):string{
 const distance=relative(snapshot.root,path);
 return distance===""?snapshot.origin:distance.startsWith("..")||resolve(distance)===distance?path:join(snapshot.origin,distance);
}


/** 🪪️ Whether `root` is a checkout snapshot directory of the live workspace `origin` (`<short base>/c/<id>`), judged by its location alone, so a receipt written from a snapshot that was pruned since still names a genuine generation of that workspace. */
export function checkoutSnapshotOfV1(root:string,origin:string,environment:Readonly<Record<string,string|undefined>>=process.env):boolean{
 const directory=resolve(root);
 return dirname(directory)===checkoutSnapshotBaseV1(origin,environment)&&new RegExp("^[0-9a-f]{"+protocol.idCharacters+"}$","u").test(basename(directory));
}

/** 🔚️ Forgets the snapshot a named step reuses, so the next capture of that step reads the live tree again. */
export async function forgetCheckoutSnapshotStepV1(workspace:string,step:string,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<void>{
 await rm(join(checkoutSnapshotBaseV1(workspace,environment),protocol.stepPrefix+step.replace(/[^A-Za-z0-9._-]/gu,"_")),{force:true});
}

export {checkoutSnapshotRelativeV1,checkoutSnapshotRootOfV1} from "./🧭️place/🟦️.ts";

async function readCheckoutFileClaimsFromLedgerV1(path:string,paths:readonly string[],signal:AbortSignal){
 const wanted=new Set(paths),seen=new Set<string>(),claims=new Map<string,string>();
 const rows=await readPhysicalCheckoutMetadataV1(path,reusePolicy.maximumRowsBytes,signal,async chunks=>{
  const hash=createHash("sha256");
  await readCheckoutRowLinesV1(chunks,line=>{
   const row=checkoutRowFromLineV1(line,path=>seen.has(path));
   if(wanted.has(row.path)){
    seen.add(row.path);
    if(row.kind==="file")claims.set(row.path,row.sha256);
   }
  },hash,reusePolicy.maximumRowsBytes);
  return hash.digest("hex");
 });
 signal.throwIfAborted();
 if(rows&&claims.size===wanted.size)return {...rows,claims};
}

/** 📑️ Reads the selected file claims from the same bounded ledger stream that matches the held source digest. */
export async function readCheckoutSnapshotFileClaimsV1(root:string,digest:string,paths:readonly string[],signal:AbortSignal):Promise<ReadonlyMap<string,string>>{
 const rows=await readCheckoutFileClaimsFromLedgerV1(join(root,protocol.rowsName),paths,signal);
 if(!rows||rows.value!==digest)throw refuseProcessV1("invalid","build.exact-checkout-generation-receipt-required");
 return rows.claims;
}
