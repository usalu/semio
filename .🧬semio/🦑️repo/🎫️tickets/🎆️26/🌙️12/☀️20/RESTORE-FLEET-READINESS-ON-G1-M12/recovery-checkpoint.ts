import {createHash,createPublicKey} from "node:crypto";
import {execFile} from "node:child_process";
import {fileURLToPath} from "node:url";
import {promisify} from "node:util";
import {resolve} from "node:path";
import {constants} from "node:fs";
import {lstat,open,readFile} from "node:fs/promises";
import schema from "./recovery-checkpoint.schema.json" with {type:"json"};

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const {verifyFleetDocumentV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts"));

type HeadV1=Readonly<{kind:"empty"}>|Readonly<{kind:"head";sha256:string;segmentSha256:string;segment:number;bytes:number;events:number;hlc:string}>;
type SnapshotCursorV1=Readonly<{segment:number;bytes:number}>;
type CatchupSegmentV1=SnapshotCursorV1&Readonly<{sha256:string}>;
type CatchupOriginV1=Readonly<{start:SnapshotCursorV1;earlier:readonly CatchupSegmentV1[]}>;
type CatchupV1=Readonly<{baseSha256:string;origins:Readonly<Record<string,CatchupOriginV1>>}>;
type CatchupExpectationV1=Readonly<{baseSha256:string;starts:Readonly<Record<string,SnapshotCursorV1>>}>;
type CompanionV1=Readonly<{origin:string;segment:string;bytes:number;sha256:string;disposition:"preserve"}>;
export type RecoveryCheckpointV1=Readonly<{
 version:1;group:string;authority:string;origin:string;ownerGeneration:string;rosterEpoch:string;policyDigest:string;nonce:string;
 issuedAtMs:number;expiresAtMs:number;snapshot:Readonly<{sha256:string;bytes:number}>;heads:Readonly<Record<string,HeadV1>>;companions?:readonly CompanionV1[];catchup?:CatchupV1;
}>;
export type RecoveryExpectationV1=Readonly<{
 group:string;authority:string;authorityKey:string;origin:string;ownerGeneration:string;rosterEpoch:string;policyDigest:string;nonce:string;
 requiredOrigins:readonly string[];maximumAgeMs:number;catchup?:CatchupExpectationV1;
}>;
type ReplayClaimV1=(key:string,expiresAtMs:number)=>Promise<boolean>;
type DecisionV1=Readonly<{ok:true;checkpoint:RecoveryCheckpointV1}>|Readonly<{ok:false;reason:"invalid"|"binding"|"roster"|"head"|"catchup"|"time"|"authority"|"replay"}>;

export const RECOVERY_CHECKPOINT_LABEL_V1="replica-recovery-checkpoint-v1";
const maximumDocumentBytes=256*1024;
const admittedCheckpoints=new WeakMap<RecoveryCheckpointV1,()=>boolean>();
const checkpointIssuers=new WeakMap<RecoveryCheckpointV1,Readonly<{group:string;authority:string;authorityKey:string;digest:string}>>();
const signatureText=/^[A-Za-z0-9_-]{86}$/u;
const originId=/^[a-z0-9][a-z0-9-]{0,39}$/u;
const hlc=/^[0-9]{13}-[0-9]{6}-([a-z0-9][a-z0-9-]{0,39})$/u;

/** 📋 Canonical material for the existing fleet document-signature domain. */
export function recoveryCheckpointTextV1(row:RecoveryCheckpointV1):string{
 const heads=Object.keys(row.heads).sort().map(origin=>{
  const head=row.heads[origin]!;
  return head.kind==="empty"?[origin,"empty"]:[origin,"head",head.sha256,head.segmentSha256,head.segment,head.bytes,head.events,head.hlc];
 });
 const companions=(row.companions??[]).map(({origin,segment,bytes,sha256,disposition})=>[origin,segment,bytes,sha256,disposition] as const)
  .sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:left[1]<right[1]?-1:left[1]>right[1]?1:0);
 const material:unknown[]=[row.version,row.group,row.authority,row.origin,row.ownerGeneration,row.rosterEpoch,row.policyDigest,row.nonce,
  row.issuedAtMs,row.expiresAtMs,[row.snapshot.sha256,row.snapshot.bytes],heads,companions];
 const cut=row.catchup;
 if(cut!==undefined){
  const origins=Object.keys(cut.origins).sort().map(origin=>{
   const {start,earlier}=cut.origins[origin]!;
   return [origin,start.segment,start.bytes,earlier.map(each=>[each.segment,each.bytes,each.sha256])];
  });
  material.push([cut.baseSha256,origins]);
 }
 return JSON.stringify(material);
}

