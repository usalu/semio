import {noticeLanguagesV1} from "../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import { refuseBuildV1 } from "../📖️texts/🟦️.ts";
import { errorTextV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import{createHash}from"node:crypto";
import{constants,chmodSync,closeSync,existsSync,fstatSync,fsyncSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,readdirSync,realpathSync,renameSync,rmSync,writeSync}from"node:fs";
import{dirname,isAbsolute,join,relative,resolve,sep}from"node:path";
import policyData from"./🔣️.json"with{type:"json"};
import{noteRestartProgressV1}from"../🧷️format-stamps/🔄️reexec/📈️progress/🟨️.mjs";
import{snapshotOriginOfRootV1}from"../📸️snapshot/🧷️origin/🟨️.mjs";

/** 🏛️ The sealed implementation store: the build tool runs from an immutable, content-addressed snapshot of its own sources, so a half-finished edit of the live tree never reaches a running or a new command. This file holds what every process needs before it can run anything: the closed policy, the mode switch, the store layout, the closed records and the cheap stat fingerprint that tells a fresh snapshot from a drifted one. It imports only Node built-ins and the first-party descriptor accessor (the front door loads it before any workspace dependency exists).
 * @see ./🔣️.json the policy, ./🧬️schema/🔣️.json its schema, ./📤️promotion/🟦️.ts how a drifted tree is promoted, ./📥️execution/🟦️.ts the seam of a command */
export type SealedLanguageV1="en"|"de";
/** 🔀️ The implementation a command runs from: the sealed snapshot (the only one that runs a command), or a promotion of the live tree to a new snapshot (runs nothing). */
export type ImplementationModeV1="sealed"|"promote";
/** 🌍️ One message of the policy in every declared language. */
export type SealedTextV1=Readonly<Record<SealedLanguageV1,string>>;
/** 📐️ The closed policy of the store exactly as its schema declares it: modes, languages, bounds, timings, lock, check and the bilingual texts. */
export interface SealedPolicyV1{readonly version:1;readonly modeVariable:string;readonly defaultMode:"sealed";readonly modes:readonly ImplementationModeV1[];readonly languages:readonly SealedLanguageV1[];readonly cacheDirectory:string;readonly stampedFiles:readonly(string|Readonly<{ecosystem:string;role:"locks"|"scope"}>)[];readonly keepPrevious:number;readonly quietMilliseconds:number;readonly stageLeaseMilliseconds:number;readonly maximumBytes:number;readonly scanBytes:number;readonly maximumTextCharacters:number;readonly maximumPathCharacters:number;readonly maximumCommandLineCharacters:number;readonly settleMilliseconds:number;readonly captureRounds:number;readonly moduleCompanions:readonly string[];readonly captureAttempts:number;readonly blockedRetryMilliseconds:number;readonly startReportMilliseconds:number;readonly coalesceMilliseconds:number;readonly helpTokens:readonly string[];readonly leadingWords:readonly string[];readonly maximumBlockedRows:number;readonly maximumBlockedDetailCharacters:number;readonly shownBlockedRows:number;readonly lock:Readonly<{leaderMaximumMilliseconds:number;pollMilliseconds:number;busyTimeoutMilliseconds:number;followerMaximumMilliseconds:number;currentMaximumMilliseconds:number}>;readonly light:Readonly<{freshMilliseconds:number;promoteAfterMilliseconds:number;refuseAfterMilliseconds:number;refreshDebounceMilliseconds:number;refreshClass:"interactive"|"batch"|"speculative";idleResidentMaximumMegabytes:number}>;readonly promotion:Readonly<{rule:"explicit"|"drift";verdictKeep:number;spreadMilliseconds:number;ownLimit:Readonly<{marginMegabytes:number;floorMegabytes:number;sampleMilliseconds:number;retryAfterMilliseconds:number;maximumStops:number;forgetMilliseconds:number}>;agedMilliseconds:number;settleMilliseconds:number;deferMaximumMilliseconds:number;noticeMilliseconds:number;current:readonly(readonly string[])[];stored?:Readonly<{environment:string;exit:number;notVerified:string;removed:readonly string[];job:Readonly<Record<string,string>>;copies:Readonly<{inside:readonly string[];beside:readonly string[];besideBase:readonly string[]}>}>;stage:Readonly<{environment:string;value:string;settleMilliseconds:number;deferMaximumMilliseconds:number;reuseMilliseconds:number}>;adoption:Readonly<{environment:string;from:readonly string[];to:string}>;group:Readonly<{rounds:number;maximumMilliseconds:number;debounceMilliseconds:number}>;verify:Readonly<{operations:readonly string[];maximumMilliseconds:number;restageAttempts:number;stageParallel:number;stageMegabytes:number;checkMegabytes:number;publicationMegabytes:number;publication:Readonly<{capBasisPoints:number;marginBasisPoints:number;marginMaximumMegabytes:number;windowSamples:number;boundMegabytes:number;segmentMegabytes:number;segmentFloorMegabytes:number;degradeAfterMilliseconds:number;deferAfterMilliseconds:number;progressWindowMilliseconds:number;progressSpareMegabytes:number;deferMaximumMilliseconds:number}>;stageCoreShare:number}>}>;readonly check:Readonly<{argument:string;floorMilliseconds:number;ceilingMilliseconds:number;baselineMultiplierBasisPoints:number;loadStretchMaximumBasisPoints:number;loadAttempts:number;loadRetryGrowthBasisPoints:number;maximumOutputBytes:number;commands:readonly(readonly string[])[];commandMilliseconds:number;selfCheckVariable:string}>;readonly readyDescriptor:number;readonly codeLoaders:Readonly<Record<string,"ts"|"tsx"|"js"|"jsx">>;readonly texts:Readonly<Record<string,SealedTextV1|Readonly<Record<string,SealedTextV1>>>>}

/** 📜️ The closed policy of the store. */
export const sealedPolicyV1:SealedPolicyV1=policyData as unknown as SealedPolicyV1;
/** 📇️ The selected manager's lock or scope file names, read as data so no manager module loads. */
function managerFilesV1(ecosystem:string,role:"locks"|"scope",environment:Readonly<Record<string,string|undefined>>):readonly string[]{
 const directory=new URL("../../⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/",import.meta.url),read=(path:string)=>JSON.parse(readFileSync(new URL(path,directory),"utf8")),catalog=read("🔣️catalog.json").adapters as Record<string,string>,selection=read("🔣️policy.json").selection as Record<string,string>,protocol=read("🧬️schema/🔣️.json")["$defs"].Protocol.const as {selectionEnvironment:string};
 const id=environment[protocol.selectionEnvironment.replace("{ECOSYSTEM}",ecosystem.toUpperCase().replace(/-/gu,"_"))]||selection[ecosystem];
 if(!id)throw refuseBuildV1("invalid","sealed.selected-package-manager-required",{ecosystem:String(ecosystem)});
 const folder=catalog[id];if(folder===undefined)throw refuseBuildV1("invalid","sealed.registered-package-manager-required",{id:String(id)});
 const descriptor=read(folder+"/🔣️.json") as {ecosystem:string;locks:{name:string}[];configurations:Record<string,string[]>};
 if(descriptor.ecosystem!==ecosystem)throw refuseBuildV1("invalid","sealed.package-manager-of-the-selected-ecosystem-required",{ecosystem:String(ecosystem),id:String(id)});
 return role==="locks"?descriptor.locks.map(lock=>lock.name):descriptor.configurations.scope!;
}
/** 🏷️ Resolves semantic manager roles through the defining accessor, retaining every selected file. */
export function sealedStampedFilesV1(policy:SealedPolicyV1=sealedPolicyV1,environment:Readonly<Record<string,string|undefined>>=process.env):readonly string[]{const files:string[]=[];for(const entry of policy.stampedFiles){if(typeof entry==="string"){files.push(entry);continue;}if(entry.role!=="locks"&&entry.role!=="scope")throw refuseBuildV1("invalid","sealed.closed-selected-manager-file-role-required");const names=managerFilesV1(entry.ecosystem,entry.role,environment);for(const name of names){if(!name||name.includes("\\")||/[!*?{}]/u.test(name)||name.split("/").some(part=>!part||part==="."||part===".."))throw refuseBuildV1("invalid","sealed.relative-selected-manager-file-required");files.push(name);}}return Object.freeze([...new Set(files)]);}

/** 🧷️ The selected manager files a receipt must name as present or absent before it can establish freshness. */
export function sealedManagerStampedFilesV1(policy:SealedPolicyV1=sealedPolicyV1,environment:Readonly<Record<string,string|undefined>>=process.env):readonly string[]{
 return sealedStampedFilesV1({...policy,stampedFiles:policy.stampedFiles.filter(entry=>typeof entry!=="string")},environment);
}


/** 🧬️ One captured file of the live tree: its repository path, content digest and the stat stamp it had when it was captured. */
export type SealedFileStampV1=readonly[path:string,sha256:string,stamp:string];
/** 🌳️ The facts a snapshot rests on: its files with stamps, the identity of every ancestor directory, the digest of every directory listing the capture depended on and every path it found absent. */
export interface SealedTreeV1{readonly files:readonly SealedFileStampV1[];readonly directories:readonly(readonly[path:string,device:string,inode:string])[];readonly listings:readonly(readonly[path:string,digest:string])[];readonly absent:readonly string[]}
/** 👈️ The pointer to the snapshot an entry currently runs from. */
export interface SealedPointerV1{readonly version:1;readonly entry:string;readonly digest:string;readonly loader:string;readonly bytes:number;readonly files:number;readonly promotedAtMs:number;readonly previous:readonly string[]}
/** 🧮️ What a promotion changed against the snapshot it replaced: the cause of a new implementation digest (a rebuild of the graph must trace back to an edited input or to such a change). */
export interface SealedChangesV1{readonly previous:string|null;readonly added:number;readonly removed:number;readonly changed:number;readonly paths:readonly string[]}
/** 🧾️ What a promotion proved about one snapshot. */
export interface SealedReceiptV1{readonly version:2;readonly entry:string;readonly digest:string;readonly loader:string;readonly createdAtMs:number;readonly capturedAtMs?:number;readonly exactSource?:true;readonly changes:SealedChangesV1;readonly validation:Readonly<{syntaxFiles:number;syntaxMilliseconds:number;loadMilliseconds:number|null}>;readonly tree:SealedTreeV1|null}
/** 🚧️ One place that blocks a promotion. */
/** 🧾️ One place a candidate is refused: `message` is the compact summary (one line, at most 300 characters); `detail` is the whole reason in every language when the summary had to be cut. */
export interface SealedRowV1{readonly path:string;readonly line:number;readonly column:number;readonly message:string;readonly detail?:string}
/** 🚫️ The record of the last blocked promotion: what blocked it and the fingerprint of the tree that was refused, so the same tree is never captured twice. */
export interface SealedBlockedV1{readonly version:1;readonly entry:string;readonly atMs:number;readonly rows:readonly SealedRowV1[];readonly tree:SealedTreeV1|null;readonly transient:boolean}

const hex=/^[a-f0-9]{64}$/u,digits=/^[0-9]+$/u;
/** #️⃣ The SHA-256 of bytes or text as lower-case hexadecimal. */
export const sealedHashV1=(value:Uint8Array|string):string=>createHash("sha256").update(value).digest("hex");
const closed=(value:unknown,keys:readonly string[]):value is Record<string,unknown>=>value!==null&&typeof value==="object"&&!Array.isArray(value)&&Object.keys(value).sort().join(",")===[...keys].sort().join(",");
const text=(value:unknown,maximum=sealedPolicyV1.maximumTextCharacters):value is string=>typeof value==="string"&&value.length>0&&value.length<=maximum;
const count=(value:unknown):value is number=>Number.isSafeInteger(value)&&(value as number)>=0;
const rows=<T>(value:unknown,each:(row:unknown)=>row is T):value is T[]=>Array.isArray(value)&&value.every(each);
const tuple=(size:number)=>(row:unknown):row is unknown[]=>Array.isArray(row)&&row.length===size;

/** 🧱️ Admits a fingerprint record: closed, every row well formed. */
export function sealedTreeOfV1(value:unknown):SealedTreeV1|undefined{
 if(!closed(value,["files","directories","listings","absent"]))return undefined;
 const files=rows(value.files,(row):row is SealedFileStampV1=>tuple(3)(row)&&text((row as unknown[])[0])&&hex.test(String((row as unknown[])[1]))&&text((row as unknown[])[2],200)),directories=rows(value.directories,(row):row is readonly[string,string,string]=>tuple(3)(row)&&typeof (row as unknown[])[0]==="string"&&digits.test(String((row as unknown[])[1]))&&digits.test(String((row as unknown[])[2]))),listings=rows(value.listings,(row):row is readonly[string,string]=>tuple(2)(row)&&text((row as unknown[])[0])&&hex.test(String((row as unknown[])[1]))),absent=rows(value.absent,(row):row is string=>text(row));
 return files&&directories&&listings&&absent?value as unknown as SealedTreeV1:undefined;
}
/** 🪝️ Admits a pointer record. */
export function sealedPointerOfV1(value:unknown):SealedPointerV1|undefined{
 return closed(value,["version","entry","digest","loader","bytes","files","promotedAtMs","previous"])&&value.version===1&&text(value.entry)&&hex.test(String(value.digest))&&hex.test(String(value.loader))&&count(value.bytes)&&value.bytes>0&&count(value.files)&&value.files>0&&count(value.promotedAtMs)&&rows(value.previous,(row):row is string=>hex.test(String(row)))&&value.previous.length<=8?value as unknown as SealedPointerV1:undefined;
}
/** 🪪️ Admits a receipt record. */
export function sealedReceiptOfV1(value:unknown):SealedReceiptV1|undefined{
 if(value===null||typeof value!=="object")return undefined;
 const optional=["capturedAtMs","exactSource"].filter(key=>Object.hasOwn(value,key));
 if(!closed(value,["version","entry","digest","loader","createdAtMs","changes","validation","tree",...optional])||value.version!==2||!(value.capturedAtMs===undefined||count(value.capturedAtMs))||!text(value.entry)||!hex.test(String(value.digest))||!hex.test(String(value.loader))||!count(value.createdAtMs)||!closed(value.changes,["previous","added","removed","changed","paths"])||!(value.changes.previous===null||hex.test(String(value.changes.previous)))||!count(value.changes.added)||!count(value.changes.removed)||!count(value.changes.changed)||!rows(value.changes.paths,(row):row is string=>text(row))||value.changes.paths.length>200||!closed(value.validation,["syntaxFiles","syntaxMilliseconds","loadMilliseconds"])||!count(value.validation.syntaxFiles)||!count(value.validation.syntaxMilliseconds)||!(value.validation.loadMilliseconds===null||count(value.validation.loadMilliseconds)))return undefined;
 if(optional.includes("exactSource")&&(value.exactSource!==true||!count(value.capturedAtMs)||value.tree===null))return undefined;
 return value.tree===null||sealedTreeOfV1(value.tree)?value as unknown as SealedReceiptV1:undefined;
}
const rowOf=(row:unknown):row is SealedRowV1=>row!==null&&typeof row==="object"&&closed(row,"detail"in row?["path","line","column","message","detail"]:["path","line","column","message"])&&text(row.path,1024)&&count(row.line)&&count(row.column)&&text(row.message,300)&&(row.detail===undefined||text(row.detail,sealedPolicyV1.maximumBlockedDetailCharacters));
/** 🛑️ Admits a blocked record. */
export function sealedBlockedOfV1(value:unknown):SealedBlockedV1|undefined{
 return closed(value,["version","entry","atMs","rows","tree","transient"])&&value.version===1&&typeof value.transient==="boolean"&&text(value.entry)&&count(value.atMs)&&rows(value.rows,rowOf)&&value.rows.length>0&&(value.tree===null||sealedTreeOfV1(value.tree)!==undefined)?value as unknown as SealedBlockedV1:undefined;
}

/** 🌐️ The languages a message is rendered in: the one the language protocol chooses, both declared languages when it chooses none. */
export function sealedLanguagesV1(environment:Readonly<Record<string,string|undefined>>=process.env,policy:SealedPolicyV1=sealedPolicyV1):readonly SealedLanguageV1[]{
 return noticeLanguagesV1(policy.languages,environment);
}
/** 🚨️ The text of a caught failure for the person at the terminal: a refusal renders from its catalog in the selected languages (one block per language), anything else is its own message, once when every language renders it the same; never the machine line `code key {values}`.
 * @see ../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts */
export function sealedErrorTextV1(error:unknown,languages:readonly SealedLanguageV1[]):string{
 return[...new Set(languages.map(language=>errorTextV1(error,language)))].join("\n");
}
/** 💬️ Renders one declared text in the selected languages, one block per language; every placeholder must be given. */
export function sealedTextV1(languages:readonly SealedLanguageV1[],key:string,values:Readonly<Record<string,string|number>>={},policy:SealedPolicyV1=sealedPolicyV1):string{
 const entry=key.split(".").reduce<unknown>((table,part)=>(table as Record<string,unknown>|undefined)?.[part],policy.texts) as SealedTextV1|undefined;
 if(!entry||typeof entry.en!=="string"||typeof entry.de!=="string")throw Error("sealed-text-undeclared:"+key);
 return languages.map(language=>entry[language].replace(/\{([A-Za-z]+)\}/gu,(_,name)=>{if(!Object.hasOwn(values,name))throw Error("sealed-text-placeholder-missing:"+name);return String(values[name]);})).join("\n");
}
/** 🎛️ Reads the mode switch: `sealed` runs the stored snapshot (the default and the only mode that runs a command; the live tree is never executed, drift is announced), `promote` promotes the live tree now and runs nothing; any other value, `live` included, is a refusal in both languages. */
export function implementationModeV1(environment:Readonly<Record<string,string|undefined>>=process.env,policy:SealedPolicyV1=sealedPolicyV1):ImplementationModeV1{
 const raw=environment[policy.modeVariable];if(raw===undefined||raw==="")return policy.defaultMode;
 const value=raw.toLowerCase() as ImplementationModeV1;
 if(!policy.modes.includes(value))throw Object.assign(Error(sealedTextV1(sealedLanguagesV1(environment,policy),"mode",{variable:policy.modeVariable,value:raw},policy)),{code:"SEMIO_IMPLEMENTATION_MODE"});
 return value;
}

/** 🗂️ The layout of one entry of the store. */
export interface SealedEntryV1{readonly entry:string;readonly source:string;readonly store:string;readonly directory:string;readonly pointer:string;readonly blocked:string;readonly checked:string;readonly lock:string;snapshot(digest:string):string;receipt(digest:string):string;loader(digest:string):string}
/** 🔑️ The directory name of an entry: the first 16 hexadecimal digits of the digest of its repository path. */
export const sealedEntryKeyV1=(entry:string):string=>sealedHashV1(entry).slice(0,16);
/** 🗺️ Resolves the store of a workspace (outside every checkout copy: it lives in the repository cache root) and the layout of one entry in it. */
export function sealedEntryOfV1(workspace:string,entry:string,policy:SealedPolicyV1=sealedPolicyV1,source:string=workspace):SealedEntryV1{
 const directory=join(sealedStoreDirectoryV1(workspace,policy),sealedEntryKeyV1(entry));
 return Object.freeze({entry,source:resolve(source),store:sealedStoreDirectoryV1(workspace,policy),directory,pointer:join(directory,"current.json"),blocked:join(directory,"blocked.json"),checked:join(directory,"checked.json"),lock:join(directory,"lock.sqlite"),snapshot:(digest:string)=>join(directory,digest+".json"),receipt:(digest:string)=>join(directory,digest+".seal.json"),loader:(digest:string)=>join(directory,digest+".loader.js")});
}
/** 📁️ The directory that holds every entry of the store of one source namespace. A declared snapshot root reaches the cache of the live checkout through a link, so its pointers and partition groups stand in their own folder: two source trees never replace each other's current snapshot.
 * @see ./🧪️tests/🧭️source-namespace/🟦️.test.ts */
export function sealedStoreDirectoryV1(workspace:string,policy:SealedPolicyV1=sealedPolicyV1):string{
 const root=resolve(workspace),store=join(root,...policy.cacheDirectory.split("/"));
 return snapshotOriginOfRootV1(root)===undefined?store:join(store,"source",sealedHashV1(root).slice(0,16));
}

/** 🪦️ Retires the entries of the store whose source file is gone and that no kernel table names any more (the door and the kernels the caller passes are `known`): the entry directory, with its snapshots, receipts and loaders, is removed, so a kernel that was deleted or renamed never lingers as a store entry that every status reads as behind. An entry whose file exists, a known entry, an entry with a live staged candidate and a directory without a readable pointer are never touched (a missing file is read through `lstat`, any error but absence keeps the entry). Answers the entries it retired.
 * @see ./🧪️tests/🗂️store/🟦️.ts */
export function retireOrphanedSealedEntriesV1(workspace:string,known:readonly string[],policy:SealedPolicyV1=sealedPolicyV1,alive:(pid:number)=>boolean=pid=>{try{process.kill(pid,0);return true;}catch(error){return(error as{code?:string}).code==="EPERM";}}):readonly string[]{
 const root=resolve(workspace),directory=sealedStoreDirectoryV1(root,policy),retired:string[]=[];
 let names:string[];try{names=readdirSync(directory);}catch{return retired;}
 for(const name of names.sort()){
  const folder=join(directory,name),pointer=sealedPointerOfV1(parse(join(folder,"current.json")));
  if(pointer===undefined||known.includes(pointer.entry)||sealedEntryKeyV1(pointer.entry)!==name)continue;
  try{lstatSync(join(root,...pointer.entry.split("/")));continue;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT"&&(error as NodeJS.ErrnoException).code!=="ENOTDIR")continue;}
  let leased=false;try{for(const file of readdirSync(folder)){const match=/^[0-9a-f]{64}\.(\d+)\.stage\.json$/u.exec(file);if(match&&alive(Number(match[1]))){leased=true;break;}}}catch{continue;}
  if(leased)continue;
  try{rmSync(folder,{recursive:true,force:true});retired.push(pointer.entry);}catch{}
 }
 return Object.freeze(retired);
}

const parse=(path:string):unknown=>{try{return JSON.parse(readFileSync(path,"utf8"));}catch{return undefined;}};
/** 🧲️ The current pointer of an entry, or nothing when there is none or it is torn or foreign. */
export const readSealedPointerV1=(entry:SealedEntryV1):SealedPointerV1|undefined=>{const value=sealedPointerOfV1(parse(entry.pointer));return value?.entry===entry.entry&&sealedSnapshotInNamespaceV1(entry,value.digest)?value:undefined;};
/** 📄️ The receipt of one snapshot. */
export const readSealedReceiptV1=(entry:SealedEntryV1,digest:string):SealedReceiptV1|undefined=>{const value=sealedReceiptOfV1(parse(entry.receipt(digest)));return value?.digest===digest&&value.entry===entry.entry?value:undefined;};
/** ⛔️ The last blocked promotion of an entry. */
export const readSealedBlockedV1=(entry:SealedEntryV1):SealedBlockedV1|undefined=>{const value=sealedBlockedOfV1(parse(entry.blocked));return value?.entry===entry.entry?value:undefined;};
/** 🔍️ The last stat check of a light command against one snapshot: when it ran, whether the live tree had drifted, and when a detached promotion was last started for it. Light commands read it to skip the check while it is recent. */
export interface SealedCheckedV1{readonly version:1;readonly entry:string;readonly digest:string;readonly atMs:number;readonly drifted:boolean;readonly refreshedAtMs:number|null;readonly driftedSinceMs?:number}
/** 🎟️ Admits a check record. */
export function sealedCheckedOfV1(value:unknown):SealedCheckedV1|undefined{
 return closed(value,["version","entry","digest","atMs","drifted","refreshedAtMs",...value!==null&&typeof value==="object"&&"driftedSinceMs" in value?["driftedSinceMs"]:[]])&&value.version===1&&text(value.entry)&&hex.test(String(value.digest))&&count(value.atMs)&&typeof value.drifted==="boolean"&&(value.refreshedAtMs===null||count(value.refreshedAtMs))&&(value.driftedSinceMs===undefined||count(value.driftedSinceMs))?value as unknown as SealedCheckedV1:undefined;
}
/** ✅️ The check record of one snapshot; a record of another snapshot is no record. */
export const readSealedCheckedV1=(entry:SealedEntryV1,digest:string):SealedCheckedV1|undefined=>{const value=sealedCheckedOfV1(parse(entry.checked));return value?.entry===entry.entry&&value.digest===digest?value:undefined;};
/** 🧳️ Keeps the check record; a store that cannot be written costs the next command one more check and nothing else. */
export function writeSealedCheckedV1(entry:SealedEntryV1,record:SealedCheckedV1):void{try{writeSealedFileV1(entry.checked,JSON.stringify(record));}catch{}}

/** ⏳️ What a light command (help or a declared light operation) does with the sealed snapshot it found. While the snapshot or its last check is younger than `light.freshMilliseconds` it runs it without looking at the tree. Otherwise it asks whether the tree drifted: no drift runs it; a tree already known to be blocked runs it (the promotion would only refuse again); a snapshot older than `light.promoteAfterMilliseconds` is promoted before the command runs; a younger one runs while a detached promotion is started (`start`), at most once per `light.refreshDebounceMilliseconds`. `probed` says that the tree was looked at, so the caller records it.
 * @see ./🧪️tests/🗂️store/🟦️.ts the laws, including the independent model */
export function sealedLightActionV1(input:Readonly<{now:number;promotedAtMs:number;checked:Pick<SealedCheckedV1,"atMs"|"drifted"|"refreshedAtMs">|undefined;drifted:()=>boolean;blocked:()=>boolean}>,policy:SealedPolicyV1=sealedPolicyV1):Readonly<{action:"run"|"promote"|"refresh";probed:boolean;drifted:boolean;start:boolean}>{
 const light=policy.light,age=input.now-input.promotedAtMs,since=input.checked?input.now-input.checked.atMs:Infinity;
 if(Math.min(age,since)<light.freshMilliseconds)return Object.freeze({action:"run",probed:false,drifted:input.checked?.drifted??false,start:false});
 if(!input.drifted())return Object.freeze({action:"run",probed:true,drifted:false,start:false});
 if(input.blocked())return Object.freeze({action:"run",probed:true,drifted:true,start:false});
 if(age>=light.promoteAfterMilliseconds)return Object.freeze({action:"promote",probed:true,drifted:true,start:false});
 const recent=input.checked?.refreshedAtMs!=null&&input.now-input.checked.refreshedAtMs<light.refreshDebounceMilliseconds;
 return Object.freeze({action:"refresh",probed:true,drifted:true,start:!recent});
}
/** 📶️ How long this machine waits after the tools changed before it publishes them unasked: a fixed time inside the window, from a hash of its name, so that the machines of a fleet do not start at the same moment. Pure.
 * @see ./🧪️tests/📶️spread/🟦️.py */
export const publicationSpreadV1=(host:string,windowMilliseconds:number):number=>windowMilliseconds>0?parseInt(createHash("sha256").update(host).digest("hex").slice(0,8),16)%windowMilliseconds:0;
/** 🧷️ What a command does with the snapshot it found when promotion is explicit (`promotion.rule` = `explicit`): it runs it, so a peer's edit of the tool never moves the implementation digest (the key of the graph memo and of the Bazel plan) under a running fleet; every `repo land` promotes the generation it landed (`🛬️landing`), and a drift that no landing promoted is information only. A drifted tree whose newest local change is `promotion.settleMilliseconds` old (quiet: the fleet's replicated edits of the tool reach a worker without any landing), a snapshot older than `promotion.agedMilliseconds`, or a restart after the running implementation yielded to a moved format stamp (it cannot follow the live tree without a new snapshot), promotes a drifted tree that is not known to be blocked on its own (a forgotten promotion cannot run day-old code for ever). The tree is compared at most once per `promotion.noticeMilliseconds` (the shared check record) and a drift that is not promoted is announced once per comparison. A `current` command (`sealedCurrentCommandV1`) is urgent whatever the check record says and promotes every drifted tree, even one known to be blocked (the promotion then reports the block and the command refuses instead of running an older snapshot). A `stage` command (`sealedStageCommandV1`, a readiness stage of a worker) looks at the tree at once and promotes a drifted, unblocked tree once its newest change is `promotion.stage.settleMilliseconds` old, so a stage never runs a snapshot hours behind the settled tree; a tree that still moves or is blocked keeps the snapshot (the trampoline also falls back to it when the promotion fails).
 * Bounded deferral: a drift that a check first saw `driftedSinceMs` ago (the check record keeps it while the same snapshot runs) and that is older than `promotion.deferMaximumMilliseconds` (`promotion.stage.deferMaximumMilliseconds` for a stage) promotes although the tree never was quiet, so continuous edits cannot keep a worker on an old snapshot for ever; a blocked tree still keeps the snapshot.
 * @see ./🧪️tests/🗂️store/🟦️.ts the laws, including the independent model, ./🚦️trampoline/🟦️.ts the caller */
export function sealedExplicitActionV1(input:Readonly<{now:number;promotedAtMs:number;checked:Pick<SealedCheckedV1,"atMs"|"drifted"|"driftedSinceMs">|undefined;restarted:boolean;drifted:()=>boolean;changedAtMs:()=>number;blocked:()=>boolean;current?:boolean;stage?:boolean;spread?:number}>,policy:SealedPolicyV1=sealedPolicyV1):Readonly<{action:"run"|"promote";probed:boolean;drifted:boolean;notice:boolean}>{
 const hard=input.restarted||input.current===true||input.now-input.promotedAtMs>=policy.promotion.agedMilliseconds;
 if(input.stage===true&&!hard&&input.now-input.promotedAtMs<policy.promotion.stage.reuseMilliseconds)return Object.freeze({action:"run",probed:false,drifted:input.checked?.drifted??false,notice:false});
 const urgent=hard||input.stage===true,since=input.checked?input.now-input.checked.atMs:Infinity,wait=input.checked?.drifted?policy.promotion.settleMilliseconds:policy.promotion.noticeMilliseconds;
 if(!urgent&&since<wait)return Object.freeze({action:"run",probed:false,drifted:input.checked?.drifted??false,notice:false});
 if(!input.drifted())return Object.freeze({action:"run",probed:true,drifted:false,notice:false});
 const bound=input.stage===true?policy.promotion.stage.deferMaximumMilliseconds:policy.promotion.deferMaximumMilliseconds,overdue=input.checked?.drifted===true&&input.checked.driftedSinceMs!==undefined&&input.now-input.checked.driftedSinceMs>=bound;
 const asked=input.restarted||input.current===true,own=asked?0:input.spread??0,settled=(milliseconds:number)=>input.now-input.changedAtMs()>=milliseconds+own;
 const promote=input.current===true||(asked||overdue||hard&&(own===0||settled(0))||settled(input.stage===true?policy.promotion.stage.settleMilliseconds:policy.promotion.settleMilliseconds))&&!input.blocked();
 return Object.freeze({action:promote?"promote":"run",probed:true,drifted:true,notice:!promote});
}
/** 🔏️ Whether a command line is one of the commands that run only an implementation sealed from the current live tree (`promotion.current`, the release-critical verbs): its words after the leading words and the options start with one of the declared rows. Such a command promotes a drifted tree before it runs, never in the background and never joins a promotion in flight (it waits for it).
 * @see ./🚦️trampoline/🟦️.ts the caller, ./📤️promotion/🟦️.ts the wait */
export function sealedCurrentCommandV1(argv:readonly string[],policy:SealedPolicyV1=sealedPolicyV1):boolean{
 const words=argv.filter(token=>!token.startsWith("-"));let start=0;
 while(start<words.length&&policy.leadingWords.includes(words[start]!))start++;
 const rest=words.slice(start);
 return policy.promotion.current.some(row=>row.length>0&&row.length<=rest.length&&row.every((word,index)=>rest[index]===word));
}
/** 🌱️ Whether a command runs as a readiness stage of a worker (`promotion.stage`: the ready role sets the declared variable to the declared value for every stage of kind `repo`): such a command promotes the newest settled tree before it runs and falls back to the previous snapshot when that promotion fails, see `sealedExplicitActionV1`. A pure function of the environment.
 * @see ./🚦️trampoline/🟦️.ts the caller, ./🧬️schema/🔣️.json `promotion.stage` */
export function sealedStageCommandV1(environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1=sealedPolicyV1):boolean{return environment[policy.promotion.stage.environment]===policy.promotion.stage.value;}
/** 🗃️ Whether the environment tells this very workspace to run its stored tools (`promotion.stored`: the variable names the root, the job of a test or type check on a worker); another root is not concerned.
 * @see ./🧪️tests/🗃️stored-job/🐍️.py */
export function sealedStoredJobV1(root:string,environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1=sealedPolicyV1):boolean{
 const named=policy.promotion.stored===undefined?undefined:environment[policy.promotion.stored.environment],physical=(path:string):string=>{try{return realpathSync(path);}catch{return resolve(path);}};
 return named!==undefined&&named!==""&&physical(named)===physical(root);
}
/** 🪞️ Whether `root` is a copy of a checkout (it carries a mark of `promotion.stored.copies`) whose store lies outside it by its real path, so anything published there would be published into another checkout.
 * @see ./🧪️tests/🚫️copy-publication/🐍️.py */
export function sealedCopyOfForeignStoreV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):boolean{
 const marks=policy.promotion.stored?.copies,here=resolve(root);
 if(marks===undefined||![...marks.inside.map(name=>join(here,name)),...marks.beside.map(suffix=>here+suffix),...marks.besideBase.map(suffix=>dirname(here)+suffix)].some(path=>existsSync(path)))return false;
 let store=join(here,...policy.cacheDirectory.split("/"));
 while(!existsSync(store))store=dirname(store);
 const inside=relative(realpathSync(here),realpathSync(store));
 return inside===".."||inside.startsWith(".."+sep)||isAbsolute(inside);
}
/** 🚫️ Whether a process of `root` may only run stored tools: it was told so by name, or it is a copy of another checkout's store. */
export const sealedRunsStoredV1=(root:string,environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1=sealedPolicyV1):boolean=>sealedStoredJobV1(root,environment,policy)||sealedCopyOfForeignStoreV1(root,policy);
/** 🏠️ The checkout that owns the store `root` reaches: `root` itself unless its store is a link into another checkout, whose snapshots name that checkout as their source. */
export function sealedStoreOwnerV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):string{
 const parts=policy.cacheDirectory.split("/"),held=realpathSync(join(resolve(root),...parts)),suffix=sep+parts.join(sep);
 return held===join(realpathSync(root),...parts)||!held.endsWith(suffix)?resolve(root):held.slice(0,-suffix.length);
}
/** 🧼️ The environment of a job that runs `root`: nothing inherited that could ask for a publication or a reinstall, the default mode, and the stored tools of that very root. */
export function sealedStoredJobEnvironmentV1(environment:Readonly<Record<string,string>>,root:string,policy:SealedPolicyV1=sealedPolicyV1):Record<string,string>{
 const stored=policy.promotion.stored!;
 return {...Object.fromEntries(Object.entries(environment).filter(([name])=>!stored.removed.some(prefix=>name.toUpperCase().startsWith(prefix)))),...stored.job,[policy.modeVariable]:policy.defaultMode,[stored.environment]:root};
}
/** 🛟️ The environment a `current` command continues with when no implementation of the live tree could be promoted: the install source set to `promotion.adoption.to` when the command asked to adopt a published green generation (the variable holds one of `promotion.adoption.from`), `undefined` for every other command line, so the refusal with exit 75 stays. A pure function.
 * @see ./🚦️trampoline/🟦️.ts the caller, ./🧬️schema/🔣️.json `promotion.adoption` */
