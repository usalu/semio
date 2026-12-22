import {isAbsolute,join,relative,resolve,sep} from "node:path";
import {createHash,randomBytes} from "node:crypto";
import {createReadStream} from "node:fs";
import {lstat,readdir,realpath} from "node:fs/promises";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1,requireIssuedResourceControlRefinementV1,scriptInvocationEnvironment,withIssuedResourceControlV1,withRequestedIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {withOwnedCommandChannelV1,withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,readOwnedCommandChannelTerminalV1,readOwnedCommandChannelDiagnosticsV1,writeOwnedCommandOutputV1,writeOwnedCommandChannelV1,streamOwnedCommandChannelV1,type OwnedCommandChannelSinksV1,type OwnedCommandChannelV1,type OwnedCommandOutputSinkV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import type {RunSourceV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import {captureCheckoutSnapshotV1,checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1,holdCheckoutSnapshotV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1,withExistingCheckoutSnapshotV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../🏗️build/📥️caller/🟦️.ts";
import {rootDevPlaygroundRequestV1,rootDevPlaygroundPreparedChildV1} from "../🌱️birth/📨️playground-request/🟦️.ts";
import {rootDevHubRequestV1} from "../🌱️birth/🌐️hub-request/🟦️.ts";
import {sourceCutResumeArgumentsV1} from "../🌱️birth/📸️cut-flag/🟦️.ts";
import {registerRestartResumptionV1} from "../../../🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import wireSchema from "./🧬️schema/📨️child.json" with {type:"json"};
import overlaySchema from "./🪟️overlay/🧬️schema/🔣️.json" with {type:"json"};
import preparationOverlaySchema from "./🧬️schema/🪟️preparation.json" with {type:"json"};
import {playgroundSourceEntriesV1,retainedPlaygroundClosureCoveredV1} from "./🔤️entries/🟦️.ts";
import {isJavascriptDependencyStageLinkV1} from "./🔗️dependency-stage/🟦️.ts";
import {repositoryCachePartitionRootDataV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import {isGeneratedDirectoryName} from "../../../⚡️caching/🟦️.ts";
import {preparationCutRetryErrorV1,type PreparationCutRetryV1} from "./🔁️retry/🟦️.ts";
import {sameWorkspaceCheckoutV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟨️.mjs";
import { refuseDevV1,sayDevV1 } from "../📖️texts/🟦️.ts";
import {withBrowserSuccessorAckV1} from "./🤝️successor/🟦️.ts";
import type {RetainedBrowserSourceV1} from "../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts";
import type {RetainedBrowserHostLaunchV1} from "../🎮️playground/🤝️successor/🏁️host/🟦️.ts";
import {bindRetainedPlaygroundPreparationOverlayPortV1} from "../../../🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🟦️.ts";

export type PlaygroundSourceCutV1=Readonly<{version:1;sourceRoot:string;sourceDigest:string}>;
const cuts=new WeakMap<object,Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;workspace:string;argv:readonly string[];retained:boolean}>>();
const receivedCuts=new WeakMap<object,Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl}>>();
const receivedRoots=new WeakMap<object,string>();
const receivedDemands=new WeakMap<object,Readonly<{name:string;endpoint:string;secret:string}>>();
type ReceivedSuccessorV1=Readonly<{identity:Readonly<{pid:number;sourceDigest:string;owner:string;port:number}>;offer:Readonly<{endpoint:string;secret:string}>}>;
const receivedSuccessors=new WeakMap<object,ReceivedSuccessorV1>();
/** 🪪️ Admits a private successor only for this exact child and held source. */
export function admitReceivedPlaygroundSuccessorV1(value:unknown,cut:PlaygroundSourceCutV1,pid:number):ReceivedSuccessorV1{
 if(validateJsonSchemaSubset(wireSchema.definitions.Successor,value).length)throw refuseDevV1("invalid","cut.closed-successor-frame-required");
 const successor=value as ReceivedSuccessorV1;
 if(successor.identity.pid!==pid||successor.identity.sourceDigest!==cut.sourceDigest)throw refuseDevV1("invalid","cut.exact-successor-child-and-cut-required");
 return Object.freeze({identity:Object.freeze({...successor.identity}),offer:Object.freeze({...successor.offer})});
}

const retainedSelections=new WeakMap<object,string>();
const overlays=new WeakMap<object,Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;cut:PlaygroundSourceCutV1;dev:bigint;ino:bigint}>>();

/** 🛂️ Requires the actual cut held by this exact live Original. */
export function requireOwnedPlaygroundSourceCutV1(invocation:ScriptInvocation,value:unknown):PlaygroundSourceCutV1{
 if(!value||typeof value!=="object")throw refuseDevV1("invalid","cut.actual-held-playground-source-cut-required");
 const owner=cuts.get(value);
 if(!owner||owner.invocation!==invocation)throw refuseDevV1("invalid","cut.actual-held-playground-source-cut-required");
 checkResourceLeaseControl(owner.control);
 return value as PlaygroundSourceCutV1;
}

/** 🔐️ Requires the held cut under an issued refinement of its owning phase. */
export function requireOwnedPlaygroundSourceCutControlV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):PlaygroundSourceCutV1{
 const cut=requireOwnedPlaygroundSourceCutV1(invocation,value);
 requireIssuedResourceControlDescendantV1(cuts.get(cut)!.control,control);
 return cut;
}

/** 🎮️ Reads the exact browser selection of an actual held cut. */
export function requireOwnedPlaygroundSourceCutRequestV1(invocation:ScriptInvocation,value:unknown){
 const cut=requireOwnedPlaygroundSourceCutV1(invocation,value);
 const request=rootDevPlaygroundRequestV1(cuts.get(cut)!.argv);
 if(!request?.sourceCut)throw refuseDevV1("invalid","cut.exact-held-playground-request-required");
 return request;
}

/** 📌️ Identifies a cut explicitly selected by digest in its owning Original. */
export function isRetainedPlaygroundSourceCutV1(invocation:ScriptInvocation,value:unknown):boolean{
 requireOwnedPlaygroundSourceCutV1(invocation,value);return cuts.get(value as object)!.retained;
}

/** 🔒️ Selects scoped lock settlement for the two fresh XLSX playground requests. */
export function xlsxSnapshotLockModeV1(request:ReturnType<typeof rootDevPlaygroundRequestV1>):"standalone"|"integrated"|undefined{
 if(!request?.sourceCut||request.sourceCutDigest||request.renderer!=="react"||request.profile!=="prototype")return undefined;
 if(request.variant==="stdio-xlsx"&&!request.sourceCutComponent)return "standalone";
 if(request.variant==="s"&&request.sourceCutComponent==="xlsx")return "integrated";
}

async function captureOwnedPlaygroundSourceCutV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[],control:ResourceLeaseControl,digest?:string,selected?:ReadonlySet<string>,borrow:boolean=false,prepared?:readonly Readonly<{path:string;sha256:string}>[]):Promise<PlaygroundSourceCutV1>{
 checkResourceLeaseControl(control);
 const excluded=new Set(checkoutSnapshotProtocolV1().excludeRootEntries),rootEntries=async()=>playgroundSourceEntriesV1(await readdir(workspace),excluded);
 const entries=borrow?[]:await rootEntries();checkResourceLeaseControl(control);
 if(!checkoutSnapshotProtocolV1().generatedOutputLinkDirectories.every(isGeneratedDirectoryName))throw refuseDevV1("invalid","cut.generated-output-link-policy-required");
 const dependencyRoot=repositoryCachePartitionRootDataV1(workspace,"dependencies");
 const request=rootDevPlaygroundRequestV1(argv);
 const mode=xlsxSnapshotLockModeV1(request);
 const settle=digest===undefined&&mode&&selected?(await import("./🔒️xlsx-lock-scope.ts")).xlsxSnapshotLockSettlerV1(workspace,selected,request?.publishedEmitter!==undefined,mode==="integrated",reason=>sayDevV1("cut.xlsx-lock-fallback",{reason})):undefined;
 const protectedSettle=prepared?await (async()=>{const {settleSnapshotCargoLocksV1}=await import("../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts"),{protectPreparedCargoLocksV1}=await import("./🔒️prepared-locks.ts");return protectPreparedCargoLocksV1(prepared,settle??settleSnapshotCargoLocksV1,workspace);})():settle;
 const snapshot=digest===undefined?await captureCheckoutSnapshotV1({workspace,entries,churn:"tolerant",...protectedSettle?{settle:protectedSettle}:{},omitGeneratedOutputs:true,omitGeneratedDependencyBindingLink:path=>isJavascriptDependencyStageLinkV1(workspace,dependencyRoot,path),signal:control.signal,onProgress:()=>{checkResourceLeaseControl(control);}}):await (async()=>{const id=checkoutSnapshotIdV1(digest),root=join(checkoutSnapshotBaseV1(workspace),id);await holdCheckoutSnapshotV1(workspace,id);const proof=await requireCheckoutSnapshotRootV1(root,workspace);if(proof.digest!==digest)throw refuseDevV1("failed","cut.retained-playground-source-digest-changed");const protocol=checkoutSnapshotProtocolV1(),heldEntries=playgroundSourceEntriesV1(await readdir(root),excluded,new Set([protocol.receiptName,protocol.rowsName]));if(!borrow&&JSON.stringify(entries)!==JSON.stringify(heldEntries))throw refuseDevV1("invalid","cut.retained-playground-source-root-entries-differ");const verified=await verifyCheckoutSnapshotV1(root,{signal:control.signal,strictLinks:true,onProgress:()=>{checkResourceLeaseControl(control);}});if(!verified.ok||verified.digest!==digest)throw refuseDevV1("failed","cut.retained-playground-source-verification-failed");return{root,digest};})();
 if(!borrow&&JSON.stringify(entries)!==JSON.stringify(await rootEntries()))throw refuseDevV1("failed","cut.playground-source-root-entries-changed-during-capture");
 checkResourceLeaseControl(control);
 const proof=await requireCheckoutSnapshotRootV1(snapshot.root,workspace);
 if(proof.digest!==snapshot.digest)throw refuseDevV1("failed","cut.captured-playground-source-digest-changed");
 const cut=Object.freeze({version:1 as const,sourceRoot:snapshot.root,sourceDigest:proof.digest});
 registerRestartResumptionV1("playground-source-cut",argv=>sourceCutResumeArgumentsV1(argv,cut.sourceDigest),pid=>holdCheckoutSnapshotV1(workspace,checkoutSnapshotIdV1(cut.sourceDigest),process.env,pid));
 if(validateJsonSchemaSubset(schema,cut).length)throw refuseDevV1("invalid","cut.closed-playground-source-cut-required");
 cuts.set(cut,{invocation,control,workspace:resolve(workspace),argv:Object.freeze([...argv]),retained:digest!==undefined});return cut;
}