/** 🧱 Requires a complete signed window rooted in the caller's pinned held cursors. */
function catchupIssue(checkpoint:RecoveryCheckpointV1,expect:CatchupExpectationV1|undefined):"binding"|"catchup"|undefined{
 const cut=checkpoint.catchup;
 if(cut===undefined||expect===undefined)return cut===expect?undefined:"binding";
 const roster=Object.keys(checkpoint.heads);
 if(cut.baseSha256!==expect.baseSha256||Object.keys(expect.starts).length!==roster.length)return "binding";
 if(Object.keys(cut.origins).length!==roster.length)return "catchup";
 let totalSegments=0,totalBytes=0;
 for(const origin of roster){
  if(!Object.hasOwn(expect.starts,origin))return "binding";
  if(!Object.hasOwn(cut.origins,origin))return "catchup";
  const {start,earlier}=cut.origins[origin]!,expected=expect.starts[origin]!,head=checkpoint.heads[origin]!;
  if(expected===null||typeof expected!=="object"||start.segment!==expected.segment||start.bytes!==expected.bytes)return "binding";
  if(head.kind==="empty"){
   if(start.segment!==0||start.bytes!==0||earlier.length!==0)return "catchup";
   continue;
  }
  if(earlier.length!==head.segment-start.segment||start.bytes>(earlier[0]?.bytes??head.bytes))return "catchup";
  for(const [index,segment] of earlier.entries()){
   totalSegments++;
   totalBytes+=segment.bytes;
   if(segment.segment!==start.segment+index||totalSegments>128||totalBytes>64*1024*1024)return "catchup";
  }
 }
}