export function sealedAdoptionEnvironmentV1(environment:Readonly<Record<string,string|undefined>>,policy:SealedPolicyV1=sealedPolicyV1):Readonly<Record<string,string>>|undefined{
 const {environment:name,from,to}=policy.promotion.adoption,value=environment[name];
 return value!==undefined&&from.includes(value)?Object.freeze({[name]:to}):undefined;
}
/** 🕰️ The newest local change time (`ctime`, which a replicated file takes when it arrives, `mtime` if later) of the paths a drift names; a path that is gone counts by its nearest existing directory. A drifted closure is quiet when this lies `promotion.settleMilliseconds` in the past.
 * @see sealedExplicitActionV1 who asks, sealedTreeDriftV1 who names the paths */
export function sealedChangedAtV1(workspace:string,changed:readonly string[]):number{
 const root=resolve(workspace);let newest=0;
 for(const path of changed){
  let at=path==="."||path===""?root:absolute(root,path);
  for(;;){const row=facts(at);if(row){newest=Math.max(newest,Number(row.mtimeMs),Number(row.ctimeMs));break;}const parent=join(at,"..");if(parent===at||relative(root,parent).startsWith(".."))break;at=parent;}
 }
 return newest;
}
/** 📖️ The text of a stored snapshot when the file is there, as long as its pointer says and hashes to its name; anything else is no snapshot. */
export function readSealedSnapshotV1(entry:SealedEntryV1,pointer:SealedPointerV1):string|undefined{
 try{
  const path=entry.snapshot(pointer.digest),identity=sealedFileIdentityV1(lstatSync(path,{bigint:true})),value=readFileSync(path,"utf8");
  if(Buffer.byteLength(value)!==pointer.bytes||sealedFileIdentityV1(lstatSync(path,{bigint:true}))!==identity)return undefined;
  if(sealedSnapshotTrustedV1(entry,pointer.digest,identity))return value;
  if(sealedHashV1(value)!==pointer.digest)return undefined;
  trustSealedSnapshotV1(entry,pointer.digest,identity);return value;
 }catch{return undefined;}
}
/** 🧾️ The identity of a stored file: device, inode, size and both times in nanoseconds. A write, a rename over the name, a link or a mode change moves one of them, so a file whose identity is the one it had when its content was hashed holds the bytes that were hashed. */
export const sealedFileIdentityV1=(row:Readonly<{dev:bigint;ino:bigint;size:bigint;mtimeNs:bigint;ctimeNs:bigint}>):string=>[row.dev,row.ino,row.size,row.mtimeNs,row.ctimeNs].join(":");
const verifiedPathV1=(entry:Pick<SealedEntryV1,"directory">):string=>join(entry.directory,"verified.json");
/** 🧾️ The identities of the stored snapshots of an entry whose bytes were hashed against their name once (digest to identity), so the next start does not read and hash 58 MB again per entry and per check. A file that is not listed, or listed with another identity, is hashed.
 * @see ./🧪️tests/🧾️verified-identity/🟦️.ts */
