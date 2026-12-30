import{machinePathV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createHash,randomBytes} from "node:crypto";
import {createReadStream,createWriteStream,readdirSync,type BigIntStats} from "node:fs";
import {lstat,mkdir,open,readdir,readFile,readlink,rename,rm,stat,statfs,symlink,utimes,writeFile} from "node:fs/promises";
import {hostname} from "node:os";
import {dirname,join,posix} from "node:path";
import {spawn} from "node:child_process";
import {gunzipSync,gzipSync} from "node:zlib";
import {pipeline} from "node:stream/promises";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {FLEET_FETCH_POLICY_V1 as policy,fleetFetchSettleV1,type FleetFetchContextV1} from "../🟦️.ts";
import {createFleetRegistryV1,readFleetMachineV1,signFleetDocumentV1,verifyFleetDocumentV1} from "../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {judgeFreeSpaceRowV1,readFreeSpaceV1,type FreeSpaceFactsV1} from "../../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import {FleetInstallInodeRefusalV1,FleetInstallInodeProofRefusalV1,fleetInstallInodeLowerBoundV1,fleetInstallPlannedInodeUpperBoundV1,fleetInstallInodeRefusalV1,isFleetInstallInodeRefusalV1} from "./📏️inode/🟦️.ts";
import {fleetInstallUnitArchiveV1} from "./🗜️tar/🟦️.ts";
import {captureFleetInstallHardlinksV1,fleetInstallPathFitsV1,fleetInstallRelativeNameV1,planFleetInstallHardlinkRestoreV1,type FleetInstallHardlinkV1} from "./🔗️hardlinks/🟦️.ts";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

/** 🔒️ The tarball integrities a lockfile pins: `name@version integrity` for every entry of the lockfile that has one, sorted, with their count and digest. */
/** ⏱️ How long a wait for a peer's upload still sleeps: nothing for a stored answer, else the rest of the minimum poll pace after the `spent` milliseconds the answer took, so the wait never spins.
 * @see ../🧪️tests/⏱️await-pace/🟦️.ts */
export function fleetInstallAwaitPaceV1(spent:number,outcome:string|undefined):number{return outcome==="stored"?0:Math.max(0,policy.installPollMinimumMilliseconds-spent);}

export function fleetInstallLockV1(text:string):Readonly<{packages:number;sha256:string}>{
 const lines:string[]=[];
 const parsed=JSON.parse(text.replace(/,(\s*[}\]])/gu,"$1")) as {packages?:Record<string,unknown[]>};
 for(const row of Object.values(parsed.packages??{})){
  const spec=row[0],integrity=[...row].reverse().find(item=>typeof item==="string"&&/^sha(512|256|1)-/u.test(item));
  if(typeof spec==="string"&&typeof integrity==="string")lines.push(`${spec} ${integrity}`);
 }
 lines.sort();
 return {packages:lines.length,sha256:createHash("sha256").update(lines.join("\n")).digest("hex")};
}
const lockOf=async(directory:string,file:string):Promise<Readonly<{packages:number;sha256:string}>|undefined>=>{try{return fleetInstallLockV1(await readFile(join(directory,file),"utf8"));}catch{return undefined;}};
const installIndexVersion=schema.definitions.InstallIndex.properties.version.const;
const signedText=(manifest:Omit<FleetInstallManifestV1,"publisher">,origin:string):string=>JSON.stringify([installIndexVersion,origin,manifest.key,manifest.index.sha256,manifest.fingerprint,schema.definitions.InstallShapeSignedFields.const.map(field=>manifest.shape[field as keyof FleetInstallShapeV1]),manifest.lock.sha256,manifest.projectionSha256,manifest.installed,manifest.roots,manifest.storeRoot]);

/** 🧬️ What a restored tree must equal: the counts and digest the installer's own scan reports. */
export type FleetInstallShapeV1=Readonly<{entries:number;directories:number;files:number;links:number;sha256:string}>;
/** 🔎️ Identifies the first portable fingerprint or publisher scan mismatch with bounded diagnostic values. */
export function fleetInstallRestoreDifferenceV1(expectedFingerprint:string,fingerprint:string,expected?:FleetInstallShapeV1,shape?:FleetInstallShapeV1,sameStore:boolean=false):Readonly<{field:string;expected:string|number;actual:string|number}>|undefined{
 const bounded=(value:unknown):string|number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=0||typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value)?value as string|number:"invalid";
 if(fingerprint!==expectedFingerprint)return {field:"fingerprint",expected:expectedFingerprint,actual:bounded(fingerprint)};
 if(expected===undefined||shape===undefined)return undefined;
 for(const field of schema.definitions.InstallShapeSignedFields.const){if(field==="sha256"&&!sameStore)continue;const key=field as keyof FleetInstallShapeV1;if(shape[key]!==expected[key])return {field,expected:expected[key],actual:bounded(shape[key])};}
 return undefined;
}

/** 🏷️ The runtime an install is a function of, next to the lock projection. */
export type FleetInstallRuntimeV1=Readonly<{bun:string;platform:"darwin"|"linux"|"win32"|"posix"|"any";arch:string;recipeSha256:string}>;
/** 🖥️ The facts of a machine that decide its class; the libc of Linux is told by the musl loader's presence in `/lib`. */
export type FleetInstallHostV1=Readonly<{platform:string;arch:string;libc?:"gnu"|"musl"}>;
export function fleetInstallHostV1(platform:string=process.platform,arch:string=process.arch,list:()=>readonly string[]=()=>{try{return readdirSync("/lib");}catch{return [];}}):FleetInstallHostV1{
 return platform==="linux"?{platform,arch,libc:list().some(name=>name.startsWith("ld-musl"))?"musl":"gnu"}:{platform,arch};
}
/** 🐧️ The runtime of an install key on this host: native optional packages differ by libc, so a Linux machine keys on `x64-gnu` or `x64-musl`; macOS and Windows keep the plain architecture, which keeps their keys. */
export function fleetInstallRuntimeV1(base:FleetInstallRuntimeV1,host:FleetInstallHostV1=fleetInstallHostV1(base.platform,base.arch)):FleetInstallRuntimeV1{
 return host.libc===undefined?base:{...base,arch:`${base.arch}-${host.libc}`};
}

/** 📋️ The published description of one installed state. */
export type FleetInstallManifestV1=Readonly<{version:1;key:string;projectionSha256:string;runtime:FleetInstallRuntimeV1;installed:string;shape:FleetInstallShapeV1;storeRoot:string;fingerprint:string;roots:readonly string[];index:Readonly<{sha256:string;bytes:number;units:number;links:number;packedBytes:number}>;lock:Readonly<{packages:number;sha256:string}>;publisher:Readonly<{origin:string;signature:string}>;createdAtMs:number}>;

/** 📣️ A progress or outcome event; the caller turns it into its own report. `wait` is emitted once and then every `installWaitNoticeMilliseconds` with the elapsed `milliseconds`; `fallback` says why the acquisition stopped waiting for the fleet and lets the caller build locally (`detail` is `stored-unrestorable` or `wait-exceeded`). */
export type FleetInstallEventV1=Readonly<{stage:"restore"|"publish"|"pack"|"wait"|"claim"|"skip"|"fallback";detail:string;bytes?:number;milliseconds?:number;units?:number;unitsTotal?:number}>;
/** 📶️ A paced progress step of a pack publish: `bytes` packed so far, `units` finished of `unitsTotal`. The terminal step is flushed after all units; a host may await the step to observe cancellation. */
export type FleetInstallProgressV1=Readonly<{bytes:number;units:number;unitsTotal:number}>;

