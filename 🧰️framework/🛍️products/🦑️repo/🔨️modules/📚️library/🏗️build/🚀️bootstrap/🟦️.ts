import declaration from "./🌱️sources/🔣️.json" with {type:"json"};
import {bootstrapUiAxes} from "./🎚️ui-axes/🟦️.ts";
import {bootstrapFlowCorePackage} from "../../../../../💻️os/📦️packages/🟦️typescript/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🌱️bootstrap/🟦️.ts";
import{requireIssuedResourceControlInvocationV1}from"../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readFileSync,lstatSync,realpathSync,readdirSync} from "node:fs";
import {join,dirname,sep,resolve,relative} from "node:path";
import {createHash} from "node:crypto";
import {bootstrapKeyV1,lockedVersionV1,type LockGraphV1} from "../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/🟦️.ts";
import {currentHostV1,selectPackageManagerV1} from "../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📚️catalog/🟦️.ts";
import {resolveDependencyBindingsV1} from "../../⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🟦️.ts";
import {fileURLToPath} from "node:url";
import {machineRootOfV1,sameWorkspaceCheckoutV1} from "../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs";
import buildPolicy from "../🔣️policy.json" with {type:"json"};
import type {JavascriptDependencyStoreSelectionV1} from "../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts";
import {buildParserReceiptMatchesV1,readBuildParserInspectionV1,readInstalledBuildParserEntryPathV1,type BuildParserReceiptV1} from "./📦️parsers/🟦️.ts";
import parserSchema from "./📦️parsers/🧬️schema/🔣️.json" with {type:"json"};
import {checkScriptInvocation,type ScriptInvocation} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../⏱️profile/🟨️.mjs";

/** 🌱️ Publishes system-only source prerequisites before any graph or application import. */
export function publishBuildBootstrapSourcesV1(root:string):void {
  const publishers={bootstrapUiAxes,bootstrapFlowCorePackage};
  for(const source of declaration.sources){if(!Object.hasOwn(publishers,source.export))throw new Error("Declared captured bootstrap publisher required");publishers[source.export as keyof typeof publishers](root);}
}

/** 🔨️ Supplies the only dependency preparation operation before build inference can run. */
export type BuildEnvironmentInstallerV1=(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,recheck?:BuildEnvironmentRecheckV1)=>Promise<void>;

/** 🧷️ The dependency store a task run holds while it decides whether to install. */
export type BuildDependencyStoreV1=Parameters<Parameters<typeof import("../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts").withJavascriptDependencyStorageV1>[3]>[0];

/** 🔁️ Answers, under the exclusive hold the installer finally obtained, whether a peer installed in the meantime: receipt-based and O(changed), never a walk. */
export type BuildEnvironmentRecheckV1=(store:BuildDependencyStoreV1,control:ResourceLeaseControl)=>Promise<boolean>;

/** 🪝️ Runs the installer only when the environment is still unready once the exclusive hold is granted, so task runs queued behind one synchronization do not each repeat it. */
export async function installUnlessReadyV1(store:BuildDependencyStoreV1,control:ResourceLeaseControl,recheck:BuildEnvironmentRecheckV1|undefined,prepare:()=>Promise<void>):Promise<boolean>{
 if(recheck&&await recheck(store,control))return false;
 await prepare();return true;
}

/** 🤝️ Accepts the evidence a shared walk gathered once the exclusive writer proved it against the live tree; anything else sends the writer back to a fresh walk. */
export function adoptedCandidateV1(status:"published"|"present"|"deferred"|"stale"|"failed"):boolean{return status==="published"||status==="present";}

/** 🎛️ Reads the JavaScript install mode: the environment wins over the build policy; anything but `all` and `closure` is refused. */
export function javascriptInstallModeV1(environment:Readonly<Record<string,string|undefined>>):"all"|"closure"{const mode=environment.SEMIO_JS_INSTALL??buildPolicy.javascriptInstall??"all";if(mode!=="all"&&mode!=="closure")throw new Error(`Unknown JavaScript install mode: ${mode}`);return mode;}

/** 📦️ Names the parser package, the only dependency scope the graph inference needs, as a workspace-relative path derived from this module's own location. */
export const buildParserScopeV1=(root:string):string=>relative(root,fileURLToPath(new URL("./📦️parsers",import.meta.url))).split(sep).join("/");