export function readSealedVerifiedV1(entry:Pick<SealedEntryV1,"directory">):Readonly<Record<string,string>>{
 const value=parse(verifiedPathV1(entry));
 return value!==null&&typeof value==="object"&&!Array.isArray(value)?Object.fromEntries(Object.entries(value as Record<string,unknown>).filter(([key,item])=>/^[0-9a-f]{64}$/u.test(key)&&typeof item==="string")) as Record<string,string>:{};
}
/** 🧾️ Whether the stored snapshot of a digest still has the identity it was verified with. */
export const sealedSnapshotTrustedV1=(entry:Pick<SealedEntryV1,"directory">,digest:string,identity:string):boolean=>readSealedVerifiedV1(entry)[digest]===identity;
/** 🧾️ Records that the stored snapshot of a digest, with this identity, hashes to its name (the newest `keepPrevious` + 4 records are kept; a lost record only costs one more hash). */
export function trustSealedSnapshotV1(entry:Pick<SealedEntryV1,"directory">,digest:string,identity:string,policy:SealedPolicyV1=sealedPolicyV1):void{
 try{
  const known=readSealedVerifiedV1(entry);if(known[digest]===identity)return;
  writeSealedFileV1(verifiedPathV1(entry),JSON.stringify(Object.fromEntries([...Object.entries(known).filter(([key])=>key!==digest).slice(-(policy.keepPrevious+4)),[digest,identity]])));
 }catch{}
}
/** 🧾️ Trusts the snapshot file this process just wrote under the digest it computed from the same text. */
export function trustWrittenSealedSnapshotV1(entry:SealedEntryV1,digest:string,policy:SealedPolicyV1=sealedPolicyV1):void{try{trustSealedSnapshotV1(entry,digest,sealedFileIdentityV1(lstatSync(entry.snapshot(digest),{bigint:true})),policy);}catch{}}

