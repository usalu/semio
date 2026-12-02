import {spawn,spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,writeFileSync,type BigIntStats} from "node:fs";
import {basename,dirname,isAbsolute,join,normalize,relative,resolve,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {MACHINE_STATE_PROTOCOL_V1,machineStateDirectoryV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {snapshotTextV1} from "./📖️texts/🟦️.ts";
import {snapshotLeaseGuardV1,snapshotLeaseOwnerV1,snapshotLeaseSweepV1,snapshotLeaseTakeV1} from "./🔒️lease/🟦️.ts";
import {neverInputDirectoryV1,NEVER_INPUT_V1} from "../🕸️graph/🧭️roster/🟨️.mjs";
import type {SnapshotAdvancePortsV1} from "./⏩️advance/🟦️.ts";

/** 📐️ The closed policy of the source snapshot: which commands run on it, the roots it copies, the capture bounds and where it lives.
 * @see ./🧬️schema/🔣️.json */
export type SnapshotPolicyV1=Readonly<typeof policy>;
/** 🎚️ `root`: the command runs with the snapshot as its checkout; `digest`: it runs on the live tree and only reports the digest of a consistent cut (commands bound to the managed workspaces of the live checkout). */
export type SnapshotModeV1="root"|"digest";
/** 🧾️ What one capture produced and what a result reports: the digest of the content, the counts, whether the cut is one moment and where it lives. */
export type SnapshotReceiptV1=Readonly<{version:1;digest:string;files:number;copied:number;removed:number;rounds:number;consistent:boolean;moved?:readonly string[];seconds:number;liveRoot:string;snapshotRoot:string;mode:SnapshotModeV1;generation?:number;via?:"journal"|"listing";lagSeconds?:number;pending?:number;tool?:SnapshotToolV1}>;
/** 📌️ The tool code a snapshot run is pinned to: the entry the child runs (checkout-relative, `/`), the SHA-256 of its bytes in the snapshot and the runtime that runs it. */
export type SnapshotToolV1=Readonly<{entry:string;sha256:string;runtime:string}>;
/** 🔌️ The seams of a capture; tests replace them, the defaults touch the real tree. */
export type SnapshotPortsV1=Readonly<{
 now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>;signal?:AbortSignal;base?:string;heavyMembers?:readonly string[];
 beforeRound?:(round:number)=>void;afterCopy?:(path:string)=>void;changed?:(copied:readonly string[],removed:readonly string[])=>void;
 link?:(liveRoot:string,snapshotRoot:string)=>Promise<void>;
 clone?:(source:string,target:string)=>Promise<void>;
 notice?:(line:string)=>void;
}>;

const rules=policy as SnapshotPolicyV1;
type StatV1=Readonly<{size:bigint;mtimeNs:bigint;ino:bigint;link?:string}>;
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

/** 🎯️ The mode a command line runs in, or nothing when it runs live. `SEMIO_SOURCE_SNAPSHOT_MODE`: `off` runs live; `digest` only reports the digest of the persistent snapshot when this machine has one (no first full capture is ever paid for it); `on` runs the commands of the policy on their snapshot (`root` mode: the command in a child whose checkout is the pinned lane root; `digest` commands stay in this process) and builds the persistent snapshot when it is missing. Unset, the policy's `defaultMode` decides for the commands that run in `root` mode (`on`: they run frozen) and every other command reports its digest. Never a command started inside a snapshot run. */
export function snapshotDueV1(operation:readonly string[],environment:NodeJS.ProcessEnv,limits:SnapshotPolicyV1=rules):SnapshotModeV1|undefined{
 const names=limits.environment,choice=environment[names.mode];
 if(environment[names.marker]!==undefined||choice==="off"||choice==="0"||choice==="false")return undefined;
 if(operation.some(word=>word==="--help"||word==="-h"||word==="--dry-run"))return undefined;
 const mode=(limits.commands as Record<string,SnapshotModeV1>)[operation[0]??""];
 if(mode===undefined)return undefined;
 if(choice==="on")return mode;
 if(choice==="digest")return "digest";
 return limits.defaultMode==="on"?mode:"digest";
}

export type SnapshotStatV1=StatV1;
/** 🪪️ The identity string of one file: size, modification time (ns), inode and link target. */
export const snapshotFingerprintV1=(stat:StatV1):string=>`${stat.size}:${stat.mtimeNs}:${stat.ino}:${stat.link??""}`;
/** 🔬️ Reads the identity of one file or link without following it; nothing when it is gone. */
export const snapshotStatV1=(path:string):StatV1|undefined=>{
 try{const stat=lstatSync(path,{bigint:true}) as BigIntStats;return {size:stat.size,mtimeNs:stat.mtimeNs,ino:stat.ino,...stat.isSymbolicLink()?{link:readlinkSync(path)}:{}};}catch{return undefined;}
};

/** 🚷️ Whether a directory or file name never belongs to the closure: the declared excluded segments and the roster of names that are never build inputs (the one list of the build graph: ignored output a peer, a test or a tool fills while a command reads).
 * @see ../🕸️graph/🧭️roster/🧬️schema/🔣️.json */
export const snapshotExcludedV1=(name:string,directory:boolean,limits:SnapshotPolicyV1=rules):boolean=>limits.excludedSegments.includes(name)||(directory?neverInputDirectoryV1(name):NEVER_INPUT_V1.fileInfixes.some(infix=>name.includes(infix)));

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
 const top=new Set(children(""));return [...found].filter(name=>top.has(name)).sort();
}

/** 🧮️ The policy with the roots the Cargo workspaces reach added to the declared ones: the one limit set the listing, the journal filter and the closure key read. */
export function snapshotEffectiveLimitsV1(root:string,limits:SnapshotPolicyV1=rules):SnapshotPolicyV1{
 if(effectiveV1.has(limits))return limits;
 const effective={...limits,roots:[...new Set([...limits.roots,...snapshotWorkspaceRootsV1(root,limits)])]} as SnapshotPolicyV1;
 effectiveV1.add(effective);return effective;
}
const effectiveV1=new WeakSet<object>();

/** 🧺️ Visits the admitted entries below one physical source directory. */
export function snapshotWalkDirectoryV1(root:string,path:string,limits:SnapshotPolicyV1,visit:(path:string)=>void,descend?:(path:string)=>boolean):void{
 const stack=[path];
 while(stack.length){
  const directory=stack.pop()!;let entries;
  try{entries=readdirSync(join(root,directory),{withFileTypes:true});}catch{continue;}
  for(const entry of entries){
   if(snapshotExcludedV1(entry.name,entry.isDirectory(),limits))continue;
   const child=directory===""?entry.name:directory+"/"+entry.name;
   if(entry.isDirectory()){if(descend===undefined||descend(child))stack.push(child);}
   else visit(child);
  }
 }
}

/** 🔭️ Lists the source closure of a checkout with the identity of every file (size, modification time, inode, link target): the declared roots, the members of the Rust roots except the heavy ones the workspace links, and the files of the root; the excluded folders never enter. */
export function snapshotEnumerateV1(root:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules):ReadonlyMap<string,StatV1>{
 const found=new Map<string,StatV1>(),walk=(path:string)=>snapshotWalkDirectoryV1(root,path,limits,file=>{const stat=snapshotStatV1(join(root,file));if(stat!==undefined)found.set(file,stat);});
 for(const name of snapshotEffectiveLimitsV1(root,limits).roots)walk(name);
 for(const name of limits.rustRoots){
  let children;try{children=readdirSync(join(root,name),{withFileTypes:true});}catch{continue;}
  for(const child of children){
   if(heavyMembers.includes(child.name)||snapshotExcludedV1(child.name,child.isDirectory(),limits))continue;
   const path=name+"/"+child.name;
   if(child.isDirectory())walk(path);else{const stat=snapshotStatV1(join(root,path));if(stat!==undefined)found.set(path,stat);}
  }
 }
 const top=(()=>{try{return readdirSync(root,{withFileTypes:true});}catch{return [];}})();
 for(const entry of top)if(entry.isFile()){const stat=snapshotStatV1(join(root,entry.name));if(stat!==undefined)found.set(entry.name,stat);}
 return found;
}

/** 🧊️ Removes the links a lane still holds into the live tree under a Rust root where the closure now holds real files (a member that is no longer heavy): a frozen snapshot never points into the live tree, and a copy through such a link would write the live tree. */
export function snapshotThawLinksV1(directory:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules):void{
 for(const name of limits.rustRoots){
  let children;try{children=readdirSync(join(directory,name),{withFileTypes:true});}catch{continue;}
  for(const child of children)if(child.isSymbolicLink()&&!heavyMembers.includes(child.name)&&!snapshotExcludedV1(child.name,false,limits))rmSync(join(directory,name,child.name),{force:true});
 }
}

const sameStat=(left:BigIntStats,right:BigIntStats):boolean=>left.size===right.size&&left.mtimeNs===right.mtimeNs&&left.ino===right.ino;

/** 🪞️ Copies one file of the live tree into the snapshot, atomically (a hidden temporary file, then a rename) and only when the file did not move while it was copied; a copy-on-write clone where the file system can. Returns the identity of what was copied, `null` when the file is gone and `undefined` when it kept moving. */
export function snapshotCopyFileV1(liveRoot:string,snapshotRoot:string,path:string,retries:number,afterCopy?:(path:string)=>void):string|null|undefined{
 const from=join(liveRoot,path),to=join(snapshotRoot,path);
 for(let attempt=0;attempt<retries;attempt++){
  let before:BigIntStats;
  try{before=lstatSync(from,{bigint:true}) as BigIntStats;}catch{return null;}
  mkdirSync(dirname(to),{recursive:true});
  if(before.isSymbolicLink()){
   const target=readlinkSync(from),inside=isAbsolute(target)&&!relative(liveRoot,target).startsWith("..")&&!isAbsolute(relative(liveRoot,target));
   rmSync(to,{force:true});symlinkSync(inside?join(snapshotRoot,relative(liveRoot,target)):target,to);
   return snapshotFingerprintV1({size:before.size,mtimeNs:before.mtimeNs,ino:before.ino,link:target});
  }
  const temporary=`${to}.snapshot-${process.pid}`;
  try{copyFileSync(from,temporary,constants.COPYFILE_FICLONE);}catch{rmSync(temporary,{force:true});continue;}
  afterCopy?.(path);
  let after:BigIntStats;
  try{after=lstatSync(from,{bigint:true}) as BigIntStats;}catch{rmSync(temporary,{force:true});return null;}
  if(sameStat(before,after)){renameSync(temporary,to);return snapshotFingerprintV1({size:after.size,mtimeNs:after.mtimeNs,ino:after.ino});}
  rmSync(temporary,{force:true});
 }
 return undefined;
}

export const snapshotWriteAtomicV1=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);};
const writeAtomic=(path:string,text:string):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,text);renameSync(temporary,path);};
export const snapshotLaneNameV1=(lane:string):string=>lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"")||"lane";
const laneName=(lane:string):string=>lane.replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"")||"lane";

