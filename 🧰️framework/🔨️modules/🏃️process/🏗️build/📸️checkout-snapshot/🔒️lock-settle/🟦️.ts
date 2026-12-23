import{mkdirSync,readdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{createHash,randomBytes}from"node:crypto";
import{dirname,join,posix}from"node:path";
import{execFile}from"node:child_process";
import{setTimeout as delay}from"node:timers/promises";

import{resolveLanguageV1}from"../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{CargoLockRefusedV1,ensureCargoLockV1,type CargoLockLanguageV1,type CargoLockOutcomeV1,type CargoLockPortV1,type CargoLockRunV1}from"../../../🦀️cargo-workspace/🔒️lock/🟦️.ts";
import{lockCurrentForLoadableV1,tolerantMembersV1}from"../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🦀️cargo-closure/🧰️direct/🟦️.ts";
import{noteScriptProcessProgressV1}from"../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{readLiveHostCapacityReservationV1}from"../../🌡️host-capacity/🎫️gate/🟦️.ts";
import{readHostCapacityPolicyV1}from"../../🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from"../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🔒️ Makes the staged copy of a capture self-consistent before it is sealed: it receives the staging root and the captured file paths (relative, `/`), may rewrite staged files only and returns the relative paths it rewrote. The live tree is never touched; the rewritten files are hashed again and the digest is taken over the settled rows. A capture applies \`settleSnapshotCargoLocksV1\` unless its request names another settler or passes \`settle:false\`. */
export type CheckoutSettlerV1=(input:Readonly<{stage:string;files:readonly string[];signal:AbortSignal;onEvent?:(text:string)=>void;protectedLocks?:readonly string[]}>)=>Promise<readonly string[]>;

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const;
const limits=Object.freeze({maximumBytes:16777216,maximumLines:65536});
const fill=(template:string,values:Readonly<Record<string,string>>):string=>template.replace(/\{([a-z]+)\}/gu,(_,name:string)=>values[name]??"");
const say=(key:keyof typeof messages,language:CargoLockLanguageV1,values:Readonly<Record<string,string>>):string=>fill(messages[key][language],values);
const digestOf=(path:string):string|null=>{try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return null;}};

/** 🧾️ Whether a staged file can decide a workspace lock: a manifest, a lockfile, a toolchain pin or a Cargo configuration; the settlement reads no other file of the copy. */
export function snapshotCargoInputV1(file:string):boolean{
 const name=file.slice(file.lastIndexOf("/")+1);
 return name===policy.manifestName||name===policy.lockName||name==="rust-toolchain"||name==="rust-toolchain.toml"||name==="config.toml"||name==="config";
}

/** 🧭️ Names the Cargo workspace roots of a staged copy: every folder (`""` for the copy root) that holds a lockfile and a manifest and lies in no excluded folder, sorted.
 * @see ./🧪️tests/🟦️.ts */
export function snapshotLockRootsV1(files:readonly string[]):readonly string[]{
 const present=new Set(files),roots:string[]=[];
 for(const file of files){
  const parts=file.split("/"),name=parts.pop()!,folder=parts.join("/");
  if(name!==policy.lockName||parts.some(part=>policy.excludedFolders.includes(part)))continue;
  if(present.has((folder===""?"":folder+"/")+policy.manifestName))roots.push(folder);
 }
 return roots.sort();
}

type ScopeFallbackReasonV1="empty-manifests"|"missing-manifest"|"missing-owner"|"missing-owner-lock"|"owner-error";
type SnapshotLockScopeV1=Readonly<{
 manifests:readonly string[];
 workspaceManifest:(stage:string,manifest:string)=>string|undefined|Promise<string|undefined>;
 unresolved?:"refuse";
 onFallback?:(reason:ScopeFallbackReasonV1)=>void;
}>;

/** 🧭️ Resolves the selected manifests against the staged tree before starting any Cargo process. */
export async function scopedSnapshotLockRootsV1(input:SnapshotLockScopeV1&Readonly<{stage:string;files:readonly string[];signal:AbortSignal;language?:CargoLockLanguageV1}>):Promise<readonly string[]>{
 input.signal.throwIfAborted();
 const all=snapshotLockRootsV1(input.files),available=new Set(all),present=new Set(input.files),selected=new Set<string>();
 const fallback=(reason:ScopeFallbackReasonV1,cause?:unknown):readonly string[]=>{
  if(input.unresolved==="refuse"){
   const language=input.language??resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
   throw Error(say("scopeRefused",language,{reason}),{cause});
  }
  input.onFallback?.(reason);
  return all;
 };
 const capturedManifest=(path:string):boolean=>present.has(path)&&!path.includes("\\")&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..")&&(path===policy.manifestName||path.endsWith("/"+policy.manifestName));
 if(!input.manifests.length)return fallback("empty-manifests");
 for(const manifest of new Set(input.manifests)){
  if(!capturedManifest(manifest))return fallback("missing-manifest");
  let owner:string|undefined;
  try{owner=await input.workspaceManifest(input.stage,manifest);}
  catch(cause){input.signal.throwIfAborted();return fallback("owner-error",cause);}
  input.signal.throwIfAborted();
  if(owner===undefined||!capturedManifest(owner))return fallback("missing-owner");
  const root=owner===policy.manifestName?"":owner.slice(0,-policy.manifestName.length-1);
  if(!available.has(root))return fallback("missing-owner-lock");
  selected.add(root);
 }
 return [...selected].sort();
}

/** 🧠️ Where settled lockfiles are remembered and which toolchain identity keys them. */
export type SnapshotLockMemoV1=Readonly<{directory:string;toolchain?:()=>Promise<string>}>;

let toolchainIdentity:Promise<string>|undefined;
const cargoToolchainV1=():Promise<string>=>toolchainIdentity??=new Promise(done=>{
 execFile("cargo",["--version","--verbose"],{env:{...process.env,CARGO_NET_OFFLINE:"true"},windowsHide:true,maxBuffer:limits.maximumBytes},(error,stdout)=>done(error===null?stdout:"unknown"));
});

/** 🧮️ The files whose bytes decide one workspace lock: every manifest, toolchain pin and Cargo configuration below its root plus the manifests reached through `path` dependencies outside it, transitively. */
export function snapshotLockClosureV1(files:readonly string[],root:string,read:(path:string)=>string|undefined):readonly string[]{
 const present=new Set(files),prefix=root===""?"":root+"/",closure=new Set<string>(),queue:string[]=[];
 for(const file of files)if(file.startsWith(prefix)&&snapshotCargoInputV1(file)&&!file.slice(prefix.length).split("/").slice(0,-1).some(part=>policy.excludedFolders.includes(part))){closure.add(file);if(file.endsWith(policy.manifestName))queue.push(file);}
 for(const name of ["rust-toolchain","rust-toolchain.toml",".cargo/config.toml",".cargo/config"])if(present.has(name))closure.add(name);
 while(queue.length){
  const manifest=queue.pop()!,text=read(manifest);
  if(text===undefined)continue;
  for(const match of text.matchAll(/\bpath\s*=\s*"([^"]+)"/gu)){
   const target=posix.normalize(posix.join(posix.dirname(manifest),match[1]!)),candidate=(target==="."?"":target+"/")+policy.manifestName;
   if(target.startsWith("..")||closure.has(candidate)||!present.has(candidate))continue;
   closure.add(candidate);queue.push(candidate);
  }
 }
 return [...closure].sort();
}

/** 🔑️ The memo key of one workspace lock: the digest of its toolchain identity and the path and bytes of every closure file. */
export function snapshotLockKeyV1(closure:readonly string[],toolchain:string,read:(path:string)=>string|undefined):string{
 const hash=createHash("sha256").update(toolchain+"\n");
 for(const path of closure)hash.update(path+"\0"+createHash("sha256").update(read(path)??"").digest("hex")+"\n");
 return hash.digest("hex");
}

const memoKeep=512;
const pruneMemo=(directory:string):void=>{
 try{
  const rows=readdirSync(directory).filter(name=>name.endsWith(".lock")).map(name=>({name,at:statSync(join(directory,name)).mtimeMs})).sort((a,b)=>b.at-a.at);
  for(const row of rows.slice(memoKeep))rmSync(join(directory,row.name),{force:true});
 }catch{}
};

/** 🔌️ Verifies or refreshes the lockfile beside one staged manifest, offline, and says what it did. */
export type SnapshotLockEnsureV1=(input:Readonly<{manifest:string;stage:string;signal:AbortSignal;report:(line:string)=>void;language:CargoLockLanguageV1}>)=>Promise<CargoLockOutcomeV1>;

/** 📡️ Preserves the child outcome and propagates caller cancellation. */
export function snapshotCargoResultV1(error:(Error&{code?:string|number|null;signal?:string|null})|null,stdout:string,stderr:string,signal:AbortSignal):CargoLockRunV1{
 if(error===null)return {status:0,stdout,stderr};
 const code=error.code;
 if(typeof code==="number")return {status:code,stdout,stderr};
 signal.throwIfAborted();
 if(code==="ENOENT")throw error;
 return {status:null,signal:error.signal??null,stdout,stderr};
}

const runCargo=(args:readonly string[],cwd:string,signal:AbortSignal,environment:NodeJS.ProcessEnv):Promise<CargoLockRunV1>=>new Promise((done,fail)=>{
 execFile("cargo",[...args],{cwd,env:environment,signal,maxBuffer:limits.maximumBytes,windowsHide:true},(error,stdout,stderr)=>{
  try{done(snapshotCargoResultV1(error,stdout,stderr,signal));}catch(cause){fail(cause);}
 });
});

/** ♻️ Reconciles only the private staged lock using the caller's offline Cargo runner. */
export const stagedCargoLockEnsurerV1=(run:(args:readonly string[],cwd:string,signal:AbortSignal)=>Promise<CargoLockRunV1>):SnapshotLockEnsureV1=>({manifest,signal,report,language})=>{
  const port:CargoLockPortV1={
  async run(args){return run(args,dirname(manifest),signal);},
  async tryHold(){return{release:()=>undefined};},
  async pause(){},
  report,
 };
 return ensureCargoLockV1({workspaceRoot:dirname(manifest),manifest,receiptDirectory:null,language,offline:true,force:false,refresh:true},port);
};
/** 🔎️ Reports the Cargo home selected by the offline child when settlement fails. */
export function snapshotCargoHomeDiagnosticV1(cwd:string,environment:Readonly<Record<string,string|undefined>>):string{
 return `Cargo lock settlement: CARGO_HOME=${JSON.stringify(environment.CARGO_HOME??null)}, cwd=${JSON.stringify(cwd)}, CARGO_NET_OFFLINE=${JSON.stringify(environment.CARGO_NET_OFFLINE??null)} / Cargo-Lock-Abgleich: dieselbe Umgebung.`;
}
export const ensureStagedCargoLockV1:SnapshotLockEnsureV1=async input=>{
 const environment={...process.env,CARGO_NET_OFFLINE:"true"};
 try{return await stagedCargoLockEnsurerV1((args,cwd,signal)=>runCargo(args,cwd,signal,environment))(input);}
 catch(error){if(!input.signal.aborted)input.report(snapshotCargoHomeDiagnosticV1(dirname(input.manifest),environment));throw error;}
};

export type SnapshotLockSettleInputV1=Readonly<{stage:string;files:readonly string[];signal:AbortSignal;onEvent?:(text:string)=>void;protectedLocks?:readonly string[];ensure?:SnapshotLockEnsureV1;concurrency?:number;strict?:boolean;language?:CargoLockLanguageV1;memo?:SnapshotLockMemoV1|false;scope?:SnapshotLockScopeV1}>;

/** 🎟️ How many workspace locks settle at once: one without a live grant of this process, otherwise the lesser of the request, the policy ceiling and the jobs and processors the grant reserved; a quiet grant (no reserved memory), a malformed plan or a grant another process claimed settle serially.
 * @see ./🧪️tests/concurrency.test.ts */
export function snapshotLockConcurrencyV1(requested:number|undefined,environment:Readonly<Record<string,string|undefined>>):number{
 try{
  const claimed=environment.SEMIO_HOST_CAPACITY_GRANT,grant=readLiveHostCapacityReservationV1(environment,readHostCapacityPolicyV1(buildPolicy.hostCapacity));
  if(claimed===undefined||grant===undefined||grant.id!==claimed||grant.reservedMegabytes<=0)return schema.definitions.Concurrency.minimum;
  return Math.max(schema.definitions.Concurrency.minimum,Math.min(requested??policy.concurrency,policy.concurrency,grant.jobs,grant.cpu));
 }catch{return schema.definitions.Concurrency.minimum;}
}

/** ⏳️ Holds a capture back until every member the live workspace manifest names is on this machine: a shared tree delivers the member list and a member's folder apart. It names the missing ones while it waits and refuses with their names when the wait ends.
 * @see ./🧪️tests/member-wait.test.ts */
export async function awaitWorkspaceMembersV1(input:Readonly<{workspace:string;signal:AbortSignal;report:(line:string)=>void;language?:CargoLockLanguageV1;now?:()=>number;pause?:(milliseconds:number)=>Promise<unknown>}>):Promise<void>{
 const{workspace,signal,report,now=Date.now,pause=milliseconds=>delay(milliseconds,undefined,{signal})}=input,language=input.language??resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,started=now(),limit=String(policy.memberWaitMilliseconds/1000);
 for(;;){
  signal.throwIfAborted();
  const detail=(tolerantMembersV1(workspace)?.faults??[]).filter(row=>row.reason==="missing").map(row=>row.directory).join(", ");
  if(detail==="")return;
  if(now()-started>=policy.memberWaitMilliseconds)throw Error(say("absentMembers",language,{limit,detail}));
  report(say("awaitingMembers",language,{seconds:String(Math.round((now()-started)/1000)),limit,detail}));
  noteScriptProcessProgressV1();
  await pause(policy.memberPollMilliseconds);
 }
}

/** 🔒️ Settles the lockfiles of a staged copy before it is sealed so the snapshot is self-consistent: a lockfile that lags its manifests is refreshed offline inside the copy and its relative path is returned; one that cannot be settled stays as captured and is reported, or, when `strict`, refuses the capture before any expensive grant is waited for. The live tree is never written.
 * @see ./🧪️tests/🟦️.ts
 * @see https://doc.rust-lang.org/cargo/commands/cargo-update.html */
export async function settleSnapshotCargoLocksV1(input:SnapshotLockSettleInputV1):Promise<readonly string[]>{
 const requested=input.concurrency;
 if(requested!==undefined&&(!Number.isSafeInteger(requested)||requested<schema.definitions.Concurrency.minimum||requested>schema.definitions.Concurrency.maximum||requested>policy.concurrency))throw new RangeError("Snapshot lock settlement concurrency outside policy");
 const concurrency=snapshotLockConcurrencyV1(requested,process.env);
 const{stage,signal,onEvent,ensure=ensureStagedCargoLockV1,strict=false}=input,files=input.files.filter(snapshotCargoInputV1),language=input.language??resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,report=(line:string)=>onEvent?.(line);
 const protectedLocks=new Set(input.protectedLocks??[]),roots=(input.scope?await scopedSnapshotLockRootsV1({...input.scope,stage,files,signal,language}):snapshotLockRootsV1(files)).filter(root=>!protectedLocks.has(root?root+"/"+policy.lockName:policy.lockName)),changed:string[]=[],failures:Error[]=[];
 const memo=input.memo===false?undefined:input.memo??(input.ensure?undefined:{directory:join(dirname(stage),".lock-memo")});
 const staged=(path:string):string|undefined=>{try{return readFileSync(join(stage,...path.split("/")),"utf8");}catch{return undefined;}};
 const toolchain=memo?await(memo.toolchain??cargoToolchainV1)():"";
 let next=0;
 await Promise.all(Array.from({length:Math.min(concurrency,roots.length)},async()=>{
  while(next<roots.length){
   signal.throwIfAborted();
   const root=roots[next++]!,label=root===""?".":root,lock=join(stage,...(root===""?[]:root.split("/")),policy.lockName),manifest=join(dirname(lock),policy.manifestName),original=readFileSync(lock),before=createHash("sha256").update(original).digest("hex");
   try{
    const key=memo?snapshotLockKeyV1(snapshotLockClosureV1(files,root,staged),toolchain,staged):undefined,remembered=memo&&key?join(memo.directory,key+".lock"):undefined;
    let known:Buffer|undefined;
    if(remembered)try{known=readFileSync(remembered);}catch{}
    if(known!==undefined){
     if(digestOf(lock)!==createHash("sha256").update(known).digest("hex"))writeFileSync(lock,known);
    }else{
     const broken=tolerantMembersV1(dirname(manifest))?.faults??[];
     if(broken.length){
      const detail=broken.map(row=>row.directory+" ("+row.reason+")").join(", "),held=lockCurrentForLoadableV1({root:stage,workspace:dirname(manifest),directory:join(dirname(stage),".closed-lock"),signal,environment:{...process.env,CARGO_NET_OFFLINE:"true"}});
      if(!held.current)throw Error(say("faulty",language,{detail})+(held.reason===undefined?"":" ["+held.reason+"]"));
      report(say("tolerated",language,{root:label,detail}));
     }else await ensure({manifest,stage,signal,report,language});
     if(remembered&&!broken.length){try{mkdirSync(memo!.directory,{recursive:true});const temporary=remembered+"."+process.pid+"."+next+".tmp";writeFileSync(temporary,readFileSync(lock));renameSync(temporary,remembered);pruneMemo(memo!.directory);}catch{}}
    }
    if(digestOf(lock)!==before){changed.push((root===""?"":root+"/")+policy.lockName);report(say("settled",language,{root:label}));}
    noteScriptProcessProgressV1();
   }catch(error){
    if(digestOf(lock)!==before){const temporary=join(dirname(lock),".semio-lock-restore-"+randomBytes(12).toString("hex"));try{writeFileSync(temporary,original,{flag:"wx"});renameSync(temporary,lock);}finally{rmSync(temporary,{force:true});}if(digestOf(lock)!==before)throw Error("Original captured Cargo lock restoration failed",{cause:error});}
    signal.throwIfAborted();
    if(!(error instanceof CargoLockRefusedV1)&&!(error instanceof Error))throw error;
    const detail=error instanceof CargoLockRefusedV1?error.texts[language]:error.message;
    if(strict)failures.push(Error(say("refused",language,{root:label,detail}),{cause:error}));
    else report(say("unsettled",language,{root:label,detail}));
   }
  }
 }));
 if(failures.length)throw failures.length===1?failures[0]!:new AggregateError(failures,failures.map(failure=>failure.message).join("; "));
 return changed.sort();
}

/** 🔒️ The settler that refuses a capture whose lockfile cannot be settled, for runs that wait for an expensive grant afterwards. */
export const strictSnapshotLockSettlerV1:CheckoutSettlerV1=input=>settleSnapshotCargoLocksV1({...input,strict:true});


/** 🔒️ Limits settlement to the captured locked workspaces, applying the caller’s rule for uncertainty. */
export const scopedSnapshotLockSettlerV1=(scope:NonNullable<SnapshotLockSettleInputV1["scope"]>):CheckoutSettlerV1=>input=>settleSnapshotCargoLocksV1({...input,scope});