const snapshotRootsV1=new Map<string,string>();
/** 🏷️ The capture root a stored snapshot names in its header (`{"version":1,"root":...`), read from the first bytes only and remembered per file (a snapshot is named by its digest and never changes); `undefined` when the file or its header cannot be read. */
export function sealedSnapshotRootV1(path:string):string|undefined{
 const known=snapshotRootsV1.get(path);if(known!==undefined)return known;
 let descriptor:number|undefined;
 try{
  descriptor=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));const buffer=Buffer.allocUnsafe(16384),count=readSync(descriptor,buffer,0,buffer.length,0);
  const found=/^\{"version":1,"root":("(?:[^"\\]|\\.)*"),"entry":/u.exec(buffer.toString("utf8",0,count));
  const root=found?JSON.parse(found[1]!) as unknown:undefined;
  if(typeof root!=="string")return undefined;
  if(snapshotRootsV1.size>=256)snapshotRootsV1.clear();
  snapshotRootsV1.set(path,root);return root;
 }catch{return undefined;}finally{if(descriptor!==undefined)try{closeSync(descriptor);}catch{}}
}
/** 🧭️ Whether the stored snapshot of a digest belongs to the source namespace of its entry: a header that names another capture root is foreign (a store shared through a link by a copy of the checkout must never run another checkout's snapshot); a header that cannot be read does not decide here (the verification of the snapshot refuses what cannot be run). */
export function sealedSnapshotInNamespaceV1(entry:Pick<SealedEntryV1,"snapshot"|"source">,digest:string):boolean{
 const root=sealedSnapshotRootV1(entry.snapshot(digest));
 return root===undefined||resolve(root)===entry.source;
}