function requirePlaygroundCutRequestV1(workspace:string,invocation:ScriptInvocation,argv:readonly string[]):void{
 const request=rootDevPlaygroundRequestV1(argv);
 if(!request?.sourceCut)throw refuseDevV1("invalid","cut.exact-react-playground-source-cut-request-required");
 const original=readOwnedBuildInvocationV1(workspace,invocation,argv);
 if(original.buildMode!==request.profile||!sameWorkspaceCheckoutV1(original,workspace))throw refuseDevV1("invalid","cut.original-playground-source-and-profile-required");
}

/** 📸️ Retains one observed checkout cut inside the exact issued React s request. */
export async function withOwnedPlaygroundSourceCutV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requirePlaygroundCutRequestV1(workspace,invocation,argv);
 if(rootDevPlaygroundRequestV1(argv)?.sourceCutDigest)throw refuseDevV1("failed","cut.retained-playground-cut-requires-a-held-preparation");
 return withIssuedResourceControlV1(invocation,"dev:playground:source-cut",0,async control=>{
  const cut=await captureOwnedPlaygroundSourceCutV1(workspace,invocation,argv,control);
  try{
   const result=await body(cut,control);
   checkResourceLeaseControl(control);
   return result;
  }finally{cuts.delete(cut);}
 });
}