/** 🗂️ The short folder that holds the snapshots of one checkout (below the root of the `repo land` overlays, so a socket path in it stays short): `<overlay base>/s`. */
export async function snapshotBaseV1(root:string,environment:NodeJS.ProcessEnv=process.env,limits:SnapshotPolicyV1=rules):Promise<string>{
 const {landOverlayBaseV1}=await import("../🚉️land/🟦️.ts");
 return join(landOverlayBaseV1(root,environment),limits.storage.directory);
}

/** 🔒️ Takes the lease of the snapshot folder of a lane for one command: a lane another live command holds yields the first free numbered lane of the pool (`<lane>-2` ... up to the declared number of lanes, reused by later commands so each keeps its incremental state and its cheap journal refresh), the pid-named lane only when all are held. The lease belongs to the process and ends with the release (a crashed owner's lease is reclaimed by the next taker), and nothing removes or rewrites a lane while its lease is held.
 * @see ./🔒️lease/🟦️.ts */
export function snapshotTakeLaneV1(base:string,lane:string,limits:SnapshotPolicyV1=rules,pid:number=process.pid):Readonly<{lane:string;busy:boolean;release:()=>void}>{
 const suffix=limits.storage.lockSuffix,first=laneName(lane);
 let name=first,busy=false,release=snapshotLeaseTakeV1(base,first,suffix,pid);
 if(release===undefined){
  busy=true;
  for(let index=2;index<=limits.storage.maximumLanes&&release===undefined;index++){name=`${first}-${index}`;release=snapshotLeaseTakeV1(base,name,suffix,pid);}
  if(release===undefined){name=`${first}-${pid}`;release=snapshotLeaseTakeV1(base,name,suffix,pid);}
 }
 return {lane:name,busy,release:release??(()=>{})};
}

