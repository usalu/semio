import {publishClosedSnapshotManifestV1} from "./📜️manifest/💾️closed-publication/🟦️.ts";
import {snapshotContinuationPinV1} from "./🪪️continuation/🟦️.ts";
import {bootstrapRepoCommandV1,type RepoExecutableV1} from "../📥️caller/🚪️command/🟦️.ts";
import {snapshotReceiptFileOfLaneV1,snapshotViewEnvironmentV1} from "./🧷️origin/🟨️.mjs";
import {spawn,spawnSync} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {snapshotBatchCopyV1,snapshotCopyMaximumV1} from "./🪟️copy/batch.ts";
import {snapshotFillHashesV1,snapshotInsideTargetV1} from "./🧮️digest/📁️files/🟦️.ts";
import {chmodSync,constants,copyFileSync,closeSync,existsSync,fstatSync,linkSync,lstatSync,openSync,mkdirSync,readFileSync,readdirSync,readlinkSync,readSync,realpathSync,renameSync,rmdirSync,rmSync,statSync,symlinkSync,unlinkSync,writeFileSync,type BigIntStats} from "node:fs";
import {rm as removeSnapshotDirectory} from "node:fs/promises";
import {basename,dirname,isAbsolute,join,normalize,relative,resolve,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import inventory from "./📋️inventory/🔣️.json" with {type:"json"};
import {snapshotLaneNameV1,snapshotBaseV1,snapshotMachineStateUnindexedV1,snapshotTakeLaneV1,snapshotPruneIdleV1,snapshotOverlayRootV1,snapshotPruneOrphansV1,type SnapshotPolicyV1} from "./🪨️lane-store/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {SCRIPT_PROCESS_INVOCATION_ENV} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {machinePathV1,machineStateUnindexedV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {planningSnapshotTextV1,snapshotTextV1} from "./📖️texts/🟦️.ts";
import {SnapshotRefusalV1} from "./🎯️source/🟦️.ts";
import {javascriptLockOwnerDirectoriesV1,readJavascriptLockManifestV1} from "../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/📋️inputs/🟦️.ts";
import {snapshotCloneHeartbeatV1} from "./⏱️heartbeat/🟦️.ts";
import {snapshotPreparationChildEnvironmentV1,snapshotPreparationGrantOfV1} from "./🪶️preparation/🟦️.ts";
import {snapshotRefresherSetV1} from "./📌️read/🟦️.ts";
import {snapshotRequireRemoteStoreV1} from "./🌐️remote-only/🟦️.ts";
import {graphRowsOfCaptureV1,graphRowsOfPackedV1,snapshotGraphDigestV1,snapshotGraphQuietV1} from "./🕸️graph-identity/🟦️.ts";
import {preparePersistentPhysicalLockV1} from "../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {snapshotLeaseGuardV1,snapshotLeaseOwnerV1,snapshotLeaseSweepV1,snapshotLeaseTakeV1,snapshotRequireLeaseV1,withSnapshotLeaseMutationV1} from "./🔒️lease/🟦️.ts";
import {neverInputDirectoryV1,NEVER_INPUT_V1} from "../🕸️graph/🧭️roster/🟨️.mjs";
import type {SnapshotAdvancePortsV1} from "./⏩️advance/🟦️.ts";
import {snapshotDigestRowsV1,snapshotDigestValueV1,snapshotSealedDigestV1} from "./🧮️digest/🟦️.ts";
import {snapshotFingerprintExecutableV1} from "./📋️inventory/🪪️fingerprint/🟦️.ts";
import {snapshotVerifyTreeV1} from "./🩺️verification/🟦️.ts";
import {discardSnapshotChildV1,discardSnapshotProvisionalV1,publishSnapshotTerminalV1,snapshotTerminalRequestOfV1} from "./🧾️terminal/🟦️.ts";
import {snapshotAdjustmentLimitV1,snapshotUnmaterializedEntriesV1,snapshotNativeDeltaV1,snapshotNativeFingerprintsV1,snapshotNativePathsV1,type SnapshotAdjustmentsV1} from "./📋️inventory/🟦️.ts";
import {snapshotExecutableV1,snapshotIdentityV1} from "./📋️inventory/🪪️fingerprint/🟦️.ts";
import {profileMarkV1,profilePhaseV1} from "../⏱️profile/🟨️.mjs";
import {snapshotReplayProgressV1,withSnapshotProgressJournalV1} from "./📈️progress/📒️journal.ts";
import {snapshotRecordCaptureEntriesV1,withSnapshotScratchEntriesV1,type SnapshotCaptureEntriesV1} from "./🗃️entries/🔌️capture.ts";
import {createSnapshotProgressV1,snapshotProgressProtocolV1,type SnapshotProgressV1} from "./📈️progress/🟦️.ts";
import {packedDocumentV1,type PackedTableV1} from "./🗜️packed-table/🟦️.ts";
import {snapshotConvergeV1,type SnapshotObservationV1,type SnapshotWaitV1} from "./🎚️convergence/🟦️.ts";
import { BUILD_TEXTS_V1, refuseBuildV1 } from "../📖️texts/🟦️.ts";
import { isRepoErrorOfV1 } from "../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
const anyOf=<T>(items:Iterable<T>,test:(item:T)=>boolean):boolean=>{for(const item of items)if(test(item))return true;return false;};

/** 🎚️ `root`: the command runs with the snapshot as its checkout; `digest`: it runs on the live tree (commands bound to the managed workspaces of the live checkout) and reports the digest of a consistent cut; its graph read is bound to the folder of that cut (`./📌️read/🟦️.ts`), so edits of the live tree never restart it. */
export type SnapshotModeV1="root"|"digest";
/** 🧾️ What one capture produced and what a result reports: the digest of the content, the counts, whether the cut is one moment and where it lives. */
export type SnapshotReceiptV1=Readonly<{version:1;digest:string;files:number;copied:number;removed:number;rounds:number;consistent:boolean;graphDigest?:string;graphConsistent?:boolean;moved?:readonly string[];seconds:number;liveRoot:string;snapshotRoot:string;mode:SnapshotModeV1;generation?:number;via?:"journal"|"listing";lagSeconds?:number;pending?:number;witnessed?:boolean;witness?:"feed"|"scan";missed?:number;tool?:SnapshotToolV1}>;
/** 🛂️ The path of an entry inside a lane, safe to write, rename or delete: refuses a path that names anything outside the lane, and unlinks (never follows) a link standing where the lane needs a folder of its own, so no mutation of a lane reaches the live tree.
 * @see ./🧪️tests/🔗️linked-parent/🟦️.ts */
export function snapshotOwnPathV1(directory:string,path:string):string{
 const parts=path.split("/");
 if(isAbsolute(path)||parts.some(part=>!part||part==="."||part===".."))throw refuseBuildV1("invalid","snapshot.path-leaves-lane");
 let parent=directory;
 for(const part of parts.slice(0,-1)){
  parent=join(parent,part);
  const held=lstatSync(parent,{throwIfNoEntry:false});
  if(held===undefined)break;
  if(held.isSymbolicLink()){unlinkSync(parent);break;}
 }
 return join(directory,path);
}

/** 🧹️ Removes one file of a snapshot tree and then every directory the removal left empty, up to (never including) `directory`, so a folder the live tree no longer has does not linger in the snapshot.
 * @see ./⏩️advance/🧪️tests/🟦️.ts */
export function snapshotRemoveFileV1(directory:string,path:string):void{
 const target=snapshotOwnPathV1(directory,path);
 rmSync(target,{force:true});
 for(let parent=dirname(target);parent!==directory&&parent.startsWith(directory+sep);parent=dirname(parent)){
  try{rmdirSync(parent);}catch{break;}
 }
}
/** 📌️ The tool code a snapshot run is pinned to: the entry the child runs (checkout-relative, `/`), the SHA-256 of its bytes in the snapshot and the runtime that runs it. */
export type SnapshotToolV1=Readonly<{entry:string;sha256:string;runtime:string}>;
/** 🧭️ Evidence requiring a full source snapshot clone. */
export type SnapshotCloneReasonV1="donor"|"pin-invalid"|"directory-missing"|"history-expired"|"history-unusable"|"overlapping-paths";
/** 🔌️ The seams of a capture; tests replace them, the defaults touch the real tree. */
export type SnapshotPortsV1=Readonly<{
 repoCommand?:RepoExecutableV1;environment?:NodeJS.ProcessEnv;
 now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;stop?:AbortSignal;base?:string;heavyMembers?:readonly string[];
 beforeRound?:(round:number)=>void;afterCopy?:(path:string)=>void;changed?:(copied:readonly string[],removed:readonly string[])=>void;
 link?:(liveRoot:string,snapshotRoot:string,folders?:readonly string[])=>Promise<void>;
 clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;
 cloning?:(lane:string,files:number,reason:SnapshotCloneReasonV1,donor?:string)=>void;
 admit?:(files:number,signal?:AbortSignal)=>Promise<void>;
 notice?:(line:string)=>void;progress?:SnapshotProgressV1;wait?:(wait:SnapshotWaitV1)=>void;
}>;

const rules=policy as SnapshotPolicyV1;

type StatV1=Readonly<{size:bigint;mtimeNs:bigint;ino:bigint;executable:boolean;link?:string}>;
export type ManifestV1={version:1;open:boolean;entries:Record<string,[string,string|null]>};

/** 🛡️ Reads the policy under its closed schema. */
export function readSnapshotPolicyV1(value:unknown=policy):SnapshotPolicyV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Policy"},value,schema as never);
 if(errors.length)throw Error("snapshot-policy-invalid:"+JSON.stringify(errors[0]));
 return value as SnapshotPolicyV1;
}

/** ✅️ Checks a document of the snapshot (a receipt, the record of used paths or a ledger row) against its closed schema; the empty list means valid. */
export function validateSnapshotDocumentV1(definition:"Receipt"|"Used"|"LedgerRow",value:unknown):readonly string[]{
 return validateJsonSchemaSubset({$ref:"#/definitions/"+definition},value,schema as never).map(error=>String(typeof error==="string"?error:(error as {message?:string}).message??JSON.stringify(error)));
}

/** 🧾️ Checks a receipt against its closed schema; the empty list means valid. */
export const validateSnapshotReceiptV1=(value:unknown):readonly string[]=>validateSnapshotDocumentV1("Receipt",value);

/** 🌍️ The languages of one notice: the chosen one, else both (no default language). */
export const snapshotLanguagesV1=(environment:NodeJS.ProcessEnv):readonly ("en"|"de")[]=>environment.SEMIO_LANGUAGE==="de"?["de"]:environment.SEMIO_LANGUAGE==="en"?["en"]:["en","de"];

/** 🎯️ The mode a command line runs in, or nothing when it runs live. `SEMIO_SOURCE_SNAPSHOT_MODE`: `off` runs live; `digest` only reports the digest of the persistent snapshot when this machine has one (no first full capture is ever paid for it); `on` runs the commands of the policy on their snapshot (`root` mode: the command in a child whose checkout is the pinned lane root; `digest` commands stay in this process) and builds the persistent snapshot when it is missing. Unset, the policy's `defaultMode` decides for the commands that run in `root` mode (`on`: they run frozen) and every other command reports its digest. Never a command started inside a snapshot run or an already issued process invocation. */
export function snapshotDueV1(operation:readonly string[],environment:NodeJS.ProcessEnv,limits:SnapshotPolicyV1=rules):SnapshotModeV1|undefined{
 const names=limits.environment,choice=environment[names.mode];
 if(environment[names.marker]!==undefined||environment[SCRIPT_PROCESS_INVOCATION_ENV]!==undefined||choice==="off"||choice==="0"||choice==="false")return undefined;
 if(operation.some(word=>word==="--help"||word==="-h"||word==="--dry-run"))return undefined;
 const mode=(limits.commands as Record<string,SnapshotModeV1>)[operation[0]??""];
 if(mode===undefined)return undefined;
 if(choice==="on")return mode;
 if(choice==="digest")return "digest";
 return limits.defaultMode==="on"?mode:"digest";
}

