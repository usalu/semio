import {lstatSync,realpathSync} from "node:fs";
import {basename,dirname,isAbsolute,relative,resolve,sep} from "node:path";
import {MACHINE_STATE_PROTOCOL_V1,machineStateDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import {snapshotLaneReaderEnterV1} from "../👁️lane-readers/🟦️.ts";
import {refuseBuildV1} from "../../📖️texts/🟦️.ts";

/** 📌️ The source snapshot a graph read is bound to: the content digest of the cut (`sha256:` and 64 hex digits) and the folder that holds it, which the command keeps leased until it ends. */
export type SnapshotReadV1=Readonly<{digest:string;root:string;graph?:string}>;

type EnvironmentV1=Readonly<Record<string,string|undefined>>;

const names=policy.environment,DIGEST=/^sha256:[0-9a-f]{64}$/u,physical=(path:string):string=>{try{return realpathSync(path);}catch{return resolve(path);}};

const readerHolds=new Set<string>();
const RECEIPT_SUFFIX=".receipt.json";

/** 👁️ Registers this process as a reader of the lane its receipt names, once per lane and for as long as the process lives, so no pruning, orphan sweep or base retirement removes the lane under a command that is still reading it (whoever holds the lease, however long the command runs). A lane that is being retired refuses the read.
 * @see ../👁️lane-readers/🟦️.ts */
function snapshotReaderHoldV1(receiptFile:string):void{
 const name=basename(receiptFile);
 if(!name.endsWith(RECEIPT_SUFFIX))return;
 const base=dirname(receiptFile),lane=name.slice(0,-RECEIPT_SUFFIX.length),key=resolve(base,lane);
 if(readerHolds.has(key))return;
 let release:(()=>void)|undefined;
 try{release=snapshotLaneReaderEnterV1(base,lane);}catch{return;}
 if(release===undefined)throw refuseBuildV1("invalid","snapshot.lane-retiring");
 readerHolds.add(key);
}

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
 snapshotReaderHoldV1(environment[names.receipt]!);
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

/** 🔑️ The part of a job key that names the snapshot: its graph identity (the digest of the graph files alone) when it has one, else the digest, or null for a read of the live tree. Two reads share work only when their snapshots are the same. */
export const snapshotKeyV1=(snapshot:Readonly<{digest:string;graph?:string}>|undefined):string|null=>snapshot?.graph??snapshot?.digest??null;

const refreshers=new Map<string,(signal:AbortSignal|undefined,environment:EnvironmentV1)=>Promise<SnapshotReadV1|undefined>>();

/** 🔁️ Registers (or, with `undefined`, removes) how the command holding this receipt obtains a new leased planning snapshot and replaces its receipt and manifest without changing the prior cut.
 * @see ../🟦️.ts `snapshotRunV1` */
export function snapshotRefresherSetV1(receiptFile:string,refresher:((signal:AbortSignal|undefined,environment:EnvironmentV1)=>Promise<SnapshotReadV1|undefined>)|undefined):void{
 if(refresher===undefined)refreshers.delete(receiptFile);else refreshers.set(receiptFile,refresher);
}

/** 🔎️ Whether this process holds the refresher registered for the invocation’s exact receipt. */
export function snapshotRefresherAvailableV1(environment:EnvironmentV1):boolean{
 const file=environment[names.receipt];return file!==undefined&&refreshers.has(file);
}

/** 🔁️ Obtains the replacement registered for the receipt in the environment and returns the snapshot a repeated graph read is bound to; nothing when this process holds no snapshot to refresh (the read then fails as it did). */
export async function snapshotRefreshV1(environment:EnvironmentV1,signal?:AbortSignal):Promise<SnapshotReadV1|undefined>{
 const file=environment[names.receipt];
 return file===undefined?undefined:refreshers.get(file)?.(signal,environment);
}