/** 🧹️ Removes the snapshots nobody holds: older than the declared hours (by the newest of the lane's manifest, generation file and receipt), then the oldest beyond the declared number of lanes. A snapshot is removed only while its lease is taken for the removal, so a lane a live command holds is never removed, and a lane taken a moment after the listing is left alone.
 * @see ./🔒️lease/🟦️.ts */
export function snapshotPruneV1(base:string,nowMs:number,limits:SnapshotPolicyV1=rules):readonly string[]{
 const gone:string[]=[],suffix=limits.storage.lockSuffix,files=[limits.storage.manifestFile,"lane.json","receipt.json","used.json"],names=(()=>{try{return readdirSync(base);}catch{return [];}})();
 snapshotLeaseSweepV1(base,nowMs);
 const lanes=names.filter(name=>!name.startsWith(".")&&!name.endsWith(suffix)&&!name.endsWith(".json")&&statSync(join(base,name),{throwIfNoEntry:false})?.isDirectory()===true);
 const rows=lanes.filter(name=>snapshotLeaseOwnerV1(base,name,suffix)===undefined).map(name=>({name,at:Math.max(0,...files.map(file=>statSync(join(base,name+"."+file),{throwIfNoEntry:false})?.mtimeMs??0))})).sort((a,b)=>a.at-b.at);
 const surplus=Math.max(0,lanes.length-limits.storage.maximumLanes);
 rows.forEach((row,index)=>{
  if(!(nowMs-row.at>limits.storage.keepHours*3600_000||index<surplus))return;
  const release=snapshotLeaseTakeV1(base,row.name,suffix,process.pid,false);
  if(release===undefined)return;
  try{rmSync(join(base,row.name),{recursive:true,force:true});for(const file of files)rmSync(join(base,row.name+"."+file),{force:true});gone.push(row.name);}finally{release();}
 });
 return gone;
}

/** 🏔️ The mount points of this machine (empty where `mount` is unavailable): a folder that holds one is never removed, because a recursive removal would descend into the mounted volume of a running test.
 * @see snapshotPruneOrphansV1 */