/** 🌳️ Everything one install state needs from its host. */
export type FleetInstallRequestV1=Readonly<{
 context:FleetFetchContextV1;
 projectionSha256:string;
 runtime:FleetInstallRuntimeV1;
 directory:string;
 lockFile:string;
 storeRoot:string;
 roots:readonly string[];
 check:()=>void;
 scan:()=>Promise<FleetInstallShapeV1>;
 remove:(path:string)=>Promise<void>;
 installed:()=>string|undefined;
 event?:(event:FleetInstallEventV1)=>void;
 progress?:(row:FleetInstallProgressV1)=>void|Promise<void>;
 owner?:string;
 space?:string;
 lock?:Readonly<{packages:number;sha256:string}>;
}>;

/** 📚️ What the index blob of a pack lists: the directories to create, the links to recreate and the unit blobs to extract. */
export type FleetInstallIndexV1=Readonly<{version:typeof installIndexVersion;inodeUpperBound:number;directories:readonly string[];links:readonly Readonly<{path:string;target:string}>[];hardlinks:readonly FleetInstallHardlinkV1[];units:readonly Readonly<{path:string;sha256:string;bytes:number;maximumPathUnits:number}>[]}>;
const KEY=/^inst-[a-f0-9]{64}$/u;
const guard=(value:unknown,message:string):void=>{const errors=validateJsonSchemaSubset({$ref:"#/definitions/InstallManifest"},value,schema);if(errors.length)throw Error(`${message}: ${errors[0]}`);};
const guardIndex=(value:unknown):void=>{const errors=validateJsonSchemaSubset({$ref:"#/definitions/InstallIndex"},value,schema);if(errors.length)throw refuseCachingV1("invalid","bootstrap.closed-install-index-required",{errors:String(errors[0])});};

/** 🔑️ The key of an install state: a digest of the lock projection and everything about the runtime that changes the installed bytes (Bun version, platform, architecture, producer recipe). */
export function fleetInstallKeyV1(projectionSha256:string,runtime:FleetInstallRuntimeV1):string{
 return policy.installKeyPrefix+createHash("sha256").update(JSON.stringify([installIndexVersion,projectionSha256,runtime.bun,runtime.platform,runtime.arch,runtime.recipeSha256])).digest("hex");
}

const directoryOf=(context:FleetFetchContextV1,space?:string):string|undefined=>context.storeRoot===undefined?undefined:space===undefined?join(context.storeRoot,...policy.installDirectory):join(context.storeRoot,...policy.installDirectory.slice(0,-1),space);

/** 📖️ Reads and validates the manifest of a key from the group store; `undefined` when absent or invalid. */
export async function fleetInstallManifestV1(context:FleetFetchContextV1,key:string,space?:string):Promise<FleetInstallManifestV1|undefined>{
 context=await fleetFetchSettleV1(context);
 const directory=directoryOf(context,space);if(directory===undefined||!KEY.test(key))return undefined;
 try{
  const facts=await stat(join(directory,key+policy.installManifestSuffix));if(!facts.isFile()||facts.size>65536)return undefined;
  const value=JSON.parse(await readFile(join(directory,key+policy.installManifestSuffix),"utf8")) as FleetInstallManifestV1;
  guard(value,"Closed install manifest required");return value.key===key?value:undefined;
 }catch{return undefined;}
}

const runTar=(argv:readonly string[],cwd:string,check:()=>void,stdio:["pipe"|"ignore"|number,"pipe"|"ignore","pipe"]):ReturnType<typeof spawn>=>{
 const child=spawn("tar",argv as string[],{cwd,stdio,env:{...process.env,COPYFILE_DISABLE:"1"},windowsHide:true}),poll=setInterval(()=>{try{check();}catch{child.kill();}},250);
 child.once("close",()=>clearInterval(poll));child.once("error",()=>clearInterval(poll));
 return child;
};
const closed=(child:ReturnType<typeof spawn>):Promise<number>=>new Promise((resolve,reject)=>{child.once("error",reject);child.once("close",code=>resolve(code??-1));});

function absoluteFleetInstallLinkV1(path:string,platform:NodeJS.Platform):string|undefined{
 if(platform==="win32")return /^[A-Za-z]:\//u.test(path)&&fleetInstallRelativeNameV1(path.slice(3))?path[0]!.toUpperCase()+path.slice(1):undefined;
 return path.startsWith("/")&&!path.startsWith("//")&&posix.normalize(path)===path?path:undefined;
}

type FleetInstallLinkBindingV1=Readonly<{kind:"relative"}|{kind:"store";suffix:string}>;

/** 🧭️ Classifies a pack link using the actual host's path dialect and the signed checkout boundary. */
export function fleetInstallLinkBindingV1(raw:string,relative:string,storeRoot:string,platform:NodeJS.Platform=process.platform):FleetInstallLinkBindingV1|undefined{
 if(!raw||/[\u0000-\u001f]/u.test(raw))return undefined;
 const target=fleetInstallLinkTextV1(raw,platform),drive=/^[A-Za-z]:/u.test(target);
 if(target.startsWith("/")||platform==="win32"&&(drive||raw.startsWith("\\"))){
  const path=absoluteFleetInstallLinkV1(target,platform);
  const root=absoluteFleetInstallLinkV1(fleetInstallLinkTextV1(storeRoot,platform).replace(/\/+$/u,""),platform);
  if(path===undefined||root===undefined||path!==root&&!path.startsWith(root+"/"))return undefined;
  return {kind:"store",suffix:path.slice(root.length)};
 }
 if(/^[A-Za-z]:[\\/]/u.test(raw)||platform==="win32"&&target.split("/").some(part=>part!=="."&&part!==".."&&!fleetInstallRelativeNameV1(part)))return undefined;
 const resolved=posix.normalize(posix.join(posix.dirname(relative),target));
 return resolved===".."||resolved.startsWith("../")?undefined:{kind:"relative"};
}

function fleetInstallRetargetV1(raw:string,binding:FleetInstallLinkBindingV1,root:string,platform:NodeJS.Platform):string|undefined{
 if(binding.kind==="relative")return raw;
 const local=fleetInstallLinkTextV1(root,platform).replace(/\/+$/u,"");
 const destination=absoluteFleetInstallLinkV1(local+binding.suffix,platform);
 if(destination===undefined||absoluteFleetInstallLinkV1(local,platform)===undefined)return undefined;
 return platform==="win32"?destination.replaceAll("/","\\"):destination;
}

/** 🪟️ The text of a link target in the one spelling the pack compares and rewrites: on Windows a junction reads back with backslashes and often the `\\?\` prefix, which would never match the store prefix written with `/`; elsewhere the text is kept. */
export function fleetInstallLinkTextV1(text:string,platform:NodeJS.Platform=process.platform):string{
 if(platform!=="win32")return text;
 const target=text.startsWith("\\\\?\\")||text.startsWith("\\??\\")?text.slice(4):text;
 return target.replaceAll("\\","/");
}