type HeldPreparationV1=import("../../../🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts").HeldCargoPreparationV1;
type PreparationBatchV1=import("../../../🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts").CargoPreparationBatchV1;
type CapturePreparedCutV1=(held:readonly HeldPreparationV1[],batch:PreparationBatchV1,control:ResourceLeaseControl,selected?:ReadonlySet<string>)=>Promise<PlaygroundSourceCutV1>;

/** 🔏️ Captures one cut only inside its genuine held preparation batch and retains it through work. */
export async function withOwnedPlaygroundPreparedCutV1<P,T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],prepare:(control:ResourceLeaseControl,capture:CapturePreparedCutV1)=>Promise<P|PreparationCutRetryV1>,body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,proof:P)=>Promise<T>):Promise<T>{
 requirePlaygroundCutRequestV1(workspace,invocation,argv);
 const outcome=await withIssuedResourceControlV1(invocation,"dev:playground:source-cut",0,async control=>{
  let cut:PlaygroundSourceCutV1|undefined,capturing=false;
  const capture:CapturePreparedCutV1=async(held,batch,batchControl,selected)=>{
   if(cut||capturing)throw refuseDevV1("invalid","cut.one-prepared-source-cut-required");capturing=true;
   try{
   requireIssuedResourceControlRefinementV1(control,batchControl);
   const {requirePendingCargoPreparationBatchV1,requireHeldCargoPreparationV1}=await import("../../../🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts");
   requirePendingCargoPreparationBatchV1(batch,held,batchControl);
   if(held.some(item=>resolve(requireHeldCargoPreparationV1(item,batchControl).root)!==resolve(workspace)))throw refuseDevV1("invalid","cut.prepared-cut-batch-workspace-mismatch");
   const prepared=held.map(item=>{const row=requireHeldCargoPreparationV1(item,batchControl),path=relative(workspace,row.lock.path);if(isAbsolute(path)||path===".."||path.startsWith(".."+sep)||!row.lock.sha256)throw Error("Actual held Cargo lock required");return {path:path.split(sep).join("/"),sha256:row.lock.sha256};});
   cut=await captureOwnedPlaygroundSourceCutV1(workspace,invocation,argv,control,rootDevPlaygroundRequestV1(argv)?.sourceCutDigest,selected,false,prepared);
   requirePendingCargoPreparationBatchV1(batch,held,batchControl);return cut;
   }catch(error){capturing=false;throw error;}
  };
  try{const proof=await prepare(control,capture);const retry=preparationCutRetryErrorV1(proof);if(retry)return {retry} as const;if(!cut)throw refuseDevV1("invalid","cut.prepared-source-cut-was-not-captured");requireOwnedPlaygroundSourceCutV1(invocation,cut);const result=await body(cut,control,proof as P);checkResourceLeaseControl(control);return {result} as const;}finally{if(cut)cuts.delete(cut);}
 });
 if("retry" in outcome)throw outcome.retry;return outcome.result;
}

export type PlaygroundSourceOverlayV1=Readonly<{version:1;root:string;sourceDigest:string}>;

/** 🛂️ Requires the actual overlay retained by this exact live Original. */
export function requireOwnedPlaygroundSourceOverlayV1(invocation:ScriptInvocation,value:unknown):PlaygroundSourceOverlayV1{
 if(!value||typeof value!=="object")throw refuseDevV1("invalid","cut.actual-held-playground-source-overlay-required");
 const owner=overlays.get(value);
 if(!owner||owner.invocation!==invocation)throw refuseDevV1("invalid","cut.actual-held-playground-source-overlay-required");
 checkResourceLeaseControl(owner.control);return value as PlaygroundSourceOverlayV1;
}

export type RetainedPlaygroundPreparationOverlayV1=Readonly<{version:1;workspace:string;sourceRoot:string;sourceDigest:string;overlayRoot:string}>;
/** 🔏️ Requires the exact live issued cut and overlay under the original preparation control. */
export function requireRetainedPlaygroundPreparationOverlayV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl):RetainedPlaygroundPreparationOverlayV1{
 requireOwnedPlaygroundSourceCutControlV1(invocation,cut,control);requireOwnedPlaygroundSourceOverlayV1(invocation,overlay);
 const owner=overlays.get(overlay);if(!owner||owner.invocation!==invocation||owner.cut!==cut||!isRetainedPlaygroundSourceCutV1(invocation,cut)||overlay.sourceDigest!==cut.sourceDigest)throw refuseDevV1("invalid","cut.exact-retained-playground-preparation-overlay-required");
 requireIssuedResourceControlRefinementV1(owner.control,control);const workspace=cuts.get(cut)!.workspace;
 const result=Object.freeze({version:1 as const,workspace,sourceRoot:cut.sourceRoot,sourceDigest:cut.sourceDigest,overlayRoot:overlay.root});if(validateJsonSchemaSubset(preparationOverlaySchema,result).length)throw refuseDevV1("invalid","cut.closed-retained-preparation-overlay-facts-required");return result;
}

type RetainedCargoSelectionV1=readonly Readonly<{manifest:string;packages:readonly string[]}>[];
const retainedSelectionKeyV1=(selections:RetainedCargoSelectionV1):string=>JSON.stringify(selections.map(row=>[row.manifest,[...row.packages].sort()]));
/** 📌️ Captures the exact planned Cargo selection under the live overlay owner. */
export function bindRetainedPlaygroundPreparationSelectionV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,selections:RetainedCargoSelectionV1):void{
 requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const key=retainedSelectionKeyV1(selections),previous=retainedSelections.get(overlay);if(previous!==undefined&&previous!==key)throw Error("Retained playground preparation selection already bound");retainedSelections.set(overlay,key);
}
/** 🔏️ Requires the exact Cargo selection captured by the retained overlay owner. */
export function requireRetainedPlaygroundPreparationSelectionV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,selections:RetainedCargoSelectionV1):void{
 requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);const key=retainedSelections.get(overlay);if(key===undefined||key!==retainedSelectionKeyV1(selections))throw Error("Exact retained playground preparation selection required");
}

