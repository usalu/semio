import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createHash} from "node:crypto";
import {lstat,readFile,readdir,open} from "node:fs/promises";
import {join,relative,resolve,dirname,basename,isAbsolute,sep,delimiter} from "node:path";
import {realpathSync} from "node:fs";
import {checkoutSnapshotBaseV1,holdCheckoutSnapshotV1,requireCheckoutSnapshotRootV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptInvocationEnvironment} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withResourceLeases,checkResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

import {runOwnedCommand,OwnedCommandFailure} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {machOSignatureDefectV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🔏️signature/🟦️.ts";
import {publishedCargoArtifactDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/📤️published/🟦️.ts";
import {retireArtifactDirectoriesV1,stageExecutableDigestV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {stageVerifiedArtifactsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {PublishedArtifactAbsentV1,requireIssuedResourceControlInvocationV1,withRequestedIssuedResourceControlV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withRepositoryCompilerStoreV1} from "../../../💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

const publishedRepoOwnerV1="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml";

import type {PublishedCargoExecutableReceiptV1} from "@semio-tech/process/cargo-test";
export type {PublishedCargoExecutableReceiptV1} from "@semio-tech/process/cargo-test";

/** 🔐️ Keeps the complete pair verified on both sides of its consumer. */
export async function withPinnedCargoPairTaskV1<T>(recheck:()=>Promise<void>,body:()=>Promise<T>):Promise<T>{await recheck();const result=await body();await recheck();return result;}

/** 🕳️ Refuses an absent publication (directory or marker) as absent, never as a broken owner, so the caller rebuilds it. */
async function requirePublishedCargoArtifactPresentV1(root:string,directory:string,marker:string):Promise<void>{
 for(const path of[directory,marker])try{await lstat(requireNativeStoragePathV1(root,path));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT"||(error as NodeJS.ErrnoException).code==="ENOTDIR")throw new PublishedArtifactAbsentV1("Published Cargo artifact absent: "+directory,{cause:error});throw error;}
}

/** 🧭️ Computes an owner only from a physically contained source manifest. */
function publishedCargoSourceOwnerV1(sourceRoot:string,manifest:string):string{const root=resolve(sourceRoot),path=resolve(manifest),tail=relative(root,path);if(!tail||isAbsolute(tail)||tail.split(sep)[0]===".."||relative(realpathSync(root),realpathSync(path))!==tail)throw Error("Physically contained Cargo source manifest required");return tail.split(sep).join("/");}

/** 🔏️ Hashes one executable in bounded cancellable reads and refuses bytes that grow or shrink while read. */
async function publishedExecutableDigestV1(path:string,size:number,control:ResourceLeaseControl):Promise<string>{
 const file = await open(path, "r");
 const hash = createHash("sha256");
 const buffer = Buffer.alloc(65536);
 const checkpointBytes = 4 * 1024 * 1024;
 const started = performance.now();
 let bytes = 0;
 let nextCheckpoint = checkpointBytes;
 let lastReport = Number.NEGATIVE_INFINITY;
 try {
  for (;;) {
   checkResourceLeaseControl(control);
   const { bytesRead } = await file.read(buffer, 0, buffer.length, null);
   if (!bytesRead) break;
   bytes += bytesRead;
   if (bytes > size) throw Error("Published Cargo executable changed while acquiring");
   hash.update(buffer.subarray(0, bytesRead));
   if (bytes >= nextCheckpoint) {
    nextCheckpoint = bytes + checkpointBytes;
    const now = performance.now();
    if (now - lastReport >= 1000) {
     await control.publish({ resource: "cargo:published-reader", mode: "shared", elapsedMs: Math.floor(now - started) });
     lastReport = now;
    }
    await control.yieldContinuation();
   }
  }
  if (bytes !== size) throw Error("Published Cargo executable changed while acquiring");
  return hash.digest("hex");
 } finally {
  await file.close();
 }
}

/** 🪝️ Binds the held executable of the `repo` owner for nested commands: `SEMIO_REPO_BINARY` names it and its directory leads `PATH` (case variants and equivalent aliases merged on Windows); every other owner or name keeps the environment unchanged. */
export function publishedCargoExecutionEnvironmentV1(manifest:string,name:string,root:string,artifact:string,environment:Readonly<Record<string,string|undefined>>):Readonly<Record<string,string|undefined>>{
 const base=resolve(root),windows=process.platform==="win32",same=(left:string,right:string)=>windows?left.toLowerCase()===right.toLowerCase():left===right;
 if(relative(base,resolve(base,manifest)).split(sep).join("/")!==publishedRepoOwnerV1||name.replace(/\.exe$/u,"")!=="repo")return environment;
 const directory=dirname(artifact),kept=Object.entries(environment).filter(([key])=>!same(key,"PATH")&&!same(key,"SEMIO_REPO_BINARY")),path=Object.entries(environment).filter(([key])=>same(key,"PATH")).flatMap(([,value])=>(value??"").split(delimiter)).filter(entry=>entry&&!same(resolve(base,entry),resolve(directory)));
 return Object.fromEntries([...kept,["PATH",[directory,...path].join(delimiter)],["SEMIO_REPO_BINARY",artifact]]);
}

/** 🔐️ Verifies the exact published executable under its publisher's shared lease, pins its bytes into an immutable digest directory, releases the publisher, and holds that digest directory with the actual fixed compiler image custody through the entire consumer callback, so a long consumer never blocks the next publication of the same destination (a publisher that holds its target recipe while it waits for the destination would otherwise close a lock cycle with a consumer that builds). */
export async function withRepositoryPublishedCargoExecutableV1<T>(manifest:string,name:string,workspace:string,mode:"prototype"|"release",invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,body:(artifact:{path:string;receipt:PublishedCargoExecutableReceiptV1;environment:Readonly<Record<string,string|undefined>>},control:ResourceLeaseControl)=>Promise<T>,options:Readonly<{sourceRoot?:string}>={}):Promise<T>{
 if(!/^[A-Za-z0-9_-]+(?:\.exe)?$/u.test(name)||/[\u0000-\u0020]/u.test(name))throw Error("Closed published Cargo executable name required");requireIssuedResourceControlInvocationV1(phaseControl,invocation);const root=resolve(workspace),source=resolve(root,manifest);
 let owner:string;
 if(options.sourceRoot!==undefined){
  const snapshot=resolve(options.sourceRoot),base=resolve(checkoutSnapshotBaseV1(root)),id=basename(snapshot);
  if(snapshot!==join(base,id)||realpathSync(snapshot)!==join(realpathSync(base),id))throw Error("Managed checkout snapshot root required");
  await requireCheckoutSnapshotRootV1(snapshot,root);
  await holdCheckoutSnapshotV1(root,id);
  await requireCheckoutSnapshotRootV1(snapshot,root);
  owner=publishedCargoSourceOwnerV1(snapshot,source);
 }else{
  owner=relative(root,source).replaceAll("\\","/");
  if(!owner||owner.startsWith("../")||owner.includes(":"))throw Error("Published Cargo manifest escapes workspace");
 }
 return withRepositoryCompilerStoreV1(root,mode,phaseControl,scriptInvocationEnvironment(invocation,process.env),async (store,control)=>{
  const directory=requireNativeStoragePathV1(store.root,publishedCargoArtifactDirectoryV1(store.root,source,mode)),leases=machinePathV1(root,".cache/b/l/m/data");
  const pinned=await withResourceLeases({directory:leases,control,signal:control.signal,resources:[{resource:"artifact:"+directory,mode:"shared"}]},()=>withRequestedIssuedResourceControlV1(control,0,async control=>{
   await store.storage.recheck();await requirePublishedCargoArtifactPresentV1(store.root,directory,join(directory,".semio-artifact.json"));for(let parent=directory;;parent=dirname(parent)){const facts=await lstat(requireNativeStoragePathV1(store.root,parent));if(!facts.isDirectory()||facts.isSymbolicLink())throw Error("Published Cargo artifact physical ancestry refused");if(parent===store.root)break;}const markerPath=requireNativeStoragePathV1(store.root,join(directory,".semio-artifact.json")),markerFacts=await lstat(markerPath);if(!markerFacts.isFile()||markerFacts.isSymbolicLink()||markerFacts.nlink!==1||markerFacts.size>1048576)throw Error("Physical Cargo artifact publication marker required");const marker=JSON.parse(await readFile(markerPath,"utf8"));if(!marker||Object.keys(marker).sort().join(",")!=="files,owner,version"||marker.version!==1||marker.owner!==owner||!Array.isArray(marker.files)||marker.files.length<1||marker.files.length>4096||new Set(marker.files).size!==marker.files.length||!marker.files.every((file:unknown)=>typeof file==="string"&&file.length<=200&&!/^(?:\/|[A-Za-z]:)/u.test(file)&&!/[\\:\u0000-\u001f]/u.test(file)&&file.split("/").every(part=>part&&part!=="."&&part!==".."))||!marker.files.includes(name))throw Error("Exact Cargo artifact publication ownership required");
   const observed:string[]=[],walk=async(path:string):Promise<void>=>{checkResourceLeaseControl(control);const facts=await lstat(requireNativeStoragePathV1(store.root,path));if(facts.isSymbolicLink()||!facts.isDirectory()&&(!facts.isFile()||facts.nlink!==1))throw Error("Published Cargo artifact physical tree refused");if(facts.isDirectory()){for(const row of await readdir(path))await walk(join(path,row));}else{observed.push(relative(directory,path).replaceAll("\\","/"));if(observed.length>4097)throw Error("Published Cargo artifact inventory capacity exceeded");}};await walk(directory);if(JSON.stringify(observed.sort())!==JSON.stringify([...marker.files,".semio-artifact.json"].sort()))throw Error("Published Cargo artifact inventory changed");
   const executable=requireNativeStoragePathV1(store.root,join(directory,name)),before=await lstat(executable);if(!before.isFile()||before.nlink!==1||before.size<1||before.size>store.storage.allocation.bytes||process.platform!=="win32"&&(before.mode&0o111)===0)throw Error("Exact runnable published Cargo artifact required");const defect=await machOSignatureDefectV1(executable);if(defect)throw new PublishedArtifactAbsentV1("Published Cargo executable cannot run, it is republished: "+defect);const digest=()=>publishedExecutableDigestV1(executable,before.size,control);
   const receipt:PublishedCargoExecutableReceiptV1={version:1,name,digest:await digest(),bytes:before.size,permissions:before.mode&0o777},after=await lstat(executable);if(before.ino!==after.ino||before.dev!==after.dev||before.size!==after.size||before.mtimeMs!==after.mtimeMs||before.ctimeMs!==after.ctimeMs||before.mode!==after.mode)throw refuseCachingV1("failed","artifacts.published-cargo-executable-identity-changed");await store.storage.recheck();
   const pinDirectory=requireNativeStoragePathV1(store.root,join(store.root,"pinned",createHash("sha256").update(source).digest("hex").slice(0,20),mode,receipt.digest)),pinnedExecutable=join(pinDirectory,name);
   await stageExecutableDigestV1(pinDirectory,"published-execution:"+owner,executable,receipt.digest,{control,signal:control.signal,leaseDirectory:leases});
   if(await publishedExecutableDigestV1(pinnedExecutable,receipt.bytes,control)!==receipt.digest)throw refuseCachingV1("failed","artifacts.published-cargo-executable-changed-during-consumption");
   const siblings=(await readdir(dirname(pinDirectory))).map(row=>join(dirname(pinDirectory),row)).filter(row=>row!==pinDirectory);
   await retireArtifactDirectoriesV1(siblings,{leaseDirectory:leases,signal:control.signal,control});
   return {receipt,pinDirectory,pinnedExecutable};
  }));
 const {receipt,pinDirectory,pinnedExecutable}=pinned;
 return withResourceLeases({directory:leases,control,signal:control.signal,resources:[{resource:"artifact:"+pinDirectory,mode:"shared"}]},()=>withRequestedIssuedResourceControlV1(control,0,async control=>{
  await store.storage.recheck();
  const before=await lstat(requireNativeStoragePathV1(store.root,pinnedExecutable)).catch(error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")throw new PublishedArtifactAbsentV1("Pinned published Cargo executable absent: "+pinDirectory,{cause:error});throw error;});
  if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1||before.size!==receipt.bytes||await publishedExecutableDigestV1(pinnedExecutable,before.size,control)!==receipt.digest)throw new PublishedArtifactAbsentV1("Pinned published Cargo executable changed: "+pinDirectory);
  const result=await body({path:pinnedExecutable,receipt,environment:publishedCargoExecutionEnvironmentV1(source,name,root,pinnedExecutable,store.environment)},control);
  checkResourceLeaseControl(control);await store.storage.recheck();
  const settled=await lstat(pinnedExecutable);if(!settled.isFile()||settled.isSymbolicLink()||settled.nlink!==1||settled.ino!==before.ino||settled.dev!==before.dev||settled.mode!==before.mode||settled.size!==before.size||await publishedExecutableDigestV1(pinnedExecutable,before.size,control)!==receipt.digest)throw refuseCachingV1("failed","artifacts.published-cargo-executable-changed-during-consumption");
  return result;
 }));
 });
}

/** 🔐️ Pins a complete Cargo executable pair under one shared reader and rechecks both members after use. */
export async function withRepositoryPublishedCargoPairV1<T>(manifest:string,names:readonly [string,string],workspace:string,mode:"prototype"|"release",invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,body:(artifacts:readonly [{path:string;receipt:PublishedCargoExecutableReceiptV1},{path:string;receipt:PublishedCargoExecutableReceiptV1}],control:ResourceLeaseControl)=>Promise<T>,options:Readonly<{sourceRoot:string}>):Promise<T>{
 if(new Set(names).size!==2||names.some(name=>!/^[A-Za-z0-9_-]+(?:\.exe)?$/u.test(name)))throw Error("Exact distinct published Cargo pair required");
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);const root=resolve(workspace),source=resolve(root,manifest),snapshot=resolve(options.sourceRoot),base=resolve(checkoutSnapshotBaseV1(root)),id=basename(snapshot);
 if(snapshot!==join(base,id)||realpathSync(snapshot)!==join(realpathSync(base),id))throw Error("Managed checkout snapshot root required");
 await requireCheckoutSnapshotRootV1(snapshot,root);await holdCheckoutSnapshotV1(root,id);await requireCheckoutSnapshotRootV1(snapshot,root);const owner=publishedCargoSourceOwnerV1(snapshot,source);
 return withRepositoryCompilerStoreV1(root,mode,phaseControl,scriptInvocationEnvironment(invocation,process.env),async(store,control)=>{
  const directory=requireNativeStoragePathV1(store.root,publishedCargoArtifactDirectoryV1(store.root,source,mode)),leases=machinePathV1(root,".cache/b/l/m/data");
  const pinned=await withResourceLeases({directory:leases,control,signal:control.signal,resources:[{resource:"artifact:"+directory,mode:"shared"}]},()=>withRequestedIssuedResourceControlV1(control,0,async control=>{
   await store.storage.recheck();await requirePublishedCargoArtifactPresentV1(store.root,directory,join(directory,".semio-artifact.json"));
   for(let parent=directory;;parent=dirname(parent)){const fact=await lstat(requireNativeStoragePathV1(store.root,parent));if(!fact.isDirectory()||fact.isSymbolicLink())throw Error("Published Cargo artifact physical ancestry refused");if(parent===store.root)break;}
   const markerPath=requireNativeStoragePathV1(store.root,join(directory,".semio-artifact.json")),markerFact=await lstat(markerPath);if(!markerFact.isFile()||markerFact.isSymbolicLink()||markerFact.nlink!==1||markerFact.size>1048576)throw Error("Physical Cargo artifact publication marker required");
   const marker=JSON.parse(await readFile(markerPath,"utf8"));if(!marker||Object.keys(marker).sort().join(",")!=="files,owner,version"||marker.version!==1||marker.owner!==owner||!Array.isArray(marker.files)||marker.files.length!==2||new Set(marker.files).size!==2||!names.every(name=>marker.files.includes(name)))throw Error("Exact Cargo pair publication ownership required");
   const observed:string[]=[],walk=async(path:string):Promise<void>=>{checkResourceLeaseControl(control);const fact=await lstat(requireNativeStoragePathV1(store.root,path));if(fact.isSymbolicLink()||!fact.isDirectory()&&(!fact.isFile()||fact.nlink!==1))throw Error("Published Cargo artifact physical tree refused");if(fact.isDirectory()){for(const row of await readdir(path))await walk(join(path,row));}else{observed.push(relative(directory,path).replaceAll("\\","/"));if(observed.length>3)throw Error("Published Cargo artifact inventory capacity exceeded");}};await walk(directory);if(JSON.stringify(observed.sort())!==JSON.stringify([...names,".semio-artifact.json"].sort()))throw Error("Published Cargo pair inventory changed");
   const sources=new Map<string,string>(),digests=new Map<string,string>(),receipts:PublishedCargoExecutableReceiptV1[]=[];
   for(const name of names){const path=requireNativeStoragePathV1(store.root,join(directory,name)),before=await lstat(path);if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1||before.size<1||before.size>store.storage.allocation.bytes||process.platform!=="win32"&&(before.mode&0o111)===0)throw Error("Exact runnable published Cargo artifact required");const defect=await machOSignatureDefectV1(path);if(defect)throw new PublishedArtifactAbsentV1("Published Cargo executable cannot run: "+defect);const digest=await publishedExecutableDigestV1(path,before.size,control),after=await lstat(path);if(before.ino!==after.ino||before.dev!==after.dev||before.size!==after.size||before.mtimeMs!==after.mtimeMs||before.ctimeMs!==after.ctimeMs||before.mode!==after.mode)throw refuseCachingV1("failed","artifacts.published-cargo-executable-identity-changed");sources.set(name,path);digests.set(name,digest);receipts.push({version:1,name,digest,bytes:before.size,permissions:before.mode&0o777});}
   if(receipts[0]!.digest===receipts[1]!.digest)throw Error("Published Cargo pair must be distinct");await store.storage.recheck();
   const identity=createHash("sha256").update(JSON.stringify(receipts.map(row=>[row.name,row.digest,row.bytes]))).digest("hex"),pinDirectory=requireNativeStoragePathV1(store.root,join(store.root,"pinned-pair",createHash("sha256").update(source).digest("hex").slice(0,20),mode,identity));
   await stageVerifiedArtifactsV1(pinDirectory,"published-pair:"+owner,sources,digests,{control,signal:control.signal,leaseDirectory:leases});
   return{pinDirectory,receipts};
  }));
  return withResourceLeases({directory:leases,control,signal:control.signal,resources:[{resource:"artifact:"+pinned.pinDirectory,mode:"shared"}]},()=>withRequestedIssuedResourceControlV1(control,0,async control=>{
   const entries=pinned.receipts.map(receipt=>({path:join(pinned.pinDirectory,receipt.name),receipt})) as [{path:string;receipt:PublishedCargoExecutableReceiptV1},{path:string;receipt:PublishedCargoExecutableReceiptV1}];
   const identities=new Map<string,readonly number[]>();const recheck=async()=>{checkResourceLeaseControl(control);await store.storage.recheck();for(const {path,receipt} of entries){const fact=await lstat(requireNativeStoragePathV1(store.root,path)),identity=[fact.dev,fact.ino,fact.mode,fact.size,fact.mtimeMs,fact.ctimeMs],prior=identities.get(path);if(!fact.isFile()||fact.isSymbolicLink()||fact.nlink!==1||fact.size!==receipt.bytes||(fact.mode&0o777)!==receipt.permissions||prior&&identity.some((value,index)=>value!==prior[index])||await publishedExecutableDigestV1(path,fact.size,control)!==receipt.digest)throw new PublishedArtifactAbsentV1("Pinned published Cargo pair changed: "+pinned.pinDirectory);identities.set(path,identity);}};
   return withPinnedCargoPairTaskV1(recheck,()=>body(entries,control));
  }));
 });
}

/** ▶️ Runs one actual published binary without releasing compiler-image reader custody or changing its terminal status. */
export async function runRepositoryPublishedCargoExecutableV1(manifest:string,name:string,args:readonly string[],workspace:string,mode:"prototype"|"release",invocation:ScriptInvocation,phaseControl:ResourceLeaseControl):Promise<number>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);const started=Date.now();
 return withRepositoryPublishedCargoExecutableV1(manifest,name,workspace,mode,invocation,phaseControl,async (artifact,control)=>{
  try{await runOwnedCommand(artifact.path,[...args],workspace,"cargo:published-execution",0,{deadline:control,env:scriptInvocationEnvironment(invocation,artifact.environment),signal:control.signal,stdout:"inherit",onProgress:async()=>{checkResourceLeaseControl(control);await control.publish({resource:"cargo:published-execution",mode:"shared",elapsedMs:Date.now()-started});await control.yieldContinuation();}});return 0;}
  catch(error){if(error instanceof OwnedCommandFailure)return error.outcome.status??(error.outcome.signal==="SIGINT"?130:1);throw error;}
 });
}