/** 🔬️ Digests what a restore must reproduce independently of the checkout path. */
export async function fleetInstallFingerprintV1(directory:string,roots:readonly string[],storeRoot:string,check:()=>void,platform:NodeJS.Platform=process.platform):Promise<string>{
 return (await inspectFleetInstallMetadataV1(directory,roots,storeRoot,check,platform,false)).fingerprint!;
}

/** 🧾️ Reads the portable fingerprint and, for publication, verifies the same links can be relocated. */
async function inspectFleetInstallMetadataV1(directory:string,roots:readonly string[],storeRoot:string,check:()=>void,platform:NodeJS.Platform,requireRelocatable:boolean):Promise<{fingerprint:string;links:ReadonlyMap<string,string>;bad?:never}|{bad:string;fingerprint?:never}>{
 const rows:string[]=[],links=new Map<string,string>();
 const walk=async(path:string,relative:string):Promise<string|undefined>=>{
  check();
  for(const name of (await readdir(path)).sort()){
   const child=join(path,name),facts=await lstat(child),here=posix.join(relative,name);
   if(facts.isSymbolicLink()){
    const raw=await readlink(child);
    const binding=fleetInstallLinkBindingV1(raw,here,storeRoot,platform);
    if(requireRelocatable){if(binding===undefined)return here;links.set(here,raw);}
    const target=binding?.kind==="store"?"<store>"+binding.suffix:fleetInstallLinkTextV1(raw,platform);
    rows.push(`l ${here} ${target}`);
   }else if(facts.isDirectory()){
    rows.push(`d ${here}`);
    const bad=await walk(child,here);if(bad!==undefined)return bad;
   }else rows.push(`f ${here} ${facts.size} ${facts.mode&0o111?1:0}`);
  }
 };
 for(const root of roots){
  const path=join(directory,...root.split("/")),facts=await lstat(path).catch(()=>undefined);
  if(!facts)continue;
  if(requireRelocatable&&facts.isSymbolicLink())return {bad:root};
  rows.push(`r ${root}`);
  const bad=await walk(path,root);if(bad!==undefined)return {bad};
 }
 return {fingerprint:createHash("sha256").update(rows.join("\n")).digest("hex"),links};
}

/** 🚧️ Finds a physical install directory without following workspace or generation aliases. */
async function fleetInstallDirectoryV1(directory:string,root:string,check:()=>void):Promise<string|undefined>{
 if(!fleetInstallPathFitsV1(directory,root))throw refuseCachingV1("invalid","bootstrap.expected-a-bounded-relative-install-path");
 let path=directory,device:number|undefined;
 for(const component of ["",...root.split("/")]){
  check();
  path=join(path,component);
  const facts=await lstat(path).catch((error:NodeJS.ErrnoException)=>{if(error.code!=="ENOENT")throw error;});
  if(!facts)return undefined;
  if(!facts.isDirectory()||device!==undefined&&facts.dev!==device)throw refuseCachingV1("invalid","bootstrap.physical-fleet-install-directory-required",{path:String(path)});
  device??=facts.dev;
 }
 return path;
}

/** 🧱️ One unit of a pack: a directory subtree or a single file at the depth where packages live (`node_modules/<name>`, `node_modules/@scope/<name>`), listed pre-order and sorted, with the stat signature that lets a later publish reuse its blob. */
export type PackUnitV1=Readonly<{path:string;entries:readonly string[];signature:string}>;
export type PackBlobV1=Readonly<{sha256:string;bytes:number}>;

export const blobPathOf=(directory:string,sha256:string):string=>join(directory,...policy.installBlobDirectory,sha256.slice(0,2),sha256);
const blobTemporaryDirectory=(directory:string):string=>join(directory,...policy.installBlobDirectory);

export async function placeBlobV1(directory:string,temporary:string,blob:PackBlobV1):Promise<void>{
 const target=blobPathOf(directory,blob.sha256),have=await stat(target).catch(()=>undefined);
 if(have?.isFile()&&have.size===blob.bytes){await rm(temporary,{force:true});const now=new Date();await utimes(target,now,now).catch(()=>{});return;}
 await mkdir(dirname(target),{recursive:true});await rename(temporary,target);
}

/** 🗺️ Splits the roots of a generation into the pieces a pack stores: directories to create, links to recreate and units to archive. A scope folder (`@scope`) is a directory whose children are units; an empty folder is a directory entry, not a unit. Neither directories (their modification times) nor links (theirs) are archived inside a unit, because either would make identical packages differ: extraction creates the directories, the index lists the links and the empty directories. */
export async function planFleetInstallPackV1(directory:string,roots:readonly string[],check:()=>void,omitFile?:(path:string,facts:BigIntStats)=>boolean):Promise<Readonly<{directories:readonly string[];links:readonly Readonly<{path:string;target:string}>[];units:readonly PackUnitV1[]}>>{
 const directories:string[]=[],links:{path:string;target:string}[]=[],units:PackUnitV1[]=[];
 const checkPath=(relative:string)=>{if(omitFile&&!fleetInstallPathFitsV1(directory,relative))throw refuseCachingV1("invalid","bootstrap.install-path-exceeds-its-portable-budget");};
 const collect=async(absolute:string,relative:string,entries:string[],lines:string[]):Promise<void>=>{
  check();checkPath(relative);
  const facts=await lstat(absolute,{bigint:true});
  if(facts.isSymbolicLink()){const target=await readlink(absolute);links.push({path:relative,target});lines.push(`l ${relative} ${target}`);return;}
  if(facts.isDirectory()){
   const names=(await readdir(absolute)).sort();
   if(names.length===0){entries.push(relative);lines.push(`d ${relative}`);}
   for(const name of names)await collect(join(absolute,name),`${relative}/${name}`,entries,lines);
   return;
  }
  if(omitFile?.(relative,facts))return;
  entries.push(relative);lines.push(`f ${relative} ${facts.size} ${Math.floor(Number(facts.mtimeMs)/1000)} ${facts.mode&0o777n}`);
 };
 const level=async(absolute:string,relative:string,scoped:boolean):Promise<void>=>{
  for(const name of (await readdir(absolute)).sort()){
   check();
   const child=join(absolute,name),here=`${relative}/${name}`;
   checkPath(here);const facts=await lstat(child);
   if(facts.isSymbolicLink()){links.push({path:here,target:await readlink(child)});continue;}
   if(facts.isDirectory()&&scoped&&name.startsWith("@")){directories.push(here);await level(child,here,false);continue;}
   if(facts.isDirectory()&&(await readdir(child)).length===0){directories.push(here);continue;}
   const entries:string[]=[],lines:string[]=[];await collect(child,here,entries,lines);
   if(entries.length>0)units.push({path:here,entries,signature:createHash("sha256").update(lines.join("\n")).digest("hex")});
  }
 };
 for(const root of roots){
  const absolute=join(directory,...root.split("/")),facts=await lstat(absolute).catch(()=>undefined);
  if(!facts)continue;
  if(facts.isSymbolicLink()){links.push({path:root,target:await readlink(absolute)});continue;}
  directories.push(root);await level(absolute,root,true);
 }
 return {directories,links,units};
}

