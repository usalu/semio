import{execFile}from"node:child_process";
import{createHash}from"node:crypto";
import{readFileSync}from"node:fs";
import{isAbsolute,join,relative,resolve,sep}from"node:path";
import{cargoLockReceiptCurrentV1,cargoLockReceiptPathV1,cargoLockStaleOutputV1}from"../../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";
import{repositoryCachePartitionRootV1}from"../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,type RemotePinV1}from"../../📐️policy/🟦️.ts";
import{remoteClosureWorkspaceV1}from"../🧮️closure/🟦️.ts";

/** 🔒️ How the requester brought the workspace lock up to date: `none` (the operation does not ask for it), `current` (nothing to do), `refreshed` (path-only rows rewritten), `refused` (the lock cannot be made current; `detail` says why in both languages). */
export type RemoteWorkspaceLockV1=Readonly<{kind:"none"|"current"|"refreshed"}>|Readonly<{kind:"refused";detail:string}>;

/** 🔌️ Verifies or refreshes the lock of one workspace manifest of the checkout offline and says what it did; throws when the lock cannot be made current. */
type RemoteLockInputV1=Readonly<{root:string;manifest:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal}>;
export type RemoteLockEnsureV1=(input:RemoteLockInputV1)=>Promise<"current"|"refreshed">;

/** 🏃️ Runs one command to its end: the status (`null` when a signal ended it) and the tail of its error stream. Tests replace it. */
export type RemoteLockRunV1=(program:string,args:readonly string[],input:Readonly<{cwd:string;environment:Readonly<Record<string,string|undefined>>;signal:AbortSignal}>)=>Promise<Readonly<{status:number|null;stderr:string;stdout:string}>>;

const runLock:RemoteLockRunV1=(program,args,input)=>new Promise((done,fail)=>{
 execFile(program,[...args],{cwd:input.cwd,env:{...input.environment} as NodeJS.ProcessEnv,signal:input.signal,maxBuffer:1<<24,windowsHide:true},(error,stdout,stderr)=>{
  if(error===null)return done({status:0,stderr,stdout});
  const code=(error as {code?:unknown}).code;
  if(typeof code==="number")return done({status:code,stderr,stdout});
  if(input.signal.aborted)return fail(input.signal.reason);
  done({status:null,stderr:stderr||error.message,stdout});
 });
});

type WorkspaceListingV1=Readonly<{workspace_root:string;packages:readonly Readonly<{manifest_path:string}>[]}>;

/** 🧾️ Checks a canonical lock receipt against the owner and every workspace manifest reported by Cargo. */
function currentWorkspaceReceiptV1(root:string,manifest:string,listing:WorkspaceListingV1):boolean{
 const directory=join(repositoryCachePartitionRootV1(root,"rust"),"cargo/lock"),lock=join(listing.workspace_root,policy.pins.lock.file);
 const owner=join(listing.workspace_root,"Cargo.toml");
 return [manifest,owner].some(candidate=>{
  const path=cargoLockReceiptPathV1(directory,root,candidate);
  if(!cargoLockReceiptCurrentV1(path))return false;
  try{
   const receipt=JSON.parse(readFileSync(path,"utf8")) as {lock:{path:string};manifests:{path:string}[]};
   if(resolve(receipt.lock.path)!==lock)return false;
   const covered=new Set(receipt.manifests.map(row=>resolve(row.path)));
   return covered.has(owner)&&listing.packages.every(row=>covered.has(resolve(row.manifest_path)));
  }catch{return false;}
 });
}

/** 🧭️ Resolves the canonical workspace without opening Cargo's dependency resolution. */
async function inspectRemoteWorkspaceLockV1(run:RemoteLockRunV1,input:RemoteLockInputV1){
 const manifest=resolve(input.root,input.manifest),portableManifest=checkoutLockPathV1(input.root,manifest),program=input.environment.SEMIO_REPO_BINARY||"repo";
 const options={cwd:input.root,environment:{...input.environment,CARGO_NET_OFFLINE:"true"},signal:input.signal};
 const metadata=["cargo","--store=shared","--configuration=prototype","--","metadata","--offline","--format-version=1","--manifest-path",manifest];
 const refuse=(result:Awaited<ReturnType<RemoteLockRunV1>>):never=>{
  const lines=result.stderr.split("\n").map(line=>line.trim()).filter(Boolean),first=lines.findIndex(line=>/^error(?:\[E[0-9]+\])?:/u.test(line)),selected=[...new Set([...(first<0?[]:[first]),...lines.slice(-3).map((_,index)=>Math.max(0,lines.length-3)+index)])];
  const detail=selected.map(index=>lines[index]!.replace(/[\x00-\x1f\x7f]/gu," ").slice(0,index===first?200:65)).join(" | ");
  throw Error(`repo cargo metadata ${result.status===null?"was interrupted":`ended with status ${result.status}`}: ${detail}`);
 };
 input.signal.throwIfAborted();
 const inspected=await run(program,["cargo","--store=isolated","--configuration=prototype","--","metadata","--offline","--format-version","1","--manifest-path",portableManifest,"--locked","--no-deps"],options);
 input.signal.throwIfAborted();
 if(inspected.status!==0)refuse(inspected);
 const listing=JSON.parse(inspected.stdout) as WorkspaceListingV1;
 const workspace=resolve(listing.workspace_root);
 checkoutLockPathV1(input.root,workspace);
 return{manifest,workspace,listing,program,metadata,options,refuse};
}