/** 🏗️ Builds the dependency installer of one selection, with the same exclusive-hold recheck as the complete installer. */
export function javascriptInstallerV1(selection:JavascriptDependencyStoreSelectionV1):BuildEnvironmentInstallerV1{
 return async(root,original,phase,recheck)=>{
  const {prepareJavascriptDependencies}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),{withGrowableJavascriptDependencyStorageV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🌿️storage/🟦️.ts");
  checkResourceLeaseControl(phase);await withGrowableJavascriptDependencyStorageV1(root,original,phase,(store,control)=>installUnlessReadyV1(store,control,recheck,()=>prepareJavascriptDependencies("sync",root,store,control,selection)).then(()=>undefined));checkResourceLeaseControl(phase);
 };
}

/** 🧭️ Plans the first JavaScript install of one run: a Bazel run in closure mode needs only the parser package before the graph exists; every other run keeps the complete install. */
export type BuildEnvironmentPlanV1=Readonly<{closure:boolean;scope?:string;install?:BuildEnvironmentInstallerV1}>;

/** 🗺️ Chooses the bootstrap scope and installer for a tool and an install mode. */
export function buildEnvironmentPlanV1(root:string,tool:string,environment:Readonly<Record<string,string|undefined>>):BuildEnvironmentPlanV1{
 if(tool!=="bazel"||javascriptInstallModeV1(environment)!=="closure")return Object.freeze({closure:false});
 const scope=buildParserScopeV1(root);return Object.freeze({closure:true,scope,install:javascriptInstallerV1({kind:"scope",owner:scope})});
}

/** 🧮️ Maps project roots onto the deepest declared dependency scope that contains each of them; the workspace root and roots no member contains belong to the root scope `.`. */
export function javascriptScopeOwnersV1(scopes:readonly string[],roots:readonly string[]):string[]{
 const declared=[...new Set(scopes)].filter(scope=>scope!==".").sort((left,right)=>right.length-left.length||(left<right?-1:1)),owners=new Set<string>();
 for(const raw of roots){const path=raw.replaceAll("\\","/").replace(/^(?:\.\/)+/u,"").replace(/\/+$/u,"");owners.add(declared.find(scope=>path===scope||path.startsWith(scope+"/"))??".");}
 return [...owners].sort();
}

/** 🗂️ The declared dependency scopes of a checkout: the root `.` and every top-level folder whose `package.json` declares `semio.workspace` (the top-level owner recipe); never the member packages the root manifest lists in `workspaces`, which belong to a scope and are no scope. A cheap read of one folder listing and the manifests below it.
 * @see ./🧪️tests/🎯️closure/🟦️.ts */
export function javascriptDeclaredScopesV1(root:string):string[]{
 const scopes=["."];
 for(const entry of readdirSync(root,{withFileTypes:true})){
  if(!entry.isDirectory()||entry.name.startsWith(".")||entry.name==="node_modules")continue;
  try{const document=JSON.parse(readFileSync(join(root,entry.name,"package.json"),"utf8")) as {semio?:{workspace?:unknown}};if(document.semio?.workspace!==undefined)scopes.push(entry.name);}catch{}
 }
 return scopes.sort();
}