/** 📦️ Packs one unit into a content-addressed blob below `blobs` (reusing the blob of an earlier pack when the unit's stat signature is in `cache`). */
export async function packFleetUnitV1(request:Pick<FleetInstallRequestV1,"directory"|"check">,blobs:string,unit:PackUnitV1,cache:Map<string,PackBlobV1>,advance?:(bytes:number)=>Promise<void>):Promise<PackBlobV1>{
 const known=cache.get(unit.signature);
 if(known){const have=await stat(blobPathOf(blobs,known.sha256)).catch(()=>undefined);if(have?.isFile()&&have.size===known.bytes){const now=new Date();await utimes(blobPathOf(blobs,known.sha256),now,now).catch(()=>{});return known;}}
 const scratch=blobTemporaryDirectory(blobs);await mkdir(scratch,{recursive:true});
 const temporary=join(scratch,`.${randomBytes(8).toString("hex")}.tmp`),hash=createHash("sha256");
 let bytes=0;
 try{
  const counted=async function*(source:AsyncIterable<Buffer>){for await(const chunk of source){hash.update(chunk);bytes+=chunk.byteLength;await advance?.(chunk.byteLength);yield chunk;}};
  const [entries,compressed,unnamed]=fleetInstallUnitArchiveV1(request.directory,unit.entries,request.check);
  await pipeline(entries,compressed,unnamed,counted,createWriteStream(temporary,{flags:"wx",mode:0o644}));
  const blob={sha256:hash.digest("hex"),bytes};
  await placeBlobV1(blobs,temporary,blob);
  cache.set(unit.signature,blob);
  return blob;
 }finally{await rm(temporary,{force:true}).catch(()=>{});}
}

export const unitCachePath=(root:string):string=>machinePathV1(root,".cache","f","install-pack-units.json");
export const readUnitCache=async(root:string):Promise<Map<string,PackBlobV1>>=>{
 try{const value=JSON.parse(await readFile(unitCachePath(root),"utf8")) as {version?:number;rows?:Record<string,PackBlobV1>};return new Map(value.version===2?Object.entries(value.rows??{}):[]);}catch{return new Map();}
};
export const writeUnitCache=async(root:string,cache:Map<string,PackBlobV1>):Promise<void>=>{
 try{
  const rows=Object.fromEntries([...cache].slice(-policy.installUnitCacheEntries)),path=unitCachePath(root),temporary=path+`.${randomBytes(4).toString("hex")}.tmp`;
  await mkdir(dirname(path),{recursive:true});await writeFile(temporary,JSON.stringify({version:2,rows}));await rename(temporary,path);
 }catch{}
};

export const poolV1=async<T>(items:readonly T[],width:number,work:(item:T)=>Promise<void>):Promise<void>=>{
 let next=0,failure:unknown;
 await Promise.all(Array.from({length:Math.min(width,items.length)},async()=>{for(;;){if(failure!==undefined)return;const index=next++;if(index>=items.length)return;try{await work(items[index]!);}catch(error){failure??=error;return;}}}));
 if(failure!==undefined)throw failure;
};

/** ⏱️ Coalesces concurrent pack updates into one paced publication and flushes the terminal row. */
export function fleetInstallProgressGateV1(interval:number,publish:(row:FleetInstallProgressV1)=>void|Promise<void>,now:()=>number=()=>performance.now()):Readonly<{advance:(row:FleetInstallProgressV1)=>Promise<void>;finish:(row:FleetInstallProgressV1)=>Promise<void>}>{
 let next=-Infinity,pending:Promise<void>|undefined,last:FleetInstallProgressV1|undefined,failure:unknown,failed=false;
 const turn=async(row:FleetInstallProgressV1)=>{
  const started=now();
  pending=Promise.resolve().then(()=>publish(row)).then(()=>{last=row;},error=>{failed=true;failure=error;}).finally(()=>{next=now()+Math.max(interval,now()-started);pending=undefined;});
  await pending;if(failed)throw failure;
 };
 return {advance:async row=>{if(failed)throw failure;if(pending||now()<next)return;await turn(row);},finish:async row=>{if(pending)await pending;if(failed)throw failure;if(!last||last.bytes!==row.bytes||last.units!==row.units||last.unitsTotal!==row.unitsTotal)await turn(row);}};
}

const hostFreeSpaceV1=async(path:string):Promise<FreeSpaceFactsV1>=>{
 if(process.platform==="win32")return readFreeSpaceV1(path,{nearest:true});
 for(let at=path;;at=dirname(at)){
  try{return judgeFreeSpaceRowV1(await statfs(at));}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT"||dirname(at)===at)throw error;}
 }
};
/** 🚧️ Why a publication into `directory` is refused for room, in both languages: its file system has less than `installPublishFloorBytes` free, or does not say within the store timeout; `undefined` when there is room. Asked asynchronously, so a mount that stopped answering never holds the event loop (Windows asks its volume call, behind the store gate). */
async function fleetInstallRoomRefusalV1(context:FleetFetchContextV1,directory:string):Promise<string|undefined>{
 let timer:ReturnType<typeof setTimeout>|undefined,facts:FreeSpaceFactsV1;
 try{facts=await Promise.race([(context.freeSpace??hostFreeSpaceV1)(directory),new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(Error("timeout")),policy.storeTimeoutMilliseconds);})]);}
 catch(error){facts={known:false,reason:"unreadable",detail:error instanceof Error?error.message:String(error)};}
 finally{clearTimeout(timer);}
 if(facts.known&&facts.availableBytes>=policy.installPublishFloorBytes)return undefined;
 const gibibytes=(bytes:number):string=>(bytes/2**30).toFixed(1),values:Readonly<Record<string,string>>={free:facts.known?gibibytes(facts.availableBytes):"",reason:facts.known?"":facts.detail,floor:gibibytes(policy.installPublishFloorBytes)},text=schema.definitions.PublishTexts.const[facts.known?"below":"unknown"];
 return [text.en,text.de].map(line=>line.replace(/\{(\w+)\}/gu,(_match,name:string)=>values[name]??"")).join(" / ");
}

/** 🧾️ The names under `directory` outside the packed roots, sorted and bounded: what an install scan counts that no pack carries, said by the publisher and by a restorer whose entry count differs, so both logs name the difference. */
async function fleetInstallOutsideRootsV1(directory:string,roots:readonly string[],check:()=>void):Promise<string>{
 const rows:string[]=[],packed=new Set(roots);
 const walk=async(path:string,relative:string):Promise<void>=>{
  for(const name of (await readdir(path)).sort()){
   check();const here=relative===""?name:`${relative}/${name}`;
   if(packed.has(here)||rows.length>=policy.installOutsideNamesMaximum)continue;
   rows.push(here);
   if((await lstat(join(path,name))).isDirectory())await walk(join(path,name),here);
  }
 };
 await walk(directory,"").catch(()=>{});
 return `${rows.length} entries outside the packed roots: ${rows.join(", ")}`;
}