/** 🪪️ Rechecks physical cut and overlay identity while their issued custody remains live. */
export async function recheckRetainedPlaygroundPreparationOverlayV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl):Promise<RetainedPlaygroundPreparationOverlayV1>{
 const facts=requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control),owner=overlays.get(overlay)!,identity=await lstat(overlay.root,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink()||identity.dev!==owner.dev||identity.ino!==owner.ino)throw refuseDevV1("failed","cut.retained-preparation-overlay-inode-changed");
 const snapshot=await requireCheckoutSnapshotRootV1(cut.sourceRoot,facts.workspace);if(snapshot.digest!==cut.sourceDigest)throw refuseDevV1("failed","cut.retained-preparation-snapshot-changed");requireRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,control);return facts;
}

/** 🪞️ Retains a private source copy and its bound dependencies through the consumer. */
export async function preflightOwnedPlaygroundSourceOverlayV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,phase:ResourceLeaseControl):Promise<void>{
 requireOwnedPlaygroundSourceCutV1(invocation,cut);const owner=cuts.get(cut)!;
 requireIssuedResourceControlRefinementV1(owner.control,phase);
 const {shortLandOverlayProjectedRootV1}=await import("./🪟️overlay/📏️short/🟦️.ts");
 const {inspectPlaygroundOverlayRowsV1}=await import("./🪟️overlay/📏️preflight/🟦️.ts");
 await inspectPlaygroundOverlayRowsV1(owner.workspace,cut.sourceRoot,cut.sourceDigest,shortLandOverlayProjectedRootV1(owner.workspace),phase);
 requireOwnedPlaygroundSourceCutV1(invocation,cut);
}

/** 🪞️ Retains a private source copy and its bound dependencies through the consumer. */
export async function withOwnedPlaygroundSourceOverlayV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,phase:ResourceLeaseControl,body:(overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireOwnedPlaygroundSourceCutV1(invocation,cut);const owner=cuts.get(cut)!;
 requireIssuedResourceControlRefinementV1(owner.control,phase);
 const proof=await requireCheckoutSnapshotRootV1(cut.sourceRoot,owner.workspace);
 if(proof.digest!==cut.sourceDigest)throw refuseDevV1("invalid","cut.actual-held-source-cut-required");
 const {withShortLandSourceOverlayV1}=await import("./🪟️overlay/📏️short/🟦️.ts");
 const {materializePlaygroundSourceOverlayV1}=await import("./🪟️overlay/🟦️.ts");
 return withShortLandSourceOverlayV1(owner.workspace,cut.sourceRoot,{bytes:proof.bytes,files:proof.files},phase,async root=>{
  if(root.length>160)throw refuseDevV1("invalid","cut.bounded-playground-overlay-root-required");
  await materializePlaygroundSourceOverlayV1(owner.workspace,cut.sourceRoot,cut.sourceDigest,root,phase);
  requireOwnedPlaygroundSourceCutV1(invocation,cut);
  const identity=await lstat(root,{bigint:true});if(!identity.isDirectory()||identity.isSymbolicLink())throw refuseDevV1("invalid","cut.actual-playground-overlay-directory-required");
  const overlay=Object.freeze({version:1 as const,root,sourceDigest:cut.sourceDigest});overlays.set(overlay,{invocation,control:phase,cut,dev:identity.dev,ino:identity.ino});
  try{return await body(overlay,phase);}finally{overlays.delete(overlay);}
 });
}

/** 🪟️ Borrows the explicitly requested immutable cut and its verified writable preparation overlay. */
export async function withRetainedPlaygroundPreparationOverlayV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],body:(cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>Promise<T>,parent?:ResourceLeaseControl):Promise<T>{
 requirePlaygroundCutRequestV1(workspace,invocation,argv);const digest=rootDevPlaygroundRequestV1(argv)?.sourceCutDigest;if(!digest||typeof body!=="function")throw refuseDevV1("invalid","cut.explicit-retained-playground-preparation-request-require");
 return withRetainedPreparationOverlayV1(workspace,invocation,argv,digest,false,body,true,parent);
}

/** 🪟️ Borrows one retained immutable cut by its exact digest and its verified writable preparation overlay without capturing or comparing the live root: only the digest, receipt and rows identity of the cut count, so a cut older than any live edit stays borrowable.
 * @see ../../../🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts the retained bridge that prepares inside the overlay */
export function withRetainedSourceCutPreparationOverlayV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],digest:string,body:(cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>Promise<T>,parent?:ResourceLeaseControl):Promise<T>{return withRetainedPreparationOverlayV1(workspace,invocation,argv,digest,false,body,false,parent);}

/** 🪟️ Borrows the retained cut and its overlay, comparing the live root entries only when `live`.
 * @see ../../../🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts the retained bridge that prepares inside the overlay */
async function withRetainedPreparationOverlayV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],digest:string,live:boolean,body:(cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl)=>Promise<T>,requireClosure:boolean=false,parent?:ResourceLeaseControl):Promise<T>{
 if(!/^[a-f0-9]{64}$/.test(digest)||typeof body!=="function")throw refuseDevV1("invalid","cut.explicit-retained-playground-preparation-request-require");
 if(parent)requireIssuedResourceControlInvocationV1(parent,invocation);
 const run=async(control:ResourceLeaseControl)=>{
  const root=join(checkoutSnapshotBaseV1(workspace),checkoutSnapshotIdV1(digest));
  return withExistingCheckoutSnapshotV1(workspace,root,control.signal,async snapshot=>{
   if(snapshot.digest!==digest)throw refuseDevV1("invalid","cut.exact-retained-playground-preparation-snapshot-required");const cut=await captureOwnedPlaygroundSourceCutV1(workspace,invocation,argv,control,digest,undefined,!live);
   try{if(requireClosure&&!retainedPlaygroundClosureCoveredV1(await readdir(cut.sourceRoot),checkoutSnapshotProtocolV1().closureRootEntries))throw refuseDevV1("invalid","cut.retained-playground-source-root-entries-differ");if(!live&&rootDevHubRequestV1(argv)?.sourceCutDigest===digest)await preflightOwnedPlaygroundSourceOverlayV1(invocation,cut,control);return await withOwnedPlaygroundSourceOverlayV1(invocation,cut,control,async(overlay,phase)=>{await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,phase);const result=await body(cut,overlay,phase);await recheckRetainedPlaygroundPreparationOverlayV1(invocation,cut,overlay,phase);checkResourceLeaseControl(phase);return result;});}finally{cuts.delete(cut);}
  });
 };
 return parent?withRequestedIssuedResourceControlV1(parent,0,run):withIssuedResourceControlV1(invocation,"dev:playground:retained-preparation",0,run);
}

