import {processPidExistsV1} from "../../../../../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts"
import { refuseCachingV1 } from "../../../../../../../../📖️texts/🟦️.ts";
import{closeSync,fstatSync,lstatSync,openSync,readFileSync,readSync,readdirSync,renameSync,unlinkSync,mkdirSync,writeFileSync,writeSync,type BigIntStats}from"node:fs";
import{basename,join,relative,sep}from"node:path";
import{rmdirSync}from"node:fs";
import{selectionRole}from"../../🏷️names/🟦️.ts";
import{planBuildGraphSelectionRetirementV1,planSupersededProgressRetirementV1}from"../../🪟️policy/🟦️.ts";
import{scopeHeldV1}from"../../../../../../../../../🏗️build/🕸️graph/📥️load/💾️owner-checkpoint/🟦️.ts";
import{createHash}from"node:crypto";
import{fileURLToPath}from"node:url";
import{runClosureReadCohortsV1}from"../../📡️session/🟦️.ts";
import{physicalSourceOriginV1}from"../../../../../../../../../🏗️build/📥️inputs/🔏️revision/🟨️.mjs";
import{MEMBER_INDEX_FILE_V1,appendMemberRowsV1,compactMemberIndexV1,encodeMemberRowV1,fullMemberRowV1,memberHashV1,memberGroupOfPathV1,memberKindOfV1,memberGroupProtectedV1,memberStampV1,parseMemberIndexV1,proveGroupV1,readMemberRowV1,type MemberRowV1}from"../🟨️.mjs";
import graphStorageSchema from"../../../../../../../../../🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json"with{type:"json"};
import closures from"../../🧬️schema/🔣️.json"with{type:"json"};
import protocol from"../🧬️schema/🔣️.json"with{type:"json"};
import{withNativeGraphDigestV1,type PhysicalGraphDigestV1}from"./🔐️digest/🟦️.ts";

const P=closures.definitions.Protocol.const,M=protocol.definitions.Protocol.const,fs={openSync,fstatSync,readSync,writeSync,closeSync,lstatSync,readFileSync}as never,hex=/^[a-f0-9]{64}$/u,worker=fileURLToPath(new URL("../../👷️closure-read-worker/🟨️.mjs",physicalSourceOriginV1(import.meta.url,(import.meta as ImportMeta&{semioPhysicalSourceURL?:string}).semioPhysicalSourceURL)));

/** 🎚️ What a scan needs from its caller: whether to stop, and where to report progress. */
export type MemberScanControlV1=Readonly<{cancelled():boolean;progress(label:string,done:number,total:number):void|Promise<void>}>;
/** 🧾️ One leaf the closure read child opens on its own, so its answer is that leaf's own hash, references and links. */
export type MemberReadRequestV1=Readonly<{path:string;stamp:string;kind:string;bytes:number;index?:Readonly<{path:string;stamp:string;bytes:number;hash:string}>}>;
/** 📬️ The closure read child's answer for one leaf. */
export type MemberReadAnswerV1=Readonly<{version:1;rows:readonly Readonly<{path:string;hash:string;expandedBytes:number;publicationGraph:string|null}>[];references:readonly string[];links:readonly Readonly<{path:string;missing:"block"|"forbidden"}>[]}>;
/** 🔌️ What indexing needs from the repository: the per-namespace writer lease (never waited for) and the closure read child, which opens each requested leaf as a request of its own and reports every answer to `accept`. */
export type MemberIndexPortsV1=Readonly<{lease(kind:"selection"|"dataset"|"canonical",identity:string,urgent?:boolean):Promise<Readonly<{release():void}>|undefined>;read(requests:readonly MemberReadRequestV1[],accept:(request:MemberReadRequestV1,answer:MemberReadAnswerV1)=>void):Promise<void>}>;
/** 📊️ What one indexing pass did. */
export type MemberIndexReportV1=Readonly<{groups:number;skipped:number;busy:number;indexed:number;refused:number;compacted:number;cancelled:boolean}>;
/** 📈️ What one deep verification found; mismatches list at most one hundred names. */
export type MemberVerifyReportV1=Readonly<{groups:number;verified:number;bytes:number;mismatched:readonly string[];mismatches:number;stale:number;unindexed:number;vanished:number;closures:number;closureMismatched:readonly string[];closureMismatches:number;cancelled:boolean}>;

type Leaf={name:string;path:string;kind:string;bytes:number;stamp:string;proof:string};
const absent=(error:unknown)=>(error as NodeJS.ErrnoException)?.code==="ENOENT";
const stamp7=(row:BigIntStats)=>[row.dev,row.ino,row.mode,row.nlink,row.size,row.mtimeNs,row.ctimeNs].join(":");

const directoryOf=(group:string)=>group==="canonical"?"inference":group==="generations"?"generations":"inference/"+group;
const present=(path:string)=>{try{return lstatSync(path).isDirectory();}catch(error){if(absent(error))return false;throw error;}};

/** 🗂️ Lists the groups of an image root: the shared `canonical` namespace and the content-addressed `generations` first (they decide which closure inventories stay referenced), then `selections/<id>` and `contexts/<id>`, sorted. */
export function listBuildGraphMemberGroupsV1(root:string):readonly string[]{
 const names:string[]=[];
 for(const kind of["selections","contexts"]){let ids:string[]=[];try{ids=readdirSync(join(root,"inference",kind));}catch(error){if(!absent(error))throw error;}for(const id of ids)if(hex.test(id))names.push(kind+"/"+id);}
 return[...(present(join(root,"inference"))?["canonical"]:[]),...(present(join(root,"generations"))?["generations"]:[]),...names.sort()];
}

function leavesOf(root:string,group:string,uninspectable?:{found:boolean}):Leaf[]{
 const base=directoryOf(group),directory=join(root,...base.split("/")),leaves:Leaf[]=[],pending=[""];
 while(pending.length){
  const at=pending.pop()!;let entries;try{entries=readdirSync(join(directory,at),{withFileTypes:true});}catch(error){if(absent(error))continue;throw error;}
  for(const entry of entries){
   const name=at?at+"/"+entry.name:entry.name;
   const directoryEntry=entry.isDirectory(),fileEntry=entry.isFile();
   if(directoryEntry&&group==="canonical"&&!at&&(entry.name==="selections"||entry.name==="contexts"))continue;
   if(name===MEMBER_INDEX_FILE_V1)continue;
   const imageName=base+"/"+name,kind=fileEntry||uninspectable?memberKindOfV1(imageName):undefined;
   const known=kind&&kind!=="member-index"&&kind!=="generation-pointer"&&memberGroupOfPathV1(imageName)?.group===group;
   if(!fileEntry){
    if(known&&uninspectable){uninspectable.found=true;return leaves;}
    if(directoryEntry)pending.push(name);
    continue;
   }
   if(!known)continue;
   const path=join(directory,name);let row:BigIntStats;try{row=lstatSync(path,{bigint:true});}catch(error){if(absent(error))continue;throw error;}
   if(!row.isFile()||row.nlink!==1n||row.size>BigInt(P.maximumFileBytes)){
    if(uninspectable){uninspectable.found=true;return leaves;}
    continue;
   }
   leaves.push({name,path,kind,bytes:Number(row.size),stamp:memberStampV1(row),proof:stamp7(row)});
  }
 }
 return leaves.sort((left,right)=>left.name<right.name?-1:left.name>right.name?1:0);
}

function indexText(root:string,group:string):string{try{return readFileSync(join(root,...directoryOf(group).split("/"),MEMBER_INDEX_FILE_V1),"utf8");}catch(error){if(absent(error))return"";throw error;}}

const turn=()=>new Promise<void>(resolve=>setImmediate(resolve));

async function hashFile(path:string,control:MemberScanControlV1):Promise<string|undefined>{
 const fd=openSync(path,"r"),digest=createHash("sha256"),chunk=Buffer.alloc(1<<20);let failed=false;
 try{for(let chunks=0;;chunks++){if(chunks%16===15){await turn();}if(control.cancelled())return undefined;const count=readSync(fd,chunk,0,chunk.length,null);if(!count)return digest.digest("hex");digest.update(chunk.subarray(0,count));}}catch(error){failed=true;throw error;}finally{try{closeSync(fd);}catch(error){if(!failed)throw error;}}
}

/** 🔬️ Re-hashes every indexed leaf of every group and every content-addressed closure inventory, reports what disagrees with its recorded hash or name, and honours cancellation between files; the one place a leaf is read again after it was written. */
export async function verifyBuildGraphMembersDeepV1(root:string,control:MemberScanControlV1,signal?:AbortSignal):Promise<MemberVerifyReportV1>{
 if(signal!==undefined){
  const result=await withNativeGraphDigestV1(root,signal,digest=>verifyMembers(root,control,(path,stamp)=>digest(path,stamp).catch(error=>{
   if(signal.aborted)return undefined;
   throw error;
  }))).catch(error=>{
   if(signal.aborted)return {...emptyVerification(),cancelled:true};
   throw error;
  });
  if(result!==undefined)return result;
 }
 return verifyMembers(root,control);
}

const emptyVerification=():MemberVerifyReportV1=>({groups:0,verified:0,bytes:0,mismatched:[],mismatches:0,stale:0,unindexed:0,vanished:0,closures:0,closureMismatched:[],closureMismatches:0,cancelled:false});