/** 📤️ Packs the roots of a complete installed generation into content-addressed unit blobs in the group store (one gzip tar per package, named by its own SHA-256, so a package that several generations share is stored once), then an index blob, then the signed manifest. Blobs are renamed into place before the index and the index before the manifest, so a reader that sees the manifest sees every blob. Units whose stat signature a previous publish of this machine packed are reused without reading them. Refuses a tree with a link that cannot move to another worktree or past the size bound; `false` leaves nothing referenced behind. A store with too little free room is skipped before anything is scanned or created. It removes nothing from the store: it returns once the manifest is announced. */
export async function fleetInstallPublishV1(request:FleetInstallRequestV1,replace:boolean=false):Promise<boolean>{
 request={...request,context:await fleetFetchSettleV1(request.context)};
 const {context}=request,directory=directoryOf(context,request.space),key=fleetInstallKeyV1(request.projectionSha256,request.runtime),installed=request.installed();
 if(directory===undefined||installed===undefined||context.root===undefined)return false;
 const lock=request.lock??await lockOf(request.directory,request.lockFile);
 if(lock===undefined){request.event?.({stage:"skip",detail:"no lockfile to bind the pack to"});return false;}
 if(!replace&&await fleetInstallManifestV1(context,key,request.space)){request.event?.({stage:"skip",detail:"published"});return true;}
 const refusal=await fleetInstallRoomRefusalV1(context,directory);
 if(refusal!==undefined){request.event?.({stage:"skip",detail:refusal});return false;}
 const roots=[];for(const root of request.roots){if(!fleetInstallPathFitsV1(request.directory,root))return false;if(await lstat(join(request.directory,...root.split("/"))).then(()=>true,()=>false))roots.push(root);}
 if(roots.length===0)return false;
 const origin=readFleetMachineV1(context.root)?.originId;
 if(origin===undefined||signFleetDocumentV1(context.root,"cache-write","install-pack","probe")?.origin!==origin){request.event?.({stage:"skip",detail:"this machine has no fleet identity to sign the pack"});return false;}
 const scanned=await request.scan(),shape:FleetInstallShapeV1={entries:scanned.entries,directories:scanned.directories,files:scanned.files,links:scanned.links,sha256:scanned.sha256};request.check();
 const metadata=await inspectFleetInstallMetadataV1(request.directory,roots,request.storeRoot,request.check,process.platform,true);
 if(metadata.bad!==undefined){request.event?.({stage:"skip",detail:`non-relocatable link ${metadata.bad}`});return false;}
 const fingerprint=metadata.fingerprint;
 await mkdir(directory,{recursive:true});
 try{
  const linking=captureFleetInstallHardlinksV1(request.directory,request.check),plan=await planFleetInstallPackV1(request.directory,roots,request.check,linking.omit);
  if(plan.links.length!==metadata.links.size||plan.links.some(link=>metadata.links.get(link.path)!==link.target))throw refuseCachingV1("failed","bootstrap.pack-links-changed-after-ownership-verification");
  const proof=await linking.prove(),cache=await readUnitCache(context.root),packed:Array<FleetInstallIndexV1["units"][number]>=[];
  let total=0,streamed=0,reported=0,finished=0;
  const progress=request.progress?fleetInstallProgressGateV1(policy.installProgressIntervalMilliseconds,request.progress):undefined;
  const advance=async(delta:number,done:boolean)=>{streamed+=delta;if(done)finished++;request.check();const row={bytes:streamed,units:finished,unitsTotal:plan.units.length};if(streamed-reported>=policy.installProgressBytes){reported=streamed;request.event?.({stage:"pack",detail:key,...row});}await progress?.advance(row);};
  await poolV1(plan.units,policy.installPackConcurrency,async unit=>{
   const targets=unit.entries.flatMap(path=>{const target=proof.targets.get(path);return target?[[path,target.sha256]]:[];});
   const signature=targets.length?createHash("sha256").update(JSON.stringify([unit.signature,targets])).digest("hex"):unit.signature;
   const blob=await packFleetUnitV1(request,directory,{...unit,signature},cache,delta=>advance(delta,false));await advance(0,true);
   const maximumPathUnits=unit.entries.reduce((width,path)=>Math.max(width,path.length),unit.path.length);
   packed.push({path:unit.path,...blob,maximumPathUnits});total+=blob.bytes;
   if(total>policy.installMaximumBytes)throw refuseCachingV1("failed","bootstrap.install-pack-past-its-bound");
  });
  request.check();await progress?.finish({bytes:streamed,units:finished,unitsTotal:plan.units.length});request.check();
  packed.sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:0);
  const plannedPaths=function*(){yield* plan.directories;for(const row of plan.links)yield row.path;for(const row of proof.rows)yield row.path;for(const unit of plan.units)yield* unit.entries;};
  const inodeUpperBound=fleetInstallPlannedInodeUpperBoundV1(plannedPaths(),request.check);
  const index={version:installIndexVersion,inodeUpperBound,directories:[...plan.directories].sort(),links:[...plan.links].sort((left,right)=>left.path<right.path?-1:1),hardlinks:proof.rows,units:packed};
  guardIndex(index);
  const encoded=Buffer.from(JSON.stringify(index));
  if(encoded.byteLength>policy.installIndexMaximumBytes)throw refuseCachingV1("invalid","bootstrap.install-index-exceeds-its-bound");
  const text=gzipSync(encoded,{level:6}),indexBlob={sha256:createHash("sha256").update(text).digest("hex"),bytes:text.byteLength};
  if(text.byteLength>policy.installIndexMaximumBytes)throw refuseCachingV1("invalid","bootstrap.packed-install-index-exceeds-its-bound");
  const scratch=blobTemporaryDirectory(directory);await mkdir(scratch,{recursive:true});
  const temporary=join(scratch,`.${randomBytes(8).toString("hex")}.tmp`);await writeFile(temporary,text,{flag:"wx",mode:0o644});await placeBlobV1(directory,temporary,indexBlob);
  await writeUnitCache(context.root,cache);
  const draft={version:1 as const,key,projectionSha256:request.projectionSha256,runtime:request.runtime,installed,shape,storeRoot:request.storeRoot,fingerprint,roots,index:{...indexBlob,units:packed.length,links:plan.links.length,packedBytes:total},lock,createdAtMs:context.now()};
  await proof.recheck();request.check();
  const after=await request.scan();
  if(after.sha256!==shape.sha256||after.entries!==shape.entries){request.event?.({stage:"skip",detail:`the tree changed while it was packed: ${shape.entries} entries before, ${after.entries} after`});return false;}
  request.event?.({stage:"pack",detail:await fleetInstallOutsideRootsV1(request.directory,roots,request.check)});
  const signed=signFleetDocumentV1(context.root,"cache-write","install-pack",signedText(draft,origin));
  if(signed===undefined||signed.origin!==origin){request.event?.({stage:"skip",detail:"this machine has no fleet identity to sign the pack"});return false;}
  const manifest:FleetInstallManifestV1={...draft,publisher:{origin:signed.origin,signature:signed.signature}};
  guard(manifest,"Closed install manifest required");
  const staged=join(directory,`.${randomBytes(8).toString("hex")}.json.tmp`);
  await writeFile(staged,JSON.stringify(manifest)+"\n",{flag:"wx",mode:0o644});
  await rename(staged,join(directory,key+policy.installManifestSuffix));
  request.event?.({stage:"publish",detail:key,bytes:total});
  await announce(context,key,manifest);
  return true;
 }catch(error){
  if(error instanceof Error&&/cancel|abort/iu.test(error.message))throw error;
  request.event?.({stage:"skip",detail:`publish failed: ${error instanceof Error?error.message:String(error)}`});
  return false;
 }
}