export type SnapshotStatV1=StatV1;
/** 🪪️ The identity string of one file: size, modification time, inode, execute classification and link target. */
export const snapshotFingerprintV1=(stat:StatV1):string=>snapshotIdentityV1(stat.size,stat.mtimeNs,stat.ino,stat.executable,stat.link);
/** 🔬️ Reads the identity of one file or link without following it; nothing when it is gone. */
export const snapshotStatV1=(path:string):StatV1|undefined=>{
 try{const stat=lstatSync(path,{bigint:true}) as BigIntStats;return {size:stat.size,mtimeNs:stat.mtimeNs,ino:stat.ino,executable:stat.isFile()&&snapshotExecutableV1(stat.mode),...stat.isSymbolicLink()?{link:readlinkSync(path)}:{}};}catch{return undefined;}
};

/** 🚷️ Whether a directory or file name never belongs to the closure: the declared excluded segments and the roster of names that are never build inputs (the one list of the build graph: ignored output a peer, a test or a tool fills while a command reads).
 * @see ../🕸️graph/🧭️roster/🧬️schema/🔣️.json */
const replicaStagingNameV1=new RegExp(inventory.definitions.ReplicaStagingName.pattern,"u");
export const snapshotExcludedV1=(name:string,directory:boolean,limits:SnapshotPolicyV1=rules):boolean=>limits.excludedSegments.includes(name)||(directory?neverInputDirectoryV1(name):NEVER_INPUT_V1.fileInfixes.some(infix=>name.includes(infix))||replicaStagingNameV1.exec(name)?.[0]===name);

/** 🫚️ The top-level folders the Cargo workspaces of a checkout reach: the root manifest and every manifest at the first level are read, and from there every workspace member (a trailing `/*` lists its folder) and every path dependency, transitively through the manifests of those folders; a folder that holds a package is a source root whatever the policy lists, so no workspace can name a package the snapshot never copied.
 * @see https://doc.rust-lang.org/cargo/reference/workspaces.html */
export function snapshotWorkspaceRootsV1(root:string,limits:SnapshotPolicyV1=rules):readonly string[]{
 const found=new Set<string>(),seen=new Set<string>(),stack:string[]=[""];
 const text=(directory:string):string|undefined=>{try{return readFileSync(join(root,directory,"Cargo.toml"),"utf8");}catch{return undefined;}};
 const children=(directory:string):string[]=>{try{return readdirSync(join(root,directory),{withFileTypes:true}).filter(entry=>entry.isDirectory()&&!snapshotExcludedV1(entry.name,true,limits)).map(entry=>entry.name);}catch{return [];}};
 for(const name of children(""))stack.push(name);
 while(stack.length){
  const directory=stack.pop()!;if(seen.has(directory))continue;seen.add(directory);
  const body=text(directory);if(body===undefined)continue;
  const targets=[...body.matchAll(/\bpath\s*=\s*"([^"]+)"/gu)].map(match=>match[1]!);
  for(const list of body.matchAll(/\bmembers\s*=\s*\[([^\]]*)\]/gu))for(const member of list[1]!.matchAll(/"([^"]+)"/gu))targets.push(member[1]!);
  for(const target of targets){
   if(target.endsWith(".rs"))continue;
   const wild=target.endsWith("/*"),relativePath=normalize(join(directory,wild?target.slice(0,-2):target)).split(sep).join("/");
   if(relativePath===""||relativePath.startsWith("..")||isAbsolute(relativePath))continue;
   const top=relativePath.split("/")[0]!;
   if(top==="."||snapshotExcludedV1(top,true,limits))continue;
   if(!limits.rustRoots.includes(top))found.add(top);
   if(wild)for(const name of children(relativePath))stack.push(relativePath+"/"+name);else stack.push(relativePath);
  }
 }
 for(const name of snapshotDependencyScopeRootsV1(root,limits))if(!limits.rustRoots.includes(name))found.add(name);
 const top=new Set(children(""));return [...found].filter(name=>top.has(name)).sort();
}

/** 📦️ The top-level folders the lock check reads as dependency scopes (the owner directories the root manifest declares): it reads each scope's manifest, its lock and every member manifest, and the frozen install reads the same files, so a snapshot holds each scope whole and never only the files its graph happened to touch.
 * @see ../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/📋️inputs/🟦️.ts */
export function snapshotDependencyScopeRootsV1(root:string,limits:SnapshotPolicyV1=rules):readonly string[]{
 let manifest;try{manifest=readJavascriptLockManifestV1(join(root,"package.json"));}catch{return [];}
 return javascriptLockOwnerDirectoriesV1(root,manifest).filter(name=>name!=="."&&!name.startsWith(".")&&!snapshotExcludedV1(name,true,limits));
}

/** 🧮️ The policy with the roots the Cargo workspaces reach and the dependency scopes the lock check reads added to the declared ones: the one limit set the listing, the journal filter and the closure key read. */
export function snapshotEffectiveLimitsV1(root:string,limits:SnapshotPolicyV1=rules):SnapshotPolicyV1{
 if(effectiveV1.has(limits))return limits;
 return snapshotLimitsWithRootsV1(limits,snapshotWorkspaceRootsV1(root,limits));
}
const effectiveV1=new WeakSet<object>();

/** 🧮️ The policy with roots that are already known (the persistent snapshot saved them with its state), marked as effective so no later listing reads the Cargo and lock manifests of every top folder again (2.7 s on a loaded machine, once per advance). */
export function snapshotLimitsWithRootsV1(limits:SnapshotPolicyV1,roots:readonly string[]):SnapshotPolicyV1{
 const effective={...limits,roots:[...new Set([...limits.roots,...roots])]} as SnapshotPolicyV1;
 effectiveV1.add(effective);return effective;
}

function* snapshotDirectoryPathsV1(root:string,path:string,limits:SnapshotPolicyV1,descend?:(path:string)=>boolean):Generator<string|undefined>{
 const stack=[path];
 while(stack.length){
  yield undefined;
  const directory=stack.pop()!;let entries;
  try{entries=readdirSync(join(root,directory),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   if(snapshotExcludedV1(entry.name,entry.isDirectory(),limits))continue;
   const child=directory===""?entry.name:directory+"/"+entry.name;
   if(entry.isDirectory()){if(descend===undefined||descend(child))stack.push(child);}
   else yield child;
  }
 }
}

/** 🧺️ Visits the admitted entries below one physical source directory. */
export function snapshotWalkDirectoryV1(root:string,path:string,limits:SnapshotPolicyV1,visit:(path:string)=>void,descend?:(path:string)=>boolean):void{
 for(const child of snapshotDirectoryPathsV1(root,path,limits,descend))if(child!==undefined)visit(child);
}

const inventoryRequestV1=(root:string,heavy:readonly string[],limits:SnapshotPolicyV1)=>{
 const effective=profilePhaseV1("snapshot.closure.roots",()=>snapshotEffectiveLimitsV1(root,limits));
 const compare=process.platform==="win32"?(path:string)=>{const stat=snapshotStatV1(join(root,path));return stat&&snapshotFingerprintV1(stat);}:undefined;
 return {effective,compare,request:{root,roots:effective.roots,rustRoots:limits.rustRoots,rootInputs:limits.rootInputs,excludedSegments:limits.excludedSegments,heavyMembers:heavy}};
};

/** 🛰️ Observes the same source roster for snapshot admission and whole-checkout verdicts. */
export async function snapshotObservedFilesV1(root:string,heavy:readonly string[],limits:SnapshotPolicyV1,signal?:AbortSignal):Promise<ReadonlyMap<string,StatV1|string>>{
 signal?.throwIfAborted();
 const {effective,compare,request}=inventoryRequestV1(root,heavy,limits);
 const native=await snapshotNativeFingerprintsV1(request,signal,compare);
 signal?.throwIfAborted();
 return native??snapshotEnumerateYieldingV1(root,heavy,effective,signal);
}

/** 🔍️ Uses a held lane's physical manifest to return only the changed paths. */
export function snapshotLeasedDeltaV1(root:string,heavy:readonly string[],limits:SnapshotPolicyV1,cut:string,signal?:AbortSignal){
 const {request,compare}=inventoryRequestV1(root,heavy,limits);
 return snapshotNativeDeltaV1(request,cut,signal,compare);
}

async function snapshotChangesV1(root:string,heavy:readonly string[],limits:SnapshotPolicyV1,signal:AbortSignal|undefined,entriesOf:()=>SnapshotCaptureEntriesV1,cut?:string,adjustments?:SnapshotAdjustmentsV1,progress?:SnapshotProgressV1,empty=false):Promise<{todo:string[];gone:string[]}>{
 const {request,compare,effective}=inventoryRequestV1(root,heavy,limits);
 if(cut){
  const delta=await snapshotNativeDeltaV1(request,cut,signal,compare,undefined,adjustments,progress);
  if(delta)return delta;
 }
 if(empty){
  const paths=await snapshotNativePathsV1(request,signal,compare,undefined,progress);
  if(paths)return {todo:paths,gone:[]};
 }
 const live=(empty?undefined:await snapshotNativeFingerprintsV1(request,signal,compare,undefined,progress))??await snapshotEnumerateYieldingV1(root,heavy,effective,signal,progress);
 signal?.throwIfAborted();
 return profilePhaseV1("snapshot.closure.delta",()=>{
  const entries=entriesOf(),todo:string[]=[],gone:string[]=[];
  for(const [path,stat] of live)if(entries.get(path)?.[0]!==(typeof stat==="string"?stat:snapshotFingerprintV1(stat)))todo.push(path);
  for(const path of entries.paths())if(!live.has(path))gone.push(path);
  return {todo,gone};
 });
}

function* snapshotSourcePathsV1(root:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1):Generator<string|undefined>{
 for(const name of snapshotEffectiveLimitsV1(root,limits).roots)yield* snapshotDirectoryPathsV1(root,name,limits);
 for(const name of limits.rustRoots){
  let children;try{children=readdirSync(join(root,name),{withFileTypes:true});}catch{continue;}
  for(const child of children){
   if(heavyMembers.includes(child.name)||snapshotExcludedV1(child.name,child.isDirectory(),limits))continue;
   const path=name+"/"+child.name;
   if(child.isDirectory())yield* snapshotDirectoryPathsV1(root,path,limits);else yield path;
  }
 }
}

function snapshotRecordPathV1(root:string,path:string|undefined,found:Map<string,StatV1>):void{
 if(path===undefined)return;
 const stat=snapshotStatV1(join(root,path));
 if(stat!==undefined)found.set(path,stat);
}

function snapshotFinishInventoryV1(root:string,limits:SnapshotPolicyV1,found:Map<string,StatV1>):void{
 for(const path of limits.rootInputs){
  const parent=join(root,dirname(path));let info;try{info=lstatSync(parent);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}
  if(info.isSymbolicLink()||!info.isDirectory())throw refuseBuildV1("invalid","snapshot.physical-cargo-configuration-directory-required");
  const full=join(root,path);let entry;try{entry=lstatSync(full);}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}
  if(!entry.isFile()&&!entry.isSymbolicLink())throw refuseBuildV1("invalid","snapshot.physical-cargo-configuration-file-required");
  const stat=snapshotStatV1(full);if(stat===undefined)throw refuseBuildV1("failed","snapshot.cargo-configuration-changed-during-inventory");found.set(path,stat);
 }
 const top=(()=>{try{return readdirSync(root,{withFileTypes:true});}catch{return [];}})();
 for(const entry of top)if(entry.isFile()){const stat=snapshotStatV1(join(root,entry.name));if(stat!==undefined)found.set(entry.name,stat);}
}