async function verifyMembers(root:string,control:MemberScanControlV1,native?:(path:string,stamp:string|null)=>Promise<PhysicalGraphDigestV1|undefined>):Promise<MemberVerifyReportV1>{
 const groups=listBuildGraphMemberGroupsV1(root),mismatched:string[]=[],closureMismatched:string[]=[];
 let files=0,verified=0,bytes=0,mismatches=0,stale=0,unindexed=0,vanished=0,closures=0,closureMismatches=0,cancelled=false;
 const finish=():MemberVerifyReportV1=>Object.freeze({groups:groups.length,verified,bytes,mismatched,mismatches,stale,unindexed,vanished,closures,closureMismatched,closureMismatches,cancelled});
 for(let at=0;at<groups.length;at++){
  if(control.cancelled()){cancelled=true;return finish();}
  await control.progress(groups[at]!,at,groups.length);await turn();
  const group=groups[at]!,index=parseMemberIndexV1(indexText(root,group),group);
  for(const leaf of leavesOf(root,group)){
   if(++files%256===0){await turn();if(control.cancelled()){cancelled=true;return finish();}}
   const row=index.valid?index.rows.get(leaf.name):undefined;
   if(!row){unindexed++;continue;}
   if(row.k!==leaf.kind||row.b!==leaf.bytes||row.s!==leaf.stamp){stale++;continue;}
   let digest:string|undefined;
   if(native!==undefined){
    const read=await native(directoryOf(group)+"/"+leaf.name,leaf.stamp);
    if(read?.status==="missing"){vanished++;continue;}
    if(read?.status==="stale"){stale++;continue;}
    if(read?.status==="refused")throw Error("Physical graph member refused / Physisches Graph-Mitglied abgelehnt: "+group+"/"+leaf.name);
    digest=read?.digest;
   }else try{digest=await hashFile(leaf.path,control);}catch(error){if(absent(error)){vanished++;continue;}throw error;}
   if(digest===undefined){cancelled=true;return finish();}
   verified++;bytes+=leaf.bytes;
   if(digest!==row.h){mismatches++;if(mismatched.length<100)mismatched.push(group+"/"+leaf.name);}
  }
 }
 for(const namespace of P.namespaces){
  let names:string[]=[];try{names=readdirSync(join(root,namespace)).sort();}catch(error){if(!absent(error))throw error;}
  for(let at=0;at<names.length;at++){
   const name=names[at]!;
   if(at%512===0){await turn();if(control.cancelled()){cancelled=true;return finish();}await control.progress(namespace,at,names.length);}
   if(!/^[a-f0-9]{64}\.json$/u.test(name))continue;
   let digest:string|undefined;
   if(native!==undefined){
    const read=await native(namespace+"/"+name,null);
    if(read?.status==="missing")continue;
    if(read!==undefined&&read.status!=="hashed")throw Error("Physical closure inventory refused / Physisches Abschluss-Inventar abgelehnt: "+namespace+"/"+name);
    digest=read?.digest;
   }else try{digest=await hashFile(join(root,namespace,name),control);}catch(error){if(absent(error))continue;throw error;}
   if(digest===undefined){cancelled=true;return finish();}
   closures++;
   if(digest!==name.slice(0,64)){closureMismatches++;if(closureMismatched.length<100)closureMismatched.push(namespace+"/"+name);}
  }
 }
 return finish();
}

type Request=MemberReadRequestV1;
const READ_CHUNK_V1=64;

function packet(root:string,files:readonly Request[],remainingBytes:number):string{return JSON.stringify({files,imageRoot:root,remainingBytes,root:process.cwd()});}

async function rowsFor(root:string,group:string,pending:readonly Leaf[],leaves:readonly Leaf[],ports:MemberIndexPortsV1,control:MemberScanControlV1,counters:{refused:number},needAll=false):Promise<MemberRowV1[]>{
 const directory=join(root,...directoryOf(group).split("/")),rows:MemberRowV1[]=[],requests:Request[]=[],byPath=new Map(leaves.map(leaf=>[leaf.path,leaf]));
 const full=(leaf:Leaf,hash:string,expanded:number,graph:string|null,references:readonly string[],links:readonly{p:string;m?:"block"}[])=>{const row=readMemberRowV1(JSON.parse(encodeMemberRowV1(fullMemberRowV1({n:leaf.name,b:leaf.bytes,h:hash,k:leaf.kind as never,s:leaf.stamp,x:expanded,g:graph,r:references,l:links}))));if(row)rows.push(row);else counters.refused++;};
 for(const leaf of pending){
  if(needAll&&counters.refused)return rows;
  if(leaf.kind==="observation"){try{const bytes=readFileSync(leaf.path);if(bytes.length===leaf.bytes)full(leaf,memberHashV1(bytes),bytes.length,null,[],[]);else counters.refused++;}catch(error){if(!absent(error))throw error;}continue;}
  if(leaf.kind==="index"){try{const bytes=readFileSync(leaf.path);if(bytes.length===leaf.bytes&&bytes.length<=P.maximumIndexBytes)full(leaf,memberHashV1(bytes),bytes.length,null,[],[]);else counters.refused++;}catch(error){if(!absent(error))throw error;}continue;}
  if(leaf.kind==="pack"){
   const idx=byPath.get(leaf.path.slice(0,-5)+".idx");if(!idx){counters.refused++;continue;}
   let hash:string;try{const bytes=readFileSync(idx.path);if(bytes.length!==idx.bytes||bytes.length>P.maximumIndexBytes)throw Error("Bounded closure index required");hash=memberHashV1(bytes);}catch(error){if(absent(error)){counters.refused++;continue;}throw error;}
   requests.push({path:leaf.path,stamp:leaf.proof,kind:leaf.kind,bytes:leaf.bytes,index:{path:idx.path,stamp:idx.proof,bytes:idx.bytes,hash}});continue;
  }
  requests.push({path:leaf.path,stamp:leaf.proof,kind:leaf.kind,bytes:leaf.bytes});
 }
 const take=(request:Request,answer:MemberReadAnswerV1)=>{const leaf=byPath.get(request.path)!,value=answer.rows[0]!;full(leaf,value.hash,value.expandedBytes,value.publicationGraph,answer.references,answer.links.map(link=>link.missing==="block"?{p:relative(directory,link.path).split(sep).join("/"),m:"block" as const}:{p:relative(directory,link.path).split(sep).join("/")}));};
 for(let from=0;from<requests.length;from+=READ_CHUNK_V1){
  if(control.cancelled()||needAll&&counters.refused)break;
  const chunk=requests.slice(from,from+READ_CHUNK_V1),done=new Set<string>();
  try{await ports.read(chunk,(request,answer)=>{take(request,answer);done.add(request.path);});}
  catch{for(const request of chunk){if(done.has(request.path))continue;if(control.cancelled()||needAll&&counters.refused)break;try{await ports.read([request],take);}catch{counters.refused++;}}}
 }
 return rows;
}

/** 📇️ Indexes the leaves no member index vouches for yet and upgrades light rows to full ones, group by group. Leaves are immutable once published, so they are read without any lease (a leaf replaced meanwhile fails the child's stamp check and is simply indexed again next pass, and a row for an old stamp can never vouch for new bytes); the group's non-blocking writer lease is held only for the appends and for compacting an index that carries more dead rows than live leaves, so a writer waits for milliseconds, never for a read. A group whose lease is taken is counted busy and left for the next pass; a leaf the closure read child refuses is counted, never fatal. */
export async function indexBuildGraphMembersV1(root:string,ports:MemberIndexPortsV1,control:MemberScanControlV1):Promise<MemberIndexReportV1>{
 const groups=listBuildGraphMemberGroupsV1(root),counters={refused:0};let skipped=0,busy=0,indexed=0,compacted=0,cancelled=false,seen=0;
 for(let at=0;at<groups.length;at++){
  if(control.cancelled()){cancelled=true;break;}
  const group=groups[at]!,[kind,identity]=group.split("/") as [string,string],target=join(root,...directoryOf(group).split("/"),MEMBER_INDEX_FILE_V1);
  await control.progress(group,at,groups.length);await turn();
  seen++;
  const leaves=leavesOf(root,group),index=parseMemberIndexV1(indexText(root,group),group),proven=proveGroupV1(index,leaves.map(leaf=>({name:leaf.name,kind:leaf.kind,bytes:leaf.bytes,stamp:leaf.stamp}))),pending=leaves.filter((_,position)=>proven.members[position]!.state!=="full");
  if(!pending.length&&!index.rejected&&!index.tornTail&&index.count<=2*leaves.length+M.compactionSlackRows){skipped++;continue;}
  const rows=pending.length?await rowsFor(root,group,pending,leaves,ports,control,counters):[];
  if(control.cancelled()){cancelled=true;break;}
  const lease=await ports.lease(kind==="contexts"?"dataset":kind==="selections"?"selection":"canonical",identity??"");if(!lease){busy++;continue;}
  try{
   try{unlinkSync(target+".tmp");}catch(error){if(!absent(error))throw error;}
   for(let from=0;from<rows.length;){let to=from,size=0;while(to<rows.length&&size+encodeMemberRowV1(rows[to]!).length+1<M.maximumAppendBytes/2){size+=encodeMemberRowV1(rows[to]!).length+1;to++;}if(to===from)to++;appendMemberRowsV1(fs,target,group,rows.slice(from,to));from=to;}
   indexed+=rows.length;
   const after=parseMemberIndexV1(indexText(root,group),group),current=leavesOf(root,group);
   if(after.valid&&(after.count>2*current.length+M.compactionSlackRows||after.rejected||after.tornTail)){
    const live=new Map(current.map(leaf=>[leaf.name,leaf.stamp])),temporary=target+".tmp";
    writeFileSync(temporary,compactMemberIndexV1(after,group,live));renameSync(temporary,target);compacted++;
   }
  }finally{lease.release();}
 }
 return Object.freeze({groups:seen,skipped,busy,indexed,refused:counters.refused,compacted,cancelled});
}