/** 📚️ Reads the index blob a manifest names; `undefined` when it is missing, short, corrupt or not a closed index. */
export async function fleetInstallIndexV1(directory:string,manifest:FleetInstallManifestV1):Promise<FleetInstallIndexV1|undefined>{
 try{
  const path=blobPathOf(directory,manifest.index.sha256),facts=await stat(path);
  if(!facts.isFile()||facts.size<1||facts.size!==manifest.index.bytes||facts.size>policy.installIndexMaximumBytes)return undefined;
  const chunks:Buffer[]=[];
  for await(const chunk of createReadStream(path,{end:facts.size-1}))chunks.push(chunk as Buffer);
  const bytes=Buffer.concat(chunks);
  if(bytes.byteLength!==manifest.index.bytes||createHash("sha256").update(bytes).digest("hex")!==manifest.index.sha256)return undefined;
  const value=JSON.parse(gunzipSync(bytes,{maxOutputLength:policy.installIndexMaximumBytes}).toString("utf8")) as FleetInstallIndexV1;guardIndex(value);return value;
 }catch{return undefined;}
}

/** 🧹️ Keeps the newest `installKeepStates` published states of each runtime (platform and architecture) and drops every older manifest, then every blob no kept manifest or index names (blobs and temporary files younger than an hour stay: a publisher may be about to name them); a store holds a few lock states, never every one the fleet has seen. */
export async function pruneFleetInstallsV1(directory:string,now:number,keep:number=policy.installKeepStates):Promise<number>{
 const rows:{name:string;createdAtMs:number;manifest:FleetInstallManifestV1}[]=[];let removed=0;
 for(const name of await readdir(directory).catch(()=>[] as string[])){
  const path=join(directory,name);
  if(name.endsWith(".tmp")){const facts=await stat(path).catch(()=>undefined);if(facts&&now-facts.mtimeMs>3600000){await rm(path,{force:true});removed++;}continue;}
  if(!name.endsWith(policy.installManifestSuffix))continue;
  try{const value=JSON.parse(await readFile(path,"utf8")) as FleetInstallManifestV1;guard(value,"Closed install manifest required");rows.push({name,createdAtMs:value.createdAtMs,manifest:value});}catch{}
 }
 rows.sort((left,right)=>right.createdAtMs-left.createdAtMs);
 const seen=new Map<string,number>(),kept:typeof rows=[];
 for(const row of rows){
  const runtime=`${row.manifest.runtime.platform}-${row.manifest.runtime.arch}`,newer=seen.get(runtime)??0;
  seen.set(runtime,newer+1);
  if(newer<keep)kept.push(row);else{await rm(join(directory,row.name),{force:true});removed++;}
 }
 const referenced=new Set<string>();
 for(const row of kept){
  const index=await fleetInstallIndexV1(directory,row.manifest);
  if(index===undefined)return removed;
  referenced.add(row.manifest.index.sha256);for(const unit of index.units)referenced.add(unit.sha256);
 }
 const base=join(directory,...policy.installBlobDirectory);
 for(const folder of await readdir(base).catch(()=>[] as string[])){
  const inside=join(base,folder);
  if(folder.startsWith(".")){const facts=await stat(inside).catch(()=>undefined);if(facts&&now-facts.mtimeMs>3600000){await rm(inside,{force:true});removed++;}continue;}
  await poolV1((await readdir(inside).catch(()=>[] as string[])).filter(name=>!referenced.has(name)),policy.installPackConcurrency,async name=>{
   const facts=await stat(join(inside,name)).catch(()=>undefined);
   if(facts&&now-facts.mtimeMs>3600000){await rm(join(inside,name),{force:true});removed++;}
  });
 }
 return removed;
}

const authorised=(context:FleetFetchContextV1,json:boolean):Record<string,string>=>({...(context.remote?.token?{authorization:`Bearer ${context.remote.token}`}:{}),...(json?{"content-type":"application/json"}:{})});

async function announce(context:FleetFetchContextV1,key:string,manifest:FleetInstallManifestV1):Promise<void>{
 const remote=context.remote;if(remote?.authenticated!==true)return;
 const body=JSON.stringify(manifest);
 try{const response=await context.fetch(`${remote.endpoint}/${remote.instance}/v1/cache/${key}`,{method:"PUT",headers:{...authorised(context,false),"content-length":String(Buffer.byteLength(body))},body,signal:AbortSignal.timeout(policy.httpTimeoutMilliseconds)});await response.body?.cancel().catch(()=>{});}catch{}
}

/** 📤️ Verifies each compressed archive using bounded reads, then passes the same open file to tar. */
export async function extractFleetPackUnitsV1(directory:string,units:readonly Readonly<{path:string;sha256:string;bytes:number}>[],target:string,check:()=>void):Promise<void>{
 await poolV1(units,policy.installPackConcurrency,async unit=>{
  check();
  const file=await open(blobPathOf(directory,unit.sha256),"r");
  try{
   const facts=await file.stat({bigint:true});
   if(!facts.isFile()||facts.size!==BigInt(unit.bytes))throw refuseCachingV1("failed","bootstrap.a-pack-blob-is-missing-or-has");
   const sameArchive=async()=>{
    const current=await file.stat({bigint:true});
    return current.size===facts.size&&current.mtimeNs===facts.mtimeNs&&current.ctimeNs===facts.ctimeNs;
   };
   const hash=createHash("sha256"),buffer=Buffer.allocUnsafe(Math.min(1<<20,unit.bytes));
   let read=0;
   while(read<unit.bytes){
    check();
    const {bytesRead}=await file.read(buffer,0,Math.min(buffer.length,unit.bytes-read),read);
    if(bytesRead===0)break;
    hash.update(buffer.subarray(0,bytesRead));read+=bytesRead;
   }
   if(read!==unit.bytes||hash.digest("hex")!==unit.sha256||!await sameArchive())throw refuseCachingV1("invalid","bootstrap.a-pack-blob-does-not-match-its");
   check();
   const child=runTar(["-xzf","-","-m",...process.platform==="darwin"?["--options","!mac-ext"]:[],"--no-same-owner","-C",target],target,check,[file.fd,"ignore","pipe"]);
   let said="";child.stderr?.on("data",chunk=>{said=(said+chunk).slice(-300);});
   if(await closed(child)!==0)throw refuseCachingV1("failed","fleet-fetch.tar-refused-a-pack-blob",{said:said.trim()});
   if(!await sameArchive())throw refuseCachingV1("invalid","bootstrap.a-pack-blob-does-not-match-its");
  }finally{await file.close();}
 });
}

