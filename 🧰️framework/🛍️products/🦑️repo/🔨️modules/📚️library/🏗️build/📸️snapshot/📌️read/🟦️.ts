import {lstatSync,readdirSync,realpathSync,statSync} from "node:fs";
import {basename,isAbsolute,join,relative,resolve,sep} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machineStateDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};

/** 📌️ The source snapshot a graph read is bound to: the content digest of the cut (`sha256:` and 64 hex digits) and the folder that holds it, which the command keeps leased until it ends. */
export type SnapshotReadV1=Readonly<{digest:string;root:string;graph?:string}>;

type EnvironmentV1=Readonly<Record<string,string|undefined>>;

const names=policy.environment,DIGEST=/^sha256:[0-9a-f]{64}$/u,physical=(path:string):string=>{try{return realpathSync(path);}catch{return resolve(path);}};

/** 📌️ Names the original workspace, which keeps the implementation, the stores, the caches, the publication and the native image, and the independently named held cut, from which a graph read takes the project source and every authority of the project (owner registry, membership, source authority, lock state): the read opens the cut's folder through `buildGraphAuthorityRootV1`, never the workspace.
 * A root-mode command runs inside its lane, so the lane is the held cut whether or not the capture was consistent (an inconsistent capture only means the files may mix two moments of the live tree, never that the lane moves): its read is bound and immutable, and no live observation can ever mark it changed. Only a digest-mode receipt (the command runs on the live tree) needs a consistent cut to bind.
 * @see ../🟦️.ts `snapshotRunV1`
 * @see ../../🕸️graph/📥️load/🚏️route/🟦️.ts `buildGraphAuthorityRootV1` */
export async function snapshotPlanRootsV1(environment:EnvironmentV1,root:string):Promise<Readonly<{root:string;snapshot?:SnapshotReadV1}>>{
 if(environment[names.receipt]===undefined)return {root};
 const receipt=(await import("../🟦️.ts")).snapshotReceiptOfV1(environment as NodeJS.ProcessEnv);
 if(!receipt||receipt.mode=="digest"&&!receipt.consistent&&!receipt.graphConsistent||receipt.digest!==environment[names.marker]||!DIGEST.test(receipt.digest))return {root};
 const live=physical(receipt.liveRoot),source=physical(receipt.snapshotRoot),requested=physical(root);
 if(requested!==source&&(receipt.mode!=="digest"||requested!==live))return {root};
 const graph=receipt.graphDigest!==undefined&&DIGEST.test(receipt.graphDigest)?receipt.graphDigest:undefined;
 return {root:live,snapshot:Object.freeze({digest:receipt.digest,root:receipt.snapshotRoot,...graph===undefined?{}:{graph}})};
}

/** ✅️ Whether a request names a usable snapshot: a digest, an absolute real run lane outside the live root, excluding the mutable persistent base. `stat` is the seam of the check. */
export function snapshotReadHeldV1(read:unknown,liveRoot:string,stat:(path:string)=>Readonly<{directory:boolean;link:boolean}>|undefined=path=>{try{const row=lstatSync(path);return {directory:row.isDirectory(),link:row.isSymbolicLink()};}catch{return undefined;}}):read is SnapshotReadV1{
 if(read===null||typeof read!=="object")return false;
 const {digest,root,graph}=read as Record<string,unknown>;
 if(graph!==undefined&&(typeof graph!=="string"||!DIGEST.test(graph)))return false;
 if(typeof digest!=="string"||!DIGEST.test(digest)||typeof root!=="string"||!isAbsolute(root)||resolve(root)!==root||basename(root).toLowerCase()===policy.incremental.lane.toLowerCase())return false;
 const inside=relative(liveRoot,root),outside=inside!==""&&(inside.split(sep)[0]===".."||isAbsolute(inside)),row=stat(root);
 return outside&&row?.directory===true&&!row.link;
}

/** 🧵️ What a slice worker of one load needs: the data it starts with and its environment. The two roots are separate parameters and never swap: `root` is the workspace, always the original checkout that owns the implementation, the stores, the caches, the publication and the native image; `sourceRoot` is the project source, the snapshot folder a load bound to a snapshot reads and nothing else (absent for a read of the live tree, whose project source is the workspace). The environment carries no snapshot marker, receipt or live root of the service, and a load bound to a snapshot declares the machine state directory of the workspace, so even a path of the snapshot that reaches a cache lands in the original caches.
 * @see ../../🕸️graph/📥️load/🟦️.ts `BuildGraphLoadOptionsV1.sourceRoot` */
