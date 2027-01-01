import{createHash,randomUUID}from"node:crypto";
import{closeSync,createReadStream,fstatSync,mkdirSync,openSync,renameSync,rmSync,statSync}from"node:fs";
import{open as openFile}from"node:fs/promises";
import{basename,dirname,join,resolve,sep}from"node:path";
import{retryRemoteExecutionContentOutageV1,type RemoteExecutionContentV1}from"../../../🗄️content/🟦️.ts";
import{readRemoteExecutionPolicyV1}from"../../../🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,type RemoteArtifactV1}from"../📐️policy/🟦️.ts";

/** 🧩️ One file a build left behind that the operation returns: where it lies on the worker (`source`) and where it goes below the requester output folder (`path`). */
export type RemoteArtifactSourceV1=Readonly<{source:string;path:string}>;

/** 📊️ Progress through one artifact transfer phase. */
export type RemoteArtifactProgressV1=Readonly<{phase:"hash"|"upload"|"download";path:string;bytes:number;total:number}>;

/** 🔎️ The package name of a Cargo `package_id`: the new form `<source>#<name>@<version>` (or `<source>/<name>#<version>` when the folder carries the name) and the old form `<name> <version> (<source>)`. Pure.
 * @see ../🧪️tests/📦️artifacts/🟦️.ts */
export function cargoPackageNameV1(id:string):string{
 const hash=id.lastIndexOf("#");
 if(hash<0)return id.split(" ")[0]!;
 const fragment=id.slice(hash+1),at=fragment.indexOf("@");
 if(at>0)return fragment.slice(0,at);
 return id.slice(0,hash).split("/").pop()!;
}

/** 📦️ The `.wasm` files the JSON report of `cargo build --message-format=json-render-diagnostics` names for the requested packages, in order of the sorted result path `<target>/<configuration>/<file>`; lines that are no JSON, other reasons, other packages and other extensions are skipped, a file named twice is kept once. Pure; an independent Python oracle reads the same vectors.
 * @see ../🧪️tests/📦️artifacts/🟦️.ts */
export function cargoWasmArtifactsV1(stdout:string,packages:readonly string[],target:string,configuration:string):readonly RemoteArtifactSourceV1[]{
 const wanted=new Set(packages),found=new Map<string,RemoteArtifactSourceV1>();
 for(const line of stdout.split("\n")){
  if(!line.startsWith("{"))continue;
  let message:{reason?:unknown;package_id?:unknown;filenames?:unknown};
  try{message=JSON.parse(line);}catch{continue;}
  if(message.reason!=="compiler-artifact"||typeof message.package_id!=="string"||!wanted.has(cargoPackageNameV1(message.package_id))||!Array.isArray(message.filenames))continue;
  for(const file of message.filenames)if(typeof file==="string"&&file.endsWith(".wasm")){
   const path=`${target}/${configuration}/${basename(file)}`;
   if(!found.has(path))found.set(path,{source:file,path});
  }
 }
 return[...found.values()].sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:0);
}

/** 💾️ The programs the same report names for the requested packages, in order of the result path `native/<configuration>/<file>`: only what Cargo itself calls the executable of a `bin` target. Tests, build scripts and libraries are skipped, a program named twice is kept once. Pure.
 * @see ../🧪️tests/📦️artifacts/💾️programs/🟦️.ts */
export function cargoProgramArtifactsV1(stdout:string,packages:readonly string[],configuration:string):readonly RemoteArtifactSourceV1[]{
 const wanted=new Set(packages),found=new Map<string,RemoteArtifactSourceV1>();
 for(const line of stdout.split("\n")){
  if(!line.startsWith("{"))continue;
  let message:{reason?:unknown;package_id?:unknown;executable?:unknown;target?:{kind?:unknown};profile?:{test?:unknown}};
  try{message=JSON.parse(line);}catch{continue;}
  const {executable:source,target}=message;
  if(message.reason!=="compiler-artifact"||typeof message.package_id!=="string"||!wanted.has(cargoPackageNameV1(message.package_id))||typeof source!=="string"||message.profile?.test===true||!Array.isArray(target?.kind)||!target.kind.includes("bin"))continue;
  const path=`native/${configuration}/${basename(source)}`;
  if(!found.has(path))found.set(path,{source,path});
 }
 return[...found.values()].sort((left,right)=>left.path<right.path?-1:left.path>right.path?1:0);
}

/** 🛡️ Why a set of artifacts is refused, or `undefined`: more files or more bytes than the policy allows, an unsafe or repeated path, a malformed digest. Pure. */
export function remoteArtifactsProblemV1(artifacts:readonly RemoteArtifactV1[]):string|undefined{
 const limits=policy.limits,seen=new Set<string>();
 if(artifacts.length>limits.maximumArtifactFiles)return`files ${artifacts.length}`;
 let bytes=0;
 for(const item of artifacts){
  if(!/^[A-Za-z0-9._-]+(\/[A-Za-z0-9._-]+)*$/u.test(item.path)||item.path.split("/").some(part=>part==="."||part===".."||part===""))return`path ${item.path.slice(0,80)}`;
  if(seen.has(item.path))return`repeated ${item.path.slice(0,80)}`;
  seen.add(item.path);
  if(!/^[0-9a-f]{64}$/u.test(item.sha256)||!Number.isSafeInteger(item.bytes)||item.bytes<0)return`digest ${item.path.slice(0,80)}`;
  bytes+=item.bytes;
 }
 return bytes>limits.maximumArtifactBytes?`bytes ${bytes}`:undefined;
}

