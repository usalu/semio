import {createHash,randomBytes} from "node:crypto";
import {constants,createReadStream,type BigIntStats} from "node:fs";
import {chmod,copyFile,lstat,mkdir,open,readFile,readdir,readlink,realpath,rename,rm,stat,symlink,utimes,writeFile} from "node:fs/promises";
import {lstatSync,readFileSync,statfsSync} from "node:fs";
import {basename,dirname,join,relative,resolve,sep} from "node:path";
import {churnLanguagesV1,concurrentEditV1} from "../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {inspectStableTreePairV1,observeStableTreeV1,type StableTreeEntryV1,type StableTreeOptionsV1} from "../../../📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts";
import {machinePathV1} from "../🏠️machine-state/🟦️.ts";
import {checkoutSnapshotShortBaseV1} from "./🏠️short-base/🟦️.ts";
import {ownProcessIdentityV1,processIdentityOfV1,processPidExistsV1,type ProcessIdentityV1} from "../../🔖️identity/🟦️.ts";
import {acquireResourceLease,ResourceLeaseTimeoutErrorV1} from "../../🔒️leases/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {settleSnapshotCargoLocksV1,type CheckoutSettlerV1} from "./🔒️lock-settle/🟦️.ts";
export type {CheckoutSettlerV1} from "./🔒️lock-settle/🟦️.ts";

const protocol=Object.freeze(JSON.parse(JSON.stringify(schema.definitions.Protocol.const)) as Readonly<{version:1;stateDirectory:string;directory:string;retiredDirectories:readonly string[];idCharacters:number;maximumRootCharacters:number;maximumFiles:number;retained:number;minimumFreeBytes:number;holdersName:string;scopedHolderTokenBytes:number;stepPrefix:string;closureRootEntries:readonly string[];maximumTotalBytes:number;receiptName:string;rowsName:string;progressEvery:number;hashInMemoryBytes:number;generatedOutputLinkDirectories:readonly string[];environment:Readonly<{root:string;state:string;digest:string;origin:string}>;excludeRootEntries:readonly string[];excludeEverywhere:readonly string[];linkEverywhere:readonly string[];texts:Readonly<Record<string,Readonly<Record<"created"|"reused"|"progress"|"pruned"|"tooLong"|"notSnapshot",string>>>>}>);

/** 📸️ The closed numbers, names and EN/DE texts of the checkout snapshot, exactly as the schema declares them.
 * @see ./🧬️schema/🔣️.json */
export function checkoutSnapshotProtocolV1():typeof protocol{return protocol;}

/** 🧾️ One captured entry: a file with the SHA-256 of its bytes, or a symbolic link with its literal target. Paths are relative to the workspace and use `/`. */
export type CheckoutRowV1=Readonly<{kind:"file";path:string;sha256:string;bytes:number;executable:boolean}|{kind:"link";path:string;target:string}>;
/** 📸️ One immutable source generation: where it lives, which live workspace it copies, the digest of its rows and what the capture cost. */
export type CheckoutSnapshotV1=Readonly<{version:1;origin:string;state:string;root:string;id:string;digest:string;files:number;links:number;bytes:number;reused:boolean;attempts:number;rows:readonly CheckoutRowV1[]}>;
/** 📣️ One progress report of a capture. */
export type CheckoutProgressV1=Readonly<{phase:"copy"|"seal"|"reuse";files:number;bytes:number;text:string}>;
/** 🎛️ The ports of one capture: the live workspace, the state directory (default: the machine state of the workspace), an allow-list of root entries, the progress report, the cancellation signal and the options of the stable tree observation. `afterCopy` is a test seam called after each consumed file. */
/** 🧹️ The retention a capture applies before and after it; every field defaults to the protocol. */
export type CheckoutRetentionV1=Readonly<{retained?:number;maximumTotalBytes?:number;minimumFreeBytes?:number;free?:(path:string)=>number}>;
/** 🎛️ The ports of one capture (see above); `retention` overrides the pruning numbers, `step` names the queue step whose attempts share one snapshot and `fresh` demands a new capture for it. */
export type CheckoutSnapshotRequestV1=Readonly<{retention?:CheckoutRetentionV1;workspace:string;state?:string;entries?:readonly string[];omitGeneratedOutputLinks?:boolean;omitGeneratedDependencyBindingLink?:(path:string)=>boolean;signal?:AbortSignal;onProgress?:(event:CheckoutProgressV1)=>void;onEvent?:(text:string)=>void;onReuseTiming?:(stage:"inventory"|"bytes"|"confirmation",milliseconds:number)=>void;environment?:Readonly<Record<string,string|undefined>>;observation?:StableTreeOptionsV1;readOnly?:boolean;step?:string;owner?:number;fresh?:boolean;now?:()=>number;afterCopy?:(path:string)=>void|Promise<void>;settle?:CheckoutSettlerV1|false;fileObserver?:(root:string)=>CheckoutSnapshotFileObserverV1}>;