/** 📥️ Restores the roots of an install state from the group store: verifies the manifest's signature, lockfile binding and index, verifies and extracts each archive, recreates links and empty directories, then proves the tree equals the publisher's per-file fingerprint and the installer's own shape. Any disagreement removes what was placed and answers `false`, which costs one real installation and never a wrong tree. */
export async function fleetInstallRestoreV1(request:FleetInstallRequestV1,manifest?:FleetInstallManifestV1):Promise<boolean>{
 request={...request,context:await fleetFetchSettleV1(request.context)};
 const {context}=request,directory=directoryOf(context,request.space),key=fleetInstallKeyV1(request.projectionSha256,request.runtime),found=manifest??await fleetInstallManifestV1(context,key,request.space);
 if(directory===undefined||!found||found.key!==key||found.projectionSha256!==request.projectionSha256||JSON.stringify(found.runtime)!==JSON.stringify(request.runtime))return false;
 if(new Set(found.roots).size!==found.roots.length||found.roots.some(root=>!fleetInstallPathFitsV1(request.directory,root)||!request.roots.includes(root)))return false;
 try{
  for(const root of found.roots)if(await fleetInstallDirectoryV1(request.directory,root,request.check)!==undefined)return false;
 }catch(error){
  request.check();
  request.event?.({stage:"skip",detail:error instanceof Error?error.message:String(error)});
  return false;
 }
 const machine=context.root===undefined?undefined:readFleetMachineV1(context.root),currentLock=request.lock??await lockOf(request.directory,request.lockFile);
 if(machine===undefined||machine.storeRoot===undefined||currentLock===undefined)return false;
 if(found.lock.sha256!==currentLock.sha256||found.lock.packages!==currentLock.packages){request.event?.({stage:"skip",detail:"the pack was installed from other packages than this lockfile pins"});return false;}
 const registry=createFleetRegistryV1({storeRoot:machine.storeRoot,group:machine.group,pinsPath:machinePathV1(context.root!,".cache","f","identity","pins-install.json")});
 const {publisher,...bare}=found;
 if(!await verifyFleetDocumentV1(registry,publisher.origin,"cache-write","install-pack",signedText(bare,publisher.origin),publisher.signature)){request.event?.({stage:"skip",detail:"the pack is not signed by a registered fleet origin"});return false;}
 const index=await fleetInstallIndexV1(directory,found);
 if(index===undefined){request.event?.({stage:"skip",detail:"the pack index is missing or corrupt"});return false;}
 const packedBytes=index.units.reduce((sum,unit)=>sum+unit.bytes,0);
 if(index.units.length!==found.index.units||index.links.length!==found.index.links||packedBytes!==found.index.packedBytes||packedBytes>policy.installMaximumBytes){
  request.event?.({stage:"skip",detail:"the archive counts or sizes disagree with the index"});return false;
 }
 let restoreHardlinks:ReturnType<typeof planFleetInstallHardlinkRestoreV1>;
 const platform=process.platform,links:{path:string;target:string;relative:boolean}[]=[];
 try{
  restoreHardlinks=planFleetInstallHardlinkRestoreV1(request.directory,found.roots,index);
  for(const link of index.links){
   request.check();
   const binding=fleetInstallLinkBindingV1(link.target,link.path,found.storeRoot,platform);
   const target=binding===undefined?undefined:fleetInstallRetargetV1(link.target,binding,request.storeRoot,platform);
   if(binding===undefined||target===undefined)throw refuseCachingV1("invalid","bootstrap.install-link-lies-outside-its-authenticated-checkout",{path:String(link.path)});
   links.push({path:link.path,target,relative:binding.kind==="relative"});
  }
 }catch(error){request.check();request.event?.({stage:"skip",detail:error instanceof Error?error.message:String(error)});return false;}
 const indexedMinimum=fleetInstallInodeLowerBoundV1(index.directories,[...index.links.map(link=>link.path),...index.hardlinks.map(link=>link.path),...index.units.map(unit=>unit.path)],true);
 if(index.inodeUpperBound<indexedMinimum)throw new FleetInstallInodeProofRefusalV1();
 const requiredInodes=Math.max(index.inodeUpperBound,found.shape.entries)+policy.installInodeReserve,space=readFreeSpaceV1(request.directory,{nearest:true});
 if(!Number.isSafeInteger(requiredInodes))throw new FleetInstallInodeProofRefusalV1();
 if(space.known&&fleetInstallInodeRefusalV1(space.freeInodes,requiredInodes))throw new FleetInstallInodeRefusalV1(request.directory,space.freeInodes!,requiredInodes);
 const placed=found.roots.map(root=>join(request.directory,...root.split("/")));
 const undo=async()=>{for(const path of [...placed].reverse())await request.remove(path).catch(()=>{});};
 try{
  request.event?.({stage:"restore",detail:"extract",bytes:found.index.packedBytes});
  for(const path of index.directories)await mkdir(join(request.directory,...path.split("/")),{recursive:true});
  await extractFleetPackUnitsV1(directory,index.units,request.directory,request.check);
  await restoreHardlinks(request.check);
  request.check();
  for(const link of links){
   request.check();
   const path=join(request.directory,...link.path.split("/"));
   await mkdir(dirname(path),{recursive:true});
   let type:"dir"|"file"|"junction"|undefined;
   if(platform==="win32"){
    const relativeDirectory=link.relative&&(await stat(join(dirname(path),link.target))).isDirectory();
    type=link.relative?(relativeDirectory?"dir":"file"):"junction";
   }
   await symlink(link.target,path,type);
  }
  const fingerprint=await fleetInstallFingerprintV1(request.directory,found.roots,request.storeRoot,request.check);
  const fingerprintDifference=fleetInstallRestoreDifferenceV1(found.fingerprint,fingerprint);
  if(fingerprintDifference)throw refuseCachingV1("invalid","bootstrap.restored-tree-differs-from-its-publisher",fingerprintDifference);
  const shape=await request.scan(),difference=fleetInstallRestoreDifferenceV1(found.fingerprint,fingerprint,found.shape,shape,found.storeRoot===request.storeRoot);
  if(difference?.field==="entries")request.event?.({stage:"skip",detail:await fleetInstallOutsideRootsV1(request.directory,found.roots,request.check)});
  if(difference)throw refuseCachingV1("invalid","bootstrap.restored-tree-differs-from-its-publisher",difference);
  request.event?.({stage:"restore",detail:key});
  return true;
 }catch(error){
  await undo();request.check();
  request.event?.({stage:"skip",detail:`restore failed: ${error instanceof Error?error.message:String(error)}`});
  return false;
 }
}

/** 🌱️ Publishes every already installed and sealed generation of this machine that the fleet does not have yet, one after the other (the same operation as the publish after an install, so a warm machine seeds the fleet); returns how many were published now, how many the fleet already had and how many could not be published. */
export async function fleetInstallSeedV1(requests:readonly FleetInstallRequestV1[]):Promise<Readonly<{published:number;present:number;failed:number}>>{
 let published=0,present=0,failed=0;
 for(const request of requests){
  const directory=directoryOf(request.context,request.space),key=fleetInstallKeyV1(request.projectionSha256,request.runtime);
  if(directory!==undefined&&await fleetInstallManifestV1(request.context,key,request.space)){present++;continue;}
  const refusal=directory===undefined?undefined:await fleetInstallRoomRefusalV1(request.context,directory);
  if(refusal!==undefined){request.event?.({stage:"skip",detail:refusal});continue;}
  if(await fleetInstallPublishV1(request).catch(()=>false))published++;else failed++;
 }
 return {published,present,failed};
}

/** 🎟️ What an acquisition hands back: whether the tree was restored, and the publish and release steps of the claim it may hold. */
export type FleetInstallAcquisitionV1=Readonly<{restored:boolean;publish():Promise<boolean>;release():Promise<void>}>;