/** 🪢️ The writer lease port of a sweep: a group is first tried without waiting; a group whose blocks already exceed the inventory limit (`urgent`) then queues for the writer with a bounded wait, because a store whose inventory is exhausted refuses every command and the shared tickets of an overlapping cohort would otherwise starve a no-wait attempt for ever. The queued exclusive ticket holds nothing while it waits and makes later cohort arrivals wait behind it; a wait that times out is a busy group, as before. */
export function createSweepLeasePortV1(input:Readonly<{acquire(kind:"selection"|"dataset"|"canonical",identity:string):Promise<Readonly<{release():void}>|undefined>;acquireQueued(kind:"selection"|"dataset"|"canonical",identity:string,timeoutMs:number):Promise<Readonly<{release():void}>|undefined>;waitMilliseconds:number}>):MemberIndexPortsV1["lease"]{
 return async(kind,identity,urgent=false)=>(await input.acquire(kind,identity))??(urgent?await input.acquireQueued(kind,identity,input.waitMilliseconds):undefined);
}

export type SupersedeReportV1=Readonly<{groups:number;busy:number;skipped:number;headers:number;removed:number;bytes:number;cancelled:boolean}>;
const recordDirectoriesV1:readonly Readonly<{name:string;pattern?:RegExp}>[]=Object.freeze([{name:"np",pattern:/^[a-f0-9]{24}-[a-f0-9]{12}\.json$/u},{name:"ip"},{name:"rr"},{name:"inference",pattern:/^(?:emoji-project-json|test-cases)\.json$/u}]);

/** 🧹️ Removes, group by group, the observation blocks that no record header of the group names any more, each group under its non-blocking writer lease (a group a builder writes is skipped as busy): every re-inference writes new blocks and the superseded ones are never read again, so without this the finite inventory of the graph store fills up and no graph command can run. Reports progress per record directory and stops at the next checkpoint when cancelled; `dryRun` only counts. */
export async function supersedeBuildGraphObservationBlocksV1(root:string,ports:Pick<MemberIndexPortsV1,"lease">,control:MemberScanControlV1,{dryRun=false,minimumBlocks=0,blocksPerHeader=0,graceMilliseconds,now}:Readonly<{dryRun?:boolean;minimumBlocks?:number;blocksPerHeader?:number;graceMilliseconds?:number;now?:number}>={}):Promise<SupersedeReportV1>{
 const{sweepSupersededObservationBlocksV1}=await import("../../../../../../../../../🏗️build/👁️observation/🟨️.mjs"),groups=listBuildGraphMemberGroupsV1(root).filter(group=>group.startsWith("selections/")||group.startsWith("contexts/"));
 let busy=0,skipped=0,headers=0,removed=0,bytes=0,cancelled=false,seen=0;
 for(let at=0;at<groups.length;at++){
  if(control.cancelled()){cancelled=true;break;}
  const group=groups[at]!,[kind,identity]=group.split("/") as [string,string],blocks=recordDirectoriesV1.reduce((sum,directory)=>{try{return sum+readdirSync(join(root,"inference",...group.split("/"),directory.name,"ob")).length;}catch{return sum;}},0),lease=await ports.lease(kind==="contexts"?"dataset":"selection",identity,minimumBlocks>0&&blocks>=minimumBlocks);
  if(!lease){busy++;continue;}
  seen++;
  try{
   for(const directory of recordDirectoriesV1){
    if(control.cancelled()){cancelled=true;break;}
    const path=join(root,"inference",...group.split("/"),directory.name);if(!present(path))continue;
    const report=await sweepSupersededObservationBlocksV1(path,{...(directory.pattern?{headerPattern:directory.pattern}:{}),dryRun,minimumBlocks,blocksPerHeader,...(graceMilliseconds!==undefined?{graceMilliseconds}:{}),...(now!==undefined?{now}:{}),progress:row=>control.progress(group+"/"+directory.name+":"+row.phase,row.done,row.total)});
    if(report.skipped)skipped++;headers+=report.headers;removed+=report.removed;bytes+=report.bytes;
   }
  }finally{lease.release();}
  if(cancelled)break;
 }
 return Object.freeze({groups:seen,busy,skipped,headers,removed,bytes,cancelled});
}

/** 📃️ What one closure sweep did: `unvouched` counts passes that refused to remove anything because a leaf's references could not be proven, `busy` the attempts that found a group writer taken. */
export type ClosureSupersedeReportV1=Readonly<{groups:number;unvouched:number;busy:number;candidates:number;removed:number;bytes:number;cancelled:boolean}>;
const closurePrefixV1:Readonly<Record<string,string>>=Object.freeze({"build-input-closures":"source:","build-lock-closures":"lock:"});

/** 💀️ Whether a read refusal says the leaf can never be decoded, so no reader can follow it to a closure: its observation blocks are gone, or its payload is no complete compressed stream (the child's inflation check failed with a truncated or corrupt stream error, which stays so; a memory or limit error says nothing about the bytes; a leaf is only judged once it is older than the grace). */
const deadLeafV1=(error:unknown)=>{const worker=(error as {closureReadFailure?:{worker?:{failure?:{message?:unknown;code?:unknown};closurePayloadRefusal?:{check?:unknown}|null}}}|undefined)?.closureReadFailure?.worker,code=worker?.failure?.code;return worker?.failure?.message==="Authenticated observation closure block required"||((code==="Z_BUF_ERROR"||code==="Z_DATA_ERROR")&&worker?.closurePayloadRefusal?.check==="inflation");};
/** 🧠️ What a sweep learned about a leaf by its path and physical stamp: the references it names, or null for a dead leaf; a leaf is read once per sweep, not once per pass. */
/** 🔑️ One writer lease of a sweep: the namespace kind and its identity; groups that share a namespace (the shared one and the generations) share one lease, so it is taken once. */
type LeaseKeyV1=readonly ["selection"|"dataset"|"canonical",string];
type LeafKnowledgeV1=Map<string,readonly string[]|null>;

/** 🪢️ Unions the closure references of every group: indexed leaves vouch for themselves, an observation block is never read on its own (the closure read child authenticates a block only through the record header that names it, and that header's references already include the block's),  the leaves without a full row are read once more by the closure read child (a dead leaf older than the grace names nothing); more than `maximumPending` of them, or one the child refuses for another reason, means the references are unproven. */
async function referencedClosuresV1(root:string,groups:readonly string[],ports:Pick<MemberIndexPortsV1,"read">,control:MemberScanControlV1,maximumPending:number,known:LeafKnowledgeV1,settledBefore:number):Promise<Set<string>|undefined>{
 const referenced=new Set<string>();
 for(const group of groups){
  if(control.cancelled())return undefined;
  const uninspectable={found:false},leaves=leavesOf(root,group,uninspectable);
  if(uninspectable.found)return undefined;
  const proven=proveGroupV1(parseMemberIndexV1(indexText(root,group),group),leaves.map(leaf=>({name:leaf.name,kind:leaf.kind,bytes:leaf.bytes,stamp:leaf.stamp})));
  for(const reference of proven.references)referenced.add(reference);
  const pending=leaves.filter((_,at)=>proven.members[at]!.state!=="full"),unread:Leaf[]=[];
  if(pending.length>maximumPending)return undefined;
  for(const leaf of pending){
   const cached=known.get(leaf.path+"\0"+leaf.proof);
   if(cached!==undefined){for(const reference of cached??[])referenced.add(reference);continue;}
   if(leaf.kind==="observation"){known.set(leaf.path+"\0"+leaf.proof,null);continue;}
   unread.push(leaf);
  }
  if(unread.length){
   const dead=new Set<string>(),read:MemberIndexPortsV1["read"]=async(requests,accept)=>{try{await ports.read(requests,accept);}catch(error){if(requests.length===1&&deadLeafV1(error)&&Number(BigInt(unread.find(leaf=>leaf.path===requests[0]!.path)!.stamp.split(":")[2]!)/1000000n)<=settledBefore){dead.add(requests[0]!.path);return;}throw error;}},counters={refused:0},rows=await rowsFor(root,group,unread,leaves,{lease:async()=>undefined,read},control,counters,true);
   if(counters.refused||rows.length+dead.size!==unread.length)return undefined;
   for(const leaf of unread)if(dead.has(leaf.path))known.set(leaf.path+"\0"+leaf.proof,null);
   for(const row of rows){const leaf=unread.find(candidate=>candidate.name===row.n)!;known.set(leaf.path+"\0"+leaf.proof,row.r??[]);for(const reference of row.r??[])referenced.add(reference);}
  }
 }
 return referenced;
}