/** 🌊️ Verifies a canonical UTF-8 snapshot through a bounded buffer and a stable, non-symlink file descriptor. */
export function verifySealedSnapshotV1(entry:SealedEntryV1,pointer:SealedPointerV1):boolean{
 let fd:number|undefined;
 try{
  if(!Number.isSafeInteger(pointer.bytes)||pointer.bytes<0||!hex.test(pointer.digest)||!sealedSnapshotInNamespaceV1(entry,pointer.digest))return false;
  const path=entry.snapshot(pointer.digest),before=lstatSync(path,{bigint:true});if(!before.isFile()||before.isSymbolicLink()||before.size!==BigInt(pointer.bytes))return false;
  fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));const opened=fstatSync(fd,{bigint:true});if(!opened.isFile()||opened.dev!==before.dev||opened.ino!==before.ino)return false;
  const identity=sealedFileIdentityV1(opened);
  if(sealedSnapshotTrustedV1(entry,pointer.digest,identity))return sealedFileIdentityV1(lstatSync(path,{bigint:true}))===identity;
  const hash=createHash("sha256"),decoder=new TextDecoder("utf-8",{fatal:true}),buffer=Buffer.allocUnsafe(65536);let total=0;
  for(;;){const count=readSync(fd,buffer,0,buffer.length,null);if(!count)break;total+=count;if(total>pointer.bytes)return false;const bytes=buffer.subarray(0,count);decoder.decode(bytes,{stream:true});hash.update(bytes);}
  decoder.decode();const after=fstatSync(fd,{bigint:true}),current=lstatSync(path,{bigint:true});
  const verified=total===pointer.bytes&&hash.digest("hex")===pointer.digest&&[after,current].every(stat=>stat.isFile()&&!stat.isSymbolicLink()&&stat.dev===opened.dev&&stat.ino===opened.ino&&stat.size===opened.size&&stat.mtimeNs===opened.mtimeNs&&stat.ctimeNs===opened.ctimeNs);
  if(verified)trustSealedSnapshotV1(entry,pointer.digest,identity);return verified;
 }catch{return false;}finally{if(fd!==undefined)closeSync(fd);}
}