/** 🔏 Authenticates one checkpoint for the caller's pinned source epoch and consumes its challenge. */
export async function verifyRecoveryCheckpointV1(document:string,signature:string,expect:RecoveryExpectationV1,claim:ReplayClaimV1,clock:()=>number=Date.now):Promise<DecisionV1>{
 const expected={...expect,requiredOrigins:[...expect.requiredOrigins]};
 if(Buffer.byteLength(document)>maximumDocumentBytes||!signatureText.test(signature)||Buffer.from(signature,"base64url").toString("base64url")!==signature)return {ok:false,reason:"invalid"};
 let value:unknown;
 try{value=JSON.parse(document);}catch{return {ok:false,reason:"invalid"};}
 if(validateJsonSchemaSubset(schema,value,schema).length)return {ok:false,reason:"invalid"};
 const row=value as RecoveryCheckpointV1;
 if(expected.authority!==expected.group+"-server"||row.group!==expected.group||row.authority!==expected.authority||row.origin!==expected.origin||row.ownerGeneration!==expected.ownerGeneration||
    row.rosterEpoch!==expected.rosterEpoch||row.policyDigest!==expected.policyDigest||row.nonce!==expected.nonce)return {ok:false,reason:"binding"};

 const wanted=new Set(expected.requiredOrigins),named=Object.keys(row.heads);
 if(wanted.size!==expected.requiredOrigins.length||wanted.size!==named.length||!wanted.has(row.origin)||named.some(origin=>!originId.test(origin)||!wanted.has(origin)))return {ok:false,reason:"roster"};
 if(named.some(origin=>{const head=row.heads[origin]!;return head.kind==="head"&&(hlc.exec(head.hlc)?.[1]!==origin||head.bytes<1||head.events<1||head.events>head.bytes);}))return {ok:false,reason:"head"};
 const seen=new Set<string>();
 let companionBytes=0;
 for(const companion of row.companions??[]){
  const {origin,segment,bytes}=companion,head=row.heads[origin],key=origin+"/"+segment;
  companionBytes+=bytes;
  if(!wanted.has(origin)||head?.kind!=="head"||Number(segment.slice(0,12))>head.segment||seen.has(key)||companionBytes>4*1024*1024)return {ok:false,reason:"head"};
  seen.add(key);
 }
 const issue=catchupIssue(row,expected.catchup);
 if(issue!==undefined)return {ok:false,reason:issue};
 const current=():boolean=>{
  const now=clock();
  return Number.isSafeInteger(now)&&Number.isSafeInteger(expected.maximumAgeMs)&&expected.maximumAgeMs>0&&row.issuedAtMs<=now&&now<row.expiresAtMs&&
   row.expiresAtMs-row.issuedAtMs<=expected.maximumAgeMs;
 };
 if(!current())return {ok:false,reason:"time"};

 try{
  const encoded=Buffer.from(expected.authorityKey,"base64url");
  if(encoded.toString("base64url")!==expected.authorityKey)return {ok:false,reason:"authority"};
  const key=createPublicKey({key:encoded,format:"der",type:"spki"});
  if(key.asymmetricKeyType!=="ed25519")return {ok:false,reason:"authority"};
  const registry={
   refresh:async()=>{},
   learn:async()=>{throw Error("Recovery checkpoint authority must already be pinned");},
   key:(origin:string,role:string)=>origin===expected.authority&&role==="admin"?key:undefined,
   groupOf:(origin:string)=>origin===expected.authority?expected.group:undefined,
   status:(origin:string)=>({status:origin===expected.authority?"ok" as const:"invalid" as const}),
   origins:()=>({[expected.authority]:{status:"ok" as const}}),
  };
  if(!await verifyFleetDocumentV1(registry,row.authority,"admin",RECOVERY_CHECKPOINT_LABEL_V1,recoveryCheckpointTextV1(row),signature))return {ok:false,reason:"authority"};
 }catch{return {ok:false,reason:"authority"};}
 if(!current())return {ok:false,reason:"time"};

 const replayKey=createHash("sha256").update(JSON.stringify([row.group,row.authority,row.origin,row.rosterEpoch,row.nonce])).digest("hex");
 try{if(!await claim(replayKey,row.expiresAtMs))return {ok:false,reason:"replay"};}catch{return {ok:false,reason:"replay"};}
 if(!current())return {ok:false,reason:"time"};
 for(const head of Object.values(row.heads))Object.freeze(head);
 Object.freeze(row.heads);
 Object.freeze(row.snapshot);
 for(const companion of row.companions??[])Object.freeze(companion);
 if(row.companions!==undefined)Object.freeze(row.companions);
 if(row.catchup!==undefined){
  for(const window of Object.values(row.catchup.origins)){
   for(const segment of window.earlier)Object.freeze(segment);
   Object.freeze(window.earlier);
   Object.freeze(window.start);
   Object.freeze(window);
  }
  Object.freeze(row.catchup.origins);
  Object.freeze(row.catchup);
 }
 const checkpoint=Object.freeze(row);
 admittedCheckpoints.set(checkpoint,current);
 checkpointIssuers.set(checkpoint,Object.freeze({group:row.group,authority:row.authority,authorityKey:expected.authorityKey,digest:createHash("sha256").update(recoveryCheckpointTextV1(checkpoint),"utf8").digest("hex")}));
 return {ok:true,checkpoint};
}

/** 🪪 Reads a live opaque checkpoint's pinned verifier identity and canonical text digest. */
export function readVerifiedRecoveryCheckpointV1(value:unknown):Readonly<{group:string;authority:string;authorityKey:string;digest:string}>|undefined{
 if(value===null||typeof value!=="object")return undefined;
 const checkpoint=value as RecoveryCheckpointV1,issuer=checkpointIssuers.get(checkpoint),current=admittedCheckpoints.get(checkpoint);
 try{if(issuer!==undefined&&current?.()===true)return issuer;}catch{}
 checkpointIssuers.delete(checkpoint);admittedCheckpoints.delete(checkpoint);return undefined;
}