/** 📬️ Removes the parent-verified CAD emitter option from the held child request. */
export function preparedPlaygroundChildArgumentsV1(argv:readonly string[],hasDemand:boolean):readonly string[]{const child=rootDevPlaygroundPreparedChildV1(argv);if(child===undefined)return [...argv];if(!hasDemand)throw Error("Issued prepared CAD demand required");return child;}

/** 🌱️ Names the child's own checkout as its workspace while every shared machine store stays under the original checkout. */
export function playgroundChildEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,root:string,original:string):Readonly<Record<string,string|undefined>>{
 return Object.freeze({...environment,SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root,[MACHINE_STATE_PROTOCOL_V1.shared.liveRootEnvironment]:original});
}

/** 👋️ Reads the one bounded child hello; an early exit or an oversized line reports its bounded evidence to `sink` before the refusal. */
export async function readPlaygroundChildHelloV1(channel:OwnedCommandChannelV1,control:ResourceLeaseControl,sink:OwnedCommandOutputSinkV1):Promise<Readonly<{version:1;kind:"hello";pid:number;nonce:string}>>{
 const line=await readOwnedCommandChannelLineV1(channel);
 if(line===null||Buffer.byteLength(line)>1024){
  const terminal=line===null?await readOwnedCommandChannelTerminalV1(channel):undefined,evidence={reason:line===null?"eof":"oversized",stdoutBytes:line===null?0:Buffer.byteLength(line),...terminal?{status:terminal.status,signal:terminal.signal}:{}};
  await writeOwnedCommandOutputV1(sink,(line===null?readOwnedCommandChannelDiagnosticsV1(channel):"")+JSON.stringify(evidence)+"\n",control);
  throw refuseDevV1("invalid","cut.bounded-playground-child-hello-required");
 }
 const hello=JSON.parse(line) as {version:1;kind:"hello";pid:number;nonce:string};
 if(validateJsonSchemaSubset(wireSchema.definitions.Hello,hello).length||hello.pid!==channel.pid)throw refuseDevV1("invalid","cut.exact-playground-child-hello-required");
 return Object.freeze(hello);
}

