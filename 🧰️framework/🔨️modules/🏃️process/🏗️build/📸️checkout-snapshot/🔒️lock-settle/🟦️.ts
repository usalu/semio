import{readFileSync}from"node:fs";
import{createHash}from"node:crypto";
import{dirname,join}from"node:path";
import{execFile}from"node:child_process";

import{resolveLanguageV1}from"../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{CargoLockRefusedV1,ensureCargoLockV1,type CargoLockLanguageV1,type CargoLockOutcomeV1,type CargoLockPortV1,type CargoLockRunV1}from"../../../🦀️cargo-workspace/🔒️lock/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🔒️ Makes the staged copy of a capture self-consistent before it is sealed: it receives the staging root and the captured file paths (relative, `/`), may rewrite staged files only and returns the relative paths it rewrote. The live tree is never touched; the rewritten files are hashed again and the digest is taken over the settled rows. A capture applies \`settleSnapshotCargoLocksV1\` unless its request names another settler or passes \`settle:false\`. */
export type CheckoutSettlerV1=(input:Readonly<{stage:string;files:readonly string[];signal:AbortSignal;onEvent?:(text:string)=>void}>)=>Promise<readonly string[]>;

const policy=schema.definitions.Policy.const,messages=schema.definitions.Messages.const;
const limits=Object.freeze({maximumBytes:16777216,maximumLines:65536});
const fill=(template:string,values:Readonly<Record<string,string>>):string=>template.replace(/\{([a-z]+)\}/gu,(_,name:string)=>values[name]??"");
const say=(key:keyof typeof messages,language:CargoLockLanguageV1,values:Readonly<Record<string,string>>):string=>fill(messages[key][language],values);
const digestOf=(path:string):string|null=>{try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return null;}};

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

/** 🧭️ Resolves all named manifests against the staged tree, or retains the full lock roster if any ownership cannot be proven. */
export async function scopedSnapshotLockRootsV1(input:Readonly<{stage:string;files:readonly string[];signal:AbortSignal;manifests:readonly string[];workspaceManifest:(stage:string,manifest:string)=>string|undefined|Promise<string|undefined>}>):Promise<readonly string[]>{
 const all=snapshotLockRootsV1(input.files),available=new Set(all),present=new Set(input.files),selected=new Set<string>();
 const canonical=(path:string):boolean=>path!==""&&!path.startsWith("/")&&!path.includes("\\")&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
 if(!input.manifests.length)return all;
 try{
  for(const manifest of new Set(input.manifests)){
   input.signal.throwIfAborted();
   if(!canonical(manifest)||!present.has(manifest)||!(manifest===policy.manifestName||manifest.endsWith("/"+policy.manifestName)))return all;
   const owner=await input.workspaceManifest(input.stage,manifest);
   if(owner===undefined||!canonical(owner)||!present.has(owner)||!(owner===policy.manifestName||owner.endsWith("/"+policy.manifestName)))return all;
   const root=owner===policy.manifestName?"":owner.slice(0,-policy.manifestName.length-1);
   if(!available.has(root))return all;
   selected.add(root);
  }
 }catch{input.signal.throwIfAborted();return all;}
 return [...selected].sort();
}

/** 🔌️ Verifies or refreshes the lockfile beside one staged manifest, offline, and says what it did. */
export type SnapshotLockEnsureV1=(input:Readonly<{manifest:string;stage:string;signal:AbortSignal;report:(line:string)=>void;language:CargoLockLanguageV1}>)=>Promise<CargoLockOutcomeV1>;

const runCargo=(args:readonly string[],cwd:string,signal:AbortSignal):Promise<CargoLockRunV1>=>new Promise((done,fail)=>{
 execFile("cargo",[...args],{cwd,env:{...process.env,CARGO_NET_OFFLINE:"true"},signal,maxBuffer:limits.maximumBytes,windowsHide:true},(error,stdout,stderr)=>{
  if(error===null)return done({status:0,stdout,stderr});
  const code=(error as NodeJS.ErrnoException).code;
  if(typeof code==="number")return done({status:code,stdout,stderr});
  signal.throwIfAborted();
  if(code==="ENOENT")return fail(error);
  done({status:null,stdout,stderr});
 });
});

/** ♻️ Reconciles only the private staged lock using the caller's offline Cargo runner. */
export const stagedCargoLockEnsurerV1=(run:typeof runCargo):SnapshotLockEnsureV1=>({manifest,signal,report,language})=>{
  const port:CargoLockPortV1={
  async run(args){return run(args,dirname(manifest),signal);},
  async tryHold(){return{release:()=>undefined};},
  async pause(){},
  report,
 };
 return ensureCargoLockV1({workspaceRoot:dirname(manifest),manifest,receiptDirectory:null,language,offline:true,force:false},port);
};
export const ensureStagedCargoLockV1=stagedCargoLockEnsurerV1(runCargo);

export type SnapshotLockSettleInputV1=Readonly<{stage:string;files:readonly string[];signal:AbortSignal;onEvent?:(text:string)=>void;ensure?:SnapshotLockEnsureV1;strict?:boolean;language?:CargoLockLanguageV1;scope?:Readonly<{manifests:readonly string[];workspaceManifest:(stage:string,manifest:string)=>string|undefined|Promise<string|undefined>}>}>;

/** 🔒️ Settles the lockfiles of a staged copy before it is sealed so the snapshot is self-consistent: a lockfile that lags its manifests is refreshed offline inside the copy and its relative path is returned; one that cannot be settled stays as captured and is reported, or, when `strict`, refuses the capture before any expensive grant is waited for. The live tree is never written.
 * @see ./🧪️tests/🟦️.ts
 * @see https://doc.rust-lang.org/cargo/commands/cargo-update.html */
export async function settleSnapshotCargoLocksV1(input:SnapshotLockSettleInputV1):Promise<readonly string[]>{
 const{stage,files,signal,onEvent,ensure=ensureStagedCargoLockV1,strict=false}=input,language=input.language??resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,report=(line:string)=>onEvent?.(line);
 const roots=input.scope?await scopedSnapshotLockRootsV1({...input.scope,stage,files,signal}):snapshotLockRootsV1(files),changed:string[]=[],failures:Error[]=[];
 let next=0;
 await Promise.all(Array.from({length:Math.min(policy.concurrency,roots.length)},async()=>{
  while(next<roots.length){
   signal.throwIfAborted();
   const root=roots[next++]!,label=root===""?".":root,lock=join(stage,...(root===""?[]:root.split("/")),policy.lockName),manifest=join(dirname(lock),policy.manifestName),before=digestOf(lock);
   try{
    await ensure({manifest,stage,signal,report,language});
    if(digestOf(lock)!==before){changed.push((root===""?"":root+"/")+policy.lockName);report(say("settled",language,{root:label}));}
   }catch(error){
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


/** 🔒️ Limits settlement only when every captured manifest resolves to a captured locked workspace; uncertainty settles every workspace. */
export const scopedSnapshotLockSettlerV1=(scope:NonNullable<SnapshotLockSettleInputV1["scope"]>):CheckoutSettlerV1=>input=>settleSnapshotCargoLocksV1({...input,scope});