export function snapshotMountsV1():readonly string[]{
 const run=spawnSync("mount",[],{encoding:"utf8",windowsHide:true});
 return run.status===0?run.stdout.split("\n").map(line=>/ on (.+?) \(/u.exec(line)?.[1]??"").filter(Boolean):[];
}

/** 🪞️ Whether a root is a scratch overlay of `repo land` (`<overlay parent>/<hash>/<lane or w-nonce>`): it is already a private copy that only the landing writes, so a command runs in it directly and never snapshots it a second time.
 * @see ../🚉️land/👷️remote-worker/🟦️.ts */
export const snapshotOverlayRootV1=(root:string):boolean=>{const parent=dirname(resolve(root));return /^[0-9a-f]{4}$/u.test(basename(parent))&&[".l","o"].includes(basename(dirname(parent)));};

/** 🗑️ Removes the snapshot folder a retired overlay root left behind (`<overlay parent>/<hash(root)>`), unless a live command holds a lane lease there or a volume is mounted inside it. Returns whether it is gone.
 * @see snapshotPruneOrphansV1 */
export async function snapshotRetireBaseV1(root:string,environment:NodeJS.ProcessEnv=process.env,limits:SnapshotPolicyV1=rules):Promise<boolean>{
 const base=await snapshotBaseV1(resolve(root),environment,limits),folder=dirname(base),suffix=limits.storage.lockSuffix;
 if(!existsSync(folder))return true;
 let entries:string[];try{entries=readdirSync(base);}catch{entries=[];}
 if(entries.some(entry=>entry.endsWith(suffix)&&snapshotLeaseOwnerV1(base,entry.slice(0,-suffix.length),suffix)!==undefined))return false;
 if(snapshotMountsV1().some(mount=>mount.startsWith(folder+sep)))return false;
 try{rmSync(folder,{recursive:true,force:true});return true;}catch{return false;}
}

/** 🧹️ Removes the snapshot folders of checkouts that are gone: below the overlay parent (`~/.l`), a `<hash>` folder whose snapshot lanes all name a live root that no longer exists (a retired `repo land` overlay) or that holds no lane at all, with no live lease and untouched for the grace period. Returns the removed folder names.
 * @see snapshotPruneV1 */
export function snapshotPruneOrphansV1(parent:string,nowMs:number,limits:SnapshotPolicyV1=rules,graceMs:number=600_000):readonly string[]{
 const gone:string[]=[],suffix=limits.storage.lockSuffix;
 let names:string[];try{names=readdirSync(parent);}catch{return gone;}
 const mounts=snapshotMountsV1();
 for(const name of names){
  const folder=join(parent,name),base=join(folder,limits.storage.directory);
  if(mounts.some(mount=>mount.startsWith(folder+sep)))continue;
  if(name.startsWith(".")||statSync(folder,{throwIfNoEntry:false})?.isDirectory()!==true)continue;
  if(nowMs-(statSync(folder).mtimeMs)<graceMs)continue;
  let entries:string[];try{entries=readdirSync(base);}catch{entries=[];}
  if(entries.some(entry=>entry.endsWith(suffix)&&snapshotLeaseOwnerV1(base,entry.slice(0,-suffix.length),suffix)!==undefined))continue;
  const roots=entries.filter(entry=>entry.endsWith(".receipt.json")).map(entry=>{try{return String((JSON.parse(readFileSync(join(base,entry),"utf8")) as {liveRoot?:string}).liveRoot??"");}catch{return "";}});
  if(roots.some(root=>root!==""&&existsSync(root)))continue;
  if(entries.some(entry=>!entry.endsWith(".receipt.json")&&nowMs-(statSync(join(base,entry),{throwIfNoEntry:false})?.mtimeMs??0)<graceMs))continue;
  const release=snapshotLeaseTakeV1(base,"orphans",suffix,process.pid,false);
  if(release===undefined)continue;
  try{rmSync(folder,{recursive:true,force:true});gone.push(name);}catch{}finally{try{release();}catch{}}
 }
 return gone;
}

export const snapshotReadManifestV1=(path:string):ManifestV1=>readManifest(path);
const readManifest=(path:string):ManifestV1=>{
 try{const value=JSON.parse(readFileSync(path,"utf8")) as ManifestV1;if(value.version===1&&!value.open&&typeof value.entries==="object")return value;}catch{}
 return {version:1,open:false,entries:{}};
};

/** #️⃣ The digest of a snapshot: SHA-256 over the sorted `path NUL content-hash` lines, so two machines with the same sources report the same digest whatever the modification times. */
export function snapshotDigestV1(hashes:ReadonlyMap<string,string>):string{
 const hash=createHash("sha256");
 for(const path of [...hashes.keys()].sort((a,b)=>a<b?-1:a>b?1:0))hash.update(`${path}\0${hashes.get(path)}\n`);
 return "sha256:"+hash.digest("hex");
}

/** #️⃣ The content hash of one snapshot file, location independent: the SHA-256 of its bytes, for a link the target with the live root replaced by a token (so a digest does not depend on where a snapshot lives). */
export function snapshotHashV1(directory:string,path:string,liveRoot:string,print:string):string{
 const link=print.split(":").slice(3).join(":");
 if(link!==""){const inside=isAbsolute(link)&&!relative(liveRoot,link).startsWith("..")&&!isAbsolute(relative(liveRoot,link));return "link:"+(inside?"@root/"+relative(liveRoot,link).split("\\").join("/"):link);}
 return createHash("sha256").update(readFileSync(join(directory,path))).digest("hex");
}

/** 🔗️ The target a link of a snapshot must have in a tree below `to`: a link that pointed into the live root points into that tree, any other keeps its target. Takes the hash of a link entry (`link:@root/…`). */
export const snapshotLinkTargetV1=(hash:string,to:string):string|undefined=>hash.startsWith("link:@root/")?join(to,hash.slice("link:@root/".length)):undefined;

/** 📸️ Captures the source closure of a checkout as a consistent snapshot: files are copied one by one, atomically and only when they did not move during the copy; the closure is listed again and whatever moved is copied again until one listing equals the copy (one moment) or the declared rounds end (then the cut is reported inconsistent with examples). A snapshot of the same lane is refreshed in place, so only changed files are copied and the compiler's incremental state survives; the lane lease is held for the whole capture (`snapshot-lane-busy` when another live command holds it). */
export async function snapshotCaptureV1(request:Readonly<{root:string;lane:string;mode?:SnapshotModeV1}>,ports:SnapshotPortsV1={},limits:SnapshotPolicyV1=rules):Promise<SnapshotReceiptV1>{
 const base=ports.base??await snapshotBaseV1(resolve(request.root));
 return snapshotLeaseGuardV1(base,request.lane,limits.storage.lockSuffix,()=>captureLaneV1(request,{...ports,base},limits));
}

async function captureLaneV1(request:Readonly<{root:string;lane:string;mode?:SnapshotModeV1}>,ports:SnapshotPortsV1,limits:SnapshotPolicyV1):Promise<SnapshotReceiptV1>{
 const now=ports.now??Date.now,sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>setTimeout(done,milliseconds))),began=now(),root=resolve(request.root),base=ports.base??await snapshotBaseV1(root);
 const directory=join(base,request.lane),manifestPath=join(base,request.lane+"."+limits.storage.manifestFile);
 const heavy=ports.heavyMembers??await heavyMembersV1();
 let manifest=readManifest(manifestPath);
 if(!manifest.entries||!existsSync(directory))manifest={version:1,open:false,entries:{}};
 if(Object.keys(manifest.entries).length===0){
  rmSync(directory,{recursive:true,force:true});
  try{manifest=await snapshotSeedV1(base,request.lane,directory,ports,limits)??manifest;}catch{rmSync(directory,{recursive:true,force:true});}
 }
 writeAtomic(manifestPath,JSON.stringify({version:1,open:true,entries:{}}));
 mkdirSync(directory,{recursive:true});snapshotThawLinksV1(directory,heavy,limits);
 const applied=new Map<string,string>(Object.entries(manifest.entries).map(([path,row])=>[path,row[0]])),hashes=new Map<string,string>(Object.entries(manifest.entries).filter(([,row])=>row[1]!==null).map(([path,row])=>[path,row[1]!]));
  let copied=0,removed=0,rounds=0,consistent=false,moved:string[]=[];
 for(let round=1;round<=limits.capture.maximumRounds;round++){
  if(ports.signal?.aborted)throw Error("snapshot-cancelled");
  ports.beforeRound?.(round);rounds=round;
  const live=snapshotEnumerateV1(root,heavy,limits),todo=[...live].filter(([path,stat])=>applied.get(path)!==snapshotFingerprintV1(stat)).map(([path])=>path),gone=[...applied.keys()].filter(path=>!live.has(path));
  if(!todo.length&&!gone.length){consistent=true;moved=[];break;}
  for(const path of gone){rmSync(join(directory,path),{force:true});applied.delete(path);hashes.delete(path);removed++;}
  for(const path of todo){
   const result=snapshotCopyFileV1(root,directory,path,limits.capture.fileRetries,ports.afterCopy);
   if(result===null){applied.delete(path);hashes.delete(path);}
   else if(result===undefined){applied.delete(path);hashes.delete(path);}
   else{applied.set(path,result);hashes.delete(path);copied++;}
  }
  moved=todo;ports.changed?.(todo,gone);
  if(round<limits.capture.maximumRounds)await sleep(limits.capture.backoffMilliseconds);
 }
 const entries:Record<string,[string,string|null]>={};
 for(const [path,print] of applied){
  let hash=hashes.get(path);
  if(hash===undefined){
   hash=snapshotHashV1(directory,path,root,print);
  hashes.set(path,hash);
  }
  entries[path]=[print,hash];
 }
 const digest=snapshotDigestV1(hashes);
 await (ports.link??defaultLinkV1)(root,directory);
 writeAtomic(manifestPath,JSON.stringify({version:1,open:false,entries}));
 const receipt:SnapshotReceiptV1={version:1,digest,files:applied.size,copied,removed,rounds,consistent,...consistent?{}:{moved:moved.slice(0,limits.capture.movedExamples)},seconds:Math.round((now()-began)/10)/100,liveRoot:root,snapshotRoot:directory,mode:request.mode??"root"};
 return Object.freeze(receipt);
}