/** 🔭️ Lists the source closure of a checkout with the identity of every file (size, modification time, inode, link target): the declared roots, the members of the Rust roots except the heavy ones the workspace links, and the files of the root; the excluded folders never enter. */
export function snapshotEnumerateV1(root:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules):ReadonlyMap<string,StatV1>{
 const found=new Map<string,StatV1>();
 for(const path of snapshotSourcePathsV1(root,heavyMembers,limits))snapshotRecordPathV1(root,path,found);
 snapshotFinishInventoryV1(root,limits,found);
 return found;
}

async function snapshotEnumerateYieldingV1(root:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1,signal?:AbortSignal,progress?:SnapshotProgressV1):Promise<ReadonlyMap<string,StatV1>>{
 const found=new Map<string,StatV1>();
 let visited=0,settled=0;
 for(const path of snapshotSourcePathsV1(root,heavyMembers,limits)){
  snapshotRecordPathV1(root,path,found);
  if(path!==undefined)settled++;
  if(++visited%128===0){
   await new Promise<void>(resolve=>setImmediate(resolve));
   signal?.throwIfAborted();
   progress?.(settled);settled=0;
  }
 }
 signal?.throwIfAborted();
 snapshotFinishInventoryV1(root,limits,found);
 progress?.(settled);
 return found;
}

/** 🧊️ Removes the links a lane still holds into the live tree under a Rust root where the closure now holds real files (a member that is no longer heavy): a frozen snapshot never points into the live tree, and a copy through such a link would write the live tree. */
export function snapshotThawLinksV1(directory:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules,owns?:(path:string)=>boolean):void{
 for(const parent of new Set(limits.rootInputs.map(path=>dirname(path)))){let info;try{info=lstatSync(join(directory,parent));}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")continue;throw error;}if(info.isSymbolicLink()||!info.isDirectory())throw refuseBuildV1("invalid","snapshot.physical-snapshot-cargo-configuration-directory-required");}
 for(const top of (()=>{try{return readdirSync(directory,{withFileTypes:true});}catch{return [];}})())if(top.isSymbolicLink()&&owns?.(top.name+"/Cargo.toml"))unlinkSync(join(directory,top.name));
 for(const name of limits.rustRoots){
  let children;try{children=readdirSync(join(directory,name),{withFileTypes:true});}catch{continue;}
  for(const child of children)if(child.isSymbolicLink()&&!heavyMembers.includes(child.name)&&!snapshotExcludedV1(child.name,false,limits)&&!owns?.(name+"/"+child.name))rmSync(join(directory,name,child.name),{force:true});
 }
}

const sameStat=(left:BigIntStats,right:BigIntStats):boolean=>left.size===right.size&&left.mtimeNs===right.mtimeNs&&left.ctimeNs===right.ctimeNs&&left.ino===right.ino&&left.mode===right.mode;

/** 🪞️ Atomically copies a stable source, retaining its execute classification and never replacing the lane on a concurrent change. */
export function snapshotCopyFileV1(liveRoot:string,snapshotRoot:string,path:string,retries:number,afterCopy?:(path:string)=>void):string|null|undefined{
 const from=join(liveRoot,path),to=snapshotOwnPathV1(snapshotRoot,path);
 for(let attempt=0;attempt<retries;attempt++){
  let before:BigIntStats;try{before=lstatSync(from,{bigint:true}) as BigIntStats;}catch{return null;}
  mkdirSync(dirname(to),{recursive:true});const temporary=`${to}.snapshot-${process.pid}-${randomBytes(8).toString("hex")}`;
  let target:string|undefined;
  try{
   if(before.isSymbolicLink()){target=readlinkSync(from);const inside=snapshotInsideTargetV1(liveRoot,target);symlinkSync(inside===undefined?target:join(snapshotRoot,inside),temporary);}
   else{copyFileSync(from,temporary,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);if(process.platform!=="win32")chmodSync(temporary,Number(before.mode)&0o777);}
  }catch{rmSync(temporary,{force:true});continue;}
  try{afterCopy?.(path);}catch(error){rmSync(temporary,{force:true});throw error;}
  let after:BigIntStats;try{after=lstatSync(from,{bigint:true}) as BigIntStats;}catch{rmSync(temporary,{force:true});return null;}
  if(sameStat(before,after)&&(!before.isSymbolicLink()||readlinkSync(from)===target)){renameSync(temporary,to);return snapshotFingerprintV1({size:after.size,mtimeNs:after.mtimeNs,ino:after.ino,executable:after.isFile()&&snapshotExecutableV1(after.mode),...target===undefined?{}:{link:target}});}
  rmSync(temporary,{force:true});
 }
 return undefined;
}

/** 🧲️ A file captured by the bounded convergence rule: its identity as the snapshot records it (the one before the read when the file moved while it was read, so any later listing differing from it copies the file again) and whether it kept moving through every attempt (`churned`: the latest complete version is held and the caller records it). */
export type SnapshotConvergedCopyV1=Readonly<{print:string;churned:boolean}>;

/** 🎚️ Copies one live file under the bounded convergence rule (`snapshotConvergeV1`): at most `attempts` reads, the first whose identity did not move is published; when every attempt saw the file move, the latest complete read is published instead of nothing and reported as churned. Nothing when the file is absent, `undefined` only when no attempt produced a complete copy (the caller requeues the path). Never waits for the file to be quiet.
 * @see ./🎚️convergence/🟦️.ts */
export function snapshotCopyConvergedV1(liveRoot:string,snapshotRoot:string,path:string,attempts:number,afterCopy?:(path:string)=>void):SnapshotConvergedCopyV1|null|undefined{
 const from=join(liveRoot,path),to=snapshotOwnPathV1(snapshotRoot,path),seen:SnapshotObservationV1[]=[];
 const printOf=(stat:BigIntStats,target?:string)=>snapshotFingerprintV1({size:stat.size,mtimeNs:stat.mtimeNs,ino:stat.ino,executable:stat.isFile()&&snapshotExecutableV1(stat.mode),...target===undefined?{}:{link:target}});
 let latest:{temporary:string;print:string}|undefined;
 const discard=():void=>{if(latest!==undefined)rmSync(latest.temporary,{force:true});latest=undefined;};
 for(let attempt=0;attempt<attempts;attempt++){
  let before:BigIntStats;try{before=lstatSync(from,{bigint:true}) as BigIntStats;}catch{discard();return null;}
  mkdirSync(dirname(to),{recursive:true});const temporary=`${to}.snapshot-${process.pid}-${randomBytes(8).toString("hex")}`;
  let target:string|undefined;
  try{
   if(before.isSymbolicLink()){target=readlinkSync(from);const inside=snapshotInsideTargetV1(liveRoot,target);symlinkSync(inside===undefined?target:join(snapshotRoot,inside),temporary);}
   else{copyFileSync(from,temporary,constants.COPYFILE_FICLONE|constants.COPYFILE_EXCL);if(process.platform!=="win32")chmodSync(temporary,Number(before.mode)&0o777);}
  }catch{rmSync(temporary,{force:true});seen.push("torn");continue;}
  try{afterCopy?.(path);}catch(error){rmSync(temporary,{force:true});discard();throw error;}
  let after:BigIntStats;try{after=lstatSync(from,{bigint:true}) as BigIntStats;}catch{rmSync(temporary,{force:true});discard();return null;}
  if(sameStat(before,after)&&(!before.isSymbolicLink()||readlinkSync(from)===target)){discard();renameSync(temporary,to);return {print:printOf(after,target),churned:false};}
  let held:bigint|undefined;try{held=before.isSymbolicLink()?before.size:(lstatSync(temporary,{bigint:true}) as BigIntStats).size;}catch{}
  if(held!==undefined&&(held===before.size||held===after.size)){discard();latest={temporary,print:printOf(before,target)};seen.push("moved");}
  else{rmSync(temporary,{force:true});seen.push("torn");}
 }
 const verdict=snapshotConvergeV1(seen,attempts);
 if(verdict.outcome==="churned"&&latest!==undefined){renameSync(latest.temporary,to);return {print:latest.print,churned:true};}
 discard();
 return undefined;
}

function snapshotCopyUnhandledV1(source:string,target:string,path:string,retries:number,churned?:(path:string)=>void):string|undefined|null{
 const parts=path.split("/");
 if(parts.some(part=>!part||part==="."||part==="..")||isAbsolute(path))return undefined;
 for(const root of [source,target]){
  let parent=root;
  for(const part of parts.slice(0,-1)){
   parent=join(parent,part);
   const info=lstatSync(parent,{throwIfNoEntry:false});
   if(!info&&root===target)break;
   if(!info?.isDirectory()||info.isSymbolicLink())return undefined;
  }
 }
 const leaf=lstatSync(join(source,path),{throwIfNoEntry:false});
 if(!leaf)return null;
 if(!leaf.isSymbolicLink()&&!leaf.isFile())return undefined;
 const result=snapshotCopyConvergedV1(source,target,path,retries);
 if(result?.churned)churned?.(path);
 return result===null||result===undefined?result:result.print;
}

export const snapshotWriteAtomicV1=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);};
const writeAtomic=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);};
/** 📖️ Reads a held manifest without changing the descriptor position, so it remains reusable. */
function heldManifestBytesV1(descriptor:number):Buffer{
 const info=fstatSync(descriptor);
 if(!info.isFile()||!Number.isSafeInteger(info.size)||info.size<0)throw refuseBuildV1("invalid","snapshot.physical-snapshot-manifest-required");
 const bytes=Buffer.alloc(info.size);
 for(let offset=0;offset<bytes.length;){
  const count=readSync(descriptor,bytes,offset,bytes.length-offset,offset);
  if(count===0)throw refuseBuildV1("failed","snapshot.incomplete-snapshot-manifest");
  offset+=count;
 }
 if(fstatSync(descriptor).size!==info.size)throw refuseBuildV1("failed","snapshot.snapshot-manifest-changed");
 return bytes;
}
const heldManifestTextV1=(descriptor:number):string=>heldManifestBytesV1(descriptor).toString("utf8");

const storedManifest=(path:string|number):ManifestV1|undefined=>{
 try{
  const text=typeof path==="string"?readFileSync(path,"utf8"):heldManifestTextV1(path);
  const value=JSON.parse(text) as ManifestV1;
  if(value.version===1&&value.open===false&&value.entries!==null&&typeof value.entries==="object"&&!Array.isArray(value.entries)){
   Object.setPrototypeOf(value.entries,null);return value;
  }
 }catch{}
 return undefined;
};

/** 🗜️ Requires the closed physical manifest as packed bytes: one buffer and a few bytes of index per file instead of a path string, an array and two strings per file; `entries` maps each path to its identity string and content hash. */
export function snapshotRequirePackedManifestV1(path:string|number):Readonly<{entries:PackedTableV1;digest:()=>string}>{
 try{
  const bytes=typeof path==="string"?readFileSync(path):heldManifestBytesV1(path);
  const {scalars,tables}=packedDocumentV1(bytes,{entries:"pair"});
  if(scalars.get("version")===1&&scalars.get("open")===false)return {entries:tables.entries,digest:()=>createHash("sha256").update(bytes).digest("hex")};
 }catch(error){if(isRepoErrorOfV1(error,BUILD_TEXTS_V1,"snapshot.invalid-packed-json-table"))throw refuseBuildV1("invalid","snapshot.invalid-snapshot-entry");}
 throw refuseBuildV1("invalid","snapshot.closed-snapshot-manifest-required");
}