const pause=(milliseconds:number)=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,milliseconds);};
/** ⚛️ Writes a file so that every reader sees all of it or none of it: a temporary file in the same directory is flushed and renamed over the name (a rename onto a file another process is reading is retried on the platforms that refuse it). */
export function writeSealedFileV1(path:string,data:string|Uint8Array,mode=0o644):void{
 mkdirSync(join(path,".."),{recursive:true});
 const temporary=path+"."+process.pid+"."+Math.random().toString(16).slice(2)+".tmp",descriptor=openSync(temporary,"wx",mode);
 try{const bytes=typeof data==="string"?Buffer.from(data):data;for(let offset=0;offset<bytes.length;)offset+=writeSync(descriptor,bytes,offset,bytes.length-offset);fsyncSync(descriptor);}catch(error){try{closeSync(descriptor);}catch{}rmSync(temporary,{force:true});throw error;}
 closeSync(descriptor);
 for(let attempt=1;;attempt++){try{renameSync(temporary,path);break;}catch(error){const code=(error as NodeJS.ErrnoException).code;if(attempt>=8||code!=="EPERM"&&code!=="EBUSY"&&code!=="EACCES"){rmSync(temporary,{force:true});throw error;}pause(20*attempt);}}
 try{chmodSync(path,mode);}catch{}
 noteRestartProgressV1();
}

