import {createHash} from "node:crypto";
import {appendFileSync,existsSync,mkdirSync,readFileSync,readdirSync,realpathSync,renameSync,rmSync,statSync,writeFileSync,type Dirent} from "node:fs";
import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
import {machinePathV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {lostPathVerdictV1,type LostPolicyV1} from "../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧺️lost/🟨️.mjs";
import mesh from "../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};
import conf from "./🔣️.json" with {type:"json"};
import {steadyChunksV1,steadyLookV1,steadyReadPortsV1,steadyReadV1,type SteadyReadPortsV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧷️steady-read/🟦️.ts";
import {retryRemoteExecutionContentOutageV1,type RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../../🟦️.ts";
import {REMOTE_OPERATION_POLICY_V1,type RemoteArtifactV1} from "../📐️policy/🟦️.ts";
import {createFleetRegistryV1,fleetIdentityDirectoryV1,readFleetMachineV1,signFleetDocumentV1,verifyFleetDocumentV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {fleetStoreRootV1} from "../../../../🌐️remote-cache/🛰️fleet/🟦️.ts";

/** 📥️ The id of the operation that reads files of another machine. */
export const READ_FILES_OPERATION_V1=conf.registration.id;
/** 📐️ The limits, the log and the signs of credentials.
 * @see ./🔣️.json */
export const READ_FILES_POLICY_V1=conf.policy;
/** 🧭️ The path rules of the mesh, the one place that says what a machine never hands out.
 * @see ../../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json `Policy.lost` */
export const READ_FILES_RULES_V1=mesh.definitions.Policy.const.lost as unknown as LostPolicyV1&Readonly<{readIgnored:readonly string[]}>;

/** 🔌️ All a machine touches to answer: the steady read of one file and the listing of a folder, nothing to write. */
export type ReadFilesPortsV1=SteadyReadPortsV1&Readonly<{readdir(path:string):Dirent[]}>;
/** 📄️ A file to hand out: its path below the checkout, its size and time, and the checksum of a small one whose text was looked at; a row without it was not searched for keys. */
export type ReadFilesRowV1=Readonly<{path:string;bytes:number;mtimeMs:number;checked?:string}>;
/** 🚫️ A path that is not handed out, and why. */
export type ReadFilesRefusalV1=Readonly<{path:string;error:string}>;
/** 🧾️ What the caller learns: the files with their checksum under the name they travel by (`unsearched`: too large to be searched for keys), the refusals and the paths beyond the limit of one call. */
export type ReadFilesResultV1=Readonly<{version:1;files:readonly Readonly<{path:string;name:string;bytes:number;mtimeMs:number;sha256:string;unsearched?:true}>[];refused:readonly ReadFilesRefusalV1[];rest:readonly string[]}>;

const DISK:ReadFilesPortsV1=Object.freeze({...steadyReadPortsV1,readdir:(path:string)=>readdirSync(path,{withFileTypes:true})});
const fold=(name:string):string=>name.normalize("NFC").toLowerCase(),names=conf.policy.credentialNames.map(source=>new RegExp(source,"iu")),texts=conf.policy.credentialTexts.map(source=>new RegExp(source,"u"));

/** 💬️ One sentence of the operation in one language. */
export const readFilesTextV1=(language:"en"|"de",key:keyof typeof conf.text.en,values:Readonly<Record<string,string|number>>={}):string=>conf.text[language][key].replace(/\{([a-z]+)\}/gu,(_,name:string)=>String(values[name]??"?"));

/** 🛂️ Why a path is never handed out, `undefined` when it may be: the refusals of the mesh for a path of the checkout; below the folder of set-aside files the same rules for what follows it; then a part or a name that looks like a credential. Pure. */
export function readFilesVerdictV1(path:string,rules:typeof READ_FILES_RULES_V1=READ_FILES_RULES_V1):string|undefined{
 const kept=path===rules.directory||path.startsWith(rules.directory+"/"),inner=kept?path.slice(rules.directory.length+1):path;
 const verdict=kept&&inner===""?null:lostPathVerdictV1(inner,rules);
 if(verdict!==null)return verdict;
 const parts=inner.split("/"),ignored=rules.readIgnored.map(fold);
 if(parts.some(part=>ignored.includes(fold(part))))return "ignored";
 return parts.some(part=>names.some(name=>name.test(part)))?"credential-name":undefined;
}

/** 🔑️ Whether a small text holds something that looks like a key or a token. */
export const readFilesCredentialTextV1=(data:Uint8Array):boolean=>{const text=Buffer.from(data).toString("utf8");return texts.some(sign=>sign.test(text));};

/** 📄️ The bytes of one file through the steady read, `undefined` when it changed or is no longer there to read. */
async function readFilesBytesV1(ports:ReadFilesPortsV1,worktree:string,parts:readonly string[],signal:AbortSignal):Promise<Buffer|undefined>{
 const kept:Uint8Array[]=[],end=await steadyReadV1(ports,worktree,parts,{signal,chunkBytes:conf.policy.chunkBytes,take:chunk=>{kept.push(chunk);}});
 return end.state==="read"?Buffer.concat(kept):undefined;
}

/** 🔎️ The files behind the paths, looked at and never changed: a folder stands for the plain files below it, a link is refused wherever it stands, the real place of every file must be the named one below the checkout, and a file of at most `contentBytes` is read for signs of credentials (`changed` when it changes while it is read). A larger one is not searched and goes only when the request names it itself, never because it lies below a named folder (`large-not-named`). At most `maximum` files, the paths beyond it are `rest`. */
export async function readFilesPlanV1(worktree:string,paths:readonly string[],maximum:number,ports:ReadFilesPortsV1=DISK,rules:typeof READ_FILES_RULES_V1=READ_FILES_RULES_V1,signal:AbortSignal=new AbortController().signal):Promise<Readonly<{files:readonly ReadFilesRowV1[];refused:readonly ReadFilesRefusalV1[];rest:readonly string[]}>>{
 const files:ReadFilesRowV1[]=[],refused:ReadFilesRefusalV1[]=[],rest:string[]=[],seen=new Set<string>(),named=new Set(paths);
 const visit=async(path:string,depth:number):Promise<void>=>{
  if(seen.has(path))return;seen.add(path);
  const no=(error:string):void=>{refused.push({path,error});},verdict=readFilesVerdictV1(path,rules),parts=path.split("/");
  if(verdict!==undefined)return no(verdict);
  try{
   const found=steadyLookV1(ports,worktree,parts);
   if(found.state==="outside")return no("traversal");
   if(found.state==="linked")return no("link");
   if(found.state==="missing")return no("missing");
   if(found.state==="not-a-folder")return no("not-directory");
   if(found.state==="not-a-file"){
    const place=join(worktree,...parts);
    if(!ports.lstat(place)?.isDirectory())return no("not-file");
    if(depth>=conf.policy.maximumDepth)return no("too-deep");
    for(const name of ports.readdir(place).map(item=>item.name).sort())await visit(`${path}/${name}`,depth+1);
    return;
   }
   if(found.state==="there"&&Number(found.stats.size)>conf.policy.contentBytes&&!named.has(path))return no("large-not-named");
   if(files.length>=maximum){rest.push(path);return;}
   if(found.state==="escapes")return no("escape");
   const bytes=Number(found.stats.size),mtimeMs=Number(found.stats.mtimeNs)/1e6;
   if(bytes>conf.policy.contentBytes){files.push({path,bytes,mtimeMs});return;}
   const data=await readFilesBytesV1(ports,worktree,parts,signal);
   if(data===undefined)return no("changed");
   if(readFilesCredentialTextV1(data))return no("credential-text");
   files.push({path,bytes:data.length,mtimeMs,checked:createHash("sha256").update(data).digest("hex")});
  }catch(error){signal.throwIfAborted();no((error as NodeJS.ErrnoException).code==="ENOENT"?"missing":"error");}
 };
 for(const path of paths)await visit(path,0);
 return {files,refused,rest};
}

/** 📤️ Puts the planned files into the content store, read through the steady read only: a small file as the very bytes that were searched, a large one hashed and then streamed in chunks. A file that changed since the plan or while it is read is left out and answered `changed`.
 * @see ./🧪️tests/🟦️.ts */
export async function handOutReadFilesV1(worktree:string,planned:readonly ReadFilesRowV1[],input:Readonly<{content:RemoteExecutionContentV1;instance:string;signal?:AbortSignal}>,ports:ReadFilesPortsV1=DISK):Promise<Readonly<{files:ReadFilesResultV1["files"];artifacts:readonly RemoteArtifactV1[];changed:readonly ReadFilesRefusalV1[]}>>{
 const signal=input.signal??new AbortController().signal,total=planned.reduce((sum,file)=>sum+file.bytes,0);
 if(total>REMOTE_OPERATION_POLICY_V1.limits.maximumArtifactBytes)throw Error(`bytes ${total}`);
 const files:ReadFilesResultV1["files"][number][]=[],artifacts:RemoteArtifactV1[]=[],changed:ReadFilesRefusalV1[]=[];
 for(const file of planned){
  signal.throwIfAborted();
  const parts=file.path.split("/"),lose=():void=>{changed.push({path:file.path,error:"changed"});};
  let data:Buffer|undefined,sha256=file.checked,bytes=file.bytes,held=true;
  if(sha256===undefined){
   const hash=createHash("sha256"),end=await steadyReadV1(ports,worktree,parts,{signal,chunkBytes:conf.policy.chunkBytes,take:chunk=>{hash.update(chunk);}});
   if(end.state!=="read"){lose();continue;}
   sha256=hash.digest("hex");bytes=end.bytes;
  }else{
   data=await readFilesBytesV1(ports,worktree,parts,signal);
   if(data===undefined||createHash("sha256").update(data).digest("hex")!==sha256){lose();continue;}
  }
  const digest=sha256,size=bytes,stream=async function*(){
   const hash=createHash("sha256"),chunks=steadyChunksV1(ports,worktree,parts,{signal,chunkBytes:conf.policy.chunkBytes});
   try{
    for(;;){
     const next=await chunks.next();
     if(next.done){if(next.value.state==="read"&&hash.digest("hex")===digest)return;held=false;throw Error(`changed ${file.path}`);}
     hash.update(next.value.chunk);yield next.value.chunk;
    }
   }finally{await chunks.return({state:"changed"});}
  };
  await retryRemoteExecutionContentOutageV1(async()=>{
   const body=data===undefined?stream():undefined;
   try{await input.content.write(input.instance,{hash:digest,size},body??data!,signal);}
   catch(error){if(held)throw error;}
   finally{await body?.return();}
  },readRemoteExecutionPolicyV1().worker.outage,signal);
  if(!held){lose();continue;}
  const name=readFilesNameV1(artifacts.length);
  artifacts.push({path:name,sha256:digest,bytes:size});
  files.push({path:file.path,name,bytes:size,mtimeMs:file.mtimeMs,sha256:digest,...file.checked===undefined?{unsearched:true as const}:{}});
 }
 return{files,artifacts,changed};
}

/** 🏷️ The plain name a file travels under; its real path stands in the result, because names of outputs are ASCII. */
export const readFilesNameV1=(index:number):string=>`files/${String(index).padStart(4,"0")}`;

/** 📓️ One line on this machine for one call, so its owner sees what was read here or what was fetched: a bounded JSON-lines file in the machine state. Never throws. */
export function noteFilesReadV1(root:string,row:Readonly<Record<string,unknown>>):void{
 try{
  const file=machinePathV1(root,".cache",...conf.policy.log);mkdirSync(dirname(file),{recursive:true});
  try{if(statSync(file).size>conf.policy.logBytes)renameSync(file,file+".1");}catch{}
  appendFileSync(file,JSON.stringify({version:1,atMs:Date.now(),...row})+"\n",{mode:0o600});
 }catch{}
}

/** ✍️ Who asks, when, and the signature of that machine over the whole question. */
export type ReadFilesRequesterV1=Readonly<{origin:string;atMs:number;signature:string}>;
type Question=Readonly<{nonce:string;worker:string;paths:readonly string[]}>;
const LABEL="files-read-v1",question=(asked:Question,atMs:number):string=>JSON.stringify([asked.nonce,asked.worker,atMs,asked.paths]);

/** ✍️ Signs the question with the submit key of this machine, `undefined` without one. */
export function signReadFilesV1(root:string,asked:Question,atMs=Date.now()):ReadFilesRequesterV1|undefined{
 const signed=signFleetDocumentV1(root,"submit",LABEL,question(asked,atMs));
 return signed===undefined?undefined:{...signed,atMs};
}

/** 🪪️ Whether the named machine of the fleet really asked exactly this, and lately. */
export async function readFilesRequesterHoldsV1(root:string,environment:Readonly<Record<string,string|undefined>>,asked:Question,requester:ReadFilesRequesterV1,now=Date.now()):Promise<boolean>{
 const machine=readFleetMachineV1(root),storeRoot=environment.SEMIO_FLEET_STORE_ROOT??fleetStoreRootV1(root);
 if(!machine||!storeRoot||Math.abs(now-requester.atMs)>conf.policy.maximumAgeMilliseconds)return false;
 return verifyFleetDocumentV1(createFleetRegistryV1({storeRoot,group:machine.group,pinsPath:join(fleetIdentityDirectoryV1(root),conf.policy.pins)}),requester.origin,"submit",LABEL,question(asked,requester.atMs),requester.signature);
}

/** 🚧️ Whether the folder for the fetched files lies outside the asking checkout, by the real places of what exists of both. */
export function readFilesOutsideV1(root:string,output:string):boolean{
 const real=(path:string):string=>{try{return realpathSync.native(path);}catch{const up=dirname(path);return up===path?path:join(real(up),basename(path));}};
 const way=relative(real(resolve(root)),real(resolve(output)));
 return way===".."||way.startsWith(".."+sep)||isAbsolute(way);
}

/** 📦️ Moves the fetched files from `staging` to their own paths below `output` and writes the list with the checksums beside them. A path the rules refuse, one that leaves the folder, or one where other bytes already lie stops it before anything is moved. */
export function settleReadFilesV1(output:string,staging:string,result:ReadFilesResultV1):readonly string[]{
 const base=resolve(output),rows=result.files.map(file=>({file,from:join(staging,...file.name.split("/")),target:resolve(base,...file.path.split("/"))}));
 for(const {file,target} of rows){
  if(readFilesVerdictV1(file.path)!==undefined||!target.startsWith(base+sep))throw Error(`path ${file.path}`);
  if(existsSync(target)&&createHash("sha256").update(readFileSync(target)).digest("hex")!==file.sha256)throw Error(`exists ${file.path}`);
 }
 mkdirSync(base,{recursive:true});
 for(const {from,target} of rows){mkdirSync(dirname(target),{recursive:true});renameSync(from,target);}
 rmSync(staging,{recursive:true,force:true});
 writeFileSync(join(base,`${basename(staging).replace(/^\.+/u,"")}.${conf.policy.listName}`),JSON.stringify(result,null,1)+"\n");
 return rows.map(row=>row.target);
}