/** 🪜️ Installs, on demand and with the progress and cancellation of the dependency storage hold, the scopes a planned task closure needs after the graph exists, whatever the install mode: a worker that installed only the scopes of its stages gets any other scope the moment a command needs it, and a scope whose receipt is current costs one receipt check. */
export async function ensureBuildScopesV1(root:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,projectRoots:()=>readonly string[],environment:Readonly<Record<string,string|undefined>>):Promise<readonly string[]>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);checkResourceLeaseControl(phaseControl);
 const machineRoot=buildBootstrapRootV1(root,invocation);
 const owners=javascriptScopeOwnersV1(javascriptDeclaredScopesV1(root),[...projectRoots(),...buildPolicy.javascriptInstallRoots]);
 if(!owners.length)return owners;
 try{
  const {cacheAreaHomeV1}=await import("../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts"),{readJavascriptDependencySyncReceiptV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/💾️storage/🟦️.ts"),{syncRequestRowsV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️incremental/🟦️.ts"),receipt=readJavascriptDependencySyncReceiptV1(join(cacheAreaHomeV1(machineRoot,"dependencies").directory,"m"));
  if(receipt!==undefined&&syncRequestRowsV1(receipt,{kind:"scopes",owners})!=="incomplete")return owners;
 }catch{}
 const {prepareJavascriptDependencies}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),{withGrowableJavascriptDependencyStorageV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🌿️storage/🟦️.ts");
 await withGrowableJavascriptDependencyStorageV1(machineRoot,invocation,phaseControl,(store,control)=>prepareJavascriptDependencies("sync",machineRoot,store,control,{kind:"scopes",owners}));
 checkResourceLeaseControl(phaseControl);
 if(resolve(root)!==resolve(machineRoot))throw(await import("../📥️source/🔏️closure/🔁️dependencies/🟦️.ts")).dependencyReadmissionV1();
 return owners;
}


/** 📈️ Bounds visible parser counters while retaining every original cancellation checkpoint. */
function parserSourceProgressV1(control:ResourceLeaseControl,check:()=>void):(progress:Readonly<{operation:string;completedOperations:number}>)=>Promise<void>{
 const protocol=parserSchema.definitions.ProgressProtocol.const;let publishedAt:number|undefined;
 return async progress=>{
  if(progress.completedOperations%protocol.operationBatch!==0)return;
  check();const now=performance.now();
  if(publishedAt===undefined||now-publishedAt>=protocol.minimumIntervalMilliseconds){await control.publish({resource:"build:parser-source:"+progress.operation+":"+progress.completedOperations,mode:"shared",elapsedMs:0});publishedAt=performance.now();}
  await control.yieldContinuation();check();
 };
}