const readManifest=(path:string):ManifestV1=>storedManifest(path)??{version:1,open:false,entries:Object.create(null)};
export const snapshotReadManifestV1=readManifest;

/** 🔏️ Requires the closed physical manifest held by an already admitted snapshot lane. */
export function snapshotRequireManifestV1(path:string|number):ManifestV1{
 const manifest=storedManifest(path);
 if(!manifest)throw refuseBuildV1("invalid","snapshot.closed-snapshot-manifest-required");
 return manifest;
}

/** #️⃣ Hashes canonically ordered source paths and content, including executable classification when physical fingerprints are available. */
export function snapshotDigestV1(hashes:ReadonlyMap<string,string>,prints?:ReadonlyMap<string,string>):string{
 return snapshotDigestRowsV1([...hashes.keys()],path=>{
  const hash=hashes.get(path)!;
  if(!prints)return hash;
  const fingerprint=prints.get(path);
  if(fingerprint===undefined)throw refuseBuildV1("invalid","snapshot.source-fingerprint-required");
  return snapshotDigestValueV1(hash,snapshotFingerprintExecutableV1(fingerprint));
 }).digest;
}

/** 🔗️ The target a link of a snapshot must have in a tree below `to`: a link that pointed into the live root points into that tree, any other keeps its target. Takes the hash of a link entry (`link:@root/…`). */
export const snapshotLinkTargetV1=(hash:string,to:string):string|undefined=>hash.startsWith("link:@root/")?join(to,hash.slice("link:@root/".length)):undefined;

/** 📸️ Captures the source closure of a checkout as a consistent snapshot: files are copied one by one, atomically and only when they did not move during the copy; the closure is listed again and whatever moved is copied again until one listing equals the copy (one moment) or the declared rounds end (then the cut is reported inconsistent with examples). A snapshot of the same lane is refreshed in place, so only changed files are copied and the compiler's incremental state survives; the lane lease is held for the whole capture (`snapshot-lane-busy` when another live command holds it). */
export async function snapshotCaptureV1(request:Readonly<{root:string;lane:string;mode?:SnapshotModeV1}>,ports:SnapshotPortsV1={},limits:SnapshotPolicyV1=rules):Promise<SnapshotReceiptV1>{
 const base=ports.base??await snapshotBaseV1(resolve(request.root));
 return snapshotLeaseGuardV1(base,request.lane,limits.storage.lockSuffix,async()=>{
  const comparison=join(base,request.lane+limits.storage.lockSuffix,"comparison");
  try{return await withSnapshotScratchEntriesV1(dirname(comparison),fresh=>captureLaneV1(request,{...ports,base},limits,comparison,fresh));}
  finally{rmSync(comparison,{force:true});}
 });
}

function materializeEntriesV1(packed:PackedTableV1|undefined):ManifestV1["entries"]{
 const entries:ManifestV1["entries"]=Object.create(null);
 if(packed)for(const [path,print,hash] of packed.rows())entries[path]=[print!,hash];
 return entries;
}

/** 🔁️ The paths of the previous round that still differ from what the snapshot holds: a later round of the bounded convergence looks only at the files it copied, never at the whole tree again, so its cost follows the churn and not the size of the checkout. */
function snapshotRecheckV1(root:string,paths:readonly string[],entries:SnapshotCaptureEntriesV1):{todo:string[];gone:string[]}{
 const todo:string[]=[],gone:string[]=[];
 for(const path of paths){
  const live=snapshotStatV1(join(root,path)),held=entries.get(path);
  if(live===undefined){if(held!==undefined)gone.push(path);}
  else if(held?.[0]!==snapshotFingerprintV1(live))todo.push(path);
 }
 return {todo,gone};
}

async function captureLaneV1(request:Readonly<{root:string;lane:string;mode?:SnapshotModeV1}>,ports:SnapshotPortsV1,limits:SnapshotPolicyV1,comparison:string,fresh:()=>Promise<SnapshotCaptureEntriesV1>):Promise<SnapshotReceiptV1>{
 const now=ports.now??Date.now,sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>setTimeout(done,milliseconds))),began=now(),root=resolve(request.root),base=ports.base??await snapshotBaseV1(root);
 const directory=resolve(base,request.lane),manifestPath=join(base,request.lane+"."+limits.storage.manifestFile);
 const heavy=ports.heavyMembers??await heavyMembersV1();
 const packed=profilePhaseV1("snapshot.manifest.read",()=>{try{return snapshotRequirePackedManifestV1(manifestPath).entries;}catch{return undefined;}});
 let live:SnapshotCaptureEntriesV1|undefined;
 const entriesOf=():SnapshotCaptureEntriesV1=>live??=snapshotRecordCaptureEntriesV1(materializeEntriesV1(packed));
 const established=existsSync(directory)&&packed!==undefined&&packed.size!==0;
 let open=false;
 const beginMutation=()=>{if(!open){writeAtomic(manifestPath,JSON.stringify({version:1,open:true,entries:{}}));open=true;}};
 const progressPath=join(base,request.lane+".progress.jsonl");
 let resumed=false;
 if(!established){
  ports.signal?.throwIfAborted();beginMutation();
  live=await fresh();
  const scratch=live;
  resumed=existsSync(directory)&&await snapshotReplayProgressV1(progressPath,([path,fingerprint,digest,mtime])=>{
   scratch.set(path,[fingerprint,digest],mtime);
  },ports.signal);
  if(resumed)await snapshotVerifyTreeV1(directory,scratch,snapshotRemoveFileV1,ports.signal);
  else{
   if(scratch.size)live=await fresh();
   rmSync(progressPath,{force:true});
   rmSync(directory,{recursive:true,force:true});
   try{
    const seeded=await snapshotSeedV1(base,request.lane,directory,ports,limits);
    if(seeded)live=snapshotRecordCaptureEntriesV1(seeded.entries);
   }catch{
    await removeSnapshotDirectory(directory,{recursive:true,force:true});
    ports.signal?.throwIfAborted();
   }
  }
 }else rmSync(progressPath,{force:true});
 const whole=!established&&(resumed||live!.size===0);
 let toldAt=-Infinity;
 let adjustments:Map<string,string|null>|undefined;
 mkdirSync(directory,{recursive:true});snapshotThawLinksV1(directory,heavy,limits,path=>live===undefined?packed!.find(path)>=0:live.has(path));
 let copied=0,removed=0,rounds=0,consistent=false,moved:string[]=[],lastGraphQuiet=true,recheck:readonly string[]|undefined;
 const unsettled=new Set<string>();
 for(let round=1;round<=limits.capture.maximumRounds;round++){
  if(ports.signal?.aborted)throw Error("snapshot-cancelled");
  ports.beforeRound?.(round);rounds=round;
  const cut=adjustments?comparison:established&&!open?manifestPath:undefined;
  const {todo,gone}=recheck===undefined?await snapshotChangesV1(root,heavy,limits,ports.signal,entriesOf,cut,adjustments,ports.progress,round===1&&!established&&live!.size===0):snapshotRecheckV1(root,recheck,entriesOf());
  if(round===1){
   const incomplete=await snapshotUnmaterializedEntriesV1(directory,live?.rows()??packed!.rows(),ports.signal,ports.progress);
   if(incomplete.length){
    const planned=new Set([...todo,...gone]);
    for(const path of incomplete)if(!planned.has(path))todo.push(path);
   }
  }
  if(!todo.length&&!gone.length){consistent=true;moved=[];break;}
  if(established&&!open&&todo.length+gone.length<=snapshotAdjustmentLimitV1){
   rmSync(comparison,{force:true});
   try{linkSync(manifestPath,comparison);adjustments=new Map();}catch{}
  }
  beginMutation();
  const entries=entriesOf();
  let mutations=0;
  for(const path of gone){
   ports.signal?.throwIfAborted();
   snapshotRemoveFileV1(directory,path);entries.forget(path);removed++;
   if(++mutations%128===0){await new Promise<void>(resolve=>setImmediate(resolve));ports.signal?.throwIfAborted();ports.progress?.(128);}
  }
  ports.progress?.(mutations%128);
  if(todo.length)await profilePhaseV1("snapshot.capture.copy",()=>withSnapshotProgressJournalV1(whole?progressPath:undefined,async append=>{
   let native=todo.length>=64&&!ports.afterCopy,hashed=0,done=0;
   const kept=whole&&round===1?entries.size-todo.filter(path=>entries.has(path)).length:0;
   const tell=()=>{if(whole&&round===1&&(done===todo.length||now()-toldAt>=limits.capture.waitReportSeconds*1000)){toldAt=now();ports.wait?.({reason:"rebuild",seconds:Math.round((toldAt-began)/1000),count:kept+done,total:kept+todo.length});}};
   tell();
   for(let start=0;start<todo.length;start+=snapshotCopyMaximumV1){
    const paths=todo.slice(start,start+snapshotCopyMaximumV1);
    const results=native?await snapshotBatchCopyV1(root,directory,paths,limits.capture.fileRetries,ports.signal):undefined;
    native=results!==undefined;
    for(const [index,path] of paths.entries()){
     ports.signal?.throwIfAborted();
     const value=results?.[index];
     const converged=value===undefined?snapshotCopyConvergedV1(root,directory,path,limits.capture.fileRetries,ports.afterCopy):undefined;
     if(converged?.churned||value===undefined&&converged===undefined)unsettled.add(path);
     const result=value===undefined?converged===null||converged===undefined?converged:converged.print
      :value===false?snapshotCopyUnhandledV1(root,directory,path,limits.capture.fileRetries,churned=>unsettled.add(churned)):value;
     if(result===null||result===undefined)entries.forget(path);
     else{
      const entry=typeof result==="string"?[result,null] as const:result;
       entries.set(path,entry);
      if(typeof result!=="string")hashed++;
      copied++;
      append?.([path,...entry,String(lstatSync(join(directory,path),{bigint:true}).mtimeNs)]);
     }
     if(++mutations%128===0)await new Promise<void>(resolve=>setImmediate(resolve));
    }
    ports.signal?.throwIfAborted();
    ports.progress?.(paths.length);
    done+=paths.length;tell();
   }
   if(hashed)profileMarkV1("snapshot.capture.native-copy-hashes",String(hashed));
  }));
  if(adjustments){
   for(const paths of [gone,todo]){
    for(const path of paths){
     adjustments.set(path,entries.get(path)?.[0]??null);
     if(adjustments.size>snapshotAdjustmentLimitV1){adjustments=undefined;break;}
    }
    if(!adjustments)break;
   }
  }
  if(round===limits.capture.maximumRounds)lastGraphQuiet=snapshotGraphQuietV1(todo)&&snapshotGraphQuietV1(gone);
  moved=todo;recheck=todo;ports.changed?.(todo,gone);
  if(round<limits.capture.maximumRounds){
   ports.wait?.({reason:"file-churn",seconds:Math.round((now()-began)/1000),count:todo.length,first:todo[0]});
   await profilePhaseV1("snapshot.capture.backoff",()=>sleep(limits.capture.backoffMilliseconds));
  }
 }
 if(live!==undefined||packed!.hasNull(1)){
  const entries=entriesOf(),paths=entries.unknownHashPaths();
  if(!paths[Symbol.iterator]().next().done){
   beginMutation();
   await profilePhaseV1("snapshot.capture.hash-fill",()=>snapshotFillHashesV1(directory,root,entries,entries.unknownHashPaths(),ports.signal,ports.progress,ports.environment));
  }
 }
 await profilePhaseV1("snapshot.links",()=> (ports.link??defaultLinkV1)(root,directory));
 ports.signal?.throwIfAborted();
 if(open)await profilePhaseV1("snapshot.manifest.publish",()=>publishClosedSnapshotManifestV1(manifestPath,entriesOf().publicationRows(),ports.signal));
 rmSync(progressPath,{force:true});
 const {digest,files}=await profilePhaseV1("snapshot.manifest.digest",()=>snapshotSealedDigestV1(manifestPath,()=>entriesOf().digestRows(),ports.signal));
 const graphDigest=snapshotGraphDigestV1(live?graphRowsOfCaptureV1(live.rows()):graphRowsOfPackedV1(packed!)),receipt:SnapshotReceiptV1={version:1,digest,files,copied,removed,rounds,consistent,graphDigest,graphConsistent:consistent||lastGraphQuiet,...consistent?{}:{moved:moved.slice(0,limits.capture.movedExamples)},seconds:Math.round((now()-began)/10)/100,liveRoot:root,snapshotRoot:directory,mode:request.mode??"root"};
 return Object.freeze(receipt);
}

