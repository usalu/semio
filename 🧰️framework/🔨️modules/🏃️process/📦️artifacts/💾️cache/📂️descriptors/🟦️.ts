import {constants} from "node:fs";
import {open,lstat} from "node:fs/promises";
import{resolve,sep,posix}from"node:path";
import schema from"../🧬️schema/🔣️.json" with{type:"json"};
import {sleepUnlessAborted} from "../../../../⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
export type NativeCacheDescriptorObservationV1=Readonly<{status:number|null;signal:string|null;reason?:"exit"|"timeout"|"cancelled"|"output-limit"|"spawn-error";stdout:string;stderr:string}>;
export type NativeCacheDescriptorFormatV1="nul-pcfatn"|"newline-pn";
const policy=Object.freeze({...schema.definitions.DescriptorPolicy.const});
/** ⏱️ Bounds how long a census waits for a holder that is only closing. */
export const nativeForeignHolderSettlePolicyV1=Object.freeze({...schema.definitions.ForeignHolderSettlePolicy.const});
/** 🔤️ Decodes the documented printable lsof field encodings with strict UTF-8 byte admission. */
export function decodeLsofPathV1(path:string):string{
 if(Buffer.byteLength(path)>policy.maximumFieldBytes)throw Error("Bounded lsof name required");const chunks:Buffer[]=[];let start=0;
 for(let i=0;i<path.length;i++){let byte:number|undefined,width=0;const character=path[i];if(character==="\\"){const next=path[i+1],escaped=next===undefined?undefined:({b:8,f:12,n:10,r:13,t:9,"\\":92}as Readonly<Record<string,number>>)[next];if(next==="x"){const hex=path.slice(i+2,i+4);if(!/^[0-9a-fA-F]{2}$/u.test(hex))throw Error("Exact lsof name encoding required");byte=Number.parseInt(hex,16);width=4;}else if(escaped!==undefined){byte=escaped;width=2;}else throw Error("Exact lsof name encoding required");}else if(character==="^"&&path[i+1]&&(path.charCodeAt(i+1)>=64&&path.charCodeAt(i+1)<=95||path[i+1]==="?")){byte=path[i+1]==="?"?127:path.charCodeAt(i+1)-64;width=2;}if(byte!==undefined){if(i>start)chunks.push(Buffer.from(path.slice(start,i),"utf8"));chunks.push(Buffer.from([byte]));i+=width-1;start=i+1;}}
 if(start<path.length)chunks.push(Buffer.from(path.slice(start),"utf8"));const decoded=new TextDecoder("utf-8",{fatal:true}).decode(Buffer.concat(chunks));if(decoded.includes("\0"))throw Error("NUL is not a filesystem name");return decoded;
}
/** 🚧️ Refuses a compiler store whose directory a process other than the exact guard still holds open; a holder that is only closing (a unit the admission broker just ended) is transient, so callers may settle and observe again, while every other refusal stays final. */
export class NativeCompilerForeignDescriptorErrorV1 extends Error{
 readonly diagnostic:Readonly<{version:1;kind:"compiler-descriptor";expectedPid:number;observedPid:number;path:string;pathTruncated:boolean;guardPath:boolean}>;
 constructor(diagnostic:NativeCompilerForeignDescriptorErrorV1["diagnostic"]){super("Compiler store has foreign open descriptors "+JSON.stringify(diagnostic));this.name="NativeCompilerForeignDescriptorErrorV1";this.diagnostic=diagnostic;}
}
/** 🔐️ Admits only complete explicitly selected field protocols and the exact physical guard's own descriptors. */
export function assertNativeCacheDescriptorCustodyV1(observation:NativeCacheDescriptorObservationV1,directory:string,guard:Readonly<{pid:number;paths:readonly string[]}>,format:NativeCacheDescriptorFormatV1):void{
 if(observation.status!==0||observation.signal!==null||observation.reason!=="exit"||observation.stderr.trim()||!Number.isSafeInteger(guard.pid)||guard.pid<=0||guard.paths.length>policy.maximumGuardPaths||!(format==="nul-pcfatn"||format==="newline-pn"))throw Error("Complete compiler descriptor inventory required");
 const wire=observation.stdout,root=resolve(directory),allowed=new Set(guard.paths),seen=new Set<string>();if(root===sep||!wire||Buffer.byteLength(wire)>policy.maximumBytes||!wire.endsWith("\n")||allowed.size!==guard.paths.length||[root,...guard.paths].some(path=>/[\\\x00-\x1f\x7f]/u.test(path)||/\^[@-_?]/u.test(path))||guard.paths.some(path=>path!==root&&!path.startsWith(root+sep)))throw Error("Complete compiler descriptor inventory required");
 let pid=0,fields=0,sets=0;const processIds=new Set<number>();
 const field=(value:string)=>{if(++fields>policy.maximumFields||!value||Buffer.byteLength(value)>policy.maximumFieldBytes||Buffer.from(value,"utf8").toString("utf8")!==value)throw Error("Bounded complete lsof fields required");};
 const processField=(value:string)=>{if(!/^[1-9][0-9]*$/u.test(value))throw Error("Exact lsof process identity required");pid=Number(value);if(!Number.isSafeInteger(pid)||processIds.has(pid))throw Error("Unambiguous lsof process identity required");processIds.add(pid);};
 const name=(value:string)=>{if(!pid)throw Error("Owned lsof name field required");if(!value)return;const path=decodeLsofPathV1(value);if(path===root||path.startsWith(root+sep)){if(pid!==guard.pid||!allowed.has(path)){const parts=Array.from(path),diagnostic=Object.freeze({version:1,kind:"compiler-descriptor",expectedPid:guard.pid,observedPid:pid,path:parts.slice(0,schema.definitions.DescriptorRefusalPolicy.const.maximumPathCodePoints).join(""),pathTruncated:parts.length>schema.definitions.DescriptorRefusalPolicy.const.maximumPathCodePoints,guardPath:allowed.has(path)});throw new NativeCompilerForeignDescriptorErrorV1(diagnostic);}seen.add(path);}};
 if(format==="newline-pn"){
  if(wire.includes("\0"))throw Error("Selected newline lsof protocol required");let start=0;
  for(let end=wire.indexOf("\n");end>=0;end=wire.indexOf("\n",start)){const value=wire.slice(start,end);field(value);if(value[0]==="p"){if(++sets>policy.maximumSets)throw Error("Bounded lsof sets required");processField(value.slice(1));}else if(value[0]==="n"){if(++sets>policy.maximumSets)throw Error("Bounded lsof sets required");name(value.slice(1));}else if(value[0]==="f"&&/^f[*0-9A-Za-z]+$/u.test(value)){}else throw Error("Selected newline lsof fields required");start=end+1;if(start===wire.length)break;}
 }else{
  let start=0,kind:"p"|"f"|undefined,identifiers=new Set<string>(),fileName:string|undefined;
  while(start<wire.length){const end=wire.indexOf("\0",start);if(end<0)throw Error("Complete NUL lsof field required");const value=wire.slice(start,end);field(value);const id=value.charAt(0),data=value.slice(1);if(!kind){if(++sets>policy.maximumSets)throw Error("Bounded lsof sets required");if(id==="p"){kind="p";processField(data);}else if(id==="f"&&pid&&data){kind="f";}else throw Error("Exact lsof set start required");}else if(kind==="p"?id!=="c":!"atn".includes(id))throw Error("Selected NUL lsof fields required");if(identifiers.has(id)||!data&&id!=="n")throw Error("Unambiguous lsof field required");identifiers.add(id);if(id==="n")fileName=data;start=end+1;if(wire[start]==="\n"){if(kind==="f"){if(fileName===undefined)throw Error("Complete lsof file name required");name(fileName);}kind=undefined;identifiers=new Set();fileName=undefined;start++;}else if(start===wire.length)throw Error("Complete lsof set terminator required");}
  if(kind!==undefined)throw Error("Complete lsof set required");
 }
 if(!processIds.size||guard.paths.some(path=>!seen.has(path)))throw Error("Physical compiler guard is absent from the complete descriptor inventory");
}

