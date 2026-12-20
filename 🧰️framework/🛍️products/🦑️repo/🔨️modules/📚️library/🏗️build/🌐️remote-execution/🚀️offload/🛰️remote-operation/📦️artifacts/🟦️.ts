import{createHash}from"node:crypto";
import{mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync}from"node:fs";
import{basename,dirname,join,resolve,sep}from"node:path";
import type{RemoteExecutionContentV1}from"../../../🗄️content/🟦️.ts";
import{REMOTE_OPERATION_POLICY_V1 as policy,type RemoteArtifactV1}from"../📐️policy/🟦️.ts";

/** 🧩️ One file a build left behind that the operation returns: where it lies on the worker (`source`) and where it goes below the requester output folder (`path`). */
export type RemoteArtifactSourceV1=Readonly<{source:string;path:string}>;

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

/** 📤️ Writes the files of a finished build into the content store under their digests (the worker side) and names them: sizes are measured before anything is read, the total is bounded by the policy, a file that is missing, changes while it is read or does not fit refuses the whole set (nothing is returned half). */
export async function putRemoteArtifactsV1(input:Readonly<{files:readonly RemoteArtifactSourceV1[];content:RemoteExecutionContentV1;instance:string;signal?:AbortSignal;read?:(path:string)=>Uint8Array}>):Promise<readonly RemoteArtifactV1[]>{
 const read=input.read??(path=>readFileSync(path)),limits=policy.limits;
 if(input.files.length>limits.maximumArtifactFiles)throw Error(`files ${input.files.length}`);
 const sizes=input.files.map(file=>statSync(file.source).size),total=sizes.reduce((sum,size)=>sum+size,0);
 if(total>limits.maximumArtifactBytes)throw Error(`bytes ${total}`);
 const rows:RemoteArtifactV1[]=[];
 for(const [index,file] of input.files.entries()){
  input.signal?.throwIfAborted();
  const bytes=read(file.source),sha256=createHash("sha256").update(bytes).digest("hex");
  if(bytes.length!==sizes[index])throw Error(`changed ${file.path}`);
  await input.content.write(input.instance,{hash:sha256,size:bytes.length},bytes,input.signal);
  rows.push({path:file.path,sha256,bytes:bytes.length});
 }
 const problem=remoteArtifactsProblemV1(rows);
 if(problem!==undefined)throw Error(problem);
 return rows;
}

/** 📥️ Reads the artifacts a worker returned out of the content store (the requester side) into `output`: the set is checked against the policy first, every blob must have the stated size and sha256 before it is written, each file lands atomically (written aside, renamed), nothing leaves `output`. Returns the absolute paths written. */
export async function fetchRemoteArtifactsV1(input:Readonly<{artifacts:readonly RemoteArtifactV1[];content:RemoteExecutionContentV1;instance:string;output:string;signal?:AbortSignal}>):Promise<readonly string[]>{
 const problem=remoteArtifactsProblemV1(input.artifacts);
 if(problem!==undefined)throw Error(problem);
 const base=resolve(input.output),written:string[]=[];
 for(const item of input.artifacts){
  input.signal?.throwIfAborted();
  const target=resolve(base,...item.path.split("/"));
  if(!target.startsWith(base+sep))throw Error(`path ${item.path}`);
  const bytes=item.bytes===0?new Uint8Array(0):await input.content.read(input.instance,{hash:item.sha256,size:item.bytes},input.signal);
  if(bytes===undefined||bytes.length!==item.bytes||createHash("sha256").update(bytes).digest("hex")!==item.sha256)throw Error(`digest ${item.path}`);
  mkdirSync(dirname(target),{recursive:true});
  const aside=join(dirname(target),`.${basename(target)}.${process.pid}.part`);
  try{writeFileSync(aside,bytes);renameSync(aside,target);}catch(error){rmSync(aside,{force:true});throw error;}
  written.push(target);
 }
 return written;
}