type SelectionV1=Readonly<{entries:readonly string[];omitGeneratedOutputLinks:boolean}>;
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

function sortCheckoutRows(rows:readonly CheckoutRowV1[]):CheckoutRowV1[]{
 return rows.map(row=>({row,pathBytes:Buffer.from(row.path,"utf8")}))
  .sort((left,right)=>Buffer.compare(left.pathBytes,right.pathBytes))
  .map(({row})=>row);
}

function encodeCheckoutRows(rows:readonly CheckoutRowV1[]):string{
 return rows.map(row=>{
  if(/[\t\n]/u.test(row.path))throw Error("Snapshot paths must not contain tabs or line breaks: "+JSON.stringify(row.path));
  return row.kind==="file"?"f\t"+row.path+"\t"+row.sha256+"\t"+(row.executable?"x":"-")+"\n":"l\t"+row.path+"\t"+row.target+"\n";
 }).join("");
}

/** 🔏️ The digest of rows: the SHA-256 of their canonical text. @see https://csrc.nist.gov/pubs/fips/180-4/upd1/final */
export const checkoutRowsDigestV1=(rows:readonly CheckoutRowV1[]):string=>sha256Of(checkoutRowsTextV1(rows));

/** 🆔️ The directory name of a snapshot: the leading characters of its digest. */
export const checkoutSnapshotIdV1=(digest:string):string=>digest.slice(0,protocol.idCharacters);

/** 🗂️ The directory below which snapshots of `workspace` live: `<machine state>/s`, so a short root that the replica never copies. */
export const checkoutSnapshotBaseV1=(workspace:string,environment:Readonly<Record<string,string|undefined>>=process.env):string=>checkoutSnapshotShortBaseV1(workspace,environment);

async function hashFileV1(path:string,bytes:number,signal?:AbortSignal):Promise<string>{
 signal?.throwIfAborted();
 if(bytes<=protocol.hashInMemoryBytes)return sha256Of(await readFile(path,signal?{signal}:undefined));
 const hash=createHash("sha256");
 for await(const chunk of createReadStream(path,signal?{signal}:undefined)){signal?.throwIfAborted();hash.update(chunk);}
 return hash.digest("hex");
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

async function readCheckoutMetadata(path:string,maximum:number,signal:AbortSignal){
 signal.throwIfAborted();
 const info=await lstat(path,{bigint:true});
 if(!info.isFile()||info.nlink!==1n||info.size>BigInt(maximum))return;
 const handle=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 try{
  if(!sameFile(info,await handle.stat({bigint:true})))return;
  const bytes=Buffer.alloc(Number(info.size));
  for(let offset=0;offset<bytes.length;){
   signal.throwIfAborted();
   const {bytesRead}=await handle.read(bytes,offset,bytes.length-offset,null);
   if(bytesRead===0)return;
   offset+=bytesRead;
  }
  if(!sameFile(info,await handle.stat({bigint:true}))||!sameFile(info,await lstat(path,{bigint:true})))return;
  return {bytes,info};
 }finally{await handle.close();}
}

function sameSelection(actual:SelectionV1|undefined,expected:SelectionV1):boolean{
 return !!actual&&Object.keys(actual).length===2&&actual.omitGeneratedOutputLinks===expected.omitGeneratedOutputLinks
  &&Array.isArray(actual.entries)&&actual.entries.length===expected.entries.length&&actual.entries.every((entry,index)=>entry===expected.entries[index]);
}

async function reusedCheckoutV1(receipt:ReceiptV1,root:string,state:string,id:string,rows:readonly CheckoutRowV1[],clock:()=>number,environment:Readonly<Record<string,string|undefined>>,onEvent?:CheckoutSnapshotRequestV1["onEvent"]):Promise<CheckoutSnapshotV1>{
 const now=new Date(clock());
 await utimes(join(root,protocol.receiptName),now,now).catch(()=>{});
 const {origin,digest,files,links,bytes}=receipt;
 onEvent?.(say("reused",{id,files,root},environment));
 return Object.freeze({version:1,origin,state,root,id,digest,files,links,bytes,reused:true,attempts:0,rows:Object.freeze(rows)});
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
   const rowsPath=join(root,protocol.rowsName),document=await readCheckoutMetadata(rowsPath,reusePolicy.maximumRowsBytes,signal);
   if(!document||sha256Of(document.bytes)!==receipt.digest)return;
   const expected=parseCheckoutRows(document.bytes,checkoutFileObservationV1);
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
   if(sha256Of(encodeCheckoutRows(rows))!==receipt.digest)return;
   signal.throwIfAborted();
   await recordHolderV1(base,id,holder);registered(id);
   return reusedCheckoutV1(receipt,root,state,id,rows,clock,environment,request.onEvent);
  });
 }catch{signal.throwIfAborted();return;}
}