/** 🚸️ Runs the original request in the exact held copied overlay. */
type DemandCheckV1=typeof import("../🎮️playground/🧩️demand/🏭️producer/🟦️.ts").requirePreparedComponentDemandChannelV1;
export type PlaygroundDemandGrantV1=Readonly<{kind?:"prepared";proof:Parameters<DemandCheckV1>[2];channel:Parameters<DemandCheckV1>[3]}|{kind:"retained";proof:RetainedBrowserSourceV1;channel:Parameters<DemandCheckV1>[3]}>;
type SuccessorRequestV1=Readonly<{owner:string;port:number;host:RetainedBrowserHostLaunchV1;recheck:()=>Promise<void>;acknowledged:(identity:Readonly<{pid:number;sourceDigest:string;owner:string;port:number}>)=>Promise<void>}>;
type LayoutRouteV1=Readonly<{hubOrigin:string;activationSha256:string;ready:(listener:import("./📨️layout-ready/🟦️.ts").PreparedLayoutListenerV1,control:ResourceLeaseControl)=>Promise<void>}>;
type PlaygroundOverlayConsumerV1<T>=Readonly<({body:(channel:OwnedCommandChannelV1)=>Promise<T>}|{sinks:OwnedCommandChannelSinksV1})&{successor?:SuccessorRequestV1;layout?:LayoutRouteV1}>;
export async function withOwnedPlaygroundOverlayChildV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,consumer:Readonly<{body:(channel:OwnedCommandChannelV1)=>Promise<T>;successor?:SuccessorRequestV1;layout?:LayoutRouteV1}>,demand?:PlaygroundDemandGrantV1):ReturnType<typeof withOwnedCommandChannelV1<T>>;
export async function withOwnedPlaygroundOverlayChildV1(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,consumer:Readonly<{sinks:OwnedCommandChannelSinksV1;successor?:SuccessorRequestV1}>,demand?:PlaygroundDemandGrantV1):ReturnType<typeof withOwnedResidentCommandChannelV1>;
export async function withOwnedPlaygroundOverlayChildV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,overlay:PlaygroundSourceOverlayV1,control:ResourceLeaseControl,consumer:PlaygroundOverlayConsumerV1<T>,demand?:PlaygroundDemandGrantV1){
 requireOwnedPlaygroundSourceCutV1(invocation,cut);requireOwnedPlaygroundSourceOverlayV1(invocation,overlay);
 const cutOwner=cuts.get(cut)!,overlayOwner=overlays.get(overlay)!;
 if(Boolean(rootDevPlaygroundRequestV1(cutOwner.argv)?.signedLayoutFixture)!==Boolean(consumer.layout)||consumer.layout&&("sinks" in consumer||consumer.successor))throw Error("cut.exact-signed-layout-consumer-required");
 if(overlayOwner.cut!==cut||overlay.sourceDigest!==cut.sourceDigest)throw refuseDevV1("invalid","cut.exact-original-playground-overlay-cut-required");
 requireIssuedResourceControlRefinementV1(overlayOwner.control,control);
 const demandOwner=demand?await import("../🎮️playground/🧩️demand/🏭️producer/🟦️.ts"):undefined,retainedSource=demand?.kind==="retained"?await import("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🔏️retained-browser/🟦️.ts"):undefined,hostOwner=consumer.successor?await import("../🎮️playground/🤝️successor/🏁️host/🟦️.ts"):undefined;
 const demandCheck=()=>{if(!demand)return;if(demand.kind==="retained"){demandOwner!.requireRetainedComponentDemandChannelV1(invocation,demand.proof,demand.channel);const held=retainedSource!.requireRetainedBrowserSourceV1(demand.proof,invocation,control);if(held.sourceRoot!==cut.sourceRoot||held.sourceDigest!==cut.sourceDigest)throw refuseDevV1("invalid","cut.exact-retained-demand-cut-required");}else demandOwner!.requirePreparedComponentDemandChannelV1(invocation,cut,demand.proof,demand.channel);};
 demandCheck();if(consumer.successor&&demand?.kind!=="retained")throw refuseDevV1("invalid","cut.successor-requires-retained-demand-authority");
 const recheck=async()=>{requireOwnedPlaygroundSourceOverlayV1(invocation,overlay);const row=await lstat(overlay.root,{bigint:true});if(!row.isDirectory()||row.isSymbolicLink()||row.dev!==overlayOwner.dev||row.ino!==overlayOwner.ino)throw refuseDevV1("failed","cut.held-playground-overlay-inode-changed");};
 await recheck();const original=readOwnedBuildInvocationV1(cutOwner.workspace,invocation,cutOwner.argv),proof=await requireCheckoutSnapshotRootV1(cut.sourceRoot,cutOwner.workspace);if(proof.digest!==cut.sourceDigest)throw refuseDevV1("failed","cut.held-playground-source-proof-changed");
 const launch=consumer.successor?hostOwner!.requireRetainedBrowserHostLaunchV1(consumer.successor.host,invocation,control):undefined,command=launch?.command??process.execPath;
 const args=[...launch?launch.args:[join(overlay.root,"📜️script.ts")],...preparedPlaygroundChildArgumentsV1(cutOwner.argv,demand!==undefined)];
 const options={control,env:{...playgroundChildEnvironmentV1(scriptInvocationEnvironment(invocation,process.env),overlay.root,cutOwner.workspace),...launch?.environment},output:{maximumBytes:Math.min(65536,original.native.transport.maximumBytes),maximumLines:Math.min(512,original.native.transport.maximumLines)}};
 let ackTask:Promise<void>|undefined;const ackStop=new AbortController();
 const handshake=async(channel:OwnedCommandChannelV1)=>{
  const hello=await readPlaygroundChildHelloV1(channel,control,"sinks" in consumer?consumer.sinks.stderr:process.stderr);
  await recheck();requireOwnedPlaygroundSourceCutV1(invocation,cut);demandCheck();if("sinks" in consumer)await streamOwnedCommandChannelV1(channel,consumer.sinks);
  const send=async(successor?:ReceivedSuccessorV1)=>{const frame={version:1,kind:"cut",parent:process.pid,nonce:hello.nonce,cut,overlayRoot:overlay.root,...consumer.layout?{layoutHubOrigin:consumer.layout.hubOrigin}:{},...demand?{demand:demand.channel}:{},...successor?{successor}:{}};if(validateJsonSchemaSubset(wireSchema.definitions.Cut,frame).length)throw refuseDevV1("invalid","cut.closed-playground-child-cut-frame-required");await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify(frame)+"\n"});};
  if(consumer.successor){
   const request=consumer.successor,identity={pid:hello.pid,sourceDigest:cut.sourceDigest,owner:request.owner,port:request.port},check=async()=>{await recheck();requireOwnedPlaygroundSourceCutV1(invocation,cut);demandCheck();await request.recheck();};
   if("sinks" in consumer){
    let sent!:()=>void,failed!:(error:unknown)=>void;const frameSent=new Promise<void>((yes,no)=>{sent=yes;failed=no;});
    ackTask=withBrowserSuccessorAckV1(identity,AbortSignal.any([control.signal,ackStop.signal]),check,async offer=>{try{await send({identity,offer});sent();}catch(error){failed(error);throw error;}}).then(()=>request.acknowledged(identity));
    void ackTask.catch(error=>{failed(error);ackStop.abort(error);});await frameSent;
   }else{await withBrowserSuccessorAckV1(identity,control.signal,check,offer=>send({identity,offer}));await request.acknowledged(identity);}
  }else await send();
  if(consumer.layout){
   const {readPreparedLayoutReadyV1}=await import("./📨️layout-ready/🟦️.ts");
   for(;;){const line=await readOwnedCommandChannelLineV1(channel);if(line===null)throw Error("cut.signed-layout-listener-ended-before-ready");const ready=readPreparedLayoutReadyV1(line,{pid:hello.pid,nonce:hello.nonce,sourceDigest:cut.sourceDigest,profile:"release",activationSha256:consumer.layout.activationSha256,hubOrigin:consumer.layout.hubOrigin});if(ready){await consumer.layout.ready(ready,control);break}await writeOwnedCommandOutputV1(process.stderr,line+"\n",control);}
  }
 };
 if("sinks" in consumer){
  try{return await withRequestedIssuedResourceControlV1(control,0,phase=>withOwnedResidentCommandChannelV1(command,args,overlay.root,{...options,control:phase,sinks:consumer.sinks},handshake),ackStop.signal);}
  finally{ackStop.abort();await ackTask?.catch(()=>{});}
 }
 return withRequestedIssuedResourceControlV1(control,original.native.child.maximumElapsedMilliseconds,childControl=>withOwnedCommandChannelV1(command,args,overlay.root,{...options,control:childControl},async channel=>{await handshake(channel);return consumer.body(channel);}));
}