const callClaim=async(context:FleetFetchContextV1,key:string,action:"claim"|"renew"|"release",body:Record<string,unknown>):Promise<Readonly<{status:number;state:string}>|undefined>=>{
 const remote=context.remote;if(remote?.authenticated!==true)return undefined;
 try{
  const response=await context.fetch(`${remote.endpoint}/${remote.instance}/claim/nx/${key}${action==="claim"?"":"/"+action}`,{method:"POST",headers:authorised(context,true),body:JSON.stringify(body),signal:AbortSignal.timeout(policy.httpTimeoutMilliseconds)});
  const value=await response.json().catch(()=>({})) as {state?:string};
  return {status:response.status,state:value.state??""};
 }catch{return undefined;}
};
const awaitStored=async(context:FleetFetchContextV1,key:string):Promise<string|undefined>=>{
 const remote=context.remote;if(remote?.authenticated!==true)return undefined;
 try{
  const response=await context.fetch(`${remote.endpoint}/${remote.instance}/claim/nx/${key}/await?timeoutMilliseconds=${policy.installAwaitMilliseconds}`,{headers:authorised(context,false),signal:AbortSignal.timeout(policy.installAwaitMilliseconds+policy.httpTimeoutMilliseconds)});
  return ((await response.json().catch(()=>({}))) as {state?:string}).state;
 }catch{return undefined;}
};

/** 🛎️ Restores the install state from the fleet when it is published, otherwise takes the fleet claim so that exactly one machine installs it while the others wait for the published archive; every failure of the claim route, the store or the wait degrades to a plain local installation. The caller installs when `restored` is false and then calls `publish`, always `release` at the end. A published state is restored whatever room the store has; a machine takes a claim and waits for another only while the store has room to publish, asked again before every turn of the wait. */
export async function fleetInstallAcquireV1(request:FleetInstallRequestV1):Promise<FleetInstallAcquisitionV1>{
 request={...request,context:await fleetFetchSettleV1(request.context)};
 const {context}=request,none:FleetInstallAcquisitionV1={restored:false,publish:async()=>false,release:async()=>{}};
 if(directoryOf(context,request.space)===undefined)return none;
 const key=fleetInstallKeyV1(request.projectionSha256,request.runtime),owner=request.owner??`${hostname().replace(/[^A-Za-z0-9._-]/gu,"-")}:${process.pid}:${randomBytes(3).toString("hex")}`;
 let stale=false;
 const attempt=async():Promise<boolean>=>{const manifest=await fleetInstallManifestV1(context,key,request.space);if(!manifest)return false;if(await fleetInstallRestoreV1(request,manifest))return true;stale=true;return false;};
 if(await attempt())return {...none,restored:true};
 if(stale||context.remote?.authenticated!==true)return {restored:false,publish:()=>fleetInstallPublishV1(request,stale),release:async()=>{}};
 const started=context.now(),deadline=started+policy.installWaitMaximumMilliseconds;
 const directory=directoryOf(context,request.space)!;
 let noticed=-Infinity,timer:ReturnType<typeof setInterval>|undefined,held=false;
 const release=async():Promise<void>=>{if(timer){clearInterval(timer);timer=undefined;}if(held){held=false;await callClaim(context,key,"release",{owner});}};
 try{
  for(;;){
   request.check();
   const refusal=await fleetInstallRoomRefusalV1(context,directory);
   if(refusal!==undefined){
    if(noticed>-Infinity&&await attempt())return {...none,restored:true};
    request.event?.({stage:"skip",detail:refusal});return {restored:false,publish:()=>fleetInstallPublishV1(request,stale),release};
   }
   const claim=await callClaim(context,key,"claim",{owner,ttlMilliseconds:policy.installClaimTtlMilliseconds});
   if(claim===undefined||claim.state==="full")return {restored:false,publish:()=>fleetInstallPublishV1(request,stale),release};
   if(context.now()>deadline){request.event?.({stage:"fallback",detail:"wait-exceeded",milliseconds:context.now()-started});return {restored:false,publish:()=>fleetInstallPublishV1(request,stale),release};}
   if(claim.state==="granted"){
    held=true;
    let beats=0;
    timer=setInterval(()=>{if(++beats>policy.installClaimMaximumBeats){clearInterval(timer);timer=undefined;return;}void callClaim(context,key,"renew",{owner,ttlMilliseconds:policy.installClaimTtlMilliseconds});},policy.installClaimRenewMilliseconds);
    timer.unref?.();
    request.event?.({stage:"claim",detail:key});
    if(await attempt()){await release();return {...none,restored:true};}
    return {restored:false,publish:()=>fleetInstallPublishV1(request,stale),release};
   }
   const at=context.now();
   if(at-noticed>=policy.installWaitNoticeMilliseconds){noticed=at;request.event?.({stage:"wait",detail:key,milliseconds:at-started});}
   const outcome=await awaitStored(context,key);
   if(outcome===undefined)return {restored:false,publish:()=>fleetInstallPublishV1(request,stale),release};
   if(outcome==="stored"){
    if(await attempt())return {...none,restored:true};
    stale=true;request.event?.({stage:"fallback",detail:"stored-unrestorable",milliseconds:context.now()-started});
    return {restored:false,publish:()=>fleetInstallPublishV1(request,true),release};
   }
   const pause=fleetInstallAwaitPaceV1(context.now()-at,outcome);
   if(pause>0)await new Promise<void>(resolve=>setTimeout(resolve,pause));
  }
 }catch(error){await release();throw error;}
}

/** 🧩️ How one scope of a funding was obtained: `restored` from the fleet (no installation ran) or `installed` here, and whether the fleet received the tree. */
export type FleetInstallScopeResultV1<T>=Readonly<{origin:"restored"|"installed";value:T;published:boolean;key:string}>;

/** 🧩️ One scope of a funding: a pack of the same inputs and host class is restored and must qualify, otherwise (no pack, a damaged pack, a tree that does not qualify) the roots a restore placed are removed, `install` runs and the tree is published once it qualified. `qualify` is the caller's own proof of a complete tree. A cancellation propagates, anything else ends in a local installation. */
export async function fleetInstallScopeV1<T>(request:FleetInstallRequestV1,steps:Readonly<{install:()=>Promise<void>;qualify:()=>Promise<T>}>):Promise<FleetInstallScopeResultV1<T>>{
 const key=fleetInstallKeyV1(request.projectionSha256,request.runtime);
 let acquisition:FleetInstallAcquisitionV1={restored:false,publish:async()=>false,release:async()=>{}};
 try{acquisition=await fleetInstallAcquireV1(request);}catch(error){request.check();if(isFleetInstallInodeRefusalV1(error))throw error;request.event?.({stage:"skip",detail:`fleet lookup failed: ${error instanceof Error?error.message:String(error)}`});}
 let repaired=false;
 try{
  if(acquisition.restored){
   try{return {origin:"restored",value:await steps.qualify(),published:false,key};}
   catch(error){
    request.check();request.event?.({stage:"skip",detail:`restored tree did not qualify: ${error instanceof Error?error.message:String(error)}`});
    for(const root of request.roots)await request.remove(join(request.directory,...root.split("/"))).catch(()=>{});
    repaired=true;
   }
  }
  await steps.install();
  const value=await steps.qualify(),published=repaired?await fleetInstallPublishV1(request,true).catch(()=>false):await acquisition.publish().catch(()=>false);
  return {origin:"installed",value,published,key};
 }finally{await acquisition.release().catch(()=>{});}
}