/** 🧾️ Describes one actually open readonly descriptor used to make a selected census positive. */
export type NativeSelectedDescriptorGuardV1=Readonly<{fd:number;path:string;type:"DIR"|"REG"}>;
const selectedDescriptorPolicyV1=Object.freeze({...schema.definitions.SelectedDescriptorPolicy.const});
const unrelatedMountWarningPolicyV1=Object.freeze({...schema.definitions.UnrelatedMountWarningPolicy.const});
/** 🔇️ Admits only lsof's complete "can't stat() <fs> file system <mount>" warning blocks whose mount is neither a guarded path, nor below one, nor above one (an unreachable foreign network volume cannot make the census of guarded paths incomplete); empty stderr passes and any other stderr refuses. */
export function lsofStderrIsUnrelatedMountWarningV1(stderr:string,inspected:readonly string[]):boolean{
 if(stderr==="")return true;const bounds=unrelatedMountWarningPolicyV1;if(!stderr.endsWith("\n")||Buffer.byteLength(stderr)>bounds.maximumBlocks*(bounds.maximumPathCharacters+256))return false;
 const lines=stderr.slice(0,-1).split("\n");if(lines.length!==lines.length-lines.length%3||lines.length/3>bounds.maximumBlocks)return false;
 for(let i=0;i<lines.length;i+=3){
  const head=lines[i]!,rest=head.startsWith(bounds.header)?head.slice(bounds.header.length):"",split=rest.indexOf(bounds.infix),fstype=rest.slice(0,split),mount=rest.slice(split+bounds.infix.length);
  const assumed=lines[i+2]!,device=assumed.slice(bounds.continuation[1]!.length,-"\" from mount table".length);
  if(split<1||!/^[A-Za-z0-9_.-]{1,32}$/u.test(fstype)||!mount||mount.length>bounds.maximumPathCharacters||mount!==posix.resolve(mount)||mount===posix.sep||/[\\\x00-\x1f\x7f]/u.test(mount)||lines[i+1]!==bounds.continuation[0]||!assumed.startsWith(bounds.continuation[1]!)||!assumed.endsWith("\" from mount table")||!/^[0-9a-f]{1,16}$/u.test(device))return false;
  if(inspected.some(path=>path===mount||path.startsWith(mount+"/")||mount.startsWith(path+"/")))return false;
 }
 return true;
}