/** 🌱️ Starts a new lane from the newest lane nobody holds: one copy-on-write clone of its folder (APFS clone, reflink, plain copy elsewhere) and its manifest, so the capture that follows copies only what changed since that lane's cut instead of every file of the closure. Nothing when no such lane exists. */
export async function snapshotSeedV1(base:string,lane:string,directory:string,ports:Readonly<{clone?:(source:string,target:string)=>Promise<void>}>={},limits:SnapshotPolicyV1=rules):Promise<ManifestV1|undefined>{
 const suffix="."+limits.storage.manifestFile;let names:string[];
 try{names=readdirSync(base).filter(name=>name.endsWith(suffix)).map(name=>name.slice(0,-suffix.length));}catch{return undefined;}
 const donors=names.filter(name=>name!==lane&&snapshotLeaseOwnerV1(base,name,limits.storage.lockSuffix)===undefined&&existsSync(join(base,name))).map(name=>({name,manifest:readManifest(join(base,name+suffix)),at:statSync(join(base,name+suffix),{throwIfNoEntry:false})?.mtimeMs??0})).filter(row=>Object.keys(row.manifest.entries).length>0).sort((a,b)=>b.at-a.at);
 for(const donor of donors){
  const release=snapshotLeaseTakeV1(base,donor.name,limits.storage.lockSuffix,process.pid,false);
  if(release===undefined)continue;
  try{
   mkdirSync(dirname(directory),{recursive:true});
   await (ports.clone??(async(source,target)=>{const {landCloneTreeV1}=await import("../🚉️land/🪟️overlay/🟦️.ts");await landCloneTreeV1(source,target);}))(join(base,donor.name),directory);
   for(const [path,row] of Object.entries(donor.manifest.entries)){const target=snapshotLinkTargetV1(row[1]??"",directory);if(target!==undefined){rmSync(join(directory,path),{force:true});symlinkSync(target,join(directory,path));}}
   return {version:1,open:false,entries:donor.manifest.entries};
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

/** 🔤️ The notice lines of a receipt in the chosen languages. */
export function snapshotNoticesV1(receipt:SnapshotReceiptV1,languages:readonly ("en"|"de")[]):readonly string[]{
 const digest=receipt.digest.slice(0,19);
 return languages.map(language=>receipt.consistent?snapshotTextV1(language,receipt.mode==="digest"?"capture.done.digest":"capture.done",{digest,files:receipt.files,copied:receipt.copied,removed:receipt.removed,rounds:receipt.rounds,seconds:receipt.seconds}):snapshotTextV1(language,"capture.inconsistent",{digest,moved:receipt.moved?.length??0,first:receipt.moved?.[0]??"-"}));
}

/** 🧭️ What one command run did: it ran in a child on the snapshot (with its exit code) or it continues in this process. */
export type SnapshotRunV1=Readonly<{kind:"spawned";code:number;receipt:SnapshotReceiptV1}>|Readonly<{kind:"inline";receipt?:SnapshotReceiptV1}>;

/** 🪨️ The heavy member of a Rust root (or heavy top folder) that holds a working directory, nothing when it holds none. The lane links such a member to the live tree instead of copying it, so a process whose working directory is inside it resolves that directory to a live path (the operating system reports the physical one) and no path of the lane can be taken relative to the lane root: a command started there runs on the live tree and only reports the digest.
 * @see ../🚉️land/🔣️.json `overlay.heavyMembers` */
export function snapshotHeavyMemberOfV1(root:string,cwd:string,heavyMembers:readonly string[],limits:SnapshotPolicyV1=rules):string|undefined{
 const parts=relative(resolve(root),resolve(cwd)).split(/[\\/]/u);
 if(parts[0]===".."||isAbsolute(parts[0]??""))return undefined;
 if(heavyMembers.includes(parts[0]!))return parts[0];
 return limits.rustRoots.includes(parts[0]!)&&parts[1]!==undefined&&heavyMembers.includes(parts[1])?parts[0]+"/"+parts[1]:undefined;
}

/** ▶️ Runs one command on a snapshot: captures it (a failure is announced and the command runs live), then `root` mode starts the same command in a child whose checkout is the snapshot, with the live root, the digest and the receipt file in its environment (it neither captures again nor restarts on a peer edit: nothing it reads moves), forwards cancellation, and prints the digest of the result at the end; `digest` mode keeps the command in this process and only binds it to the digest. */
export async function snapshotRunV1(asked:Readonly<{root:string;cwd:string;operation:readonly string[];mode:SnapshotModeV1;entry:string;arguments:readonly string[];environment:NodeJS.ProcessEnv;lane?:string;extraPaths?:readonly string[];extraDirectory?:string}>,ports:SnapshotAdvancePortsV1={},limits:SnapshotPolicyV1=rules):Promise<SnapshotRunV1>{
 if(snapshotOverlayRootV1(asked.root))return {kind:"inline"};
 const heavyMembers=ports.heavyMembers??await heavyMembersV1(),member=asked.mode==="root"?snapshotHeavyMemberOfV1(asked.root,asked.cwd,heavyMembers,limits):undefined,request={...asked,mode:member===undefined?asked.mode:"digest" as const};
 const notice=ports.notice??(line=>{process.stderr.write(line+"\n");}),languages=snapshotLanguagesV1(request.environment),names=limits.environment,environment=request.environment;
 let base:string,taken:ReturnType<typeof snapshotTakeLaneV1>,receipt:SnapshotReceiptV1;
 if(ports.store===undefined){
  const{journalSettleV1}=await import("../📜️change-journal/🟦️.ts"),skipped=await journalSettleV1(request.root,environment);
  if(skipped!==undefined)for(const language of languages)notice(snapshotTextV1(language,"store.skipped",{reason:skipped[language]}));
 }
 if(member!==undefined)for(const language of languages)notice(snapshotTextV1(language,"heavy.live",{cwd:request.cwd,member}));
 try{
  base=ports.base??await snapshotBaseV1(request.root,environment);
  taken=snapshotTakeLaneV1(base,request.lane??environment[names.agent]??"repo",limits);
 }catch(error){
  for(const language of languages)notice(snapshotTextV1(language,"capture.failed",{reason:String((error as Error).message??error).slice(0,200)}));
  return {kind:"inline"};
 }
 try{
  const {snapshotAcquireV1,snapshotBasePathsV1}=await import("./⏩️advance/🟦️.ts"),{journalMachineV1}=await import("../📜️change-journal/🟦️.ts");
  const store=ports.store??journalMachineV1(request.root,environment)?.store,build=environment[names.mode]==="on"||environment[names.mode]===undefined&&request.mode==="root"&&limits.defaultMode==="on";
  if(build&&store!==undefined&&!existsSync(snapshotBasePathsV1(base,limits).state))for(const language of languages)notice(snapshotTextV1(language,"base.building"));
  for(const language of languages)notice(snapshotTextV1(language,"capture.begin",{command:request.operation[0]??""}));
  const got=await snapshotAcquireV1({root:request.root,lane:taken.lane,mode:request.mode,base,build},{...ports,base,...store===undefined?{}:{store},extraPaths:request.extraPaths??[],extraDirectory:request.extraDirectory,fresh:environment.SEMIO_SOURCE_SNAPSHOT_FRESH==="1"},limits);
  if(got===undefined){taken.release();if(environment[names.mode]==="digest")for(const language of languages)notice(snapshotTextV1(language,"base.absent"));return {kind:"inline"};}
  receipt=got;
 }catch(error){
  taken.release();
  for(const language of languages)notice(snapshotTextV1(language,"capture.failed",{reason:String((error as Error).message??error).slice(0,200)}));
  return {kind:"inline"};
 }
 const receiptFile=join(base,taken.lane+".receipt.json"),usedFile=join(base,taken.lane+".used.json");
 const bound:NodeJS.ProcessEnv={[names.marker]:receipt.digest,[names.liveRoot]:receipt.liveRoot,[names.receipt]:receiptFile};
 const frozen=await import("./🧊️frozen/🟦️.ts"),heavy=heavyMembers;
 const manifests=await import("./📜️manifest/🟦️.ts");
 const manifestOf=(known:readonly string[]|undefined,toolHash:string|undefined):string=>{
  const file=join(base,taken.lane+".manifest.json");
  try{
   const cut=frozen.snapshotCutV1(base,taken.lane,limits),key=manifests.manifestWriteV1(file,manifests.manifestCaptureV1({sources:receipt.digest,cut:cut.hashes as ReadonlyMap<string,string>,...known?.length?{used:known}:{},toolchain:[process.version,toolHash??""].join(" "),flags:request.arguments}));
   Object.assign(bound,manifests.manifestEnvironmentV1(file,key));return key;
  }catch{return "";}
 };
 if(request.mode==="digest"){
  writeAtomic(receiptFile,JSON.stringify(receipt));for(const line of snapshotNoticesV1(receipt,languages))notice(line);manifestOf(undefined,undefined);Object.assign(environment,bound);
  try{const judge=frozen.snapshotWatchV1({liveRoot:receipt.liveRoot,base,lane:taken.lane,command:request.operation[0]??"",digest:receipt.digest,heavyMembers:heavy,notice:(key,values)=>{for(const language of languages)notice(snapshotTextV1(language,key,values));}},limits);process.once("exit",()=>{try{judge();}catch{}});}catch{}
  return {kind:"inline",receipt};
 }
 const cwd=join(receipt.snapshotRoot,relative(request.root,request.cwd)),inside=relative(request.root,request.entry),mapped=!inside.startsWith("..")&&!isAbsolute(inside)?join(receipt.snapshotRoot,inside):request.entry;
 const tool=mapped===request.entry?undefined:frozen.snapshotToolPinV1(receipt.snapshotRoot,inside.split("\\").join("/")),sealed:SnapshotReceiptV1=tool===undefined?receipt:Object.freeze({...receipt,tool});
 writeAtomic(receiptFile,JSON.stringify(sealed));rmSync(usedFile,{force:true});
 try{const {snapshotUsedOfOperationV1}=await import("./🧊️frozen/📋️used/🟦️.ts"),known=snapshotUsedOfOperationV1({root:receipt.snapshotRoot,cwd,operation:request.operation,arguments:request.arguments});if(known.length)frozen.snapshotRecordUsedV1({[names.used]:usedFile},known);}catch{}
 manifestOf(frozen.snapshotReadUsedV1(usedFile),tool?.sha256);
 let cut:ReturnType<typeof frozen.snapshotCutV1>={prints:new Map(),hashes:new Map()};
 try{cut=frozen.snapshotCutV1(base,taken.lane,limits);}catch{}
 for(const line of snapshotNoticesV1(sealed,languages))notice(line);
 if(tool!==undefined)for(const language of languages)notice(snapshotTextV1(language,"tool.pinned",{entry:tool.entry,sha:tool.sha256.slice(0,12),runtime:tool.runtime}));
 let own:ReturnType<typeof frozen.snapshotFreezeOwnV1>|undefined;
 try{own=frozen.snapshotFreezeOwnV1({base,lane:taken.lane,snapshotRoot:receipt.snapshotRoot},limits);}catch{}
 const startedMs=Date.now();
 const childArguments=request.operation[0]==="cargo"?(await import("./⏩️advance/🟦️.ts")).snapshotCargoChildArgumentsV1(request.root,receipt.snapshotRoot,request.arguments):request.arguments;
 const child=spawn(process.execPath,[...process.execArgv,existsSync(mapped)?mapped:request.entry,...childArguments],{cwd:existsSync(cwd)?cwd:receipt.snapshotRoot,env:{...environment,...bound,[names.used]:usedFile,SEMIO_WORKSPACE_ROOT:receipt.snapshotRoot,REPO_ROOT:receipt.snapshotRoot,[MACHINE_STATE_PROTOCOL_V1.environment]:machineStateDirectoryV1(environment)??join(receipt.liveRoot,".cache")},stdio:"inherit",windowsHide:true});
 const forward=(signal:NodeJS.Signals)=>()=>{child.kill(signal);};
 const handlers:[NodeJS.Signals,()=>void][]=(["SIGINT","SIGTERM"] as NodeJS.Signals[]).map(signal=>[signal,forward(signal)]);
 for(const [signal,handler] of handlers)process.on(signal,handler);
 const code=await new Promise<number>(done=>{child.on("error",()=>done(127));child.on("close",(status,signal)=>done(status??(signal==="SIGINT"?130:143)));});
 for(const [signal,handler] of handlers)process.off(signal,handler);
 try{
  const adoption=own===undefined?undefined:frozen.snapshotAdoptOwnV1({liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,frozen:own},limits);
  if(adoption!==undefined&&adoption.adopted.size)for(const language of languages)notice(snapshotTextV1(language,"own.adopted",{files:[...adoption.adopted.keys()].join(", ")}));
  if(adoption!==undefined&&adoption.conflicts.length)for(const language of languages)notice(snapshotTextV1(language,"own.conflict",{files:adoption.conflicts.join(", ")}));
  const verdict=frozen.snapshotJudgeV1({liveRoot:receipt.liveRoot,snapshotRoot:receipt.snapshotRoot,usedFile,adopted:adoption?.adopted??new Map(),cut,heavyMembers:heavy},limits);
  if(verdict.kind==="valid")for(const language of languages)notice(snapshotTextV1(language,"verdict.valid",{used:verdict.used}));
  else for(const language of languages)notice(snapshotTextV1(language,"verdict.void",{changed:verdict.changed.length,used:verdict.used,first:verdict.changed[0]??"-"}));
  frozen.snapshotLedgerAppendV1(join(base,limits.ledger.file),{version:1,atMs:Date.now(),command:request.operation[0]??"",digest:receipt.digest,...tool===undefined?{}:{tool:tool.sha256},verdict:verdict.kind,used:verdict.used,changed:verdict.changed.length,...verdict.changed.length?{first:verdict.changed.slice(0,limits.ledger.firstExamples)}:{},adopted:adoption?.adopted.size??0,conflicts:adoption?.conflicts.length??0,seconds:Math.round((Date.now()-startedMs)/10)/100},limits);
 }catch{}
 taken.release();
 try{snapshotPruneV1(base,Date.now(),limits);snapshotPruneOrphansV1(dirname(dirname(base)),Date.now(),limits);}catch{}
 for(const language of languages)notice(snapshotTextV1(language,"run.report",{digest:receipt.digest.slice(0,19),mode:request.mode}));
 return {kind:"spawned",code,receipt:sealed};
}