/** 🔓️ Reads a file of the live tree from the disk. A process that runs from a snapshot answers `readFileSync` of any path the snapshot holds from the snapshot, so a check of the live tree must not use it: this reads through a descriptor, which no snapshot intercepts. */
export function readLiveFileV1(path:string):Buffer{
 const descriptor=openSync(path,"r");
 try{const size=fstatSync(descriptor).size,bytes=Buffer.allocUnsafe(size);let offset=0;while(offset<size){const count=readSync(descriptor,bytes,offset,size-offset,offset);if(!count)break;offset+=count;}return bytes.subarray(0,offset);}finally{closeSync(descriptor);}
}
const stampOf=(row:{dev:bigint;ino:bigint;size:bigint;nlink:bigint;mtimeNs:bigint;ctimeNs:bigint}):string=>[row.dev,row.ino,row.size,row.nlink,row.mtimeNs,row.ctimeNs].join(":");
const absolute=(root:string,path:string):string=>join(root,...path.split("/"));
const facts=(path:string)=>{try{return lstatSync(path,{bigint:true});}catch{return undefined;}};
/** 📚️ The digest of the entries of a directory (name and kind, sorted by bytes), the same for a listing a capture remembered and for one read now; a link or a special file makes it unequal to everything. */
export function sealedListingDigestV1(entries:readonly(readonly[string,"d"|"f"])[]):string{return sealedHashV1(JSON.stringify(entries));}
function listedV1(path:string):string|undefined{
 try{
  const found:(readonly[string,"d"|"f"])[]=[];
  for(const row of readdirSync(path,{withFileTypes:true})){if(row.isSymbolicLink())return undefined;if(row.isDirectory())found.push([row.name,"d"]);else if(row.isFile())found.push([row.name,"f"]);else return undefined;}
  found.sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0])));
  return sealedListingDigestV1(found);
 }catch{return undefined;}
}
/** 📢️ Tells whether the live tree still is the tree a snapshot was captured from, without reading a file that did not change: every file keeps its stat stamp (a changed stamp is settled by hashing that one file, so a touch or a restored checkout is no drift), every ancestor directory keeps its identity, every remembered listing and every remembered absence holds. A `session` shares what one comparison learned with the next one of the same moment (the entries of one workspace hold the same ~4000 files): a file is stat-ed, hashed and a directory listed once per session, so comparing eleven entries costs one comparison.
 * @see {@link sealedDriftSessionV1} */
export function sealedTreeDriftV1(workspace:string,tree:SealedTreeV1,policy:SealedPolicyV1=sealedPolicyV1,environment:Readonly<Record<string,string|undefined>>=process.env,session?:SealedDriftSessionV1):Readonly<{fresh:boolean;changed:readonly string[]}>{
 const root=resolve(workspace),changed:string[]=[],look=(path:string)=>{if(session===undefined)return facts(path);if(!session.stats.has(path))session.stats.set(path,facts(path));return session.stats.get(path);};
 const same=(path:string,stamp:string,sha256:string):boolean=>{const known=session?.hashes.get(path);if(known!==undefined&&known[0]===stamp)return known[1]===sha256;try{const found=sealedHashV1(readLiveFileV1(absolute(root,path)));session?.hashes.set(path,[stamp,found]);return found===sha256;}catch{return false;}};
 const listing=(path:string)=>{if(session===undefined)return listedV1(path);if(!session.listings.has(path))session.listings.set(path,listedV1(path));return session.listings.get(path);};
 for(const path of sealedManagerStampedFilesV1(policy,environment))if(!tree.files.some(row=>row[0]===path)&&!tree.absent.includes(path))changed.push(path);
 for(const[path,sha256,recorded] of tree.files){
  const row=look(absolute(root,path));if(!row||!row.isFile()){changed.push(path);continue;}
  const stamp=stampOf(row);if(stamp===recorded)continue;
  if(!same(path,stamp,sha256))changed.push(path);
 }
 for(const[path,device,inode] of tree.directories){const row=look(path===""?root:absolute(root,path));if(!row||!row.isDirectory()||String(row.dev)!==device||String(row.ino)!==inode)changed.push(path===""?".":path);}
 for(const[path,digest] of tree.listings)if(listing(absolute(root,path))!==digest)changed.push(path);
 for(const path of tree.absent)if(look(absolute(root,path)))changed.push(path);
 return Object.freeze({fresh:changed.length===0,changed:Object.freeze(changed)});
}
/** 🧠️ What the comparisons of one moment share: the stat of every path, the digest of every file whose stamp was settled by hashing, the digest of every listing. A session must not outlive the moment it describes (one command, one status).
 * @see {@link sealedTreeDriftV1} */
export interface SealedDriftSessionV1{readonly stats:Map<string,ReturnType<typeof facts>>;readonly hashes:Map<string,readonly[string,string]>;readonly listings:Map<string,string|undefined>}
/** 🧠️ Opens an empty drift session. */
export const sealedDriftSessionV1=():SealedDriftSessionV1=>({stats:new Map(),hashes:new Map(),listings:new Map()});
/** 🔏️ Reuses a witnessed exact capture whose tree still matches the live source in content, whatever its capture time: an earlier capture of unchanged source is as exact as one taken by the running command, and any drift still refuses.
 * @see ./🧪️tests/exact-source.json */
export function sealedExactSourceV1(workspace:string,receipt:SealedReceiptV1|undefined,policy:SealedPolicyV1,environment:Readonly<Record<string,string|undefined>>,session?:SealedDriftSessionV1):boolean{
 return receipt?.exactSource===true&&receipt.tree!==null&&receipt.capturedAtMs!==undefined
  &&sealedTreeDriftV1(workspace,receipt.tree,policy,environment,session).fresh;
}
/** 📸️ What a capture remembers beyond the bytes of its files: the directories it passed, the listings it read, the absences it found and the packages it found unresolved. */
export interface SealedStructureV1{readonly directories:readonly Readonly<{path:string;dev:string;ino:string}>[];readonly observations:readonly(Readonly<{kind:"absent";path:string}>|Readonly<{kind:"directory";path:string;entries:readonly(readonly[string,"d"|"f"])[]}>|Readonly<{kind:"package";specifier?:string;from?:string;candidate?:string|null}>)[]}
/** 🕳️ Every path an installation would create to provide a package a capture found unresolved: its `node_modules` directory beside the importer and in each ancestor directory up to the workspace root (nearest first), so the capture's tree drifts, and the snapshot is taken again, the moment the package is installed.
 * @see https://nodejs.org/api/modules.html#loading-from-node_modules-folders the lookup order */