/** 🎯️ Holds one managed run source as a cut for the renderer-only WGPU route and drops it when its callback ends or is cancelled. */
export async function withHeldRunSourceCutV1<T>(workspace:string,invocation:ScriptInvocation,argv:readonly string[],source:RunSourceV1,body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const request=rootDevPlaygroundRequestV1(argv);
 if(!request||request.renderer!=="wgpu"||request.sourceCut||typeof body!=="function")throw refuseDevV1("invalid","cut.exact-wgpu-run-source-request-required");
 const original=readOwnedBuildInvocationV1(workspace,invocation,argv);
 if(original.buildMode!==request.profile||!sameWorkspaceCheckoutV1(original,workspace)||resolve(source.origin)!==resolve(workspace))throw refuseDevV1("invalid","cut.original-playground-source-and-profile-required");
 return withIssuedResourceControlV1(invocation,"dev:playground:run-source-cut",0,control=>withExistingCheckoutSnapshotV1(workspace,source.root,control.signal,async snapshot=>{
  if(snapshot.digest!==source.digest||resolve(snapshot.origin)!==resolve(workspace))throw refuseDevV1("failed","cut.held-playground-source-proof-changed");
  const cut=Object.freeze({version:1 as const,sourceRoot:snapshot.root,sourceDigest:snapshot.digest});
  if(validateJsonSchemaSubset(schema,cut).length)throw refuseDevV1("invalid","cut.closed-playground-source-cut-required");
  cuts.set(cut,{invocation,control,workspace:resolve(workspace),argv:Object.freeze([...argv]),retained:false});
  try{const result=await body(cut,control);checkResourceLeaseControl(control);return result;}finally{cuts.delete(cut);}
 }));
}

/** 🚸️ Runs the exact original request as a child while retaining its source-cut channel. */
export async function withOwnedPlaygroundCutChildV1<T>(invocation:ScriptInvocation,cut:PlaygroundSourceCutV1,control:ResourceLeaseControl,body:(channel:OwnedCommandChannelV1)=>Promise<T>){
 requireOwnedPlaygroundSourceCutV1(invocation,cut);
 const owner=cuts.get(cut)!;requireIssuedResourceControlRefinementV1(owner.control,control);
 const original=readOwnedBuildInvocationV1(owner.workspace,invocation,owner.argv);
 const proof=await requireCheckoutSnapshotRootV1(cut.sourceRoot,owner.workspace);
 if(proof.digest!==cut.sourceDigest)throw refuseDevV1("failed","cut.held-playground-source-proof-changed");
 return withOwnedCommandChannelV1(process.execPath,[join(cut.sourceRoot,"📜️script.ts"),...owner.argv],cut.sourceRoot,{control,env:scriptInvocationEnvironment(invocation,process.env),output:{maximumBytes:Math.min(65536,original.native.transport.maximumBytes),maximumLines:Math.min(512,original.native.transport.maximumLines)}},async channel=>{
  const hello=await readPlaygroundChildHelloV1(channel,control,process.stderr);
  requireOwnedPlaygroundSourceCutV1(invocation,cut);checkResourceLeaseControl(control);
  await writeOwnedCommandChannelV1(channel,{version:1,text:JSON.stringify({version:1,kind:"cut",parent:process.pid,nonce:hello.nonce,cut})+"\n"});
  return body(channel);
 });
}

/** 📥️ Receives the parent's cut through this child's owned input pipe. */
const receivedLayout = new WeakMap<object,Readonly<{hubOrigin:string;nonce:string}>>();

export async function receiveOwnedPlaygroundCutV1(invocation:ScriptInvocation,argv:readonly string[]):Promise<PlaygroundSourceCutV1>{
 const capabilities=invocation.capabilities as {workspaceRoot?:unknown};
 if(typeof capabilities.workspaceRoot!=="string")throw refuseDevV1("invalid","cut.original-playground-workspace-required");
 const request=rootDevPlaygroundRequestV1(argv),original=readOwnedBuildInvocationV1(capabilities.workspaceRoot,invocation,argv);
 if(!request?.sourceCut||request.profile!==original.buildMode)throw refuseDevV1("invalid","cut.exact-original-react-playground-source-cut-request");
 const nonce=randomBytes(32).toString("hex");process.stdout.write(JSON.stringify({version:1,kind:"hello",pid:process.pid,nonce})+"\n");
 const line=await new Promise<string>((accept,reject)=>{
  let bytes=Buffer.alloc(0);const clean=()=>{process.stdin.off("data",data);process.stdin.off("end",end);process.stdin.off("error",fail);invocation.control.signal.removeEventListener("abort",abort);process.stdin.pause();};
  const fail=(error:unknown)=>{clean();reject(error);};
  const data=(chunk:Buffer)=>{if(chunk.length>2048-bytes.length)return fail(refuseDevV1("invalid","cut.bounded-playground-cut-frame-required"));bytes=Buffer.concat([bytes,chunk]);const end=bytes.indexOf(10);if(end<0)return;if(end!==bytes.length-1)return fail(refuseDevV1("invalid","cut.one-playground-cut-frame-required"));clean();accept(bytes.subarray(0,end).toString("utf8"));};
  const end=()=>fail(refuseDevV1("failed","cut.playground-parent-channel-closed")),abort=()=>fail(invocation.control.signal.reason);process.stdin.on("data",data);process.stdin.once("end",end);process.stdin.once("error",fail);invocation.control.signal.addEventListener("abort",abort,{once:true});if(invocation.control.signal.aborted)abort();else process.stdin.resume();
 });
 const frame=JSON.parse(line) as {parent:number;nonce:string;cut:PlaygroundSourceCutV1;overlayRoot?:string;layoutHubOrigin?:string;demand?:Readonly<{name:string;endpoint:string;secret:string}>;successor?:unknown};
 if(validateJsonSchemaSubset(wireSchema.definitions.Cut,frame).length||frame.parent!==process.ppid||frame.nonce!==nonce)throw refuseDevV1("invalid","cut.actual-playground-parent-cut-required");
 const proof=await requireCheckoutSnapshotRootV1(frame.cut.sourceRoot,original.workspaceRoot);
 if(proof.digest!==frame.cut.sourceDigest)throw refuseDevV1("failed","cut.playground-child-source-proof-changed");
 const cut=Object.freeze({...frame.cut});
 if(frame.layoutHubOrigin!==undefined){if(!request.signedLayoutFixture||frame.overlayRoot===undefined)throw Error("cut.signed-layout-original-required");receivedLayout.set(cut,Object.freeze({hubOrigin:frame.layoutHubOrigin,nonce}));}else if(request.signedLayoutFixture)throw Error("cut.signed-layout-origin-required");
 if(frame.overlayRoot!==undefined){
  const root=await realpath(frame.overlayRoot),cwd=await realpath(process.cwd()),entry=await realpath(process.argv[1]??""),expected=await realpath(join(root,"📜️script.ts"));
  if(root!==resolve(frame.overlayRoot)||cwd!==root||entry!==expected)throw refuseDevV1("invalid","cut.exact-playground-overlay-child-execution-required");
  const hash=createHash("sha256");let bytes=0;
  for await(const chunk of createReadStream(join(root,checkoutSnapshotProtocolV1().rowsName),{signal:invocation.control.signal})){bytes+=chunk.length;if(bytes>overlaySchema.definitions.Policy.const.maximumReceiptBytes)throw refuseDevV1("invalid","cut.bounded-playground-overlay-receipt-required");hash.update(chunk);}
  if(hash.digest("hex")!==cut.sourceDigest)throw refuseDevV1("failed","cut.playground-overlay-source-receipt-changed");
  receivedRoots.set(cut,root);
 }
 if(frame.demand!==undefined){if(frame.overlayRoot===undefined)throw refuseDevV1("failed","cut.demand-channel-requires-a-held-playground-overlay");receivedDemands.set(cut,Object.freeze({...frame.demand}));}
 if(frame.successor!==undefined){if(frame.overlayRoot===undefined||frame.demand===undefined)throw refuseDevV1("invalid","cut.successor-requires-held-overlay-and-demand");receivedSuccessors.set(cut,admitReceivedPlaygroundSuccessorV1(frame.successor,cut,process.pid));}
 return cut;
}