/** 🛡️ Classifies every filesystem-selected record against exact own readonly descriptor identities. */
export function assertNativeSelectedDescriptorCustodyV1(observation:NativeCacheDescriptorObservationV1,guard:Readonly<{selection:"filesystem"|"exact-files";pid:number;files:readonly NativeSelectedDescriptorGuardV1[]}>):void{
 const bounds=selectedDescriptorPolicyV1,wire=observation.stdout,maximumGuards=guard.selection==="exact-files"?bounds.maximumExactFileGuards:bounds.maximumGuards;if(guard.selection!=="filesystem"&&guard.selection!=="exact-files"||observation.status!==0||observation.signal!==null||observation.reason!=="exit"||!lsofStderrIsUnrelatedMountWarningV1(observation.stderr,guard.files.map(file=>file.path))||!Number.isSafeInteger(guard.pid)||guard.pid<1||guard.files.length<1||guard.files.length>maximumGuards||!wire||Buffer.byteLength(wire)>bounds.maximumBytes||!wire.endsWith("\0\n")){const diagnostic={version:1,kind:"selected-observation",selection:guard.selection==="filesystem"||guard.selection==="exact-files"?guard.selection:"invalid",status:observation.status,signal:typeof observation.signal==="string"?observation.signal.slice(0,64):null,reason:typeof observation.reason==="string"?observation.reason.slice(0,32):null,stdoutBytes:Buffer.byteLength(wire),stderrBytes:Buffer.byteLength(observation.stderr),endingHex:Buffer.from(wire).subarray(-bounds.maximumRefusalEndingBytes).toString("hex"),stderrPreview:Array.from(observation.stderr).slice(0,bounds.maximumRefusalStderrCodePoints).join(""),guardCount:guard.files.length,maximumGuards,expectedPid:Number.isSafeInteger(guard.pid)?guard.pid:null};throw Error("Complete selected Native descriptor inventory required "+JSON.stringify(diagnostic));}
 const guards=new Map<number,NativeSelectedDescriptorGuardV1>(),paths=new Set<string>();for(const file of guard.files){if(!Number.isSafeInteger(file.fd)||file.fd<0||file.fd>2147483647||file.path!==resolve(file.path)||file.path.length>256||/[\\\x00-\x1f\x7f]/u.test(file.path)||/\^[@-_?]/u.test(file.path)||file.type!=="DIR"&&file.type!=="REG"||guards.has(file.fd)||paths.has(file.path))throw Error("Exact distinct selected Native readonly guards required");guards.set(file.fd,file);paths.add(file.path);}
 const groups=wire.slice(0,-2).split("\0\n");if(groups.length>bounds.maximumLines)throw Error("Bounded selected Native descriptor sets required");let processSeen=false;const seen=new Set<number>();for(const[setIndex,group]of groups.entries()){const fields=group.split("\0"),values=new Map<string,string>();for(const field of fields){if(!field||Buffer.byteLength(field)>bounds.maximumFieldBytes||Buffer.from(field,"utf8").toString("utf8")!==field||/[\r\n]/u.test(field)||values.has(field[0]!)||field.length<2)throw Error("Unambiguous selected Native descriptor fields required");values.set(field[0]!,field.slice(1));}const start=fields[0]?.[0];if(start==="p"){if(processSeen||values.size!==2||!values.has("c")||values.get("p")!==String(guard.pid)){const pid=Array.from(values.get("p")??""),command=Array.from(values.get("c")??""),diagnostic=Object.freeze({version:1,kind:"selected-process",selection:guard.selection,expectedPid:guard.pid,observedPid:pid.slice(0,32).join(""),pidTruncated:pid.length>32,command:command.slice(0,64).join(""),commandTruncated:command.length>64,setIndex,duplicateProcess:processSeen&&values.get("p")===String(guard.pid)});throw Error("Exact own selected Native process required "+JSON.stringify(diagnostic));}processSeen=true;continue;}if(!processSeen||start!=="f"||values.size!==4||!["f","a","t","n"].every(key=>values.has(key)))throw Error("Complete selected Native file descriptor required");const raw=values.get("f")!;if(!/^(?:0|[1-9][0-9]*)$/u.test(raw))throw Error("Exact numeric selected Native descriptor required");const fd=Number(raw),file=guards.get(fd);if(!file||seen.has(fd)||values.get("a")!=="r"||values.get("t")!==file.type||decodeLsofPathV1(values.get("n")!)!==file.path)throw Error("Native image has unknown or foreign open descriptors");seen.add(fd);}
 if(!processSeen||seen.size!==guards.size)throw Error("Every actual selected Native descriptor guard must be observed");
}

