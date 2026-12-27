import{existsSync,mkdirSync}from"node:fs";
import{homedir}from"node:os";
import{join,resolve}from"node:path";
import{cargoLockManifestsV1,ensureCargoLockV1,ensureCargoRegistryV1,registerCargoLockEnsurerV1,type CargoLockEnsureRequestV1,type CargoLockOutcomeV1,type CargoLockPortV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import{acquireResourceLease,checkResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{captureOwnedCommandResultV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import{resolveLanguageV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{repositoryCachePartitionRootV1,repositoryLeaseDirectoryV1}from"../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import{cargoInvocationManifestV1,discoverCargoWorkspaces,type CargoWorkspaceScope}from"../🟦️.ts";
import"../../../🏗️build/🦀️cargo-closure/🕸️planning/🟦️.ts";
import{fleetFetchContextV1}from"../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import{cargoLockRegistryCratesV1,fleetCratesRestoreV1}from"../../../⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🦀️crates/🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

const limits=Object.freeze({maximumBytes:16777216,maximumLines:65536}),poll=250;

/** 🗃️ Locates the machine-local lock receipts beside the Cargo preparation receipts, inside the Rust partition once it is mounted. */
export function repositoryCargoLockReceiptDirectoryV1(workspace:string):string|null{const root=repositoryCachePartitionRootV1(workspace,"rust");if(!existsSync(root))return null;const directory=join(root,"cargo/lock");mkdirSync(directory,{recursive:true});return directory;}

/** 🛟 Restores opportunistically without hiding cancellation. */
export async function attemptRepositoryRegistryRestoreV1(restore:()=>Promise<unknown>,check:()=>void):Promise<void>{check();try{await restore();}catch{}check();}

/** 🔌️ Runs the lock refresh with the caller's own Cargo program, environment, cancellation and a per-workspace try-lease of the repository lease directory. */
function repositoryCargoLockPortV1(request:Omit<CargoLockEnsureRequestV1,"force">,leaseDirectory:string):CargoLockPortV1{
 const control=request.control;
 return{
  async run(args,capture){checkResourceLeaseControl(control);const output=capture==="diagnostic"?{...limits,overflow:"elide" as const}:limits;const result=await captureOwnedCommandResultV1(request.program,[...request.prefix,...args],request.cwd,{control,env:request.environment,output});return{status:result.signal===null?result.status:null,signal:result.signal,stdout:result.stdout,stderr:result.stderr};},
  async tryHold(resource){checkResourceLeaseControl(control);try{const lease=await acquireResourceLease({directory:leaseDirectory,resource,mode:"exclusive",signal:control.signal,control,timeoutMs:0});return{release:()=>{lease.release();}};}catch(error){if(error instanceof Error&&error.message==="Resource lease timed out: "+resource)return null;throw error;}},
  async pause(milliseconds){checkResourceLeaseControl(control);await control.publish({resource:"cargo-lock:wait",mode:"exclusive",elapsedMs:0});await new Promise<void>((done,fail)=>{const timer=setTimeout(()=>{control.signal.removeEventListener("abort",abort);done();},milliseconds),abort=()=>{clearTimeout(timer);fail(control.signal.reason);};control.signal.addEventListener("abort",abort,{once:true});});await control.yieldContinuation();},
  report:line=>{process.stderr.write(line+"\n");},
  ensureRegistry:()=>ensureRepositoryCargoRegistryV1(request),
  async restoreRegistry(content,home,offline){await attemptRepositoryRegistryRestoreV1(async()=>{const context=fleetFetchContextV1(request.environment,request.lockCustody?.receiptWorkspace??request.workspaceRoot,offline?{remote:undefined}:{});await fleetCratesRestoreV1(context,home,cargoLockRegistryCratesV1(content));},()=>checkResourceLeaseControl(control));},
 };
}

/** 🔐️ Verifies the lockfile of one Cargo invocation against its manifest set through the repository's receipt; a lagging lock is refused with the lock command and rewritten only when the request is the explicit lock operation (`refresh`). */
export function ensureRepositoryCargoLockV1(request:CargoLockEnsureRequestV1):Promise<CargoLockOutcomeV1>{
 const manifest=cargoInvocationManifestV1(request.args,request.cwd);
 return ensureCargoLockV1({workspaceRoot:request.workspaceRoot,manifest,receiptDirectory:repositoryCargoLockReceiptDirectoryV1(request.lockCustody?.receiptWorkspace??request.workspaceRoot),language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],request.environment).language,offline:request.environment.CARGO_NET_OFFLINE==="true",force:request.force,refresh:request.refresh===true,immutable:request.lockCustody?.immutable===true},repositoryCargoLockPortV1(request,request.lockCustody?.leaseDirectory??repositoryLeaseDirectoryV1(request.workspaceRoot)));
}

/** 🧭️ The workspaces whose lock depends on any edited manifest: the owner of a member, and every owner that reaches it as a member or through a path dependency, so one dependency edit names every lock it makes stale.
 * @see https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html */
export function cargoLockAffectedOwnersV1(root:string,edited:readonly string[],owners:readonly CargoWorkspaceScope[]=discoverCargoWorkspaces(root)):readonly CargoWorkspaceScope[]{
 const changed=new Set(edited.map(path=>resolve(root,path)));
 return owners.filter(owner=>{
  const members=owner.contribution.members.filter(member=>!/[*?\[{]/u.test(member)).map(member=>resolve(root,owner.directory,member,"Cargo.toml"));
  return cargoLockManifestsV1(root,[resolve(root,owner.manifest),...members]).some(path=>changed.has(path));
 });
}

/** ♻️ Checks the lock of each owner in turn, receipt-checked so a current lock costs nothing, and rewrites a stale one only under `refresh` (the explicit lock operation); returns the manifests whose lock was looked at. */
export async function refreshCargoLocksV1(root:string,owners:readonly CargoWorkspaceScope[],environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl,ports:Readonly<{lock?:(owner:CargoWorkspaceScope)=>Promise<void>}>={},refresh=false):Promise<readonly string[]>{
 const done:string[]=[];
 for(const owner of owners){
  control.signal.throwIfAborted();
  if(ports.lock)await ports.lock(owner);else await ensureRepositoryCargoLockV1({workspaceRoot:root,cwd:resolve(root,owner.directory),program:"cargo",prefix:[],args:["metadata","--manifest-path",resolve(root,owner.manifest)],environment,control,force:false,refresh});
  done.push(owner.manifest);
 }
 return done;
}

/** 🧾️ One transaction for a dependency edit: names the owners the edited manifests make stale and refreshes all their locks before returning, so no later build waits for one. */
export async function refreshCargoLocksAfterDependencyEditV1(root:string,edited:readonly string[],environment:Readonly<Record<string,string|undefined>>,control:ResourceLeaseControl,ports:Readonly<{lock?:(owner:CargoWorkspaceScope)=>Promise<void>}>={}):Promise<readonly string[]>{
 return refreshCargoLocksV1(root,cargoLockAffectedOwnersV1(root,edited),environment,control,ports,true);
}

/** 🏠️ The Cargo home the child Cargo of this environment reads: the bounded one a compiler store admits, else Cargo's own default, so the registry is filled exactly where the offline child looks.
 * @see ../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts */
export function repositoryCargoRegistryHomeV1(environment:Readonly<Record<string,string|undefined>>,inherited:Readonly<Record<string,string|undefined>>=process.env):string{return resolve(environment.CARGO_HOME||inherited.CARGO_HOME||join(homedir(),".cargo"));}

/** 📥️ Makes the shared Cargo home hold every locked crate of the workspace of one Cargo invocation before an offline Cargo reads it: only the network grant (`CARGO_NET_OFFLINE`) forbids fetching what is missing, never the `--offline` of the child, and the fetch runs under the same per-home try-lease, progress and cancellation as the native route. */
export function ensureRepositoryCargoRegistryV1(request:Omit<CargoLockEnsureRequestV1,"force">):Promise<number>{
 const home=repositoryCargoRegistryHomeV1(request.environment);
 return ensureCargoRegistryV1({manifest:cargoInvocationManifestV1(request.args,request.cwd),home,language:resolveLanguageV1(CATALOG_LANGUAGES_V1,[],request.environment).language,offline:request.environment.CARGO_NET_OFFLINE==="true"},repositoryCargoLockPortV1(request,request.lockCustody?.leaseDirectory??repositoryLeaseDirectoryV1(request.workspaceRoot)));
}
registerCargoLockEnsurerV1(ensureRepositoryCargoLockV1);