async function attestCheckoutRoster(root:string,entries:ReadonlyMap<string,StableTreeEntryV1>,expected:ReturnType<typeof parseCheckoutRows<CheckoutSnapshotFileObservationV1>>,observer:CheckoutSnapshotFileObserverV1,signal:AbortSignal,advance:(size:number)=>void,linked?: (path:string)=>boolean){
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

/** 📸️ Captures the live `workspace` as ONE stable generation into `<state>/s/<id>` and returns it. Every file is cloned (copy-on-write where the filesystem offers it, a plain copy elsewhere) and hashed from the copy exactly once; two listings of the live tree must agree to the byte of every stamp and an entry edited within the settle window is waited out, otherwise the churn policy of the `snapshot` layer repeats only what changed. The directory is named after the digest of its rows, so an unchanged tree reuses the earlier snapshot; files are made read-only; `node_modules` links are kept as links (their target stays the live installed packages) and `.git`, build outputs and the machine state are left out. Concurrent captures of one digest race by atomic rename and the loser reuses the winner's directory.
 * @see https://nodejs.org/api/fs.html#fscopyfilesrc-dest-mode
 * @see ../../../📁️filesystem/🧾️observation/🔁️churn/📸️snapshot/🟦️.ts */
export function captureCheckoutSnapshotV1(request:CheckoutSnapshotRequestV1):Promise<CheckoutSnapshotV1>{return captureCheckoutSnapshotOwnedV1(request,String(process.pid),()=>{});}

async function captureCheckoutSnapshotOwnedV1(request:CheckoutSnapshotRequestV1,holder:string,registered:(id:string)=>void):Promise<CheckoutSnapshotV1>{
 request.signal?.throwIfAborted();
 const origin=resolve(request.workspace),state=request.state?resolve(request.state):machinePathV1(origin,protocol.stateDirectory),environment=request.environment??process.env,base=checkoutSnapshotBaseV1(origin,environment),clock=request.now??Date.now,started=clock();
 const signal=request.signal??idleSignal;
 const allow=new Set(request.entries??protocol.closureRootEntries),stage=join(base,".t"+process.pid+"-"+randomBytes(4).toString("hex"));
 const selection:SelectionV1={entries:[...allow].sort(),omitGeneratedOutputLinks:request.omitGeneratedOutputLinks===true};
 const longest=join(base,"0".repeat(protocol.idCharacters));
 if(longest.length>protocol.maximumRootCharacters)throw Error(say("tooLong",{root:longest,length:longest.length,maximum:protocol.maximumRootCharacters},environment));
 const link=(path:string)=>protocol.linkEverywhere.includes(basename(path));
 const selected=(path:string):boolean=>{
  const name=basename(path);
  if(path===base||path.startsWith(base+sep))return false;
  if(link(path))return true;
  if(request.omitGeneratedOutputLinks&&relative(origin,path).split(sep).some(part=>protocol.generatedOutputLinkDirectories.includes(part))&&lstatSync(path).isSymbolicLink())return false;
  if(request.omitGeneratedOutputLinks&&request.omitGeneratedDependencyBindingLink?.(path)&&lstatSync(path,{throwIfNoEntry:false})?.isSymbolicLink())return false;
  if(protocol.excludeEverywhere.includes(name))return false;
  if(dirname(path)===origin&&(protocol.excludeRootEntries.includes(name)||!allow.has(name)))return false;
  return true;
 };
 await mkdir(base,{recursive:true});
 const step=request.step,owner=request.owner;
 const identity=!request.omitGeneratedOutputLinks&&step!==undefined&&owner!==undefined&&alive(owner)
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
    return reusedCheckoutV1(receipt,root,state,id,[],clock,environment,request.onEvent);
   });
   if(snapshot)return snapshot;
  }
 }
 const settler=request.settle===false?undefined:request.settle??settleSnapshotCargoLocksV1;
 if(request.fileObserver&&request.fresh!==true&&!request.afterCopy&&!settler&&request.readOnly!==false){
  const previous=await reuseCheckoutV1({base,origin,state,selection,selected,link,signal,clock,environment,request,holder,registered,observer:request.fileObserver});
  if(previous)return previous;
 }
 await pruneCheckoutSnapshotsV1({...request.retention,workspace:origin,state,environment,...request.onEvent?{onEvent:request.onEvent}:{}}).catch(()=>[]);
 await mkdir(stage,{recursive:true});
 let files=0,bytes=0;
 const progress=(phase:"copy"|"seal"):void=>{
  const text=say("progress",{phase,files,mebibytes:Math.round(bytes/1048576)},environment);
  request.onProgress?.(Object.freeze({phase,files,bytes,text}));
 };
 try{
  const roots=async()=>(await readdir(origin)).sort().map(name=>join(origin,name)).filter(selected);
  const stagedLeaves=new Set<string>(),stagedDirectories=new Set<string>(),createdDirectories=new Map<string,Promise<void>>();
  const ensureDirectory=(directory:string):Promise<void>=>{
   let pending=createdDirectories.get(directory);
   if(!pending){pending=mkdir(directory,{recursive:true}).then(()=>{});createdDirectories.set(directory,pending);}
   return pending;
  };
  const consume=async(path:string):Promise<ConsumedV1>=>{
   request.signal?.throwIfAborted();
   const destination=join(stage,relative(origin,path)),row=await lstat(path);
   const previouslyStaged=stagedLeaves.has(path);
   stagedLeaves.add(path);
   for(let parent=dirname(path);parent!==origin&&!stagedDirectories.has(parent);parent=dirname(parent))stagedDirectories.add(parent);
   await ensureDirectory(dirname(destination));
   if(previouslyStaged)await rm(destination,{force:true});
   let value:ConsumedV1;
   if(row.isSymbolicLink()||link(path)){
    const target=row.isSymbolicLink()?await readlink(path):path;
    await symlink(target,destination,await linkTypeV1(target,destination));
    value={kind:"link",target};
   }else{
    await copyFile(path,destination,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);
    const copied=await lstat(destination);
    value={kind:"file",sha256:await hashFileV1(destination,copied.size),bytes:copied.size,executable:executableMode(row.mode)};
    bytes+=copied.size;
   }
   if(++files%protocol.progressEvery===0)progress("copy");
   await request.afterCopy?.(path);
   return value;
  };
  const seen=await observeStableTreeV1(roots,consume,{...request.observation,signal,environment,include:selected,leaf:link,
   prepareRetry:async roster=>{
    const obsolete:string[]=[],discard:Array<readonly [Set<string>,string]>=[];
    for(const [staged,current] of [[stagedDirectories,roster.directories],[stagedLeaves,roster.entries]] as const){
     for(const path of staged){
      if(current.has(path))continue;
      discard.push([staged,path]);
      if(dirname(path)===origin||roster.directories.has(dirname(path)))obsolete.push(path);
     }
    }
    await pool(obsolete,64,async path=>{
     signal.throwIfAborted();
     await rm(join(stage,relative(origin,path)),{recursive:true,force:true});
    });
    for(const [staged,path] of discard)staged.delete(path);
    createdDirectories.clear();
   },
  });
  if(seen.files.size>protocol.maximumFiles)throw Error("Bounded checkout snapshot file count required");
  const capturedRows:CheckoutRowV1[]=[...seen.files].map(([path,value])=>({...value,path:posix(relative(origin,path))}) as CheckoutRowV1);
  if(settler){
   const rewritten=new Set(await settler({stage,files:capturedRows.filter(row=>row.kind==="file").map(row=>row.path),signal,...request.onEvent?{onEvent:request.onEvent}:{}}));
   for(const [index,row] of capturedRows.entries()){
    if(!rewritten.delete(row.path))continue;
    if(row.kind!=="file")throw Error("Settled checkout snapshot entry must be a file: "+row.path);
    const staged=join(stage,...row.path.split("/")),size=(await lstat(staged)).size;
    capturedRows[index]={...row,sha256:await hashFileV1(staged,size,signal),bytes:size};
   }
   if(rewritten.size)throw Error("Settled checkout snapshot entry is not a captured file: "+[...rewritten].sort().join(", "));
  }
  const leafDirectories=new Set(seen.directories);
  for(const directory of seen.directories)leafDirectories.delete(dirname(directory));
  await pool([...leafDirectories],64,async directory=>{
   signal.throwIfAborted();
   await mkdir(join(stage,relative(origin,directory)),{recursive:true});
  });
  const rows=sortCheckoutRows(capturedRows);
  progress("seal");
  request.signal?.throwIfAborted();
  const text=encodeCheckoutRows(rows),digest=sha256Of(text),id=checkoutSnapshotIdV1(digest),root=join(base,id);
  const fileRows=rows.filter(row=>row.kind==="file") as Extract<CheckoutRowV1,{kind:"file"}>[],total=fileRows.reduce((sum,row)=>sum+row.bytes,0);
  const receipt:ReceiptV1={version:1,origin,digest,files:fileRows.length,links:rows.length-fileRows.length,bytes:total,selection};
  let displaced:string|undefined;
  const reusable=holder.includes("-")&&await withGenerationV1(base,id,"shared",signal,async()=>{
   const retained=await readWarmReceipt(root,origin,id,signal);
   if(!retained||retained.digest!==digest||!sameSelection(retained.selection,selection))return false;
   const verified=await verifyCheckoutSnapshotV1(root,{strictLinks:true,immutableFiles:true,signal,...request.fileObserver?{fileObserver:request.fileObserver(root)}:{}}).catch(()=>{signal.throwIfAborted();return;});
   const directories=new Set(seen.directories.map(path=>posix(relative(origin,path))));
   if(!verified?.ok||verified.extra.length!==0||verified.digest!==digest||!await matchesCheckoutDirectories(root,directories,signal))return false;
   await recordHolderV1(base,id,holder);registered(id);
   return true;
  });
  const reused=reusable||await withGenerationV1(base,id,"exclusive",signal,async()=>{
   const current=await lstat(root).catch(error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return;throw error;});
   let valid=current?.isDirectory()===true&&await validReceiptV1(root,digest);
   if(valid){
    if(request.fileObserver){
     const retained=await readWarmReceipt(root,origin,id,signal);
     const verified=await verifyCheckoutSnapshotV1(root,{strictLinks:true,immutableFiles:true,signal,fileObserver:request.fileObserver(root)}).catch(()=>{signal.throwIfAborted();return;});
     const directories=new Set(seen.directories.map(path=>posix(relative(origin,path))));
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
   await writeFile(join(stage,protocol.rowsName),text);
   await writeFile(join(stage,protocol.receiptName),JSON.stringify(receipt)+"\n");
   if(request.readOnly!==false)await pool(fileRows,64,row=>{
    request.signal?.throwIfAborted();
    return chmod(join(stage,...row.path.split("/")),row.executable?0o555:0o444);
   });
   request.signal?.throwIfAborted();
   if(current){
    const retired=join(base,".t"+process.pid+"-"+randomBytes(4).toString("hex"));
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
  const snapshot:CheckoutSnapshotV1=Object.freeze({version:1,origin,state,root,id,digest,files:fileRows.length,links:rows.length-fileRows.length,bytes:total,reused,attempts:seen.attempts,rows:Object.freeze(rows)});
  request.onEvent?.(say(reused?"reused":"created",{id,files:snapshot.files,mebibytes:Math.round(total/1048576),seconds:Math.round((clock()-started)/1000),attempts:seen.attempts,root},environment));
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

/** 📖️ Reads the rows a snapshot recorded when it was captured, as `path` to `sha256` for files. */
export async function readCheckoutSnapshotRowsV1(root:string):Promise<ReadonlyMap<string,string>>{
 return parseCheckoutRows(await readFile(join(root,protocol.rowsName)),sha256=>sha256).files;
}

const sha256Pattern=/^[a-f0-9]{64}$/u;
const checkoutFileObservationV1=(sha256:string,executable:boolean):CheckoutSnapshotFileObservationV1=>({sha256,executable});

function parseCheckoutRows<FileValue>(image:Uint8Array,fileValue:(sha256:string,executable:boolean)=>FileValue){
 const files=new Map<string,FileValue>(),links=new Map<string,string>();
 const lines=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(image).split("\n");
 if(lines.pop()!=="")throw Error("Terminated checkout rows required");
 for(const line of lines){
  const parts=line.split("\t"),[kind,path,value,mode]=parts;
  if(!path||path.includes("\0")||path.split("/").some(part=>part===""||part==="."||part==="..")||files.has(path)||links.has(path))throw Error("Unambiguous checkout rows required");
  if(kind==="f"&&parts.length===4&&value!==undefined&&sha256Pattern.test(value)&&(mode==="x"||mode==="-"))files.set(path,fileValue(value,mode==="x"));
  else if(kind==="l"&&parts.length===3&&value&&!value.includes("\0"))links.set(path,value);
  else throw Error("Invalid checkout row");
 }
 return {files,links};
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

const sameFile=(before:BigIntStats,after:BigIntStats)=>after.isFile()&&before.dev===after.dev&&before.ino===after.ino
 &&before.mode===after.mode&&before.size===after.size&&before.nlink===after.nlink&&before.mtimeNs===after.mtimeNs&&before.ctimeNs===after.ctimeNs;

async function observeCheckoutFile(path:string,canonical:string,buffer:Buffer,signal:AbortSignal):Promise<CheckoutSnapshotFileObservationV1|undefined>{
 try{
  signal.throwIfAborted();
  const original=await lstat(path,{bigint:true});
  if(!original.isFile()||await realpath(path)!==canonical)return;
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

type VerifyCheckoutOptions=Readonly<{signal?:AbortSignal;strictLinks?:boolean;immutableFiles?:boolean;onProgress?:(files:number)=>void|Promise<void>;fileObserver?:CheckoutSnapshotFileObserverV1}>;

/** 🔬️ Hashes the files on disk again and compares them with the captured rows, keeping changed and extra paths separate. */
export async function verifyCheckoutSnapshotV1(root:string,options:VerifyCheckoutOptions={}):Promise<Readonly<{ok:boolean;digest:string;changed:readonly string[];extra:readonly string[]}>>{
 const {strictLinks,immutableFiles,onProgress,fileObserver}=options;
 const stop=new AbortController(),signal=options.signal?AbortSignal.any([options.signal,stop.signal]):stop.signal;
 signal.throwIfAborted();
 const policy=schema.definitions.VerificationPolicy.const,pendingBatches=fileObserver?.pendingBatches??1;
 if(fileObserver&&(!Number.isSafeInteger(fileObserver.maximumFiles)||fileObserver.maximumFiles<1||fileObserver.maximumFiles>policy.maximumBatchFiles||!Number.isSafeInteger(pendingBatches)||pendingBatches<1||pendingBatches>policy.maximumPendingBatches))throw Error("Bounded checkout byte observation required / Begrenzte Prüfsummenabfrage für den Snapshot erforderlich");
 const readOptions={signal},receiptPath=join(root,protocol.receiptName),rowsPath=join(root,protocol.rowsName);
 const receiptDocument=immutableFiles?await readCheckoutMetadata(receiptPath,reusePolicy.maximumReceiptBytes,signal):undefined;
 const rowsDocument=immutableFiles?await readCheckoutMetadata(rowsPath,reusePolicy.maximumRowsBytes,signal):undefined;
 if(immutableFiles&&(!receiptDocument||!rowsDocument))throw Error("Physical checkout metadata required");
 const receipt=JSON.parse(receiptDocument?.bytes.toString("utf8")??await readFile(receiptPath,{encoding:"utf8",signal})) as {digest:string};
 const image=rowsDocument?.bytes??await readFile(rowsPath,readOptions),{files:rows,links}=parseCheckoutRows(image,checkoutFileObservationV1);
 const changed:string[]=[],extra:string[]=[],seen=new Set<string>(),seenLinks=new Set<string>();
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
    ||typeof value.executable!=="boolean"||typeof value.sha256!=="string"||value.sha256.length!==64||!sha256Pattern.test(value.sha256)))))throw Error("Invalid checkout byte observation / Ungültige Prüfsummenabfrage für den Snapshot");
  for(const [index,name] of paths.entries()){
   const observed=observations?.[index]??null;
   await compare(name,observed??(fileObserver?await readPhysical(name,0):null));
  }
 };
 const walk=async(directory:string):Promise<void>=>{
  signal.throwIfAborted();
  for(const entry of await readdir(directory,{withFileTypes:true})){
   signal.throwIfAborted();
   const path=join(directory,entry.name),name=posix(relative(root,path));
   if(name===protocol.receiptName||name===protocol.rowsName)continue;
   if(entry.isDirectory())await walk(path);
   else if(entry.isSymbolicLink()){if(strictLinks){seenLinks.add(name);const target=links.get(name);if(target===undefined)extra.push(name);else if(await readlink(path)!==target)changed.push(name);}continue;}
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
 if(strictLinks)for(const name of links.keys()){signal.throwIfAborted();if(!seenLinks.has(name))changed.push(name);}
 const observedDigest=sha256Of(image),recorded=rowsDocument&&sameFile(rowsDocument.info,await lstat(rowsPath,{bigint:true}))?observedDigest
  :rowsDocument?"":sha256Of(await readFile(rowsPath,readOptions));
 signal.throwIfAborted();
 return Object.freeze({ok:recorded===receipt.digest&&recorded===observedDigest&&changed.length===0,digest:recorded,changed:Object.freeze(changed.sort()),extra:Object.freeze(extra.sort())});
}

/** 🔒️ Registers the calling process as a holder of snapshot `id`: `<base>/.holders/<id>/<pid>`. A snapshot with a live holder is never removed; a holder is live while its process exists. */
export async function holdCheckoutSnapshotV1(workspace:string,id:string,environment:Readonly<Record<string,string|undefined>>=process.env,pid:number=process.pid):Promise<void>{
 const base=checkoutSnapshotBaseV1(workspace,environment);
 if(!snapshotIdPattern.test(id))throw Error("Exact checkout generation required");
 await withGenerationV1(base,id,"shared",idleSignal,async()=>{
  if(!(await lstat(join(base,id))).isDirectory())throw Error("Exact checkout generation required");
  await recordHolderV1(base,id,String(pid));
 });
}

async function recordHolderV1(base:string,id:string,holder:string):Promise<void>{
 const directory=join(base,protocol.holdersName,id);
 await mkdir(directory,{recursive:true});
 await writeFile(join(directory,holder),"");
}

/** 🧷️ Holds each captured generation for exactly the body lifetime, independently of other users in this process. */
export async function withCheckoutSnapshotV1<T>(request:CheckoutSnapshotRequestV1,body:(snapshot:CheckoutSnapshotV1)=>Promise<T>):Promise<T>{
 const holder=String(process.pid)+"-"+randomBytes(protocol.scopedHolderTokenBytes).toString("hex"),ids=new Map<string,Readonly<{dev:bigint;ino:bigint}>>(),base=checkoutSnapshotBaseV1(request.workspace,request.environment);
 let lease:Awaited<ReturnType<typeof acquireResourceLease>>|undefined,held:string|undefined;
 try{
  const snapshot=await captureCheckoutSnapshotOwnedV1(request,holder,id=>{ids.set(id,{dev:0n,ino:0n});const facts=lstatSync(join(base,id),{bigint:true});ids.set(id,{dev:facts.dev,ino:facts.ino});});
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


/** 🧷️ Retains an existing managed generation for the exact body lifetime. */
export async function withExistingCheckoutSnapshotV1<T>(workspace:string,sourceRoot:string,signal:AbortSignal,body:(snapshot:Readonly<{root:string;origin:string;id:string;digest:string;files:number;bytes:number}>)=>Promise<T>):Promise<T>{
 const origin=resolve(workspace),base=checkoutSnapshotBaseV1(origin),root=resolve(sourceRoot),id=basename(root);
 if(!snapshotIdPattern.test(id)||dirname(root)!==base||typeof body!=="function")throw Error("Exact managed checkout generation required");
 return withGenerationV1(base,id,"shared",signal,async()=>{
  const facts=await lstat(root,{bigint:true});
  if(!facts.isDirectory()||facts.isSymbolicLink()||await realpath(root)!==join(await realpath(base),id))throw Error("Physical checkout generation required");
  const receipt=await readWarmReceipt(root,origin,id,signal),rows=await readCheckoutMetadata(join(root,protocol.rowsName),reusePolicy.maximumRowsBytes,signal);
  if(!receipt||!rows||sha256Of(rows.bytes)!==receipt.digest)throw Error("Exact checkout generation receipt required");
  const holder=String(process.pid)+"-"+randomBytes(protocol.scopedHolderTokenBytes).toString("hex");
  await recordHolderV1(base,id,holder);
  try{signal.throwIfAborted();return await body(Object.freeze({root,origin,id,digest:receipt.digest,files:receipt.files,bytes:receipt.bytes}));}
  finally{await rm(join(base,protocol.holdersName,id,holder),{force:true});}
 });
}

async function liveHoldersV1(base:string,id:string):Promise<number>{
 const directory=join(base,protocol.holdersName,id);let live=0;
 for(const name of await readdir(directory).catch(()=>[])){
  const match=new RegExp("^([1-9][0-9]*)(?:-[a-f0-9]{"+(protocol.scopedHolderTokenBytes*2)+"})?$","u").exec(name),pid=match?Number(match[1]):0;
  if(Number.isSafeInteger(pid)&&pid>0&&alive(pid))live++;else await rm(join(directory,name),{force:true});
 }
 return live;
}

/** 🧹️ Retires one unheld checkout generation under its exclusive lease. */
export async function retireCheckoutSnapshotV1(request:Readonly<{workspace:string;environment?:Readonly<Record<string,string|undefined>>;id:string}>):Promise<boolean>{
 return retireCheckoutSnapshotInV1(checkoutSnapshotBaseV1(request.workspace,request.environment),request.id);
}

async function retireCheckoutSnapshotInV1(base:string,id:string):Promise<boolean>{
 if(!snapshotIdPattern.test(id))throw Error("Valid checkout generation required");
 const retiring=join(base,".t"+process.pid+"-"+randomBytes(4).toString("hex"));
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

/** 🧹️ Removes snapshots, oldest use first, while there are more than `retained`, their recorded bytes exceed `maximumTotalBytes` or the free space of the volume is below `minimumFreeBytes`. Only a snapshot a live process holds (see {@link holdCheckoutSnapshotV1}) or one named in `keep` is protected: age protects nothing. Abandoned stage directories of dead captures are removed too. Returns the ids removed. */
export async function pruneCheckoutSnapshotsV1(request:Readonly<{workspace:string;state?:string;keep?:readonly string[];retained?:number;maximumTotalBytes?:number;minimumFreeBytes?:number;free?:(path:string)=>number;onEvent?:(text:string)=>void;environment?:Readonly<Record<string,string|undefined>>}>):Promise<readonly string[]>{
 const environment=request.environment??process.env,state=request.state?resolve(request.state):machinePathV1(resolve(request.workspace),protocol.stateDirectory),removed=[...await pruneCheckoutBaseV1(checkoutSnapshotBaseV1(request.workspace,environment),request,environment)];
 for(const name of protocol.retiredDirectories)removed.push(...await pruneCheckoutBaseV1(join(state,name),{...request,retained:0,keep:[]},environment));
 return Object.freeze(removed);
}

async function pruneCheckoutBaseV1(base:string,request:Readonly<{keep?:readonly string[];retained?:number;maximumTotalBytes?:number;minimumFreeBytes?:number;free?:(path:string)=>number;onEvent?:(text:string)=>void}>,environment:Readonly<Record<string,string|undefined>>):Promise<readonly string[]>{
 const kept=new Set(request.keep??[]),rows:{id:string;used:number;bytes:number;held:boolean}[]=[];
 const free=request.free??((path:string):number=>{const row=statfsSync(path);return Number(row.bavail)*Number(row.bsize);});
 for(const entry of await readdir(base,{withFileTypes:true}).catch(()=>[])){
  if(entry.isFile()&&entry.name.startsWith(protocol.stepPrefix)){
   const row=(()=>{try{return JSON.parse(readFileSync(join(base,entry.name),"utf8")) as {owner?:unknown};}catch{return {} as {owner?:unknown};}})();
   if(typeof row.owner!=="number"||!alive(row.owner))await rm(join(base,entry.name),{force:true});
   continue;
  }
  if(!entry.isDirectory())continue;
  if(entry.name.startsWith(".t")){
   const owner=/^\.t(\d+)-/u.exec(entry.name);
   if(owner===null||!alive(Number(owner[1])))await removeTreeV1(join(base,entry.name)).catch(()=>{});
   continue;
  }
  if(!snapshotIdPattern.test(entry.name))continue;
  const receiptPath=join(base,entry.name,protocol.receiptName),info=await lstat(receiptPath).catch(()=>undefined),receipt=JSON.parse(await readFile(receiptPath,"utf8").catch(()=>"{}")) as {bytes?:number};
  rows.push({id:entry.name,used:info===undefined?0:info.mtimeMs,bytes:receipt.bytes??0,held:kept.has(entry.name)||await liveHoldersV1(base,entry.name)>0});
 }
 rows.sort((left,right)=>left.used-right.used||(left.id<right.id?-1:1));
 const retained=request.retained??protocol.retained,budget=request.maximumTotalBytes??protocol.maximumTotalBytes,floor=request.minimumFreeBytes??protocol.minimumFreeBytes,removed:string[]=[];
 let count=rows.length,total=rows.reduce((sum,row)=>sum+row.bytes,0);
 const measure=():number=>{try{return free(base);}catch{return Number.POSITIVE_INFINITY;}};
 for(const row of rows){
  if(row.held)continue;
  if(!(count>retained||total>budget||measure()<floor))break;
  if(!await retireCheckoutSnapshotInV1(base,row.id))continue;
  count--;total-=row.bytes;removed.push(row.id);
  request.onEvent?.(say("pruned",{id:row.id},environment));
 }
 return Object.freeze(removed);
}

/** 🛂️ Requires `root` to be a checkout snapshot of the live workspace `origin` (its receipt names that origin and the digest of its rows) and returns its receipt; a build refuses any other directory as a source root.
 * @see ./🧬️schema/🔣️.json */
export async function requireCheckoutSnapshotRootV1(root:string,origin:string,environment:Readonly<Record<string,string|undefined>>=process.env):Promise<Readonly<{digest:string;files:number;bytes:number}>>{
 try{
  const receipt=JSON.parse(await readFile(join(root,protocol.receiptName),"utf8")) as {origin?:string;digest?:string;files:number;bytes:number},digest=sha256Of(await readFile(join(root,protocol.rowsName)));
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