/** 📏️ Exposes the unchanged complete selected-census raw output ceilings as immutable DATA. */
export function nativeSelectedDescriptorProtocolV1():typeof selectedDescriptorPolicyV1{return selectedDescriptorPolicyV1;}

/** 🔭️ Selects the complete physical compiler scopes without unrelated machine-wide descriptors. */
export function planNativeCompilerDescriptorObservationV1(platform:string,directories:readonly string[],filesystemRoot:string|null=null):Readonly<{command:string;args:readonly string[];directories:readonly string[];format:"newline-pn"}>{
 const protocol=schema.definitions.ScopedDescriptorPolicy.const;if(platform!=="darwin"&&platform!=="linux")throw Error("Complete scoped compiler descriptor observation is unavailable on this host");const roots=compilerDescriptorRootsV1(directories);if(platform==="darwin"&&(filesystemRoot===null||filesystemRoot==="/"||filesystemRoot!==posix.resolve(filesystemRoot)||filesystemRoot.length>protocol.maximumPathCharacters||/[\\\x00-\x1f\x7f]/u.test(filesystemRoot)||roots.some(root=>!root.startsWith(filesystemRoot+"/"))))throw Error("Authenticated dedicated compiler filesystem required");const selection=platform==="darwin"?[...protocol.filesystem,filesystemRoot!]:[...protocol.recursive,...roots.flatMap(root=>[protocol.selector,root])];return Object.freeze({command:protocol.command,args:Object.freeze([...protocol.prefix,...selection]),directories:Object.freeze(roots),format:"newline-pn"});
}