/** 🌱️ Starts a new lane from the newest lane nobody holds: one copy-on-write clone of its folder (APFS clone, reflink, plain copy elsewhere) and its manifest, so the capture that follows copies only what changed since that lane's cut instead of every file of the closure. Nothing when no such lane exists. */
export async function snapshotSeedV1(base:string,lane:string,directory:string,ports:Pick<SnapshotPortsV1,"admit"|"clone"|"cloning"|"signal"|"progress">={},limits:SnapshotPolicyV1=rules):Promise<ManifestV1|undefined>{
 ports.signal?.throwIfAborted();
 const suffix="."+limits.storage.manifestFile;let names:string[];
 try{names=readdirSync(base).filter(name=>name.endsWith(suffix)).map(name=>name.slice(0,-suffix.length));}catch{return undefined;}
 const donors=names.filter(name=>name!==lane).map(name=>({name,at:statSync(join(base,name+suffix),{throwIfNoEntry:false})?.mtimeMs??0})).sort((a,b)=>b.at-a.at);
 for(const donor of donors){
  ports.signal?.throwIfAborted();
  const release=await snapshotLeaseTakeV1(base,donor.name,limits.storage.lockSuffix,process.pid,false);
  if(release===undefined)continue;
  try{
   if(!existsSync(join(base,donor.name)))continue;
   const manifest=storedManifest(join(base,donor.name+suffix));
   if(!manifest)continue;
   const files=Object.keys(manifest.entries).length;
   if(!files)continue;
   ports.cloning?.(lane,files,"donor",donor.name);
   await ports.admit?.(files,ports.signal);
   mkdirSync(dirname(directory),{recursive:true});
   await (ports.clone??(async(source,target,signal)=>{const {snapshotCloneTreeV1}=await import("./🪟️copy/🟦️.ts");await snapshotCloneTreeV1(source,target,signal,{progress:ports.progress});}))(join(base,donor.name),directory,ports.signal);
   ports.signal?.throwIfAborted();
   for(const [path,row] of Object.entries(manifest.entries)){const target=snapshotLinkTargetV1(row[1]??"",directory);if(target!==undefined){const own=snapshotOwnPathV1(directory,path);rmSync(own,{force:true});mkdirSync(dirname(own),{recursive:true});symlinkSync(target,own);}}
   return manifest;
  }finally{release();}
 }
 return undefined;
}

const heavyMembersV1=async():Promise<readonly string[]>=>{
 const {readLandPolicyV1}=await import("../🚉️land/🟦️.ts");
 return readLandPolicyV1().overlay.heavyMembers;
};

const defaultLinkV1=async(liveRoot:string,snapshotRoot:string):Promise<void>=>{
 const {landLinkWorkspaceV1}=await import("../🚉️land/🪟️overlay/🟦️.ts");
 await landLinkWorkspaceV1(liveRoot,snapshotRoot);
};

/** 🧾️ Reads the receipt of the snapshot a command runs on (from the receipt file named in its environment), for result writers that add `sourceSnapshot` to their output; nothing when the command runs live. */
export function snapshotReceiptOfV1(environment:NodeJS.ProcessEnv,limits:SnapshotPolicyV1=rules):SnapshotReceiptV1|undefined{
 const file=environment[limits.environment.receipt];
 if(file===undefined)return undefined;
 try{const value=JSON.parse(readFileSync(file,"utf8"));return validateSnapshotReceiptV1(value).length?undefined:value as SnapshotReceiptV1;}catch{return undefined;}
}

/** 🧺️ Reobserves only the authored source inventory of an original digest snapshot. */
export async function snapshotPublicationMembershipV1(root:string,environment:NodeJS.ProcessEnv,signal?:AbortSignal):Promise<import("./📜️manifest/🟦️.ts").ManifestMembershipV1>{
 const file=environment.SEMIO_INPUT_MANIFEST,marker=environment[rules.environment.marker],receiptFile=environment[rules.environment.receipt];
 if(!file?.endsWith(".execution.json")||receiptFile!==file.slice(0,-".execution.json".length)+".receipt.json")throw refuseBuildV1("invalid","snapshot.original-publication-snapshot-receipt-required");
 const receipt=snapshotReceiptOfV1(environment);
 if(!receipt?.consistent||receipt.mode!=="digest"||receipt.liveRoot!==root||receipt.digest!==marker)throw refuseBuildV1("invalid","snapshot.original-publication-digest-snapshot-required");
 const inventory=await snapshotObservedFilesV1(root,await heavyMembersV1(),rules,signal);
 return {source:receipt.digest,paths:inventory.keys()};
}

/** 🔤️ The notice lines of a receipt in the chosen languages. */
export function snapshotNoticesV1(receipt:SnapshotReceiptV1,languages:readonly ("en"|"de")[]):readonly string[]{
 const digest=receipt.digest.slice(0,19);
 return languages.map(language=>receipt.consistent?snapshotTextV1(language,receipt.mode==="digest"?"capture.done.digest":"capture.done",{digest,files:receipt.files,copied:receipt.copied,removed:receipt.removed,rounds:receipt.rounds,seconds:receipt.seconds}):snapshotTextV1(language,"capture.inconsistent",{digest,moved:receipt.moved?.length??0,first:receipt.moved?.[0]??"-"}));
}

/** 🧭️ What one command run did: it ran in a child on the snapshot (with its exit code) or it continues in this process. */
export type SnapshotRunV1=Readonly<{kind:"spawned";code:number;receipt:SnapshotReceiptV1}>|Readonly<{kind:"inline";receipt?:SnapshotReceiptV1;finish?:(signal?:AbortSignal)=>Promise<void>}>;

/** 🪨️ The heavy member of a Rust root (or heavy top folder) that holds a working directory, nothing when it holds none. The lane links such a member to the live tree instead of copying it, so a process whose working directory is inside it resolves that directory to a live path (the operating system reports the physical one) and no path of the lane can be taken relative to the lane root: a command started there runs on the live tree and only reports the digest.
 * @see ../🚉️land/🔣️.json `overlay.heavyMembers` */
export function snapshotHeavyMemberOfV1(root:string,cwd:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules):string|undefined{
 const parts=relative(resolve(root),resolve(cwd)).split(/[\\/]/u);
 if(parts[0]===".."||isAbsolute(parts[0]??""))return undefined;
 if(heavyMembers.includes(parts[0]!))return parts[0];
 return limits.rustRoots.includes(parts[0]!)&&parts[1]!==undefined&&heavyMembers.includes(parts[1])?parts[0]+"/"+parts[1]:undefined;
}

type SnapshotRunRequestV1=Readonly<{root:string;cwd:string;operation:readonly string[];mode:SnapshotModeV1;entry:string;arguments:readonly string[];environment:NodeJS.ProcessEnv;lane?:string;required?:boolean;extraPaths?:readonly string[];extraDirectories?:readonly string[];expectedDigest?:string;isolated?:boolean;publish?:readonly string[];retain?:import("./🔁️reuse/🟦️.ts").SnapshotRetainV1}>;
type SnapshotPreparedV1=Readonly<{kind:"prepared";run:()=>Promise<SnapshotRunV1>;discard:()=>Promise<void>}>;
type SnapshotPreparationV1=SnapshotRunV1|SnapshotPreparedV1;
type SnapshotRunPortsV1=SnapshotAdvancePortsV1&Readonly<{prepareCapacity?:SnapshotPreparationAdmissionV1;scopeRequest?:(request:SnapshotRunRequestV1)=>SnapshotRunRequestV1;verifySource?:(receipt:SnapshotReceiptV1,phase:"before"|"after",signal?:AbortSignal)=>Promise<void>;refreshing?:boolean}>;

/** 🎟️ An admission that ends after capture and manifest preparation, before the held snapshot starts its child. */
export type SnapshotPreparationAdmissionV1=<T>(body:(environment:NodeJS.ProcessEnv,signal?:AbortSignal)=>Promise<T>,signal?:AbortSignal)=>Promise<T>;

/** ▶️ Runs one command on a snapshot: captures it (a required execution source refuses failure; an optional capture may run live), then `root` mode starts the same command in a child whose checkout is the snapshot, with the live root, the digest and the receipt file in its environment (it neither captures again nor restarts on a peer edit: nothing it reads moves), forwards cancellation, and prints the digest of the result at the end; `digest` mode keeps the command in this process and binds it to the digest and to the snapshot folder, which its graph read takes as the tree to read (the frame of its plan request names both) while the lane stays leased until `finish`. */
export async function snapshotRunV1(asked:SnapshotRunRequestV1,ports:SnapshotRunPortsV1={},limits:SnapshotPolicyV1=rules):Promise<SnapshotRunV1>{
 const admit=asked.mode==="root"&&!snapshotOverlayRootV1(asked.root)?ports.prepareCapacity:undefined;
 let phase:SnapshotPreparationV1|undefined,completed=false;
 const prepare=async(environment:NodeJS.ProcessEnv,signal?:AbortSignal)=>{
  if(admit)signal?.throwIfAborted();
  phase=await snapshotPrepareRunV1(ports.scopeRequest?.(asked)??asked,{...ports,signal},limits,environment,ports.signal);
  if(admit)signal?.throwIfAborted();
  return phase;
 };
 try{
  const result=admit?await admit(prepare,ports.signal):await prepare({},ports.signal);
  if(admit)ports.signal?.throwIfAborted();
  const outcome=result.kind==="prepared"?await result.run():result;
  completed=true;return outcome;
 }finally{
  if(phase?.kind==="prepared")await phase.discard();
  else if(!completed&&phase?.kind==="inline")await phase.finish?.(AbortSignal.abort(ports.signal?.reason)).catch(()=>undefined);
 }
}