/** 🏗️ Removes, under the shared hold of the graph image, the closure inventories no leaf of any group names: a leaf's references are proven by its index row (or read once more), an inventory younger than the grace may belong to a leaf still being written, and each batch is removed while every group's non-blocking writer lease is held and the references are proven again, so no writer can start naming an inventory that is being removed. Nothing is removed while any reference is unproven or a writer is busy. */
export async function supersedeBuildGraphClosuresV1(root:string,ports:Pick<MemberIndexPortsV1,"lease"|"read">,control:MemberScanControlV1,{dryRun=false,graceMilliseconds=3600000,now=Date.now(),maximumPending=65536,batch=256}:Readonly<{dryRun?:boolean;graceMilliseconds?:number;now?:number;maximumPending?:number;batch?:number}>={}):Promise<ClosureSupersedeReportV1>{
 const groups=listBuildGraphMemberGroupsV1(root),cut=groups.join("\0"),known:LeafKnowledgeV1=new Map(),keys:LeaseKeyV1[]=[["canonical",""],...groups.flatMap<LeaseKeyV1>(group=>{const[kind,identity]=group.split("/");return identity?[[kind==="contexts"?"dataset":"selection",identity]]:[];})];let unvouched=0,busy=0,removed=0,bytes=0,cancelled=false,candidates=0;
 const done=()=>Object.freeze({groups:groups.length,unvouched,busy,candidates,removed,bytes,cancelled});
 const collect=(referenced:ReadonlySet<string>)=>{
  const rows:{path:string;key:string;allocated:number;proof:string}[]=[];
  for(const[namespace,prefix]of Object.entries(closurePrefixV1)){
   let names:string[]=[];try{names=readdirSync(join(root,namespace));}catch(error){if(!absent(error))throw error;}
   for(const name of names){
    if(!/^[a-f0-9]{64}\.json$/u.test(name)||referenced.has(prefix+name.slice(0,64)))continue;
    const path=join(root,namespace,name);let row:BigIntStats;try{row=lstatSync(path,{bigint:true});}catch(error){if(absent(error))continue;throw error;}
    if(!row.isFile()||row.nlink!==1n||now-Number(row.mtimeNs/1000000n)<graceMilliseconds)continue;
    rows.push({path,key:prefix+name.slice(0,64),allocated:Number(row.blocks)*512,proof:stamp7(row)});
   }
  }
  return rows;
 };
 await control.progress("closures:references",0,groups.length);
 const first=await referencedClosuresV1(root,groups,ports,control,maximumPending,known,now-graceMilliseconds);
 if(!first){if(control.cancelled())cancelled=true;else unvouched++;return done();}
 const list=collect(first);candidates=list.length;
 if(dryRun){removed=list.length;bytes=list.reduce((sum,row)=>sum+row.allocated,0);return done();}
 for(let from=0;from<list.length;from+=batch){
  if(control.cancelled()){cancelled=true;break;}
  await control.progress("closures:remove",from,list.length);await turn();
  const held:Array<{release():void}>=[];
  try{
   for(const [kind,identity] of keys){
    if(control.cancelled()){cancelled=true;break;}
    const lease=await ports.lease(kind,identity);
    if(!lease){busy++;break;}
    held.push(lease);
   }
   if(held.length!==keys.length)break;
   const referenced=await referencedClosuresV1(root,groups,ports,control,maximumPending,known,now-graceMilliseconds);
   if(control.cancelled()){cancelled=true;break;}
   if(!referenced||listBuildGraphMemberGroupsV1(root).join("\0")!==cut){unvouched++;break;}
   for(const row of list.slice(from,from+batch)){
    if(referenced.has(row.key))continue;
    let current:BigIntStats;try{current=lstatSync(row.path,{bigint:true});}catch(error){if(absent(error))continue;throw error;}
    if(stamp7(current)!==row.proof)continue;
    try{unlinkSync(row.path);}catch(error){if(absent(error))continue;throw error;}
    removed++;bytes+=row.allocated;
   }
  }finally{for(const lease of held)lease.release();}
 }
 return done();
}

/** 📉️ What one least-recently-used pass over the optional graph cache did: its bytes before and after (the logical size of every optional leaf, the measure of the optional ledger) against the ledger's fixed limit and the pass's target, and how many groups were retired, busy (their writer is taken), in use (an optional leaf written within the protected idle time) or excluded (the caller's own namespace). */
export type OptionalLruReportV1=Readonly<{usedBytes:number;maximumBytes:number;targetBytes:number;remainingBytes:number;groups:number;retiredGroups:number;retiredFiles:number;retiredBytes:number;busy:number;protected:number;excluded:number;excludedBytes:number;cancelled:boolean}>;
type OptionalLeafV1=Readonly<{name:string;path:string;bytes:number;rank:number;mtimeMs:number}>;
const ownerRecordPathV1=new RegExp(graphStorageSchema.definitions.OptionalQuota.definitions.OwnerRecordPath.const,"u");
const optionalLeafPatternV1=new RegExp(graphStorageSchema.definitions.OptionalQuota.definitions.OptionalPath.const,"u");
/** 📌️ The optional units a read still needs resident: the owner record headers (`np/<24 hex>-<12 hex>.json`, pinned for every selection by `np/<24 hex>`) of the owners of the newest sealed generation, or of its parent while the pointer is a quarantine, and every unit written since a live builder began (`sinceMs`, the oldest holder of the generation custody whose process still runs). No retirement removes a pinned unit, so a read that takes hours never loses the records it wrote or the base it resumes from. */
export type OptionalPinsV1=Readonly<{keys:ReadonlySet<string>;sinceMs:number|undefined;groups:ReadonlySet<string>;graceGroups:ReadonlySet<string>}>;

/** 📌️ Reads generation and in-flight pins and includes the selected group whose writer lease is already held, before that writer opens its reader. */
export function pinnedOptionalUnitsV1(root:string,heldSelectionGroup?:string,now:number=Date.now()):OptionalPinsV1{
 const keys=new Set<string>(),base=join(root,"generations");let sinceMs:number|undefined;
 try{
  const pointer=JSON.parse(readFileSync(join(base,"current.json"),"utf8")) as {manifest?:string|null;parent?:string|null},digest=pointer.manifest??pointer.parent??undefined;
  if(digest&&hex.test(digest)){
   const manifest=JSON.parse(readFileSync(join(base,"m",digest+".json"),"utf8")) as {owners?:Record<string,{root?:string}>};
   for(const row of Object.values(manifest.owners??{}))if(typeof row?.root==="string")keys.add("np/"+createHash("sha256").update(row.root).digest("hex").slice(0,24));
  }
 }catch{}
 try{
  for(const name of readdirSync(join(base,"s"))){
   if(!/^[0-9a-f]{24}\.json$/u.test(name))continue;
   try{
    const custody=JSON.parse(readFileSync(join(base,"s",name),"utf8")) as {state?:string;holder?:{pid?:number;startedMs?:number}},holder=custody.holder;
    if(custody.state==="held"&&holder&&typeof holder.pid==="number"&&Number.isSafeInteger(holder.pid)&&typeof holder.startedMs==="number"&&Number.isFinite(holder.startedMs)&&processPidExistsV1(holder.pid))sinceMs=Math.min(sinceMs??Infinity,holder.startedMs);
   }catch{}
  }
 }catch{}
 const groups=new Set<string>(heldSelectionGroup===undefined?[]:[heldSelectionGroup]),graceGroups=new Set<string>(),live=new Set<string>(),inflight=join(root,"inflight"),held=heldSelectionGroup,grace=(group:string)=>{groups.add(group);if(!live.has(group)&&group!==held)graceGroups.add(group);};
 try{
  for(const name of readdirSync(inflight)){
   try{
    const file=join(inflight,name),row=JSON.parse(readFileSync(file,"utf8")) as {group?:string;pid?:number;diedAt?:number};
    if(typeof row.group!=="string"||typeof row.pid!=="number"||!Number.isSafeInteger(row.pid))unlinkSync(file);
    else if(processPidExistsV1(row.pid)){groups.add(row.group);graceGroups.delete(row.group);live.add(row.group);}
    else if(row.diedAt===undefined){writeFileSync(file,JSON.stringify({...row,diedAt:now}));grace(row.group);}
    else if(now-row.diedAt<OPTIONAL_PIN_GRACE_MILLISECONDS_V1)grace(row.group);
    else unlinkSync(file);
   }catch{}
  }
 }catch{}
 return Object.freeze({keys,sinceMs,groups,graceGroups});
}

/** ⏳️ How long the pin of a holder that died keeps its owner checkpoint packs, counted from the first read that saw the holder gone: a worker stopped by the memory guard or killed leaves its completed owners for the retry that follows (queued behind host capacity for minutes to hours), instead of losing them to the next retirement pass; a dead pin older than this is removed and pins nothing.
 * @see ./🧪️tests/♻️lru */
export const OPTIONAL_PIN_GRACE_MILLISECONDS_V1=6*3600000;

/** 📌️ Pins the owner checkpoint (`oc/` packs) of one group for the life of this process and {@link OPTIONAL_PIN_GRACE_MILLISECONDS_V1} after it: a running read holds the packs a restarted worker resumes from, so optional-cache retirement skips them while the pid lives and for the grace after it is gone. Answers the release function (an explicit release removes the pin at once). */
export function pinInflightOptionalGroupV1(root:string,group:string,pid:number=process.pid):()=>void{
 const directory=join(root,"inflight"),file=join(directory,createHash("sha256").update(group).digest("hex").slice(0,24)+"."+pid+".json");
 try{mkdirSync(directory,{recursive:true});writeFileSync(file,JSON.stringify({version:1,group,pid}));}catch{return()=>undefined;}
 return()=>{try{unlinkSync(file);}catch{}};
}
/** 🤝️ Whether a read is in flight: a group with a live holder (its pin is not only the grace of a holder that is gone). The shared owner records are held while one is, because every selection reads them. */
const readInFlightV1=(pins:OptionalPinsV1):boolean=>[...pins.groups].some(group=>!pins.graceGroups.has(group));
const ownerOfRecordV1=(key:string):string|undefined=>/^np\/([a-f0-9]{24})-[a-f0-9]{12}\.json$/u.exec(key)?.[1];
const unitPinnedV1=(pins:OptionalPinsV1,key:string,newest:number,group?:string):boolean=>pins.keys.has(key)||ownerOfRecordV1(key)!==undefined&&pins.keys.has("np/"+ownerOfRecordV1(key))||pins.sinceMs!==undefined&&newest>=pins.sinceMs||group!==undefined&&key.startsWith("oc/")&&pins.groups.has(group)||group==="canonical"&&ownerRecordPathV1.test(key)&&readInFlightV1(pins);

const optionalDirectoryOfV1=(root:string,group:string)=>join(root,"inference",...(group==="canonical"?[]:group.split("/")));