/** 🪟️ Keeps exact readonly root identities visible throughout the complete selected observation. */
export interface NativeCompilerDescriptorWitnessesV1{readonly directories:readonly string[];check():Promise<void>;}
async function withCompilerDirectoryWitnessesOwnedV1<T>(directories:readonly string[],check:()=>void,body:(witnesses:NativeCompilerDescriptorWitnessesV1)=>Promise<T>):Promise<T>{
 let failed=false,primary:unknown;const held:{handle:Awaited<ReturnType<typeof open>>;path:string;dev:bigint;ino:bigint}[]=[];const verify=async(row:typeof held[number])=>{check();const actual=await row.handle.stat({bigint:true});check();const named=await lstat(row.path,{bigint:true});check();if(!actual.isDirectory()||!named.isDirectory()||named.isSymbolicLink()||actual.dev!==row.dev||actual.ino!==row.ino||named.dev!==row.dev||named.ino!==row.ino)throw Error("Original compiler directory witness changed");};
 try{for(const path of directories){check();const handle=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW|constants.O_DIRECTORY),row={handle,path,dev:0n,ino:0n};held.push(row);check();const actual=await handle.stat({bigint:true});check();const named=await lstat(path,{bigint:true});check();if(!actual.isDirectory()||!named.isDirectory()||named.isSymbolicLink()||actual.dev!==named.dev||actual.ino!==named.ino)throw Error("Exact readonly compiler directory witness required");row.dev=actual.dev;row.ino=actual.ino;}const witnesses=Object.freeze({directories:Object.freeze(held.map(row=>row.path)),check:async()=>{for(const row of held)await verify(row);}});await witnesses.check();const result=await body(witnesses);await witnesses.check();return result;}catch(error){failed=true;primary=error;throw error;}finally{const closed=await Promise.allSettled(held.map(row=>row.handle.close())),errors=closed.flatMap(row=>row.status==="rejected"?[row.reason]:[]);if(errors.length)throw new AggregateError(failed?[primary,...errors]:errors,"Compiler directory witness close failed",failed?{cause:primary}:undefined);}
}
/** 🧿️ Acquires positive witnesses without creating files or changing caller authority. */
export async function withNativeCompilerDescriptorWitnessesV1<T>(directories:readonly string[],check:()=>void,body:(witnesses:NativeCompilerDescriptorWitnessesV1)=>Promise<T>):Promise<T>{if(process.platform!=="darwin"&&process.platform!=="linux")throw Error("Complete scoped compiler descriptor observation is unavailable on this host");return withCompilerDirectoryWitnessesOwnedV1(compilerDescriptorRootsV1(directories),check,body);}

/** 🏔️ Refuses missing or nested mounts before selecting the authenticated dedicated filesystem. */
export function readNativeMountPathsV1(observation:NativeCacheDescriptorObservationV1):readonly string[]{
 const bounds=schema.definitions.CompilerMountPolicy.const,wire=observation.stdout;if(observation.status!==0||observation.signal!==null||observation.reason!=="exit"||observation.stderr!==""||!wire.endsWith("\n")||Buffer.byteLength(wire)>bounds.maximumBytes)throw Error("Complete compiler mount inventory required");const lines=wire.slice(0,-1).split("\n"),mounts=new Set<string>();if(lines.length>bounds.maximumLines)throw Error("Bounded compiler mount inventory required");for(const line of lines){const split=line.indexOf(" on "),flags=line.lastIndexOf(" (");if(split<1||split!==line.lastIndexOf(" on ")||flags<=split+4||!line.endsWith(")")||line.length>bounds.maximumFieldCharacters||/[\x00-\x1f\x7f]/u.test(line))throw Error("Unambiguous compiler mount inventory required");const path=line.slice(split+4,flags);if(path!==posix.resolve(path)||/[\\\uFFFD]/u.test(path)||mounts.has(path))throw Error("Distinct physical compiler mounts required");mounts.add(path);}return Object.freeze([...mounts]);
}