/** 🛂️ Requires the actual cut retained by this exact live child Original. */
export function requireReceivedPlaygroundCutV1(invocation:ScriptInvocation,value:unknown):PlaygroundSourceCutV1{
 if(!value||typeof value!=="object")throw refuseDevV1("invalid","cut.actual-received-playground-source-cut-required");
 const owner=receivedCuts.get(value);
 if(!owner||owner.invocation!==invocation)throw refuseDevV1("invalid","cut.actual-received-playground-source-cut-required");
 checkResourceLeaseControl(owner.control);return value as PlaygroundSourceCutV1;
}

/** 🌐️ Returns the signed Layout route only under the exact received cut custody. */
export function requireReceivedPlaygroundLayoutV1(invocation:ScriptInvocation,value:unknown):Readonly<{hubOrigin:string;nonce:string}>|undefined{requireReceivedPlaygroundCutV1(invocation,value);return receivedLayout.get(value as object);}

/** 🎟️ Requires the exact phase that holds the received cut. */
export function requireReceivedPlaygroundCutControlV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):void{
 requireReceivedPlaygroundCutV1(invocation,value);
 if(receivedCuts.get(value as object)?.control!==control)throw refuseDevV1("invalid","cut.exact-received-playground-source-control-required");
}

/** 🪞️ Reads the verified execution root only while the child retains its source cut. */
export function requireReceivedPlaygroundExecutionRootV1(invocation:ScriptInvocation,value:unknown):string{
 requireReceivedPlaygroundCutV1(invocation,value);const root=receivedRoots.get(value as object);
 if(root===undefined)throw refuseDevV1("invalid","cut.actual-playground-overlay-child-required");return root;
}

/** 📡️ Reads the parent-projected demand channel only inside the live received cut. */
export function requireReceivedPlaygroundDemandChannelV1(invocation:ScriptInvocation,value:unknown):Readonly<{name:string;endpoint:string;secret:string}>{
 requireReceivedPlaygroundCutV1(invocation,value);const channel=receivedDemands.get(value as object);
 if(channel===undefined)throw refuseDevV1("invalid","cut.actual-playground-component-demand-channel-required");return channel;
}

/** 🪪️ Returns successor identity only from this live authenticated cut channel. */
export function receivedPlaygroundSuccessorV1(invocation:ScriptInvocation,value:unknown):ReceivedSuccessorV1|undefined{
 requireReceivedPlaygroundCutV1(invocation,value);return receivedSuccessors.get(value as object);
}

/** 📨️ Retains the received source cut for the child's issued operation lifetime. */
export async function withReceivedPlaygroundCutV1<T>(invocation:ScriptInvocation,argv:readonly string[],body:(cut:PlaygroundSourceCutV1,control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const stop=new AbortController(),lost=()=>stop.abort(refuseDevV1("failed","cut.playground-parent-channel-closed")),unexpected=()=>stop.abort(refuseDevV1("invalid","cut.unexpected-playground-parent-frame"));
 process.stdin.once("end",lost);process.stdin.once("close",lost);
 try{return await withIssuedResourceControlV1(invocation,"dev:playground:received-cut",0,async control=>{
  const cut=await receiveOwnedPlaygroundCutV1(invocation,argv);
  checkResourceLeaseControl(control);receivedCuts.set(cut,{invocation,control});process.stdin.on("data",unexpected);process.stdin.resume();
  try{const result=await body(cut,control);checkResourceLeaseControl(control);return result;}finally{receivedCuts.delete(cut);receivedRoots.delete(cut);receivedDemands.delete(cut);receivedSuccessors.delete(cut);process.stdin.off("data",unexpected);process.stdin.pause();}
 },stop.signal);}finally{process.stdin.off("end",lost);process.stdin.off("close",lost);}
}
bindRetainedPlaygroundPreparationOverlayPortV1({require:requireRetainedPlaygroundPreparationOverlayV1,recheck:recheckRetainedPlaygroundPreparationOverlayV1,selection:requireRetainedPlaygroundPreparationSelectionV1});