/** 📤️ Streams bounded files to the content store after hashing their held descriptors, refusing changes during either pass. */
export async function putRemoteArtifactsV1(input:Readonly<{files:readonly RemoteArtifactSourceV1[];content:RemoteExecutionContentV1;instance:string;signal?:AbortSignal;progress?:(event:RemoteArtifactProgressV1)=>void}>):Promise<readonly RemoteArtifactV1[]>{
 const limits=policy.limits,problem=remoteArtifactsProblemV1(input.files.map(file=>({path:file.path,sha256:"0".repeat(64),bytes:0})));
 if(problem!==undefined)throw Error(problem);
 const sizes=input.files.map(file=>statSync(file.source).size),total=sizes.reduce((sum,size)=>sum+size,0);
 if(total>limits.maximumArtifactBytes)throw Error(`bytes ${total}`);
 const rows:RemoteArtifactV1[]=[];
 for(const [index,file] of input.files.entries()){
  input.signal?.throwIfAborted();const fd=openSync(file.source,"r");
  try{
   const initial=fstatSync(fd,{bigint:true}),same=(row:typeof initial)=>row.dev===initial.dev&&row.ino===initial.ino&&row.size===initial.size&&row.mtimeNs===initial.mtimeNs&&row.ctimeNs===initial.ctimeNs;
   if(!initial.isFile()||initial.size!==BigInt(sizes[index]!))throw Error(`changed ${file.path}`);
   const chunks=()=>createReadStream(file.source,{fd,autoClose:false,start:0,highWaterMark:1024*1024,...input.signal===undefined?{}:{signal:input.signal}});
   const first=createHash("sha256");let counted=0;
   for await(const chunk of chunks()){input.signal?.throwIfAborted();first.update(chunk as Buffer);counted+=(chunk as Buffer).length;input.progress?.({phase:"hash",path:file.path,bytes:counted,total:sizes[index]!});}
   if(counted!==sizes[index]||!same(fstatSync(fd,{bigint:true})))throw Error(`changed ${file.path}`);
   const sha256=first.digest("hex");
   await retryRemoteExecutionContentOutageV1(async()=>{
    const second=createHash("sha256");let sent=0,complete=false;
    const body=(async function*(){for await(const chunk of chunks()){input.signal?.throwIfAborted();const bytes=chunk as Buffer;second.update(bytes);sent+=bytes.length;input.progress?.({phase:"upload",path:file.path,bytes:sent,total:counted});yield bytes;}complete=true;})();
    try{await input.content.write(input.instance,{hash:sha256,size:counted},counted===0?new Uint8Array(0):body,input.signal);}finally{if(!complete)await body.return(undefined);}
    input.signal?.throwIfAborted();
    if(complete&&(sent!==counted||second.digest("hex")!==sha256)||!same(fstatSync(fd,{bigint:true}))||!same(statSync(file.source,{bigint:true})))throw Error(`changed ${file.path}`);
   },readRemoteExecutionPolicyV1().worker.outage,input.signal);
   rows.push({path:file.path,sha256,bytes:counted});
  }finally{closeSync(fd);}
 }
 return rows;
}

/** 📥️ Streams verified blobs into unique temporary files and atomically publishes each completed artifact. */
export async function fetchRemoteArtifactsV1(input:Readonly<{artifacts:readonly RemoteArtifactV1[];content:RemoteExecutionContentV1;instance:string;output:string;signal?:AbortSignal;progress?:(event:RemoteArtifactProgressV1)=>void}>):Promise<readonly string[]>{
 const problem=remoteArtifactsProblemV1(input.artifacts);
 if(problem!==undefined)throw Error(problem);
 const base=resolve(input.output),written:string[]=[];
 for(const item of input.artifacts){
  input.signal?.throwIfAborted();
  const target=resolve(base,...item.path.split("/"));
  if(!target.startsWith(base+sep))throw Error(`path ${item.path}`);
  mkdirSync(dirname(target),{recursive:true});
  await retryRemoteExecutionContentOutageV1(async()=>{
  const aside=join(dirname(target),`.${basename(target)}.${process.pid}.${randomUUID()}.part`),hash=createHash("sha256");let size=0,handle:Awaited<ReturnType<typeof openFile>>|undefined;
  try{
   handle=await openFile(aside,"wx",0o600);
   const stream=item.bytes===0?(async function*(){})():await input.content.stream(input.instance,{hash:item.sha256,size:item.bytes},input.signal);
   if(stream===undefined)throw Error(`digest ${item.path}`);
   for await(const chunk of stream){
    input.signal?.throwIfAborted();size+=chunk.length;if(size>item.bytes)throw Error(`digest ${item.path}`);hash.update(chunk);
    for(let offset=0;offset<chunk.length;){const result=await handle.write(chunk,offset,chunk.length-offset);if(result.bytesWritten<=0)throw Error(`write ${item.path}`);offset+=result.bytesWritten;}
    input.progress?.({phase:"download",path:item.path,bytes:size,total:item.bytes});
   }
   input.signal?.throwIfAborted();if(size!==item.bytes||hash.digest("hex")!==item.sha256)throw Error(`digest ${item.path}`);
   await handle.close();handle=undefined;input.signal?.throwIfAborted();renameSync(aside,target);
  }catch(error){await handle?.close().catch(()=>{});rmSync(aside,{force:true});throw error;}
  },readRemoteExecutionPolicyV1().worker.outage,input.signal);
  written.push(target);
 }
 return written;
}