/** 🗃️ Lists the optional leaves of one group (index files, receipts and publications never match the optional pattern), records before the packs they index and observation blocks last, so a pass cut short never leaves a record naming a removed block. */
async function optionalLeavesOfV1(root:string,group:string,control:MemberScanControlV1):Promise<{leaves:OptionalLeafV1[];newest:number}|undefined>{
 const directory=optionalDirectoryOfV1(root,group),prefix=group==="canonical"?"":group+"/",leaves:OptionalLeafV1[]=[],pending=[""];let newest=0,scanned=0;
 while(pending.length){
  if(control.cancelled())return undefined;
  const at=pending.pop()!;let entries;try{entries=readdirSync(join(directory,at),{withFileTypes:true});}catch(error){if(absent(error))continue;throw error;}
  for(const entry of entries){
   if(++scanned%256===0){await turn();if(control.cancelled())return undefined;}
   const name=at?at+"/"+entry.name:entry.name;
   if(entry.isDirectory()){if(group==="canonical"&&!at&&(entry.name==="selections"||entry.name==="contexts"))continue;pending.push(name);continue;}
   if(!entry.isFile()||!optionalLeafPatternV1.test(prefix+name))continue;
   const path=join(directory,name);let row;try{row=lstatSync(path);}catch(error){if(absent(error))continue;throw error;}
   if(!row.isFile()||row.nlink!==1)continue;newest=Math.max(newest,row.mtimeMs);
   leaves.push({name,path,bytes:row.size,mtimeMs:row.mtimeMs,rank:/(?:^|\/)ob\//u.test(name)?2:/\.pack(?:\.[a-f0-9]{8}\.tmp)?$/u.test(name)?1:0});
  }
 }
 return{leaves:leaves.sort((left,right)=>left.rank-right.rank||(left.name<right.name?-1:left.name>right.name?1:0)),newest};
}

/** ♻️ Retires optional graph cache groups least recently written first until the optional bytes are at most `targetBytes` (the ledger's low-water mark unless given), so an insertion into a full cache stores its records instead of being declined. Optional leaves are recomputable accelerators that no generation, pin or mandatory publication names; a group is retired only under its non-blocking writer lease (every reader and writer of a namespace holds it, so a busy group is skipped, never waited for), never when it is the caller's own (`exclude`) and never while an optional leaf of it is younger than the protected idle time. Its member index is compacted to the leaves that remain. Reports progress per group and checks cancellation during inventory and retirement. A dry run only plans. */
async function retireOptionalGroupsPassV1(root:string,ports:Pick<MemberIndexPortsV1,"lease">,control:MemberScanControlV1,{targetBytes=graphStorageSchema.definitions.OptionalQuota.definitions.DefaultPolicy.const.lowWaterBytes,dryRun=false,exclude=[],protectedMilliseconds=M.groupProtectedIdleMilliseconds,now=Date.now(),pins=pinnedOptionalUnitsV1(root)}:Readonly<{targetBytes?:number;dryRun?:boolean;exclude?:readonly string[];protectedMilliseconds?:number;now?:number;pins?:OptionalPinsV1}>):Promise<OptionalLruReportV1>{
 if(!Number.isSafeInteger(targetBytes)||targetBytes<0)throw Error("exact-optional-graph-target-bytes-required");
 const groups:{group:string;newest:number;bytes:number;free:number;overShare:boolean}[]=[],ownerShareBytes=Math.floor(graphStorageSchema.definitions.OptionalQuota.definitions.DefaultPolicy.const.maximumBytes*graphStorageSchema.definitions.OptionalQuota.definitions.OwnerRecordShare.const.basisPoints/10000);
 let cancelled=false;
 for(const group of ["canonical",...listBuildGraphMemberGroupsV1(root).filter(group=>group.startsWith("selections/")||group.startsWith("contexts/"))]){
  const inventory=await optionalLeavesOfV1(root,group,control);
  if(!inventory){cancelled=true;break;}
  let bytes=0,free=0;
  for(const leaf of inventory.leaves){
   bytes+=leaf.bytes;
   if(!unitPinnedV1(pins,optionalEntryOfV1(leaf.name)??leaf.name,leaf.mtimeMs,group))free+=leaf.bytes;
  }
  const ownerBytes=group==="canonical"?inventory.leaves.filter(leaf=>ownerRecordPathV1.test(optionalEntryOfV1(leaf.name)??leaf.name)).reduce((sum,leaf)=>sum+leaf.bytes,0):0,overShare=ownerBytes>ownerShareBytes;
  if(bytes>0)groups.push({group,newest:overShare?0:inventory.newest,bytes,free,overShare});
 }
 groups.sort((left,right)=>left.newest-right.newest||(left.group<right.group?-1:left.group>right.group?1:0));
 const usedBytes=groups.reduce((sum,row)=>sum+row.bytes,0);let remaining=usedBytes,retiredGroups=0,retiredFiles=0,retiredBytes=0,busy=0,protectedGroups=0,excluded=0,excludedBytes=0;
 for(let at=0;at<groups.length&&!cancelled;at++){
  if(control.cancelled()){cancelled=true;break;}
  const row=groups[at]!;if(remaining<=targetBytes&&!row.overShare)break;const ownerOnly=remaining<=targetBytes;await control.progress(row.group,at,groups.length);await turn();
  if(control.cancelled()){cancelled=true;break;}
  if(exclude.includes(row.group)){excluded++;excludedBytes+=row.bytes;continue;}
  if(memberGroupProtectedV1(row.newest,now,protectedMilliseconds)){protectedGroups++;continue;}
  if(row.free===0){protectedGroups++;continue;}
  if(dryRun){retiredGroups++;retiredBytes+=row.free;remaining-=row.free;continue;}
  const[kind,identity]=row.group.split("/") as [string,string|undefined],lease=await ports.lease(kind==="contexts"?"dataset":kind==="selections"?"selection":"canonical",identity??"");
  if(!lease){busy++;continue;}
  try{
   const inventory=await optionalLeavesOfV1(root,row.group,control);
   if(!inventory||control.cancelled()){cancelled=true;break;}
   if(memberGroupProtectedV1(inventory.newest,Date.now(),protectedMilliseconds)){protectedGroups++;continue;}
   let bytes=0,files=0,scanned=0;
   for(const leaf of inventory.leaves){
    if(++scanned%256===0){await turn();if(control.cancelled()){cancelled=true;break;}}
    if(unitPinnedV1(pins,optionalEntryOfV1(leaf.name)??leaf.name,leaf.mtimeMs,row.group)||ownerOnly&&!ownerRecordPathV1.test(optionalEntryOfV1(leaf.name)??leaf.name))continue;
    try{unlinkSync(leaf.path);}catch(error){if(absent(error))continue;throw error;}
    files++;bytes+=leaf.bytes;
   }
   if(files>0){compactGroupIndexV1(root,row.group);retiredGroups++;retiredFiles+=files;retiredBytes+=bytes;remaining-=bytes;}
  }finally{lease.release();}
 }
 return Object.freeze({usedBytes,maximumBytes:graphStorageSchema.definitions.OptionalQuota.definitions.DefaultPolicy.const.maximumBytes,targetBytes,remainingBytes:Math.max(0,remaining),groups:groups.length,retiredGroups,retiredFiles,retiredBytes,busy,protected:protectedGroups,excluded,excludedBytes,cancelled});
}

/** ♻️ {@link retireOptionalGroupsPassV1} in two rounds: first every pin holds; when that leaves the cache above its target, the packs pinned only by the grace of a dead holder go too, least recently written first, because a retry on another snapshot lane reads another scope and a full cache of packs nobody resumes from would decline every new checkpoint of the live read.
 * @see ./🧪️tests/♻️lru */
export async function retireBuildGraphOptionalGroupsLruV1(root:string,ports:Pick<MemberIndexPortsV1,"lease">,control:MemberScanControlV1,options:Parameters<typeof retireOptionalGroupsPassV1>[3]):Promise<OptionalLruReportV1>{
 const pins=options.pins??pinnedOptionalUnitsV1(root),strict=await retireOptionalGroupsPassV1(root,ports,control,{...options,pins});
 if(strict.cancelled||options.dryRun===true||!pins.graceGroups.size||strict.remainingBytes<=strict.targetBytes)return strict;
 const soft=await retireOptionalGroupsPassV1(root,ports,control,{...options,pins:Object.freeze({...pins,groups:new Set([...pins.groups].filter(group=>!pins.graceGroups.has(group)))})});
 return Object.freeze({...soft,usedBytes:strict.usedBytes,retiredGroups:strict.retiredGroups+soft.retiredGroups,retiredFiles:strict.retiredFiles+soft.retiredFiles,retiredBytes:strict.retiredBytes+soft.retiredBytes});
}

/** 🧺️ The retirement unit of an optional leaf inside one group: a record header with its packs and temporaries (`np|ip|rr/<24 hex>.json…`), a memory record pack with its index (`mr/<stem>`), else the leaf itself. Observation blocks are shared by headers and belong to no unit, the supersede sweep retires them once no header names them. */
export function optionalEntryOfV1(name:string):string|undefined{
 if(/(?:^|\/)ob\//u.test(name))return undefined;
 return /^(oc\/[a-f0-9]{2}\.pack)(?:\.tmp)?$/u.exec(name)?.[1]??/^((?:np\/[a-f0-9]{24}-[a-f0-9]{12}|(?:ip|rr)\/[a-f0-9]{24})\.json)(?:\.|$)/u.exec(name)?.[1]??/^(mr\/[0-9a-z]+-[0-9]+-[a-f0-9]{16})\.(?:pack|idx)/u.exec(name)?.[1]??name;
}

/** 📉️ What one in-group pass did: the group's bytes plus the bytes of the other groups before and after, against the target, how many units lost only their accelerator packs (`shedUnits`, `shedBytes`) and how many were retired whole or protected. */
export type OptionalEntriesReportV1=Readonly<{usedBytes:number;targetBytes:number;remainingBytes:number;entries:number;shedUnits:number;shedBytes:number;retiredEntries:number;retiredFiles:number;retiredBytes:number;protected:number;cancelled:boolean}>;

/** 🏎️ Whether an optional leaf only speeds a recomputation up (the fact packs under `<record>.records/` and the memory packs of `mr/`): losing it costs time, never an answer, while a record header with its result is the answer a later read takes without inferring. */
export const optionalAcceleratorV1=(name:string):boolean=>/\.records\/|^(?:mr|oc)\//u.test(name);

/** ♻️ Retires the least recently written units of ONE group (the writer's own, whose group a pass over other groups must keep) until its bytes plus `otherBytes` are at most `targetBytes`, so a full cache whose bytes sit in the live group still takes new records instead of declining every publication for ever. The pin that keeps the checkpoint packs (`oc/`) of the held selection holds against other groups only; with `shedCheckpoints` (the writer's own pass over its full group) the oldest packs go too, because packs the full quota would decline to replace let every restarted worker redo its finished owners for ever. Two tiers, each oldest first: first the accelerator packs of every unit (a finished owner keeps its record), then, only when that is not enough, whole units, header first and packs after, so a pass cut short never leaves a header naming a removed pack. A unit written within the protected idle time stays; the member index is compacted to the leaves that remain. The caller holds the group's writer lease. */
export async function retireBuildGraphOptionalEntriesLruV1(root:string,group:string,control:MemberScanControlV1,{targetBytes=graphStorageSchema.definitions.OptionalQuota.definitions.DefaultPolicy.const.lowWaterBytes,otherBytes=0,dryRun=false,protectedMilliseconds=M.groupProtectedIdleMilliseconds,now=Date.now(),pins=pinnedOptionalUnitsV1(root),shedCheckpoints=false}:Readonly<{targetBytes?:number;otherBytes?:number;dryRun?:boolean;protectedMilliseconds?:number;now?:number;pins?:OptionalPinsV1;shedCheckpoints?:boolean}>={}):Promise<OptionalEntriesReportV1>{
 if(!Number.isSafeInteger(targetBytes)||targetBytes<0||!Number.isSafeInteger(otherBytes)||otherBytes<0)throw Error("exact-optional-graph-target-bytes-required");
 const inventory=await optionalLeavesOfV1(root,group,control);
 if(!inventory||control.cancelled())return Object.freeze({usedBytes:otherBytes,targetBytes,remainingBytes:otherBytes,entries:0,shedUnits:0,shedBytes:0,retiredEntries:0,retiredFiles:0,retiredBytes:0,protected:0,cancelled:true});
 const{leaves}=inventory,units=new Map<string,{key:string;newest:number;bytes:number;leaves:OptionalLeafV1[]}>();
 for(const leaf of leaves){const key=optionalEntryOfV1(leaf.name);if(key===undefined)continue;const unit=units.get(key)??{key,newest:0,bytes:0,leaves:[]};unit.newest=Math.max(unit.newest,leaf.mtimeMs);unit.bytes+=leaf.bytes;unit.leaves.push(leaf);units.set(key,unit);}
 const order=[...units.values()].sort((left,right)=>left.newest-right.newest||(left.key<right.key?-1:left.key>right.key?1:0)),usedBytes=leaves.reduce((sum,leaf)=>sum+leaf.bytes,0)+otherBytes,byRank=(left:OptionalLeafV1,right:OptionalLeafV1)=>left.rank-right.rank||(left.name<right.name?-1:left.name>right.name?1:0);
 let remaining=usedBytes,retiredEntries=0,retiredFiles=0,retiredBytes=0,shedUnits=0,shedBytes=0,protectedEntries=0,cancelled=false;
 const drop=(list:OptionalLeafV1[])=>{if(dryRun)return;for(const leaf of list.sort(byRank)){try{unlinkSync(leaf.path);}catch(error){if(absent(error))continue;throw error;}retiredFiles++;}};
 for(let at=0;at<order.length&&remaining>targetBytes;at++){
  if(control.cancelled()){cancelled=true;break;}
  const unit=order[at]!,fast=unit.leaves.filter(leaf=>optionalAcceleratorV1(leaf.name)&&!(unit.key.startsWith("oc/")&&!shedCheckpoints&&unitPinnedV1(pins,unit.key,unit.newest,group)));
  if(!fast.length||memberGroupProtectedV1(unit.newest,now,protectedMilliseconds))continue;
  await control.progress(group+"/"+unit.key,at,order.length);await turn();
  if(control.cancelled()){cancelled=true;break;}
  const freed=fast.reduce((sum,leaf)=>sum+leaf.bytes,0);drop(fast);
  shedUnits++;shedBytes+=freed;remaining-=freed;unit.bytes-=freed;unit.leaves=unit.leaves.filter(leaf=>!optionalAcceleratorV1(leaf.name));
 }
 for(let at=0;at<order.length&&remaining>targetBytes&&!cancelled;at++){
  if(control.cancelled()){cancelled=true;break;}
  const unit=order[at]!;if(!unit.leaves.length)continue;await control.progress(group+"/"+unit.key,at,order.length);await turn();
  if(control.cancelled()){cancelled=true;break;}
  if(memberGroupProtectedV1(unit.newest,now,protectedMilliseconds)||unitPinnedV1(pins,unit.key,unit.newest,shedCheckpoints?undefined:group)){protectedEntries++;continue;}
  drop(unit.leaves);
  retiredEntries++;retiredBytes+=unit.bytes;remaining-=unit.bytes;
 }
 if(!dryRun&&retiredFiles>0)compactGroupIndexV1(root,group);
 return Object.freeze({usedBytes,targetBytes,remainingBytes:Math.max(0,remaining),entries:order.length,shedUnits,shedBytes,retiredEntries,retiredFiles,retiredBytes,protected:protectedEntries,cancelled});
}

/** 🗜️ Rewrites the member index of a group to the leaves that still exist. */
function compactGroupIndexV1(root:string,group:string):void{
 const target=join(root,...directoryOf(group).split("/"),MEMBER_INDEX_FILE_V1),index=parseMemberIndexV1(indexText(root,group),group);
 if(index.valid&&index.count){const live=new Map(leavesOf(root,group).map(leaf=>[leaf.name,leaf.stamp])),temporary=target+".tmp";writeFileSync(temporary,compactMemberIndexV1(index,group,live));renameSync(temporary,target);}
}

/** 🧒️ Binds the closure read child: the captured worker, heap and wire bounds the closure proof uses, one cohort of requests per child under the caller's lease control, each leaf its own request so that its answer is its own. */
export function closureReadChildPortV1(root:string,control:import("../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts").ResourceLeaseControl):MemberIndexPortsV1["read"]{
 return async(requests,accept)=>{
  let remainingBytes:number=P.maximumProofBytes;
  await runClosureReadCohortsV1(requests.map(request=>[request]),worker,root,control,async rows=>packet(root,rows,remainingBytes),async(text,rows)=>{
   const answer=JSON.parse(text) as MemberReadAnswerV1,request=rows[0]!;
   if(!answer||answer.version!==1||!Array.isArray(answer.rows)||answer.rows.length!==1||answer.rows[0]!.path!==request.path||!Array.isArray(answer.references)||!Array.isArray(answer.links))throw refuseCachingV1("invalid","storage.closed-closure-read-result-required");
   accept(request,answer);
   remainingBytes=P.maximumProofBytes;
  },async deferred=>{remainingBytes-=deferred.readBytes;});
 };
}

const S=P.retirementSelection,selectionRemovalOrderV1=["other","analysis","progress","receipt","publication","index"];
/** 🗓️ One selection as a retirement unit: its bytes (the whole directory of the selection and the owner checkpoint scope of the same identity), its newest write, what references it (`plan` a live retirement intent, `pin` an in-flight or generation pin, `lease` its namespace writer or the caller's own namespace, `idle` a write within the protected idle time, `foreign` an entry that is no ordinary file or directory) and the bytes per member role. */
export type SelectionUnitV1=Readonly<{identity:string;bytes:number;files:number;newestMs:number;references:readonly ("plan"|"pin"|"lease"|"idle"|"foreign")[];roles:Readonly<Record<string,number>>}>;
/** 📉️ What one retirement pass over the selections did: the bytes of all selections before, against the pass's target, how many units were retired (whole selections), busy (their writer is taken), referenced (plan, pin, idle or foreign) and the bytes freed per member role. */
export type SelectionRetirementReportV1=Readonly<{usedBytes:number;targetBytes:number;remainingBytes:number;units:number;retiredUnits:number;retiredFiles:number;retiredBytes:number;roles:Readonly<Record<string,number>>;busy:number;referenced:number;cancelled:boolean}>;
/** 🔌️ What the retirement of selections needs from the repository: the non-blocking writer of one selection namespace, run around one body (a taken writer answers `held:false`, never waits). */
export type SelectionHoldPortV1=Readonly<{hold<T>(kind:"selection",identity:string,body:()=>Promise<T>):Promise<Readonly<{held:false}>|Readonly<{held:true;value:T}>>}>;
type SelectionFilesV1=Readonly<{files:readonly Readonly<{path:string;rel:string;bytes:number;role:string}>[];directories:readonly string[];newest:number;foreign:boolean}>;
const selectionIdentityV1=/^[a-f0-9]{64}$/u;

/** 🧺️ Lists every file of one selection (its directory and its owner checkpoint scope) with the member role of the closure schema (`other` for leaves of the optional classes), the newest write and whether an entry is no ordinary file or directory. */
async function selectionFilesV1(root:string,identity:string,control:MemberScanControlV1):Promise<SelectionFilesV1|undefined>{
 const files:{path:string;rel:string;bytes:number;role:string}[]=[],directories:string[]=[];let newest=0,foreign=false,scanned=0;
 for(const base of[join(root,...S.selections.split("/"),identity),join(root,...S.progress.split("/"),identity)]){
  const pending=[base];
  while(pending.length){
   if(control.cancelled())return undefined;
   const at=pending.pop()!;let entries;try{entries=readdirSync(at,{withFileTypes:true});}catch(error){if(absent(error))continue;throw error;}
   directories.push(at);
   for(const entry of entries){
    if(++scanned%256===0){await turn();if(control.cancelled())return undefined;}
    const path=join(at,entry.name);
    if(entry.isDirectory()){pending.push(path);continue;}
    let row;try{row=lstatSync(path);}catch(error){if(absent(error))continue;throw error;}
    if(!row.isFile()){foreign=true;continue;}
    if(files.length>=P.retirementSelection.maximumUnitFiles)throw refuseCachingV1("invalid","storage.bounded-selection-retirement-files-required");
    const rel=relative(root,path).split(sep).join("/");files.push({path,rel,bytes:row.size,role:selectionRole(rel)??(rel.endsWith("/"+MEMBER_INDEX_FILE_V1)?"index":"other")});newest=Math.max(newest,row.mtimeMs);
   }
  }
 }
 return{files,directories,newest,foreign};
}

/** 📌️ The source of every retirement intent of the catalog, or undefined when one cannot be read (then every selection counts as planned). */
function retirementPlanSourcesV1(root:string):readonly string[]|undefined{
 const catalog=join(root,P.retirementCatalog),sources:string[]=[];let names:string[];
 try{names=readdirSync(catalog);}catch(error){if(absent(error))return sources;throw error;}
 for(const name of names){
  if(!/^[a-f0-9]{64}\.json$/u.test(name))continue;
  try{const value=JSON.parse(readFileSync(join(catalog,name),"utf8")) as {plan?:{source?:unknown}};if(typeof value?.plan?.source!=="string")return undefined;sources.push(value.plan.source);}catch(error){if(absent(error))continue;return undefined;}
 }
 return sources;
}

/** 🗓️ Inventories the selections of an image root as retirement units. */
async function selectionUnitsV1(root:string,control:MemberScanControlV1,pins:OptionalPinsV1,exclude:readonly string[],now:number,protectedMilliseconds:number):Promise<readonly SelectionUnitV1[]|undefined>{
 const identities=new Set<string>();
 for(const directory of[S.selections,S.progress])try{for(const name of readdirSync(join(root,...directory.split("/"))))if(selectionIdentityV1.test(name))identities.add(name);}catch(error){if(!absent(error))throw error;}
 if(identities.size>S.maximumUnits)throw refuseCachingV1("invalid","storage.bounded-selection-retirement-units-required");
 const sources=retirementPlanSourcesV1(root),units:SelectionUnitV1[]=[];
 for(const identity of[...identities].sort()){
  const listing=await selectionFilesV1(root,identity,control);if(!listing)return undefined;
  const prefix=S.selections+"/"+identity+"/",references=new Set<"plan"|"pin"|"lease"|"idle"|"foreign">(),roles:Record<string,number>={};let bytes=0;
  for(const file of listing.files){bytes+=file.bytes;roles[file.role]=(roles[file.role]??0)+file.bytes;}
  if(sources===undefined||sources.some(source=>source===S.selections+"/"+identity||source.startsWith(S.selections+"/"+identity+"/")))references.add("plan");
  if(pins.groups.has("selections/"+identity)||pins.sinceMs!==undefined&&listing.newest>=pins.sinceMs||listing.files.some(file=>file.rel.startsWith(prefix)&&pins.keys.has(file.rel.slice(prefix.length))))references.add("pin");
  if(exclude.includes("selections/"+identity))references.add("lease");
  if(memberGroupProtectedV1(listing.newest,now,protectedMilliseconds))references.add("idle");
  if(listing.foreign)references.add("foreign");
  units.push(Object.freeze({identity,bytes,files:listing.files.length,newestMs:Math.floor(listing.newest),references:Object.freeze([...references]),roles:Object.freeze(roles)}));
 }
 return units;
}

/** 🗑️ Removes one selection under its writer: the leaves of the optional classes first, then the source analysis store, the owner checkpoint packs, the receipt, the publication and the index last, so every state a cut leaves is one a later pass retires on; the emptied directories go bottom up. A selection written within the protected idle time since the inventory stays. */
async function retireSelectionUnitV1(root:string,identity:string,control:MemberScanControlV1,protectedMilliseconds:number):Promise<Readonly<{state:"retired"|"protected"|"cancelled";files:number;bytes:number;roles:Readonly<Record<string,number>>}>>{
 const listing=await selectionFilesV1(root,identity,control),none={files:0,bytes:0,roles:{}};
 if(!listing)return{state:"cancelled",...none};
 if(listing.foreign||memberGroupProtectedV1(listing.newest,Date.now(),protectedMilliseconds))return{state:"protected",...none};
 const roles:Record<string,number>={};let files=0,bytes=0;
 for(const file of[...listing.files].sort((left,right)=>selectionRemovalOrderV1.indexOf(left.role)-selectionRemovalOrderV1.indexOf(right.role)||(left.path<right.path?-1:left.path>right.path?1:0))){
  if(files%256===255){await turn();if(control.cancelled()){compactGroupIndexV1(root,"selections/"+identity);return{state:"cancelled",files,bytes,roles};}}
  try{unlinkSync(file.path);}catch(error){if(absent(error))continue;throw error;}
  files++;bytes+=file.bytes;roles[file.role]=(roles[file.role]??0)+file.bytes;
 }
 for(const directory of[...listing.directories].sort((left,right)=>right.length-left.length))try{rmdirSync(directory);}catch(error){const code=(error as NodeJS.ErrnoException)?.code;if(code!=="ENOENT"&&code!=="ENOTEMPTY")throw error;}
 return{state:"retired",files,bytes,roles};
}

/** ♻️ Retires whole selections (their publications, receipts, source analysis store, owner checkpoint packs and optional leaves) least recently written first until the bytes of all selections are at most `targetBytes` (the low-water mark of the closure schema unless given), so the image holding them stays bounded. A selection that a live retirement plan, a pin (in-flight or generation) or a writer lease references, the caller's own (`exclude`) and one written within the protected idle time is never retired; a busy writer is skipped, never waited for. A dry run only plans.
 * @see ./🧪️tests/♻️selections/🟦️.ts */
export async function retireBuildGraphSelectionsLruV1(root:string,port:SelectionHoldPortV1,control:MemberScanControlV1,{targetBytes=S.lowWaterBytes,dryRun=false,exclude=[],protectedMilliseconds=M.groupProtectedIdleMilliseconds,now=Date.now(),pins=pinnedOptionalUnitsV1(root)}:Readonly<{targetBytes?:number;dryRun?:boolean;exclude?:readonly string[];protectedMilliseconds?:number;now?:number;pins?:OptionalPinsV1}>={}):Promise<SelectionRetirementReportV1>{
 if(!Number.isSafeInteger(targetBytes)||targetBytes<0)throw Error("exact-selection-target-bytes-required");
 const inventory=await selectionUnitsV1(root,control,pins,exclude,now,protectedMilliseconds),usedBytes=inventory?.reduce((sum,unit)=>sum+unit.bytes,0)??0,roles:Record<string,number>={};
 const report=(more:Partial<Mutable<SelectionRetirementReportV1>>):SelectionRetirementReportV1=>Object.freeze({usedBytes,targetBytes,remainingBytes:usedBytes,units:inventory?.length??0,retiredUnits:0,retiredFiles:0,retiredBytes:0,roles:Object.freeze({...roles}),busy:0,referenced:0,cancelled:false,...more});
 if(!inventory)return report({cancelled:true});
 const retired=new Set<string>(),busy=new Set<string>(),idle=new Set<string>();let retiredFiles=0,retiredBytes=0,remaining=usedBytes,cancelled=false;
 for(;;){
  if(control.cancelled()){cancelled=true;break;}
  const view=inventory.filter(unit=>!retired.has(unit.identity)).map(unit=>({identity:unit.identity,bytes:unit.bytes,newestMs:unit.newestMs,references:[...new Set([...unit.references,...(busy.has(unit.identity)?["lease"]:[]),...(idle.has(unit.identity)?["idle"]:[])])]})),next=planBuildGraphSelectionRetirementV1({targetBytes,units:view})[0];
  if(next===undefined)break;
  const unit=inventory.find(row=>row.identity===next)!;await control.progress(next,retired.size,inventory.length);await turn();
  if(dryRun){retired.add(next);retiredBytes+=unit.bytes;remaining-=unit.bytes;for(const[role,size]of Object.entries(unit.roles))roles[role]=(roles[role]??0)+size;continue;}
  const held=await port.hold("selection",next,()=>retireSelectionUnitV1(root,next,control,protectedMilliseconds));
  if(!held.held){busy.add(next);continue;}
  const outcome=held.value;retiredFiles+=outcome.files;retiredBytes+=outcome.bytes;for(const[role,size]of Object.entries(outcome.roles))roles[role]=(roles[role]??0)+size;
  if(outcome.state==="cancelled"){cancelled=true;break;}
  if(outcome.state==="protected"){idle.add(next);continue;}
  retired.add(next);remaining-=unit.bytes;
 }
 return report({remainingBytes:Math.max(0,remaining),retiredUnits:retired.size,retiredFiles,retiredBytes,busy:busy.size,referenced:inventory.filter(unit=>!retired.has(unit.identity)&&(unit.references.length>0||idle.has(unit.identity))).length,cancelled});
}
/** 📉️ What one pass over the owner checkpoint generations did: the generations found, retired (their bytes and files, a dry run counts no files), busy (their writer is taken) and kept (current, held, recently written, busy or empty). */
export type SupersededProgressReportV1=Readonly<{scopes:number;retiredScopes:number;retiredFiles:number;retiredBytes:number;busy:number;kept:number;cancelled:boolean}>;
type ProgressStampV1=Readonly<{path:string;dev:number;ino:number;mode:number;size:number;mtimeMs:number;ctimeMs:number}>;
type ProgressScopeV1=Readonly<{identity:string;directory:string;bytes:number;newestMs:number;holder:"live"|"dead"|"unknown"|"none";files:readonly ProgressStampV1[];directories:readonly ProgressStampV1[]}>;

/** 📝️ Whether the holder record is complete enough to prove every recorded process has exited. */
function recordedHoldersV1(directory:string):boolean{try{const row=JSON.parse(readFileSync(join(directory,"holder.json"),"utf8")) as {version?:unknown;holders?:unknown};return row.version===1&&Array.isArray(row.holders)&&row.holders.length>0&&row.holders.every(holder=>holder&&Number.isSafeInteger(holder.pid)&&holder.pid>0&&Number.isSafeInteger(holder.startMs)&&holder.startMs>0);}catch{return false;}}

/** 🧺️ Inventories one checkpoint scope without following foreign or uncertain filesystem entries. */
async function progressScopeV1(directory:string,identity:string,device:number,control:MemberScanControlV1):Promise<ProgressScopeV1|undefined>{
 const files:ProgressStampV1[]=[],directories:ProgressStampV1[]=[],pending=[directory];let bytes=0,newest=0,scanned=0;
 const uncertain=()=>Object.freeze({identity,directory,bytes:0,newestMs:0,holder:"unknown" as const,files:[],directories:[]});
 while(pending.length){
  if(control.cancelled())return undefined;
  const at=pending.pop()!;let entries,dir;try{dir=lstatSync(at);if(!dir.isDirectory()||dir.isSymbolicLink()||dir.dev!==device)return uncertain();entries=readdirSync(at,{withFileTypes:true});}catch(error){if(absent(error))return uncertain();throw error;}
  directories.push({path:at,dev:dir.dev,ino:dir.ino,mode:dir.mode,size:dir.size,mtimeMs:dir.mtimeMs,ctimeMs:dir.ctimeMs});
  for(const entry of entries){
   if(++scanned>S.maximumUnitFiles)return uncertain();
   if(scanned%256===0){await turn();if(control.cancelled())return undefined;}
   const path=join(at,entry.name);let row;try{row=lstatSync(path);}catch(error){if(absent(error))return uncertain();throw error;}
   if(row.isSymbolicLink()||row.dev!==device)return uncertain();
   if(row.isDirectory()){pending.push(path);continue;}
   if(!row.isFile()||row.nlink!==1)return uncertain();
   files.push({path,dev:row.dev,ino:row.ino,mode:row.mode,size:row.size,mtimeMs:row.mtimeMs,ctimeMs:row.ctimeMs});bytes+=row.size;newest=Math.max(newest,row.mtimeMs);
  }
 }
 const holder=scopeHeldV1(directory)?"live":!files.some(row=>row.path===join(directory,"holder.json"))?"none":recordedHoldersV1(directory)?"dead":"unknown";
 return Object.freeze({identity,directory,bytes,newestMs:Math.floor(newest),holder,files,directories});
}

/** ♻️ Retires the superseded owner checkpoint generations (`inference/progress/<identity>`) whatever the quota, the pins and the retirement plans: only confirmed-dead holder scopes are eligible; the newest when none lives, the caller (`exclude`), unknown or missing holders, busy writers and recently written scopes stay. Selections are never touched. A dry run only plans.
 * @see ./🧪️tests/♻️superseded-progress/🟦️.ts */
export async function retireSupersededBuildGraphProgressV1(root:string,port:SelectionHoldPortV1,control:MemberScanControlV1,{dryRun=false,exclude=[],protectedMilliseconds=M.groupProtectedIdleMilliseconds,now=Date.now(),allowNewest=false,pins=()=>pinnedOptionalUnitsV1(root),enough=async()=>false,maximumScopes=S.maximumUnits}:Readonly<{dryRun?:boolean;exclude?:readonly string[];protectedMilliseconds?:number;now?:number;allowNewest?:boolean;pins?:()=>OptionalPinsV1;enough?:()=>Promise<boolean>;maximumScopes?:number}>={}):Promise<SupersededProgressReportV1>{
 if(!Number.isSafeInteger(maximumScopes)||maximumScopes<1||maximumScopes>S.maximumUnits)throw Error("bounded-progress-retirement-scopes-required");
 const base=join(root,...S.progress.split("/")),scopes:ProgressScopeV1[]=[],ancestry:{path:string;dev:number;ino:number;mode:number}[]=[];let names:string[]=[],device:number;
 try{const source=lstatSync(root);if(!source.isDirectory()||source.isSymbolicLink())throw Error("Original graph root required");device=source.dev;ancestry.push({path:root,dev:source.dev,ino:source.ino,mode:source.mode});let at=root;for(const part of S.progress.split("/")){at=join(at,part);const row=lstatSync(at);if(!row.isDirectory()||row.isSymbolicLink()||row.dev!==device)throw Error("Original progress directory required");ancestry.push({path:at,dev:row.dev,ino:row.ino,mode:row.mode});}names=readdirSync(base).filter(name=>selectionIdentityV1.test(name)).sort();}catch(error){if(!absent(error))throw error;return Object.freeze({scopes:0,retiredScopes:0,retiredFiles:0,retiredBytes:0,busy:0,kept:0,cancelled:false});}
 const checkAncestry=()=>{for(const dir of ancestry){const current=lstatSync(dir.path);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==dir.dev||current.ino!==dir.ino||current.mode!==dir.mode)throw Error("Original progress ancestor changed");}};
 if(names.length>S.maximumUnits)throw refuseCachingV1("invalid","storage.bounded-selection-retirement-units-required");
 const report=(more:Partial<Mutable<SupersededProgressReportV1>>):SupersededProgressReportV1=>Object.freeze({scopes:scopes.length,retiredScopes:0,retiredFiles:0,retiredBytes:0,busy:0,kept:scopes.length,cancelled:false,...more});
 for(const name of names){const scope=await progressScopeV1(join(base,name),name,device,control);if(!scope)return report({cancelled:true});scopes.push(scope);}
 const named=(scope:ProgressScopeV1)=>{const group="selections/"+scope.identity,held=allowNewest?pins():undefined;return scope.holder==="live"||exclude.includes(group)||allowNewest&&(scope.holder!=="dead"||scope.directories.length!==1||scope.files.some(row=>!(/^(?:holder\.json|[a-f0-9]{2}\.pack)$/u.test(basename(row.path))))||held!.groups.has(group)&&!held!.graceGroups.has(group)||held!.sinceMs!==undefined&&scope.newestMs>=held!.sinceMs);},
  plan=planSupersededProgressRetirementV1({nowMs:now,protectedMs:protectedMilliseconds,allowNewest,scopes:scopes.map(scope=>({identity:scope.identity,bytes:scope.bytes,newestMs:scope.newestMs,holder:named(scope)?"live":scope.holder}))});
 let retired=0,retiredFiles=0,retiredBytes=0,busy=0;
 for(const identity of plan){
  if(control.cancelled())return report({retiredScopes:retired,retiredFiles,retiredBytes,busy,kept:scopes.length-retired,cancelled:true});
  const scope=scopes.find(row=>row.identity===identity)!;await control.progress(identity,retired,plan.length);await turn();
  if(dryRun){retired++;retiredBytes+=scope.bytes;continue;}
  const held=await port.hold("selection",identity,async()=>{
   checkAncestry();const fresh=await progressScopeV1(scope.directory,identity,device,control);
   if(!fresh)return{state:"cancelled"as const,files:0,bytes:0};
   if(fresh.holder!=="dead"||named(fresh)||memberGroupProtectedV1(fresh.newestMs,Date.now(),protectedMilliseconds))return{state:"kept"as const,files:0,bytes:0};
   let files=0,bytes=0;
   for(const row of fresh.files){
    if(files%256===255){await turn();if(control.cancelled())return{state:"cancelled"as const,files,bytes};}
    checkAncestry();for(const dir of fresh.directories){const current=lstatSync(dir.path);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==dir.dev||current.ino!==dir.ino||current.mode!==dir.mode)throw Error("Original progress directory changed");}
    let current;try{current=lstatSync(row.path);}catch(error){if(absent(error))continue;throw error;}
    if(!current.isFile()||current.isSymbolicLink()||current.nlink!==1||current.dev!==row.dev||current.ino!==row.ino||current.mode!==row.mode||current.size!==row.size||current.mtimeMs!==row.mtimeMs||current.ctimeMs!==row.ctimeMs)throw Error("Original progress file changed");
    unlinkSync(row.path);files++;bytes+=row.size;
   }
   checkAncestry();for(const directory of[...fresh.directories].sort((left,right)=>right.path.length-left.path.length))try{const current=lstatSync(directory.path);if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==directory.dev||current.ino!==directory.ino||current.mode!==directory.mode)throw Error("Original progress directory changed");rmdirSync(directory.path);}catch(error){const code=(error as NodeJS.ErrnoException)?.code;if(code!=="ENOENT"&&code!=="ENOTEMPTY")throw error;}
   return{state:"retired"as const,files,bytes};
  });
  if(!held.held){busy++;continue;}
  retiredFiles+=held.value.files;retiredBytes+=held.value.bytes;
  if(held.value.state==="cancelled")return report({retiredScopes:retired,retiredFiles,retiredBytes,busy,kept:scopes.length-retired,cancelled:true});
  if(held.value.state==="retired"){retired++;if(retired>=maximumScopes||!dryRun&&await enough())break;}
 }
 return report({retiredScopes:retired,retiredFiles,retiredBytes,busy,kept:scopes.length-retired});
}
type Mutable<T>={-readonly[K in keyof T]:T[K]};