/** 🏁️ Installs the complete locked JavaScript dependencies under the exclusive hold, once a peer has not already done it. */
export const completeBuildEnvironmentInstallerV1:BuildEnvironmentInstallerV1=async(root,original,phase,recheck)=>{
  const {prepareJavascriptDependencies}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts");
  const {withGrowableJavascriptDependencyStorageV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🌿️storage/🟦️.ts");checkResourceLeaseControl(phase);await withGrowableJavascriptDependencyStorageV1(root,original,phase,(store,control)=>installUnlessReadyV1(store,control,recheck,()=>prepareJavascriptDependencies("sync",root,store,control,{kind:"all"})).then(()=>undefined),{ready:recheck});checkResourceLeaseControl(phase);
};

/** 🎟️ Puts the memory booking of the operation `dependencies` around an installer: it is asked for only here, when material must really be synchronised, and before the installer opens the dependency store, so an install that waits for memory holds nothing a build needs. Inside a command that already holds a booking it runs under that one and never waits for it.
 * @see ../🌡️host-capacity/🟦️.ts `buildCapacityDeferredV1` */
export const bookedBuildEnvironmentInstallerV1=(install:BuildEnvironmentInstallerV1,ports:Partial<Parameters<typeof import("../🌡️host-capacity/🟦️.ts").withBuildCapacityV1>[3]>={},environment:NodeJS.ProcessEnv=process.env):BuildEnvironmentInstallerV1=>async(root,original,phase,recheck)=>{
  const {withBuildCapacityV1,requireRanHereV1}=await import("../🌡️host-capacity/🟦️.ts");
  requireRanHereV1(await withBuildCapacityV1(["dependencies","ensure"],environment,()=>install(root,original,phase,recheck),{control:phase,admitDeferred:true,cwd:root,repositoryRoot:root,...ports}));
};

/** 🎟️ The installer of `dependencies ensure`: the whole locked installation under its memory booking. */
export const capacityBuildEnvironmentInstallerV1:BuildEnvironmentInstallerV1=bookedBuildEnvironmentInstallerV1(completeBuildEnvironmentInstallerV1);

/** 🪞️ The checkout whose machine state (dependency store, receipts, `node_modules` bindings) the parser bootstrap binds: the original live checkout, which a snapshot lane process reaches as `originalRoot` of its capabilities. The sources are the snapshot's by value, the state is never the snapshot's; a `requested` root that is neither the issued workspace nor its original is refused.
 * @see ../📸️snapshot/🪞️lane-root/🟦️.ts */
export function buildBootstrapRootV1(requested:string,invocation:ScriptInvocation):string{
  const issued=invocation.capabilities as {workspaceRoot?:unknown;originalRoot?:unknown};
  if(typeof issued.workspaceRoot!=="string"||issued.originalRoot!==undefined&&typeof issued.originalRoot!=="string"||!sameWorkspaceCheckoutV1({workspaceRoot:issued.workspaceRoot,...issued.originalRoot===undefined?{}:{originalRoot:issued.originalRoot}},requested))throw new Error("Original build bootstrap repository required");
  return machineRootOfV1({workspaceRoot:issued.workspaceRoot,...issued.originalRoot===undefined?{}:{originalRoot:issued.originalRoot}});
}

import {BuildBootstrapSourceChangedErrorV1,withBuildBootstrapSourceRetriesV1} from "./🔁️source-change/🟦️.ts";
export {BuildBootstrapSourceChangedErrorV1} from "./🔁️source-change/🟦️.ts";

/** 🥾️ Acquires locked parser dependencies with bounded, contained source-change retries. */
export async function ensureBuildEnvironmentV1(requested:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,install:BuildEnvironmentInstallerV1=completeBuildEnvironmentInstallerV1,publish:(root:string)=>void=publishBuildBootstrapSourcesV1,requestedScope?:string,restarts?:number):Promise<boolean>{
 requireIssuedResourceControlInvocationV1(phaseControl,invocation);
 return withBuildBootstrapSourceRetriesV1(phaseControl,restarts??dependencyInstallSchema.$defs.SourceOwnerBootstrapProtocol.const.sourceChangeRestarts,control=>ensureBuildEnvironmentAttemptV1(requested,invocation,control,install,publish,requestedScope));
}

async function ensureBuildEnvironmentAttemptV1(requested:string,invocation:ScriptInvocation,phaseControl:ResourceLeaseControl,install:BuildEnvironmentInstallerV1,publish:(root:string)=>void,requestedScope?:string):Promise<boolean>{
  requireIssuedResourceControlInvocationV1(phaseControl,invocation);const check=()=>{checkScriptInvocation(invocation);checkResourceLeaseControl(phaseControl);};check();
  const root=buildBootstrapRootV1(requested,invocation);publish(root);check();
  const bootstrap=dependencyInstallSchema.$defs.SourceOwnerBootstrapProtocol.const,scope=requestedScope??bootstrap.scope,base=scope==="."?root:join(root,...scope.split("/")),workspace=root;
  const {withJavascriptDependencyStorageV1,withJavascriptDependencyReceiptStorageV1,readJavascriptDependencySourceOwnerScopeReadV1,readJavascriptDependencySourceOwnerReadyV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts"),{requireJavascriptDependencyStorageV1,javascriptDependencyReadContextV1}=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/📥️read-context/🟦️.ts");
  const {requireNativeStoragePathV1}=await import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts");
  const bounded=(path:string,maximum:number,installed=false)=>withArtifactReadFileSyncV1(path,check,file=>{const before=file.stat();if((installed?before.nlink<1n:before.nlink!==1n)||before.size>BigInt(maximum))throw new Error("Bounded regular bootstrap input required");const bytes=Buffer.alloc(Number(before.size));let offset=0;while(offset<bytes.length){check();const count=file.read(bytes,offset,Math.min(65536,bytes.length-offset),offset);if(!count)throw new Error("Bootstrap input truncated");offset+=count;}const after=file.stat(),current=lstatSync(path,{bigint:true});check();if(file.read(Buffer.alloc(1),0,1,offset)||["dev","ino","mode","nlink","size","mtimeNs","ctimeNs"].some(key=>before[key as keyof typeof before]!==after[key as keyof typeof after]||before[key as keyof typeof before]!==current[key as keyof typeof current]))throw new Error("Bootstrap input changed during read");return bytes;});
  const manifestBytes=bounded(join(base,"package.json"),8388608),manifest=JSON.parse(manifestBytes.toString()),packageManager=selectPackageManagerV1("javascript"),packageHost=currentHostV1(),lock=bounded(join(root,packageManager.primaryLockName()),8388608),key=bootstrapKeyV1(packageManager,{manifest,host:packageHost,lock}),lockGraph=(()=>{let graph:LockGraphV1|undefined;return()=>graph??=packageManager.parseLock(lock);})();
  const {withRepositoryCacheStoreV1}=await import("../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),storage=(publishReceipt:boolean,body:Parameters<typeof withJavascriptDependencyStorageV1>[3])=>publishReceipt?withJavascriptDependencyReceiptStorageV1(workspace,invocation,phaseControl,body):withRepositoryCacheStoreV1(workspace,"dependencies",invocation,phaseControl,body);
  let candidate:{walk:unknown;startedAt:number}|undefined;
  const inspectIn=(publishReceipt:boolean,cheap:boolean):Parameters<typeof withJavascriptDependencyStorageV1>[3]=>async(store,actualControl)=>{
    const check=()=>{checkScriptInvocation(invocation);checkResourceLeaseControl(phaseControl);checkResourceLeaseControl(actualControl);};check();
    await requireJavascriptDependencyStorageV1(workspace,store);const context=await javascriptDependencyReadContextV1(workspace,store),{withCurrentBunWorkspaceOwnershipV1}=await import("../../🗂️workspaces/🟦️bun/🟦️.ts"),currentOwner=()=>withCurrentBunWorkspaceOwnershipV1(workspace,{kind:"all"},{signal:actualControl.signal,advance:parserSourceProgressV1(actualControl,check)},async custody=>{const read=await readJavascriptDependencySourceOwnerScopeReadV1(workspace,context,actualControl,{version:1,scopes:custody.scopes},scope);return Object.freeze({...read,observed:custody.observed});}),generation=await import("../../⚡️caching/🚀️bootstrap/📦️dependencies/🧾️generation/💾️storage/🟦️.ts"),walkStartedAt=Date.now(),journal=publishReceipt||cheap?undefined:dependencyVouchV1(workspace,scope,actualControl.signal),fast=await profilePhaseV1("dependencies.verify",()=>generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope,undefined,journal?{vouch:journal.open}:{}));if(journal)profileMarkV1("dependencies.vouch",await journal.describe());if(fast.status==="mismatch"&&!cheap&&!publishReceipt)generation.reportJavascriptDependencyGenerationMismatchV1(bootstrap.scope,fast);if(cheap&&fast.status!=="match")return "material-required";let walk:Awaited<ReturnType<typeof currentOwner>>|undefined,owner:Pick<Awaited<ReturnType<typeof currentOwner>>,"receipts"|"sha256">,cached=publishReceipt&&candidate?{walk:candidate.walk as Awaited<ReturnType<typeof currentOwner>>,startedAt:candidate.startedAt}:undefined;if(publishReceipt)candidate=undefined;try{owner=fast.status==="match"?fast:cached?(walk=cached.walk):(walk=await currentOwner());}catch(error){if(publishReceipt)throw error;return "material-required";}
    const walkOriginAt=generation.generationWalkOriginV1(cached?.startedAt,walkStartedAt);
    const confirmWalk=()=>generation.confirmGenerationWalkV1({replay:()=>generation.replayJavascriptDependencyGenerationWalkV1(workspace,context,actualControl,check,walk!,walkOriginAt),walk:()=>currentOwner()});
    const witness=():BuildParserReceiptV1=>{
      if(!lstatSync(join(base,"node_modules")).isSymbolicLink())throw new Error("Original parser dependency binding required");
      const target=requireNativeStoragePathV1(store.root,realpathSync(join(base,"node_modules"))),stage=dirname(target),bindingPath=requireNativeStoragePathV1(store.root,join(stage,"bindings.json")),bindingBytes=bounded(bindingPath,1048576),binding=readJavascriptDependencySourceOwnerReadyV1(JSON.parse(bindingBytes.toString())).value;
      if(binding.scope!==scope||binding.generation!==owner.receipts.find(row=>row.scope===scope)?.generation||target!==join(store.root,packageManager.generationDirectory(),binding.generation.slice(0,20),"node_modules")||!resolveDependencyBindingsV1(binding.bindings,workspace,store.root).some(row=>row.sourceDirectory===join(base,"node_modules")&&row.targetDirectory===target))throw new Error("Original parser generation receipt required");
      const parsers=parserSchema.definitions.InstalledParserEntries.const.map(({name})=>{
        check();const directory=requireNativeStoragePathV1(store.root,realpathSync(join(target,...name.split("/"))));if(!directory.startsWith(stage+sep))throw new Error("Original installed parser package required");
        const installed=JSON.parse(bounded(join(directory,"package.json"),1048576,true).toString()),entry=requireNativeStoragePathV1(store.root,readInstalledBuildParserEntryPathV1(directory,name,installed));check();if(!entry.startsWith(directory+sep))throw new Error("Original installed parser package required");
        const locked=lockedVersionV1(lockGraph(),name);
        if(typeof installed.version!=="string"||!locked||installed.version!==locked)throw new Error("Exact locked parser version required");
        const hash=createHash("sha256");let files=0,bytes=0,entries=0;const walk=(parent:string)=>{const state=lstatSync(parent);if(!state.isDirectory()||state.isSymbolicLink())throw new Error("Physical installed parser directory required");for(const item of readdirSync(parent).sort()){check();if(++entries>2048)throw new Error("Bounded installed parser entries required");const path=requireNativeStoragePathV1(store.root,join(parent,item)),state=lstatSync(path);if(state.isDirectory()&&!state.isSymbolicLink())walk(path);else{if(!state.isFile()||state.isSymbolicLink()||++files>1024||bytes+state.size>33554432)throw new Error("Bounded installed parser package required");const content=bounded(path,33554432-bytes,true);bytes+=content.length;hash.update(JSON.stringify([relative(directory,path).split(sep).join("/"),content.length])).update(content);}}};walk(directory);
        return {name,version:installed.version,digest:hash.digest("hex"),files,bytes};
      });return {version:1,key,generation:binding.generation,bindingDigest:createHash("sha256").update(bindingBytes).digest("hex"),parsers};
    };
    let current:BuildParserReceiptV1;try{current=profilePhaseV1("dependencies.witness",witness);}catch(error){if(publishReceipt)throw error;return "material-required";}
    if(!bounded(join(base,"package.json"),8388608).equals(manifestBytes)||!bounded(join(root,packageManager.primaryLockName()),8388608).equals(lock))throw new BuildBootstrapSourceChangedErrorV1();
    if(publishReceipt&&cached&&walk){const sealed=await generation.publishJavascriptDependencyGenerationReceiptV1(workspace,store,actualControl,check,walk,cached.startedAt);if(!adoptedCandidateV1(sealed)){cached=undefined;const again=await confirmWalk();if(again.via==="walk"){walk=again.walk;owner=walk;current=witness();}}}
    if(!publishReceipt&&walk)candidate={walk,startedAt:walkStartedAt};await store.recheck();check();const confirmed=walk&&!cached?await confirmWalk():await profilePhaseV1("dependencies.recheck",()=>generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope,undefined,{recheck:true,...(journal?{vouch:journal.open}:{})}));if(("sha256" in confirmed?confirmed.sha256:undefined)!==owner.sha256)throw new Error("Current parser Source-owner custody changed");if(journal&&fast.status==="match")await journal.seal();const path=requireNativeStoragePathV1(store.root,join(store.root,bootstrap.directory,createHash("sha256").update(JSON.stringify([key,current.generation,current.bindingDigest])).digest("hex")+".json"));
    if(!publishReceipt&&walk&&lstatSync(path,{throwIfNoEntry:false})&&buildParserReceiptMatchesV1(JSON.parse(bounded(path,bootstrap.maximumReceiptBytes).toString()),current))await generation.publishGenerationBestEffortV1({attempt:()=>generation.publishJavascriptDependencyGenerationReceiptSharedV1(workspace,store,actualControl,check,walk!,walkStartedAt),aborted:()=>actualControl.signal.aborted,report:generation.reportJavascriptDependencyGenerationPublishV1(walk.evidence.scope)});
    if(!publishReceipt){if(!lstatSync(path,{throwIfNoEntry:false}))return "receipt-required";return buildParserReceiptMatchesV1(JSON.parse(bounded(path,bootstrap.maximumReceiptBytes).toString()),current)?"ready":"receipt-required";}
    if(!buildParserReceiptMatchesV1(current,current))throw new Error("Closed parser material receipt required");const text=JSON.stringify(current),name=path.slice(path.lastIndexOf(sep)+1);await withArtifactRelativeDirectoryV1(store.root,check,async base=>{if(await base.entry(bootstrap.directory)===null){await base.withNewDirectory(bootstrap.directory,async child=>{await child.sync();});await base.sync();}await base.withDirectory(bootstrap.directory,async directory=>{const existing=await directory.entry(name);if(existing){if(existing.kind!=="file"||!buildParserReceiptMatchesV1(JSON.parse(bounded(path,bootstrap.maximumReceiptBytes).toString()),current))throw new Error("Existing immutable parser receipt changed");return;}const bytes=Buffer.from(text);await directory.withNewFile(name,async file=>{let offset=0;while(offset<bytes.length){check();offset+=file.write(bytes,offset,Math.min(65536,bytes.length-offset),offset);await actualControl.yieldContinuation();check();}file.sync();});await directory.sync();if(bounded(path,bootstrap.maximumReceiptBytes).toString()!==text)throw new Error("Exact durable parser receipt changed");});});check();const settled=walk&&!cached?await confirmWalk():await generation.verifyJavascriptDependencyGenerationReceiptV1(workspace,context,actualControl,scope);if(("sha256" in settled?settled.sha256:undefined)!==owner.sha256)throw new Error("Parser Source-owner changed after receipt");if(walk&&!cached)await generation.publishJavascriptDependencyGenerationReceiptV1(workspace,store,actualControl,check,walk,walkOriginAt);return "ready";
  };
  const inspect=async(publishReceipt:boolean)=>storage(publishReceipt,inspectIn(publishReceipt,false)),recheck:BuildEnvironmentRecheckV1=async(store,control)=>await inspectIn(false,true)(store,control)!=="material-required";
  const inspection=readBuildParserInspectionV1(await inspect(false));if(inspection==="ready"){check();return false;}check();
  if(inspection==="material-required"){await invocation.control.publish({owner:invocation.policy.owner,command:"build:dependencies","stage":"running"});check();await install(root,invocation,phaseControl,recheck);check();}
  if(readBuildParserInspectionV1(await inspect(true))!=="ready")throw new Error("Exact published parser bootstrap receipt required");check();return inspection==="material-required";

}