/** 🔒️ Reuses a matching canonical receipt or resolves a cold lock under the ordinary guard. Only Cargo's stale-lock refusal requests the path-only refresh. */
export const remoteLockEnsureWithV1=(run:RemoteLockRunV1):RemoteLockEnsureV1=>async input=>{
 const {manifest,workspace,listing,program,metadata,options,refuse}=await inspectRemoteWorkspaceLockV1(run,input);
 if(currentWorkspaceReceiptV1(input.root,manifest,{...listing,workspace_root:workspace}))return"current";
 const lock=join(workspace,policy.pins.lock.file),digest=():string|null=>{try{return createHash("sha256").update(readFileSync(lock)).digest("hex");}catch{return null;}};
 const before=digest(),verified=await run(program,[...metadata,"--locked"],options);
 input.signal.throwIfAborted();
 if(verified.status===0)return"current";
 if(verified.status===null||!cargoLockStaleOutputV1(verified.stderr))refuse(verified);
 const refreshed=await run(program,[...metadata,"--no-deps"],options);
 input.signal.throwIfAborted();
 if(refreshed.status!==0)refuse(refreshed);
 return digest()===before?"current":"refreshed";
};

/** 🔒️ The default ensure step: {@link remoteLockEnsureWithV1} with real processes. */
export const remoteLockEnsureV1:RemoteLockEnsureV1=remoteLockEnsureWithV1(runLock);

/** 🔒️ Brings the `Cargo.lock` of the workspace a `cargo build` request names up to date with the live tree before the request is pinned: a path crate that appeared or moved since the lock was written would make every worker fail `--locked`. The rule is the path-only refresh (registry and git rows never move; if one would, the lock is restored and the request is refused). Operations without `pins.lock` and arguments without a checkout workspace are left alone; never throws except when `signal` aborts.
 * @see ../../🧬️schema/🔣️.json `Policy.pins.lock`
 * @see ../../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🧬️schema/🔣️.json */
export async function remoteWorkspaceLockCurrentV1(root:string,operation:string,args:Readonly<Record<string,unknown>>,environment:Readonly<Record<string,string|undefined>>,signal:AbortSignal,ensure:RemoteLockEnsureV1=remoteLockEnsureV1):Promise<RemoteWorkspaceLockV1>{
 if(!(policy.pins.lock.operations as readonly string[]).includes(operation))return{kind:"none"};
 const workspace=remoteClosureWorkspaceV1(operation,args);
 if(workspace===undefined)return{kind:"none"};
 try{return{kind:await ensure({root,manifest:`${workspace}/${policy.pins.lock.manifest}`,environment,signal})};}
 catch(error){signal.throwIfAborted();const texts=(error as {texts?:Record<string,string>}).texts;return{kind:"refused",detail:`${workspace}: ${texts===undefined?String((error as Error)?.message??error):`${texts.en} | ${texts.de}`}`.slice(0,500)};}
}

function checkoutLockPathV1(root:string,path:string):string{
 const name=relative(root,path);
 if(name===".."||name.startsWith(`..${sep}`)||isAbsolute(name))throw Error("Cargo workspace for remote lock preparation is outside the checkout");
 return name.split(sep).join("/");
}

function existingLockPinV1(root:string,path:string):RemotePinV1{
 const name=checkoutLockPathV1(root,path),bytes=readFileSync(path);
 if(bytes.length===0)throw Error(`Empty Cargo input: ${name}`);
 return{path:name,sha256:createHash("sha256").update(bytes).digest("hex")};
}

/** 📌️ Resolves the selected manifest and pins the existing canonical lock. Cargo on the worker verifies dependency freshness. */
export async function remoteWorkerVerifiedLockPinsV1(root:string,operation:string,args:Readonly<Record<string,unknown>>,environment:RemoteLockInputV1["environment"],signal:AbortSignal,run:RemoteLockRunV1=runLock):Promise<readonly RemotePinV1[]>{
 const workspace=remoteClosureWorkspaceV1(operation,args);
 if(operation!==policy.pins.lock.workerVerification.operation||workspace===undefined)throw Error("Worker lock verification requires an exact cargo build workspace");
 const manifest=resolve(root,workspace,policy.pins.lock.manifest),selected=existingLockPinV1(root,manifest),inspected=await inspectRemoteWorkspaceLockV1(run,{root,manifest,environment,signal});
 const owner=join(inspected.workspace,policy.pins.lock.manifest),lock=join(inspected.workspace,policy.pins.lock.file);
 const pins=[selected,...manifest===owner?[]:[existingLockPinV1(root,owner)],existingLockPinV1(root,lock)];
 remoteWorkerVerifiedLockPinsCurrentV1(root,pins);
 return pins;
}

/** 🔍️ Confirms that exactly the bytes to be shipped as revision pins are still present. */
export function remoteWorkerVerifiedLockPinsCurrentV1(root:string,pins:readonly RemotePinV1[]):void{
 for(const pin of pins)if(existingLockPinV1(root,resolve(root,pin.path)).sha256!==pin.sha256)throw Error(`Cargo input changed: ${pin.path}`);
}