export function sealedUnresolvedPackagePathsV1(specifier:string,from:string):readonly string[]{
 const parts=specifier.split("/"),name=parts.slice(0,specifier.startsWith("@")?2:1).join("/"),directories=from.split("/").filter(part=>part!==""&&part!==".");
 return directories.map((_,index)=>[...directories.slice(0,directories.length-index),"node_modules",name].join("/")).concat(["node_modules/"+name]);
}
/** 📏️ Fingerprints the live closure of a capture right now: the stamp of every captured file and of the declared stamped files (a lock file moves installed packages), plus the structure the capture remembered. The sha-256 of a file is the one the capture recorded, never a second read. A path in `absentHoles` is a file the capture read from its proven bytes because the live tree does not hold it yet: it is fingerprinted as absent, so the snapshot stays fresh while it is missing and drifts when it appears.  A package the capture found unresolved that appeared at or after `capturedSinceMs` stays recorded as absent, so the tree drifts at once and the capture is taken again.*/
export function sealedTreeOfCaptureV1(workspace:string,captured:readonly Readonly<{path:string;sha256:string}>[],structure:SealedStructureV1|undefined,policy:SealedPolicyV1=sealedPolicyV1,environment:Readonly<Record<string,string|undefined>>=process.env,absentHoles:ReadonlySet<string>=new Set(),capturedSinceMs?:number):SealedTreeV1|undefined{
 if(!structure)return undefined;
 const root=resolve(workspace),files:SealedFileStampV1[]=[],absent:string[]=[];
 for(const row of captured){const found=facts(absolute(root,row.path));if(!found&&absentHoles.has(row.path)){absent.push(row.path);continue;}if(!found||!found.isFile())return undefined;files.push([row.path,row.sha256,stampOf(found)]);}
 for(const path of sealedStampedFilesV1(policy,environment)){const found=facts(absolute(root,path));if(found?.isFile())try{files.push([path,sealedHashV1(readLiveFileV1(absolute(root,path))),stampOf(found)]);}catch{return undefined;}else if(!found)absent.push(path);else return undefined;}
 const listings:(readonly[string,string])[]=[];
 for(const row of structure.observations){if(row.kind==="directory")listings.push([row.path,sealedListingDigestV1(row.entries)]);else if(row.kind==="absent")absent.push(row.path);else if(row.candidate===null&&row.specifier!==undefined)for(const path of sealedUnresolvedPackagePathsV1(row.specifier,row.from??"")){const found=facts(absolute(root,path)),listed=found?listedV1(absolute(root,path)):undefined;if(!found||capturedSinceMs!==undefined&&Number(found.ctimeMs)>=capturedSinceMs)absent.push(path);else if(listed!==undefined)listings.push([path,listed]);}}
 return Object.freeze({files,directories:structure.directories.map(row=>[row.path,row.dev,row.ino] as const),listings,absent:[...new Set(absent)]});
}
/** 🕰️ The newest modification or change time of the files of a fingerprint, in milliseconds; a tree edited within the settle window may still be mid-edit. */
export function sealedNewestChangeV1(workspace:string,tree:SealedTreeV1):number{
 const root=resolve(workspace);let newest=0;
 for(const[path] of tree.files){const row=facts(absolute(root,path));if(row)newest=Math.max(newest,Number((row.mtimeNs>row.ctimeNs?row.mtimeNs:row.ctimeNs)/1000000n));}
 return newest;
}
/** 🔎️ Repository-relative form of a path for a notice: inside the workspace it is relative with `/`, outside it stays as it is. */
export function sealedRelativeV1(workspace:string,path:string):string{const inside=relative(resolve(workspace),path);return inside&&!inside.startsWith("..")&&!inside.includes(":")?inside.split(sep).join("/"):path;}

/** ⚖️ Compares the files of two snapshots by content: which paths were added, removed or changed (bounded list, exact counts). */
export function sealedChangesV1(previous:Readonly<{digest:string;files:readonly(readonly[string,string])[]}>|undefined,files:readonly(readonly[string,string])[],maximum=200):SealedChangesV1{
 const before=new Map(previous?.files??[]),after=new Map(files),paths:string[]=[];let added=0,removed=0,changed=0;
 for(const[path,sha256] of after){const old=before.get(path);if(old===undefined){added++;paths.push(path);}else if(old!==sha256){changed++;paths.push(path);}}
 for(const[path] of before)if(!after.has(path)){removed++;paths.push(path);}
 return Object.freeze({previous:previous?.digest??null,added,removed,changed,paths:Object.freeze(paths.sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b))).slice(0,maximum))});
}

/** 🍞️ The loader text a pointer's snapshot runs under (the loader the candidate was proven with: the snapshot checks its own loader identity), when the stored file hashes to its name. */
export function readSealedLoaderV1(entry:SealedEntryV1,pointer:SealedPointerV1):string|undefined{
 try{const value=readFileSync(entry.loader(pointer.loader),"utf8");return sealedHashV1(value)===pointer.loader?value:undefined;}catch{return undefined;}
}

/** 🏠️ Finds the workspace root from a directory inside it: the nearest ancestor that holds the paired build marker and a package manifest with workspaces (the same rule as the front door's; a law compares the two). */
export function findSealedRootV1(start:string,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 let directory=resolve(start.trim()||environment.SEMIO_WORKSPACE_ROOT?.trim()||environment.REPO_ROOT?.trim()||process.cwd());
 for(let depth=0;depth<32;depth++){
  if(["📋️project.json","package.json"].every(name=>lstatSync(join(directory,name),{throwIfNoEntry:false})?.isFile())){
   const{workspaces}=JSON.parse(readFileSync(join(directory,"package.json"),"utf8"));
   if(Array.isArray(workspaces)||workspaces!==null&&typeof workspaces==="object")return directory;
  }
  const parent=resolve(directory,"..");if(parent===directory)break;directory=parent;
 }
 throw Error(sealedTextV1(sealedLanguagesV1(),"workspaceRootMissing"));
}

/** 🔖️ The same fingerprint with the stat stamps of the live files as they are now, and the digests of the snapshot kept: a tree is "unchanged since it was refused" while no file changes again, and any later edit of a file (other than back to the snapshot's own bytes) is a change. A file that is gone keeps its old stamp, so it counts as a change. */
export function sealedRestampV1(workspace:string,tree:SealedTreeV1):SealedTreeV1{
 const root=resolve(workspace);
 return Object.freeze({...tree,files:tree.files.map(([path,sha256,stamp])=>{const found=facts(absolute(root,path));return[path,sha256,found&&found.isFile()?stampOf(found):stamp] as const;})});
}

/** 💡️ Whether a command line is one the front door answers without the build implementation (a help request or one of its declared light operations): such a command runs the stored snapshot as it is and never waits for a promotion. */
export function sealedLightCommandV1(argv:readonly string[],operations:readonly string[],policy:SealedPolicyV1=sealedPolicyV1):boolean{
 if(argv.some(token=>policy.helpTokens.includes(token)))return true;
 const words=argv.filter(token=>!token.startsWith("-")),first=words.find(token=>!policy.leadingWords.includes(token));
 return first!==undefined&&operations.includes(first);
}