export function snapshotWorkerV1<R extends Readonly<{root:string;snapshot?:SnapshotReadV1}>>(request:R,environment:EnvironmentV1):Readonly<{data:Omit<R,"snapshot">&Readonly<{sourceRoot?:string;snapshot?:string}>;environment:Record<string,string|undefined>}>{
 const next:Record<string,string|undefined>={...environment};
 for(const name of [names.marker,names.liveRoot,names.receipt,names.used])delete next[name];
 const {snapshot,...rest}=request;
 if(snapshot===undefined)return {data:rest,environment:next};
 const state=machineStateDirectoryV1(environment as NodeJS.ProcessEnv)??machinePathV1(request.root,".cache");
 return {data:{...rest,sourceRoot:snapshot.root,snapshot:snapshot.digest},environment:{...next,[MACHINE_STATE_PROTOCOL_V1.environment]:state}};
}

/** 🔗️ Binds the workspace packages of the snapshot's dependency folders to the snapshot itself, as the capture does when it cuts the snapshot: a package that resolves through `node_modules` then names a file of the cut and never one of another checkout, so the project source of a read is closed under its own folder. A link that already names the snapshot stays untouched, and so does any resolving `node_modules` link of the snapshot, whichever generation it names (generations are shared by every root of a store, so the live checkout's generation is as much the lane's own as another one, and replacing the link by a real folder would make its dependency receipt stale on every restart): the run binds once and keeps that generation, so every graph read and restart meets the generation its receipt was sealed for.
 * @see ../../🚉️land/🪟️overlay/🟦️.ts `landBindDependenciesV1` */
export async function snapshotBindDependenciesV1(liveRoot:string,sourceRoot:string):Promise<void>{
 const {landBindDependenciesV1,landDependencyFoldersV1,landRelinkDependenciesV1}=await import("../../🚉️land/🪟️overlay/🟦️.ts");
 let known:readonly string[]|undefined;
 try{const held=Object.keys((await import("../🟦️.ts")).snapshotReadManifestV1(sourceRoot+"."+policy.storage.manifestFile).entries);if(held.length>0)known=landDependencyFoldersV1(held);}catch{}
 landRelinkDependenciesV1(liveRoot,sourceRoot,()=>{},known);
 const holds=(folder:string):boolean=>{
  const own=lstatSync(join(sourceRoot,folder,"node_modules"),{throwIfNoEntry:false});
  if(!own?.isSymbolicLink())return false;
  try{return realpathSync(join(sourceRoot,folder,"node_modules"))!==undefined;}catch{return false;}
 };
 const folders=["",...readdirSync(sourceRoot,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&entry.name!=="node_modules"&&statSync(join(liveRoot,entry.name,"node_modules"),{throwIfNoEntry:false})?.isDirectory()).map(entry=>entry.name)];
 for(const folder of folders)if(lstatSync(join(liveRoot,folder,"node_modules"),{throwIfNoEntry:false})!==undefined&&!holds(folder))landBindDependenciesV1(liveRoot,sourceRoot,undefined,folder);
}

/** 🔑️ The part of a job key that names the snapshot: its graph identity (the digest of the graph files alone) when it has one, else the digest, or null for a read of the live tree. Two reads share work only when their snapshots are the same. */
export const snapshotKeyV1=(snapshot:Readonly<{digest:string;graph?:string}>|undefined):string|null=>snapshot?.graph??snapshot?.digest??null;

const refreshers=new Map<string,(signal?:AbortSignal)=>Promise<SnapshotReadV1|undefined>>();

/** 🔁️ Registers (or, with `undefined`, removes) how the command that holds the snapshot of this receipt file brings it up to date: an incremental capture into the same held folder that replaces the receipt, the manifest and the judged digest.
 * @see ../🟦️.ts `snapshotRunV1` */
export function snapshotRefresherSetV1(receiptFile:string,refresher:((signal?:AbortSignal)=>Promise<SnapshotReadV1|undefined>)|undefined):void{
 if(refresher===undefined)refreshers.delete(receiptFile);else refreshers.set(receiptFile,refresher);
}

/** 🔁️ Brings the snapshot the environment names up to date and returns the snapshot a repeated graph read is bound to; nothing when this process holds no snapshot to refresh (the read then fails as it did). */
export async function snapshotRefreshV1(environment:EnvironmentV1,signal?:AbortSignal):Promise<SnapshotReadV1|undefined>{
 const file=environment[names.receipt];
 return file===undefined?undefined:refreshers.get(file)?.(signal);
}