async function snapshotPrepareRunV1(asked:SnapshotRunRequestV1,ports:SnapshotRunPortsV1,limits:SnapshotPolicyV1,preparationEnvironment:NodeJS.ProcessEnv,executionSignal:AbortSignal|undefined):Promise<SnapshotPreparationV1>{
 const terminalRequest=snapshotTerminalRequestOfV1(asked.environment),terminalDirectory=asked.environment.SEMIO_TEST_ARTIFACT_DIR;
 await snapshotRequireRemoteStoreV1(asked);
 if(asked.isolated||asked.expectedDigest!==undefined){
  const base=ports.base,inside=base===undefined?"":relative(resolve(asked.root),resolve(base));
  if(!asked.isolated||!/^sha256:[a-f0-9]{64}$/u.test(asked.expectedDigest??"")||asked.mode!=="root"||asked.environment.SEMIO_SOURCE_SNAPSHOT_FRESH!=="1"||ports.store!==undefined||base===undefined||!isAbsolute(base)||!inside||!(inside.startsWith(".."+sep)||isAbsolute(inside))||realpathSync(asked.root)!==resolve(asked.root))throw refuseBuildV1("invalid","snapshot.isolated-exact-source-snapshot-required");
  mkdirSync(base);
 }
 if(terminalRequest&&(asked.operation[0]!=="test-file"||asked.mode!=="root"||!terminalDirectory))throw refuseBuildV1("failed","snapshot.snapshot-terminal-receipt-requires-a-root-mode");
 if(snapshotOverlayRootV1(asked.root)){if(asked.required||ports.verifySource||terminalRequest||asked.environment.SEMIO_SOURCE_SNAPSHOT_FRESH==="1")throw refuseBuildV1("failed","snapshot.fresh-source-snapshot-is-unavailable-in-an");return {kind:"inline"};}
 const heavyMembers=ports.heavyMembers??await heavyMembersV1(),member=asked.mode==="root"?snapshotHeavyMemberOfV1(asked.root,asked.cwd,heavyMembers,limits):undefined,request={...asked,mode:member===undefined?asked.mode:"digest" as const};
 const notice=ports.notice??(line=>{process.stderr.write(line+"\n");}),languages=snapshotLanguagesV1(request.environment),names=limits.environment,environment=request.environment;
 const captureEnvironment=Object.keys(preparationEnvironment).length?{...environment,...preparationEnvironment}:environment;
 let activeSignal=ports.signal,activeEnvironment=captureEnvironment;
 const progress=ports.progress??(environment[snapshotProgressProtocolV1.environment]===snapshotProgressProtocolV1.enabled?createSnapshotProgressV1(notice):undefined);
 const fresh=terminalRequest!==undefined||environment.SEMIO_SOURCE_SNAPSHOT_FRESH==="1",required=fresh||asked.required===true||ports.verifySource!==undefined;
 if((asked.required||ports.verifySource)&&request.mode!=="root")throw refuseBuildV1("failed","snapshot.fresh-source-snapshot-required");
 if(terminalRequest&&request.mode!=="root")throw refuseBuildV1("failed","snapshot.snapshot-terminal-receipt-requires-an-immutable-root");
 let store=ports.store;
 if(store===undefined&&!asked.isolated){
  const{journalMachineV1,journalSettleV1}=await import("../📜️change-journal/🟦️.ts"),skipped=await journalSettleV1(request.root,captureEnvironment);
  if(skipped!==undefined)for(const language of languages)notice(snapshotTextV1(language,"store.skipped",{reason:skipped[language]}));
  store=journalMachineV1(request.root,environment)?.store;
 }
 if(member!==undefined)for(const language of languages)notice(snapshotTextV1(language,"heavy.live",{cwd:request.cwd,member}));
 if(environment[names.mode]==="digest"&&!fresh&&store===undefined){
  for(const language of languages)notice(snapshotTextV1(language,"base.absent"));
  return {kind:"inline"};
 }
 let base:string,taken:Awaited<ReturnType<typeof snapshotTakeLaneV1>>,receipt:SnapshotReceiptV1,retained:Extract<Awaited<ReturnType<typeof import("./🔁️reuse/🟦️.ts").snapshotReuseTakeV1>>,{kind:"reused"}>|undefined;
 try{
  base=ports.base??await snapshotBaseV1(request.root,environment);
  if(ports.base===undefined)snapshotMachineStateUnindexedV1(request.root);
  const retain=request.mode==="root"?asked.retain:undefined;
  if(retain?.pin!==undefined){
   const reuse=await import("./🔁️reuse/🟦️.ts"),answer=await reuse.snapshotReuseTakeV1(base,retain,request.mode,limits,ports.signal);
   if(answer.kind==="reused")retained=answer;
   else if(retain.explicit)throw reuse.snapshotReuseRefusalV1(languages,retain.task,answer);
   else for(const language of languages)notice(snapshotTextV1(language,"pin.recapture",{task:retain.task,reason:snapshotTextV1(language,`pin.reason.${answer.reason}`,answer.values)}));
  }
  const preferred=request.lane??environment[names.agent]??"repo";
  taken=retained!==undefined?{lane:retained.lane,busy:false,release:retained.release}:await snapshotTakeLaneV1(base,snapshotLaneNameV1(preferred)===limits.incremental.lane?"repo-"+limits.incremental.lane:preferred,limits);
 }catch(error){
  if(error instanceof SnapshotRefusalV1)throw error;
  for(const language of languages)notice(snapshotTextV1(language,required?"capture.refused":"capture.failed",{reason:String((error as Error).message??error).slice(0,200)}));
  if(required)throw error;
  return {kind:"inline"};
 }
 const build=fresh||environment[names.mode]==="on"||environment[names.mode]===undefined&&request.mode==="root"&&limits.defaultMode==="on";
 let cloning:{lane:string;files:number}|undefined;
 const admit=ports.admit??(async(files:number,signal?:AbortSignal)=>{const {waitForSnapshotLaneInodesV1}=await import("../🌡️host-capacity/💽️disk/🟦️.ts");await waitForSnapshotLaneInodesV1(captureEnvironment,files,{...signal===undefined?{}:{signal},workspace:request.root,write:notice});});
 const acquire=async(signal?:AbortSignal)=>(await import("./⏩️advance/🟦️.ts")).snapshotAcquireV1({root:request.root,lane:taken.lane,mode:request.mode,base,build},{...ports,environment:captureEnvironment,admit,wait:wait=>{ports.wait?.(wait);for(const language of languages)notice(snapshotTextV1(language,`wait.${wait.reason}` as "wait.base-queue"|"wait.base-readers"|"wait.file-churn"|"wait.rebuild",wait.reason==="file-churn"?{count:wait.count,seconds:wait.seconds,first:wait.first??"-"}:wait.reason==="rebuild"?{count:wait.count,total:wait.total??wait.count,seconds:wait.seconds}:{count:wait.count,seconds:wait.seconds}));},...signal===undefined?{}:{signal},progress,base,...store===undefined?{}:{store},extraPaths:request.extraPaths??[],extraDirectories:request.extraDirectories,fresh,cloning:(lane,files,reason,donor)=>{
  cloning={lane,files};
  for(const language of languages)notice(snapshotTextV1(language,"capture.clone",{lane,files,reason:snapshotTextV1(language,`capture.clone.reason.${reason}`,reason==="donor"?{donor:donor??""}:{})}));
  ports.cloning?.(lane,files,reason,donor);
 },clone:async(source,target,cloneSignal)=>{
  const planned=cloning;
  const clone=ports.clone??(async(source:string,target:string,signal?:AbortSignal)=>{const {snapshotCloneTreeV1}=await import("./🪟️copy/🟦️.ts");await snapshotCloneTreeV1(source,target,signal,{progress});});
  if(planned===undefined)return clone(source,target,cloneSignal);
  return snapshotCloneHeartbeatV1(()=>clone(source,target,cloneSignal),seconds=>{for(const language of languages)notice(snapshotTextV1(language,"capture.clone.wait",{...planned,seconds}));});
 }},limits);
 try{
  const {snapshotBasePathsV1}=await import("./⏩️advance/🟦️.ts");
  if(build&&store!==undefined&&!existsSync(snapshotBasePathsV1(base,limits).state))for(const language of languages)notice(snapshotTextV1(language,"base.building"));
  if(retained===undefined)for(const language of languages)notice(snapshotTextV1(language,"capture.begin",{command:request.operation[0]??""}));
  let got=retained?.receipt??await acquire();
  if(got!==undefined&&retained===undefined){
   const {settleModuleCutV1,readModuleMemoV1,writeModuleMemoV1}=await import("./🧱️module-cut/🟦️.ts"),{moduleNewestChangeV1}=await import("../🏛️sealed/📤️promotion/🟦️.ts");
   const memoFile=join(base,taken.lane+".imports.json"),before=readModuleMemoV1(memoFile),memo=new Map(before),{cargoNeedV1}=await import("../../⚡️caching/🦀️cargo/🎯️need/🟦️.ts"),cargo=cargoNeedV1({root:request.root,cwd:request.cwd,operation:request.operation},request.operation[0]==="cargo"?{selection:(await import("./🧊️frozen/📋️used/🟦️.ts")).snapshotCargoSelectionV1}:{});
   got=await profilePhaseV1("snapshot.module-cut.settle",()=>settleModuleCutV1({receipt:got!,reacquire:()=>acquire(),cargo,memo,newestChange:(root,files)=>moduleNewestChangeV1(root,files),...required?{inconsistent:(receipt:SnapshotReceiptV1)=>receipt.consistent?undefined:receipt.moved?.[0]??"."}:{},say:line=>notice(line),...ports.now===undefined?{}:{now:ports.now},...ports.sleep===undefined?{}:{sleep:ports.sleep},...ports.signal===undefined?{}:{signal:ports.signal}}));
   writeModuleMemoV1(memoFile,memo,before);
  }
  if(got===undefined){if(required)throw refuseBuildV1("invalid","snapshot.fresh-source-snapshot-required");taken.release();if(environment[names.mode]==="digest")for(const language of languages)notice(snapshotTextV1(language,"base.absent"));return {kind:"inline"};}
  if(required&&!got.consistent)throw refuseBuildV1("invalid","snapshot.consistent-fresh-source-snapshot-required");
  if(asked.expectedDigest!==undefined&&got.digest!==asked.expectedDigest)throw refuseBuildV1("invalid","snapshot.expected-source-snapshot-digest-does-not-match");
  receipt=got;
  if(asked.retain!==undefined&&request.mode==="root"){
   const digest=receipt.digest;
   if(retained!==undefined)for(const language of languages)notice(snapshotTextV1(language,"pin.reused",{digest,lane:taken.lane}));
   else try{
    (await import("./🔁️reuse/🟦️.ts")).snapshotReuseWriteV1(base,asked.retain.key,{version:1,task:asked.retain.task,roots:asked.retain.roots,digest,lane:taken.lane});
    for(const language of languages)notice(snapshotTextV1(language,"pin.recorded",{digest,task:asked.retain.task}));
   }catch{}
  }
 }catch(error){
  taken.release();
  if(ports.signal?.aborted)throw ports.signal.reason;
  for(const language of languages)notice(snapshotTextV1(language,required?"capture.refused":"capture.failed",{reason:String((error as Error).message??error).slice(0,200)}));
  if(required)throw error;
  return {kind:"inline"};
 }
 let handedOff=false,terminalPublished=false,terminalCompleted=false,goGrant:Awaited<ReturnType<typeof import("./🪪️go-grant/🟦️.ts").issueSnapshotGoGrantV1>>,siteGrant:Awaited<ReturnType<typeof import("./🪪️site-grant/🟦️.ts").issueSnapshotSiteGrantV1>>,flowGrant:Awaited<ReturnType<typeof import("./🪪️flow-grant/🟦️.ts").issueSnapshotFlowGrantV1>>,reference:ReturnType<typeof import("./🧊️frozen/🟦️.ts").snapshotHoldCutV1>|undefined;
 const discard=async()=>{try{if(terminalRequest){await discardSnapshotChildV1(terminalRequest,terminalDirectory!);if(!terminalCompleted)await discardSnapshotProvisionalV1(terminalRequest,terminalDirectory!,terminalPublished);}}finally{try{flowGrant?.close();}finally{try{siteGrant?.close();}finally{try{goGrant?.close();}finally{try{reference?.close();}finally{taken.release();}}}}}};
 try{
 const receiptFile=snapshotReceiptFileOfLaneV1(base,taken.lane),usedFile=join(base,".used",taken.lane);
 const bound:NodeJS.ProcessEnv={[names.marker]:receipt.digest,[names.liveRoot]:receipt.liveRoot,[names.receipt]:receiptFile};
 const frozen=await import("./🧊️frozen/🟦️.ts"),heavy=heavyMembers;
 const manifests=await import("./📜️manifest/🟦️.ts");
 let cut:ReturnType<typeof frozen.snapshotCutV1>|undefined;
 const manifestPath=join(base,taken.lane+"."+limits.storage.manifestFile);
 const admittedCut=()=>cut??=profilePhaseV1("snapshot.execution.cut",()=>reference?.read()??frozen.snapshotCutV1(base,taken.lane,limits));
 type SelectionV1=NonNullable<Awaited<ReturnType<typeof import("./🧊️frozen/🗂️selection/🟦️.ts").snapshotSelectedCutV1>>>;
 const manifestOf=async(known:readonly string[]|undefined,toolHash:string|undefined,selected?:SelectionV1):Promise<void>=>{
  const file=join(base,taken.lane+".execution.json");
  const input={sources:receipt.digest,used:known??[],toolchain:[process.version,toolHash??""].join(" "),flags:request.arguments};
  try{
   const {manifestSelectedEntriesV1,writeNativeManifestV1}=await import("./📜️manifest/🚪️worker/🟦️.ts");
   const native=()=>{
    if(known?.length)return writeNativeManifestV1(file,{...input,entries:manifestSelectedEntriesV1(selected??admittedCut(),known)},ports.signal);
    const writeCut=(path:string)=>writeNativeManifestV1(file,{...input,cut:path},ports.signal);
    return reference?reference.inspect(writeCut,ports.signal):writeCut(manifestPath);
   };
   const key=await profilePhaseV1("snapshot.execution.manifest",async()=>await native()
    ??manifests.manifestWriteV1(file,manifests.manifestCaptureV1({...input,cut:admittedCut().hashes})));
   Object.assign(bound,manifests.manifestEnvironmentV1(file,key));
  }catch(error){ports.signal?.throwIfAborted();throw Error(languages.map(language=>snapshotTextV1(language,"manifest.required",{})).join("\n"),{cause:error});}
 };
 if(request.mode==="digest"){
  writeAtomic(receiptFile,JSON.stringify(receipt));for(const line of snapshotNoticesV1(receipt,languages))notice(line);await manifestOf(undefined,undefined);Object.assign(environment,bound);
  const watch=frozen.snapshotWatchV1({liveRoot:receipt.liveRoot,base,files:receipt.files,manifest:manifestPath,command:request.operation[0]??"",digest:receipt.digest,heavyMembers:heavy,notice:(key,values)=>{for(const language of languages)notice(planningSnapshotTextV1(language,key,values));}},limits);
  let released=false,refreshed=false,refreshUsed=false;
  let replacementFinish:((signal?:AbortSignal)=>Promise<void>)|undefined;
  const release=()=>{if(!released){released=true;snapshotRefresherSetV1(receiptFile,undefined);taken.release();}};
  const exit=()=>{try{if(!refreshed)watch?.exit();}catch{}finally{release();}};
  if(request.operation[0]==="run"&&!asked.required&&asked.expectedDigest===undefined&&asked.retain===undefined&&!ports.refreshing){
   snapshotRefresherSetV1(receiptFile,async(signal,issuedEnvironment)=>{
    if(released||refreshUsed)return undefined;
    refreshUsed=true;signal?.throwIfAborted();
    const nextEnvironment:NodeJS.ProcessEnv={...environment,...issuedEnvironment,SEMIO_SOURCE_SNAPSHOT_FRESH:"1"};
    const keys=[names.marker,names.liveRoot,names.receipt,names.used,...Object.keys(manifests.manifestEnvironmentV1("",""))];
    for(const key of keys)delete nextEnvironment[key];
    const next=await snapshotRunV1({...asked,environment:nextEnvironment,lane:"retry-"+randomBytes(8).toString("hex")},{...ports,signal,refreshing:true},limits);
    if(next.kind!=="inline"||!next.receipt||!next.finish)return undefined;
    try{
     signal?.throwIfAborted();
     if(released){await next.finish(AbortSignal.abort()).catch(()=>undefined);return undefined;}
     for(const key of keys){if(nextEnvironment[key]===undefined)delete environment[key];else environment[key]=nextEnvironment[key];}
     replacementFinish=next.finish;refreshed=true;watch?.discard();
     return {digest:next.receipt.digest,root:next.receipt.snapshotRoot,...next.receipt.graphDigest===undefined?{}:{graph:next.receipt.graphDigest}};
    }catch(error){await next.finish(AbortSignal.abort(error)).catch(()=>undefined);throw error;}
   });
  }
  process.once("exit",exit);handedOff=true;
  return {kind:"inline",receipt,async finish(signal){
   if(released)return;
   try{if(replacementFinish)await replacementFinish(signal);else await watch?.finish(signal);}catch(error){
    for(const language of languages)notice(snapshotTextV1(language,"verdict.failed",{reason:String((error as Error).message??error).slice(0,200)}));
    if(fresh||signal?.aborted)throw error;
   }finally{process.off("exit",exit);release();}
  }};
 }
 snapshotRequireLeaseV1(taken.release,base,taken.lane,limits.storage.lockSuffix);
 reference=frozen.snapshotHoldCutV1(manifestPath);
 const within=(path:string):boolean=>path!==""&&!isAbsolute(path)&&path.split(sep)[0]!=="..";
 const cwd=join(receipt.snapshotRoot,relative(request.root,request.cwd)),inside=relative(request.root,request.entry),mapped=within(inside)?join(receipt.snapshotRoot,inside):request.entry;
 const entry=inside.split(sep).join("/");
 const unsealed=()=>Error(languages.map(language=>snapshotTextV1(language,"tool.unsealed",{entry})).join("\n"));
 let local:string|undefined;
 if(mapped!==request.entry){
  try{
   const physical=relative(realpathSync(receipt.snapshotRoot),realpathSync(mapped));
   if(!within(physical))throw unsealed();
   local=physical.split(sep).join("/");
  }catch{throw unsealed();}
 }
 rmSync(usedFile,{recursive:true,force:true});
 try{const {snapshotUsedOfOperationV1}=await import("./🧊️frozen/📋️used/🟦️.ts"),known=snapshotUsedOfOperationV1({root:receipt.snapshotRoot,cwd,operation:request.operation,arguments:request.arguments});if(known.length)frozen.snapshotRecordUsedV1({[names.used]:usedFile},known);}catch{}
 const known=frozen.snapshotReadUsedV1(usedFile)??[];
 const {snapshotSelectedCutV1}=await import("./🧊️frozen/🗂️selection/🟦️.ts");
 const selected=await reference.inspect(path=>snapshotSelectedCutV1(path,local?[...known,local]:known,limits.ownWrites.names,ports.signal),ports.signal);
 if(selected&&selected.files!==receipt.files)throw Error(languages.map(language=>snapshotTextV1(language,"manifest.required",{})).join("\n"));
 let tool:SnapshotToolV1|undefined;
 if(local!==undefined){
  const expected=(selected??admittedCut()).hashes.get(local);
  if(expected)tool=frozen.snapshotToolPinV1(receipt.snapshotRoot,entry);
  if(tool===undefined||tool.sha256!==expected)throw unsealed();
 }
 const sealed:SnapshotReceiptV1=tool===undefined?receipt:Object.freeze({...receipt,tool});
 writeAtomic(receiptFile,JSON.stringify(sealed));
 await manifestOf(known,tool?.sha256,selected);
 for(const line of snapshotNoticesV1(sealed,languages))notice(line);
 if(tool!==undefined)for(const language of languages)notice(snapshotTextV1(language,"tool.pinned",{entry:tool.entry,sha:tool.sha256.slice(0,12),runtime:tool.runtime}));
 let own:ReturnType<typeof frozen.snapshotFreezeOwnV1>|undefined;
 if(!asked.isolated)try{own=frozen.snapshotFreezeOwnV1({base,lane:taken.lane,snapshotRoot:receipt.snapshotRoot,...selected?{owned:selected.owned}:{cut:admittedCut()}},limits);}catch{}
 const nativeWire=environment.SEMIO_NATIVE_SOURCE_REQUEST;
 let native:Readonly<{request:import("../🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts").RemoteNativeSourceRequestV1;file:string;guard:Awaited<ReturnType<typeof import("../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/📸️held/🟦️.ts").beginHeldNativeV1>>}>|undefined;
 if(nativeWire!==undefined){
  if(!terminalRequest||terminalRequest.scope!=="held"||!terminalDirectory||request.operation[0]!=="test-file"||!environment.SEMIO_TEST_FILE_RESULT)throw refuseBuildV1("invalid","snapshot.owned-held-native-snapshot-invocation-required");
  const {remoteOperationProblemV1}=await import("../🌐️remote-execution/🚀️offload/🛰️remote-operation/📐️policy/🟦️.ts"),requested=JSON.parse(nativeWire);if(remoteOperationProblemV1("NativeSourceRequest",requested))throw refuseBuildV1("invalid","snapshot.closed-native-source-expectation-required");
  const at=request.arguments.indexOf("test-file"),{testFileArgumentsV1,resolveTestFilesV1,readCheckoutTestFilePolicyV1}=await import("../🔬️test-file/🟦️.ts");if(at<0)throw refuseBuildV1("invalid","snapshot.native-test-file-command-required");
  const options=testFileArgumentsV1(request.arguments.slice(at+1));if(!options.json||options.dryRun||options.affected||options.remoteOnly||options.files.length!==1)throw refuseBuildV1("invalid","snapshot.one-local-native-json-test-file-required");
  const files=resolveTestFilesV1(receipt.snapshotRoot,cwd,options.files,readCheckoutTestFilePolicyV1(receipt.snapshotRoot),receipt.liveRoot);if(files.length!==1)throw refuseBuildV1("invalid","snapshot.one-resolved-native-test-file-required");
  const file=files[0]!,measure=async()=>{
   const result=await reference!.inspect(async path=>{
    const manifest=openSync(path,"r");
    try{
     const input={root:receipt.snapshotRoot,cwd,file,receipt,manifest};
     if(ports.nativeSourceMeasure)return await ports.nativeSourceMeasure(input);
     const {selectedNativeSourceWorkerV1}=await import("../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🎯️selection/🧵️.ts");
     const {withSnapshotSourceFileReaderV1}=await import("./🧮️digest/📁️files/🟦️.ts");
     return await withSnapshotSourceFileReaderV1(activeEnvironment,"snapshot:held-cargo-source",read=>selectedNativeSourceWorkerV1(input,activeSignal,undefined,read));
    }finally{closeSync(manifest);}
   },activeSignal);
   if(!result)throw refuseBuildV1("failed","snapshot.held-snapshot-manifest-no-longer-bound");
   return result;
  };
  const {beginHeldNativeV1}=await import("../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/📸️held/🟦️.ts"),guard=await beginHeldNativeV1({request:requested,actual:{platform:process.platform,arch:process.arch},measure});native={request:requested,file,guard};
 }
 const startedMs=Date.now();
 const childArguments=request.operation[0]==="cargo"?(await import("./⏩️advance/🟦️.ts")).snapshotCargoChildArgumentsV1(request.root,receipt.snapshotRoot,request.arguments):request.arguments;
 const childEnvironment={...snapshotViewEnvironmentV1({digest:receipt.digest,liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,receiptFile},{...snapshotPreparationChildEnvironmentV1(environment),...bound}),[names.used]:usedFile};
  delete childEnvironment.SEMIO_SITE_SOURCE_LANE_GRANT;
   delete childEnvironment.SEMIO_FLOW_GENERATION_GRANT;
  if(request.operation[0]==="run"&&request.operation[1]?.startsWith("@semio-tech/framework-os-dev:build-local-site-")){
   const {issueSnapshotSiteGrantV1,snapshotSiteSelectionV1,SNAPSHOT_SITE_GRANT_ENVIRONMENT_V1}=await import("./🪪️site-grant/🟦️.ts");
   if(snapshotSiteSelectionV1(childArguments)){
    const signal=ports.signal??new AbortController().signal;
    siteGrant=await issueSnapshotSiteGrantV1({base,lane:taken.lane,release:taken.release,receipt:receiptFile,held:reference,args:childArguments,sourceDigest:sealed.digest,origin:sealed.liveRoot,signal});
    if(siteGrant)childEnvironment[SNAPSHOT_SITE_GRANT_ENVIRONMENT_V1]=siteGrant.holder;
     const {issueSnapshotFlowGrantV1,SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1}=await import("./🪪️flow-grant/🟦️.ts");
     flowGrant=await issueSnapshotFlowGrantV1({base,lane:taken.lane,release:taken.release,receipt:receiptFile,held:reference,args:childArguments,sourceDigest:sealed.digest,origin:sealed.liveRoot,signal});
     if(flowGrant)childEnvironment[SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1]=flowGrant.holder;
   }
  }
 if(request.operation[0]==="run"&&request.operation[1]==="@semio-tech/repo-launcher-go:test"){
  const {issueSnapshotGoGrantV1,snapshotGoGrantEnvironmentV1,snapshotGoGrantSelectionV1}=await import("./🪪️go-grant/🟦️.ts");
  delete childEnvironment[snapshotGoGrantEnvironmentV1];
  const selection=snapshotGoGrantSelectionV1(childArguments),signal=ports.signal??new AbortController().signal;
  if(selection){
   goGrant=await issueSnapshotGoGrantV1({base,lane:taken.lane,release:taken.release,receipt:receiptFile,held:reference,selection,sourceDigest:sealed.digest,origin:sealed.liveRoot,signal})
    .catch(()=>{signal.throwIfAborted();return undefined;});
   if(goGrant)childEnvironment[snapshotGoGrantEnvironmentV1]=goGrant.holder;
  }
 }
 const [executable,argv,bootstrapEnvironment]=bootstrapRepoCommandV1(receipt.snapshotRoot,[mapped,...childArguments],childEnvironment,ports.repoCommand??(tool?[process.execPath]:undefined));
 const localPreparation=preparationEnvironment.SEMIO_HOST_CAPACITY_GRANT!==undefined&&preparationEnvironment.SEMIO_HOST_CAPACITY_GRANT!==(snapshotPreparationGrantOfV1(environment)??environment).SEMIO_HOST_CAPACITY_GRANT;
 if(localPreparation&&cut){cut=undefined;reference.dropRead();}
 const run=async():Promise<SnapshotRunV1>=>{
 activeSignal=executionSignal;activeEnvironment=environment;
 const verifySource=async(phase:"before"|"after")=>{
  snapshotRequireLeaseV1(taken.release,base,taken.lane,limits.storage.lockSuffix);
  if(ports.verifySource){
   await ports.verifySource(receipt,phase,executionSignal);
   executionSignal?.throwIfAborted();
   snapshotRequireLeaseV1(taken.release,base,taken.lane,limits.storage.lockSuffix);
  }
 };
 await verifySource("before");
 const continuation=snapshotContinuationPinV1(environment,bootstrapEnvironment);
 let code:number;
 try{
 const child=spawn(executable,argv,{cwd:existsSync(cwd)?cwd:receipt.snapshotRoot,env:continuation.environment,stdio:"inherit",windowsHide:true});
 const forward=(signal:NodeJS.Signals)=>()=>{child.kill(signal);};
 const stop=()=>{child.kill("SIGTERM");};
 if(ports.stop?.aborted)stop();else ports.stop?.addEventListener("abort",stop,{once:true});
 const handlers:[NodeJS.Signals,()=>void][]=(["SIGINT","SIGTERM"] as NodeJS.Signals[]).map(signal=>[signal,forward(signal)]);
 for(const [signal,handler] of handlers)process.on(signal,handler);
 code=await new Promise<number>(done=>{child.on("error",()=>done(127));child.on("close",(status,signal)=>done(status??(signal==="SIGINT"?130:143)));});
 for(const [signal,handler] of handlers)process.off(signal,handler);
 ports.stop?.removeEventListener("abort",stop);
 }finally{continuation.release();}
 await verifySource("after");
 let publishFailed=false;
 try{
  const adoption=own===undefined?undefined:frozen.snapshotAdoptOwnV1({liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,frozen:own},limits);
  const written=new Map(adoption?.adopted);
  if(code===0&&asked.publish?.length)try{
   const {snapshotPublishOutputsV1}=await import("./🎯️source/🟦️.ts"),publication=snapshotPublishOutputsV1({liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,outputs:asked.publish});
   for(const [path,hash] of publication.published)written.set(path,hash);
   for(const output of asked.publish)if(!anyOf(admittedCut().prints.keys(),path=>path===output||path.startsWith(output+"/")))rmSync(snapshotOwnPathV1(receipt.snapshotRoot,output),{recursive:true,force:true});
   for(const language of languages)notice(snapshotTextV1(language,"output.published",{files:publication.published.size,removed:publication.removed.length}));
  }catch(error){for(const language of languages)notice(snapshotTextV1(language,"output.failed",{reason:String((error as Error)?.message??error).slice(0,200),lane:taken.lane}));publishFailed=true;}
  if(adoption!==undefined&&adoption.adopted.size)for(const language of languages)notice(snapshotTextV1(language,"own.adopted",{files:[...adoption.adopted.keys()].join(", ")}));
  if(adoption!==undefined&&adoption.conflicts.length)for(const language of languages)notice(snapshotTextV1(language,"own.conflict",{files:adoption.conflicts.join(", ")}));
  const blessed=await import("./🥂️bless/🟦️.ts"),blessSwitch=code===0&&!asked.isolated?blessed.snapshotBlessSwitchV1(environment):undefined;
  if(blessSwitch!==undefined)try{
   const result=blessed.snapshotBlessWritebackV1({liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,heavyMembers:heavy,sinceMs:startedMs,frozen:admittedCut().prints,roots:[...snapshotEffectiveLimitsV1(receipt.liveRoot,limits).roots,...limits.rustRoots]},limits);
   for(const [path,hash] of result.published)written.set(path,hash);
   const list=(paths:Iterable<string>)=>[...paths].slice(0,limits.bless.examples).join(", ");
   for(const language of languages){
    if(result.published.size)notice(snapshotTextV1(language,"bless.published",{switch:blessSwitch,files:result.published.size,list:[...result.published.keys()].join(", ")}));
    else if(!result.conflicts.length&&!result.refused.length)notice(snapshotTextV1(language,"bless.none",{switch:blessSwitch}));
    if(result.conflicts.length)notice(snapshotTextV1(language,"bless.conflict",{list:list(result.conflicts)}));
    if(result.refused.length)notice(snapshotTextV1(language,"bless.refused",{list:list(result.refused)}));
   }
   if(result.conflicts.length||result.refused.length)publishFailed=true;
  }catch(error){for(const language of languages)notice(snapshotTextV1(language,"bless.failed",{reason:String((error as Error)?.message??error).slice(0,200)}));publishFailed=true;}
  const cancelled=code===130||code===143||ports.stop?.aborted===true||activeSignal?.aborted===true,verdict=cancelled?undefined:await frozen.snapshotJudgeV1({liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,usedFile,adopted:written,readCut:admittedCut,files:receipt.files,reference,heavyMembers:heavy,environment},limits,activeSignal);
  if(verdict===undefined)for(const language of languages)notice(snapshotTextV1(language,"verdict.cancelled",{}));
  else if(verdict.kind==="valid")for(const language of languages)notice(snapshotTextV1(language,"verdict.valid",{used:verdict.used}));
  else for(const language of languages)notice(snapshotTextV1(language,"verdict.void",{changed:verdict.changed.length,used:verdict.used,first:verdict.changed[0]??"-"}));
  if(terminalRequest){
   const held=reference?.read();if(!held||anyOf(held.hashes.values(),value=>typeof value!=="string")||snapshotDigestV1(held.hashes as ReadonlyMap<string,string>,held.prints)!==receipt.digest||adoption?.conflicts.length)throw refuseBuildV1("invalid","snapshot.held-snapshot-terminal-identity-differs");
   const after=native?await native.guard.finish():undefined;
   const terminal=await publishSnapshotTerminalV1(terminalRequest,terminalDirectory!,receipt,code);terminalPublished=true;
   if(native&&after){const path=resolve(environment.SEMIO_TEST_FILE_RESULT!),directory=resolve(terminalDirectory!);if(dirname(path)!==directory)throw refuseBuildV1("invalid","snapshot.owned-native-result-directory-required");const info=lstatSync(path);if(!info.isFile()||info.isSymbolicLink()||info.nlink!==1||info.size>16777216)throw refuseBuildV1("invalid","snapshot.bounded-native-test-result-required");const result=readFileSync(path,"utf8"),{admitNativeSourceEvidenceV1}=await import("../🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️native-source/🟦️.ts"),evidence=admitNativeSourceEvidenceV1({request:native.request,nonce:terminalRequest.token,file:native.file,before:native.guard.before,after,actual:{platform:process.platform,arch:process.arch},terminal,result,status:code});writeFileSync(join(directory,"snapshot-native-"+terminalRequest.token+".json"),JSON.stringify(evidence),{flag:"wx",mode:0o600});}
  }
  if(verdict!==undefined)frozen.snapshotLedgerAppendV1(join(base,limits.ledger.file),{version:1,atMs:Date.now(),command:request.operation[0]??"",digest:receipt.digest,...tool===undefined?{}:{tool:tool.sha256},verdict:verdict.kind,used:verdict.used,changed:verdict.changed.length,...verdict.changed.length?{first:verdict.changed.slice(0,limits.ledger.firstExamples)}:{},adopted:adoption?.adopted.size??0,conflicts:adoption?.conflicts.length??0,seconds:Math.round((Date.now()-startedMs)/10)/100},limits);
 }catch(error){
  if(!activeSignal?.aborted)for(const language of languages)notice(snapshotTextV1(language,"verdict.failed",{reason:String((error as Error)?.message??error)}));
  if(required)throw error;
 }
 try{await snapshotPruneIdleV1(base,Date.now(),limits);await snapshotPruneOrphansV1(dirname(dirname(base)),Date.now(),limits);}catch{}
 for(const language of languages)notice(snapshotTextV1(language,"run.report",{digest:receipt.digest.slice(0,19),mode:request.mode}));
 terminalCompleted=true;return {kind:"spawned",code:code||(publishFailed?1:0),receipt:sealed};
 };
 handedOff=true;return {kind:"prepared",run,discard};
 }finally{if(!handedOff)await discard();}
}