/** 🧊 Checks bounded snapshot bytes against a checkpoint authenticated in this process. */
export async function verifyRecoverySnapshotV1(checkpoint:RecoveryCheckpointV1,path:string,maximumBytes:number,signal:AbortSignal):Promise<boolean>{
 const current=admittedCheckpoints.get(checkpoint);
 const fresh=()=>!signal.aborted&&current?.()===true;
 if(!fresh()||!Number.isSafeInteger(maximumBytes)||maximumBytes<checkpoint.snapshot.bytes)return false;
 const bytes=checkpoint.snapshot.bytes;
 try{
  const named=await lstat(path,{bigint:true});
  if(!named.isFile()||named.size!==BigInt(bytes))return false;
  const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
  try{
   const opened=await file.stat({bigint:true});
   const same=(right:typeof opened)=>right.isFile()&&right.dev===opened.dev&&right.ino===opened.ino&&right.size===opened.size&&right.mtimeNs===opened.mtimeNs&&right.ctimeNs===opened.ctimeNs;
   if(!same(named)||!fresh())return false;
   const digest=createHash("sha256"),buffer=Buffer.alloc(256*1024);
   let offset=0;
   while(offset<bytes){
    if(!fresh())return false;
    const {bytesRead}=await file.read(buffer,0,Math.min(buffer.length,bytes-offset),offset);
    if(bytesRead===0)return false;
    digest.update(buffer.subarray(0,bytesRead));
    offset+=bytesRead;
   }
   return digest.digest("hex")===checkpoint.snapshot.sha256&&same(await file.stat({bigint:true}))&&same(await lstat(path,{bigint:true}))&&fresh();
  }finally{await file.close();}
 }catch{return false;}
}