import{withArtifactReadFileSyncV1,withArtifactRelativeDirectoryV1}from"../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️descriptor/🟦️.ts";

/** 🪪️ The vouch of one `ensureBuildEnvironmentV1` look at the dependency receipt: `open` hands the same vouch to the complete pass and to the recheck of one receipt, `describe` names how it was obtained for the profile, `seal` stores the journal position once both passes held. A journal that cannot vouch (switched off, no service, gap, overflow, restart) leaves both passes complete walks. */
export function dependencyVouchV1(workspace:string,scope:string,signal:AbortSignal):Readonly<{open:(key:string)=>Promise<import("../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🪪️vouch/🟦️.ts").VouchV1|undefined>;describe:()=>Promise<string>;seal:()=>Promise<void>}>{
 const opened=new Map<string,Promise<import("../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🪪️vouch/🟦️.ts").VouchV1|undefined>>();let last:Promise<import("../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🪪️vouch/🟦️.ts").VouchV1|undefined>|undefined;
 return Object.freeze({
  open:(key:string)=>{let vouch=opened.get(key);if(!vouch){vouch=import("../🏡️resident/📜️journal/🪪️vouch/🟦️.ts").then(module=>module.openJournalVouchV1(workspace,"dependencies:"+scope,key,process.env,signal)).catch(()=>{signal.throwIfAborted();return undefined;});opened.set(key,vouch);}last=vouch;return vouch;},
  describe:async()=>{const vouch=await last;return vouch===undefined?"off":vouch.mode+(vouch.refusal===undefined?"":":"+vouch.refusal);},
  seal:async()=>{try{await(await last)?.seal();}catch{}},
 });
}

import {javascriptInstallSchemaV1 as dependencyInstallSchema} from "../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧱️schemas/🟦️.ts";