/** 🧲️ Refuses missing or nested mounts before selecting the authenticated dedicated filesystem. */
export function assertNativeCompilerMountScopeV1(observation:NativeCacheDescriptorObservationV1,root:string,directories:readonly string[]):void{const mounts=new Set(readNativeMountPathsV1(observation));if(!mounts.has(root)||directories.some(path=>!path.startsWith(root+"/"))||[...mounts].some(path=>path.startsWith(root+"/")&&directories.some(directory=>path===directory||path.startsWith(directory+"/")||directory.startsWith(path+"/"))))throw Error("Original dedicated compiler filesystem scope required");
}

function compilerDescriptorRootsV1(directories:readonly string[]):string[]{const protocol=schema.definitions.ScopedDescriptorPolicy.const;if(!Array.isArray(directories)||directories.length<1||directories.length>protocol.maximumRoots)throw Error("Exact bounded compiler descriptor roots required");const roots=[...directories];for(const root of roots)if(typeof root!=="string"||root.length>protocol.maximumPathCharacters||root==="/"||root!==posix.resolve(root)||/[\\\x00-\x1f\x7f]/u.test(root)||/\^[@-_?]/u.test(root))throw Error("Exact physical compiler descriptor root required");if(new Set(roots).size!==roots.length||roots.some((root,index)=>roots.some((other,second)=>index!==second&&root.startsWith(other+"/"))))throw Error("Distinct disjoint compiler descriptor roots required");return roots;}

/** 🧭️ Selected filesystem names must prove an absolute unambiguous location before scope filtering. */
export function assertNativeCompilerSelectedDescriptorNamesV1(wire:string):void{if(!wire||Buffer.byteLength(wire)>policy.maximumBytes||!wire.endsWith("\n"))throw Error("Complete selected compiler descriptor names required");let names=0;for(const line of wire.split("\n")){if(line[0]!=="n")continue;if(++names>policy.maximumFields)throw Error("Bounded selected compiler names required");const path=decodeLsofPathV1(line.slice(1));if(!path||!posix.isAbsolute(path)||path!==posix.normalize(path)||/[\\\x00-\x1f\x7f]/u.test(path))throw Error("Absolute unambiguous selected compiler descriptor name required");}if(!names)throw Error("Positive selected compiler names required");}

/** 🔁️ Repeats a selected census while only a bystander's descriptor (Finder, Spotlight and alike, which open a freshly mounted volume's directory for a moment) refuses it; every other refusal, the exhausted attempts and cancellation end it at once. Returns the attempts used. */
export async function observeNativeSelectedCensusV1(observe:()=>Promise<void>,attempts:number,backoffMilliseconds:number,signal:AbortSignal):Promise<number>{
 for(let attempt=1;;attempt++){
  signal.throwIfAborted();
  try{await observe();return attempt;}
  catch(error){if(attempt>=attempts||!(error instanceof Error)||!error.message.startsWith("Exact own selected Native process required"))throw error;await sleepUnlessAborted(backoffMilliseconds,signal);signal.throwIfAborted();}
 }
}

/** 🕰️ Repeats a complete compiler census while only a foreign holder refuses it (a unit the admission broker just ended is still closing its descriptors, so the next census sees it gone); the exhausted attempts, every other refusal and cancellation end it at once, so a truly foreign holder is still refused. Returns the attempts used. */
export async function observeNativeCompilerCensusV1(observe:()=>Promise<void>,signal:AbortSignal,attempts:number=nativeForeignHolderSettlePolicyV1.attempts,backoffMilliseconds:number=nativeForeignHolderSettlePolicyV1.backoffMilliseconds):Promise<number>{
 for(let attempt=1;;attempt++){
  signal.throwIfAborted();
  try{await observe();return attempt;}
  catch(error){if(attempt>=attempts||!(error instanceof NativeCompilerForeignDescriptorErrorV1))throw error;await sleepUnlessAborted(backoffMilliseconds,signal);signal.throwIfAborted();}
 }
}