const execute=promisify(execFile);
const snapshotScanner=fileURLToPath(new URL("./recovery-snapshot-scan.py",import.meta.url));
const journalScanner=fileURLToPath(new URL("./recovery-journal-scan.py",import.meta.url));
const {localOnlyPathV1,litterPathV1,refusePathV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚧️boundary/🟦️.ts"));
const journalContract="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json";

type SnapshotEvidenceV1={bytes:unknown;sha256:unknown;metadata:{version:unknown;hlc:unknown;cursors:unknown};rows?:unknown};
type ManifestRowV1=Readonly<{operation:"delete";hlc:string}|{operation:"put";hlc:string;sha256:string;bytes:number;executable:boolean}|{operation:"link";hlc:string;target:string}>;
type ReceiveRowsV1=Readonly<Record<string,ManifestRowV1|null>>;

/** 🧾 Provides bounded scanner input through the managed child. */
function scannerInput(process:ReturnType<typeof execute>,value:string):void{
 const stdin=process.child.stdin;
 if(stdin===null)throw Error("Scanner stdin unavailable");
 stdin.on("error",()=>{});
 stdin.end(value);
}

/** 🧭 Authenticates snapshot byte evidence and its complete cursor map. */
async function readRecoverySnapshot(checkpoint:RecoveryCheckpointV1,path:string,maximumBytes:number,signal:AbortSignal,paths?:readonly string[]):Promise<SnapshotEvidenceV1|undefined>{
 const fresh=admittedCheckpoints.get(checkpoint);
 const {bytes,sha256}=checkpoint.snapshot;
 if(signal.aborted||fresh?.()!==true||!Number.isSafeInteger(maximumBytes)||maximumBytes<bytes)return undefined;
 try{
  const process=execute("repo",["tools","exec","--light","python","--",snapshotScanner,path,String(bytes),...(paths===undefined?[]:["--paths"])],
   {encoding:"utf8",signal,timeout:60000,maxBuffer:paths===undefined?65536:8*1024*1024,windowsHide:true});
  if(paths!==undefined)scannerInput(process,JSON.stringify(paths));
  const {stdout}=await process;
  if(signal.aborted||!fresh())return undefined;
  const read=JSON.parse(stdout) as SnapshotEvidenceV1;
  if(read.bytes!==bytes||read.sha256!==sha256||read.metadata.version!==1||typeof read.metadata.hlc!=="string"||!hlc.test(read.metadata.hlc))return undefined;
  const value=read.metadata.cursors;
  if(value===null||typeof value!=="object"||Array.isArray(value))return undefined;
  const cursors=value as Record<string,SnapshotCursorV1>,names=Object.keys(cursors);
  const agrees=names.length===Object.keys(checkpoint.heads).length&&names.every(origin=>{
   const head=checkpoint.heads[origin],cursor=cursors[origin];
   if(!Object.hasOwn(checkpoint.heads,origin)||cursor===null||typeof cursor!=="object"||Object.keys(cursor).length!==2)return false;
   return head?.kind==="empty"
    ?cursor.segment===0&&cursor.bytes===0
    :head?.kind==="head"&&cursor.segment===head.segment&&cursor.bytes===head.bytes;
  });
  return agrees?read:undefined;
 }catch{return undefined;}
}

/** 📖 Checks the exact snapshot cursor map against an authenticated checkpoint. */
export async function verifyRecoverySnapshotCursorsV1(checkpoint:RecoveryCheckpointV1,path:string,maximumBytes:number,signal:AbortSignal):Promise<boolean>{
 return await readRecoverySnapshot(checkpoint,path,maximumBytes,signal)!==undefined;
}

/** 📚 Checks the journal evidence returned by the managed, descriptor-based reader. */
async function readRecoveryJournal(checkpoint:RecoveryCheckpointV1,store:string,signal:AbortSignal):Promise<boolean>{
 const fresh=admittedCheckpoints.get(checkpoint);
 if(fresh?.()!==true||signal.aborted)return false;
 try{
  const process=execute("repo",["tools","exec","--light","python","--",journalScanner,store],
   {encoding:"utf8",signal,timeout:30000,maxBuffer:16384,windowsHide:true});
  scannerInput(process,JSON.stringify(checkpoint));
  const {stdout}=await process;
  const evidence=JSON.parse(stdout) as {version:unknown;origins:unknown;companions:unknown;catchup:unknown;verified:unknown};
  return evidence.version===1&&evidence.verified===true&&evidence.origins===Object.keys(checkpoint.heads).length&&
   evidence.companions===(checkpoint.companions?.length??0)&&evidence.catchup===(checkpoint.catchup!==undefined)&&fresh()&&!signal.aborted;
 }catch{return false;}
}


/** 🧵 Checks the snapshot and journal extents named by an authenticated receipt. */
export async function verifyRecoveryCutEvidenceV1(checkpoint:RecoveryCheckpointV1,snapshotFile:string,store:string,maximumSnapshotBytes:number,signal:AbortSignal):Promise<boolean>{
 return await verifyRecoverySnapshotCursorsV1(checkpoint,snapshotFile,maximumSnapshotBytes,signal)&&await readRecoveryJournal(checkpoint,store,signal);
}

/** 🧭 Checks complete signed catch-up byte coverage rooted at the pinned held positions. */
export async function verifyRecoveryCatchupEvidenceV1(checkpoint:RecoveryCheckpointV1,snapshotFile:string,store:string,maximumSnapshotBytes:number,signal:AbortSignal):Promise<boolean>{
 return checkpoint.catchup!==undefined&&await verifyRecoveryCutEvidenceV1(checkpoint,snapshotFile,store,maximumSnapshotBytes,signal);
}


/** 🧱 Checks canonical path syntax before any scope or protection comparison. */
function canonicalRecoveryPath(path:string):boolean{
 return typeof path==="string"&&path.length>0&&Buffer.byteLength(path)<=1024&&path===path.normalize("NFC")&&
  !/[\u0000-\u001f\u007f\\]/u.test(path)&&path.split("/").every(part=>part!==""&&part!=="."&&part!=="..");
}

/** 🛑 Accepts portable worktree paths outside Git and private engine state. */
function recoverySourcePath(path:string):boolean{
 if(!canonicalRecoveryPath(path))return false;
 const parts=path.normalize("NFKC").toLowerCase().split("/");
 return parts.length===path.split("/").length&&parts[0]!==".cache"&&!parts.some(part=>part===".git"||part===""||part==="."||part===".."||
  /[<>:"\\|?*\u0000-\u001f\u007f]|[. ]$/u.test(part)||/^(?:con|prn|aux|nul|com[0-9]|lpt[0-9])(?:\.|$)/u.test(part))&&
  !localOnlyPathV1(path)&&!litterPathV1(path)&&refusePathV1(path)===undefined;
}

/** 🔎 Returns bounded typed snapshot rows from a checked catch-up cut for a safe worktree scope. */
export async function verifyRecoveryReceiveScopeV1(checkpoint:RecoveryCheckpointV1,snapshotFile:string,store:string,maximumSnapshotBytes:number,paths:readonly string[],signal:AbortSignal):Promise<ReceiveRowsV1|undefined>{
 const scope=[...paths],fresh=admittedCheckpoints.get(checkpoint);
 if(checkpoint.catchup===undefined||fresh?.()!==true||signal.aborted||scope.length===0||scope.length>1024||
    new Set(scope).size!==scope.length||!scope.every(recoverySourcePath)||Buffer.byteLength(JSON.stringify(scope))>1024*1024)return undefined;
 const read=await readRecoverySnapshot(checkpoint,snapshotFile,maximumSnapshotBytes,signal,scope);
 const value=read?.rows;
 if(value===null||typeof value!=="object"||Array.isArray(value)||Object.keys(value).length!==scope.length)return undefined;
 try{
  const contract=JSON.parse(await readFile(resolve(journalContract),"utf8"));
  const rows=value as Record<string,ManifestRowV1|null>;
  if(!scope.every(path=>Object.hasOwn(rows,path)&&(rows[path]===null||!validateJsonSchemaSubset(contract.definitions.ManifestEntry,rows[path],contract).length)))return undefined;
  if(!await readRecoveryJournal(checkpoint,store,signal)||!fresh()||signal.aborted)return undefined;
  for(const row of Object.values(rows))if(row!==null)Object.freeze(row);
  return Object.freeze(rows);
 }catch{return undefined;}
}

/** 🧷 Checks scoped evidence against every name in the separately pinned conflict inventory. */
export async function verifyRecoveryStageScopeV1(checkpoint:RecoveryCheckpointV1,snapshotFile:string,store:string,maximumSnapshotBytes:number,paths:readonly string[],protectedPaths:readonly string[],protectedInventorySha256:string,signal:AbortSignal):Promise<ReceiveRowsV1|undefined>{
 if(signal.aborted||paths.length===0||paths.length>1024||protectedPaths.length===0||protectedPaths.length>65536)return undefined;
 const scope=[...paths],inventory=[...protectedPaths];
 if(!scope.every(recoverySourcePath)||!inventory.every(canonicalRecoveryPath))return undefined;
 const serialized=JSON.stringify(inventory);
 if(Buffer.byteLength(serialized)>8*1024*1024||createHash("sha256").update(serialized).digest("hex")!==protectedInventorySha256)return undefined;
 const fold=(path:string)=>path.normalize("NFKC").toUpperCase();
 const names=new Set(inventory.map(fold)),parents=new Set<string>();
 if(new Set(inventory).size!==inventory.length||new Set(scope.map(fold)).size!==scope.length)return undefined;
 for(const name of names){
  for(let slash=name.indexOf("/");slash>=0;slash=name.indexOf("/",slash+1))parents.add(name.slice(0,slash));
 }
 for(const path of scope){
  const name=fold(path);
  if(names.has(name)||parents.has(name))return undefined;
  for(let slash=name.indexOf("/");slash>=0;slash=name.indexOf("/",slash+1))if(names.has(name.slice(0,slash)))return undefined;
 }
 return verifyRecoveryReceiveScopeV1(checkpoint,snapshotFile,store,maximumSnapshotBytes,scope,signal);
}
