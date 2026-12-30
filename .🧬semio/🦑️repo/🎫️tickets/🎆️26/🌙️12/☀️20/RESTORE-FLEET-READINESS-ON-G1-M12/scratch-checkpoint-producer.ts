import {execFile} from "node:child_process";
import {createHash,randomBytes} from "node:crypto";
import {constants} from "node:fs";
import {lstat,mkdtemp,open} from "node:fs/promises";
import {join,resolve} from "node:path";
import {recoveryCheckpointTextV1,type RecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import schema from "./recovery-checkpoint.schema.json" with {type:"json"};

const {validateJsonSchemaSubset}=await import(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));

type Start={segment:number;bytes:number};
type Fixture={root:string;ownerGeneration:string;nonce:string};
type Specification={roster:readonly string[];dispositions:Readonly<Record<string,"head"|"empty">>;starts:Readonly<Record<string,Start>>;baseSha256:string};
const fixtures=new WeakSet<object>();
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const ident=(s:any)=>[s.dev,s.ino,s.mode,s.size,s.mtimeMs,s.ctimeMs].join(":");

/** 🧪 Create only a synthetic owner context beneath ticket scratch. */
export async function createScratchCheckpointContext():Promise<Fixture>{
 const root=await mkdtemp(join(import.meta.dir,"🗑️generated","issuer-"));
 const fixture=Object.freeze({root,ownerGeneration:"scratch-"+randomBytes(8).toString("hex"),nonce:randomBytes(16).toString("hex")});
 fixtures.add(fixture); return fixture;
}

/** 📎 Capture and freeze bounded scratch bytes after named and descriptor checks. */
async function frozen(root:string,parts:string[],maximum:number):Promise<Blob>{
 const parents=[root]; for(const part of parts.slice(0,-1))parents.push(join(parents.at(-1)!,part));
 const before=await Promise.all(parents.map(p=>lstat(p)));
 if(before.some(s=>!s.isDirectory()||s.isSymbolicLink()))throw Error("parent");
 const path=join(root,...parts),named=await lstat(path);
 if(!named.isFile()||named.size>maximum)throw Error("file");
 const fd=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW);
 try{
  if(ident(named)!==ident(await fd.stat()))throw Error("open changed");
  const bytes=await fd.readFile();
  if(bytes.length!==named.size||ident(named)!==ident(await fd.stat())||ident(named)!==ident(await lstat(path)))throw Error("file changed");
  const after=await Promise.all(parents.map(p=>lstat(p)));
  if(after.some((s,i)=>ident(s)!==ident(before[i])))throw Error("parent changed");
  return new Blob([bytes]);
 }finally{await fd.close();}
}

async function scanner(script:string,args:string[],input:string|undefined,signal:AbortSignal):Promise<any>{
 return await new Promise((resolve,reject)=>{
  const child=execFile("repo",["tools","exec","--light","python","--",join(import.meta.dir,script),...args],{timeout:25000,maxBuffer:1024*1024,signal},(error,stdout)=>{
   if(error)return reject(error);
   try{resolve(JSON.parse(stdout));}catch(e){reject(e);}
  });
  child.stdin?.on("error",()=>{}); child.stdin?.end(input);
 });
}

/** 🧾 Derive a signable document only from a branded synthetic fixture and verified bytes. */
export async function prepareScratchCheckpoint(fixture:Fixture,spec:Specification,signal:AbortSignal):Promise<{document:RecoveryCheckpointV1;text:string;snapshot:Blob;captured:readonly {origin:string;name:string;blob:Blob}[]}|undefined>{
 try{
  if(!fixtures.has(fixture)||Buffer.byteLength(JSON.stringify(spec))>65536)return undefined;
  spec=structuredClone(spec);
  if(!fixtures.has(fixture)||signal.aborted||spec.roster.length<1||spec.roster.length>32||new Set(spec.roster).size!==spec.roster.length||!spec.roster.includes("scratch-local")||spec.roster.some(x=>!/^scratch-[a-z0-9-]{1,30}$/.test(x))||Object.keys(spec.dispositions).sort().join()!==[...spec.roster].sort().join()||Object.keys(spec.starts).sort().join()!==[...spec.roster].sort().join()||!/^[a-f0-9]{64}$/.test(spec.baseSha256))return undefined;
  const snapshot=await frozen(fixture.root,["snapshot.json"],16*1024*1024),snapshotBytes=new Uint8Array(await snapshot.arrayBuffer());
  const metadata=await scanner("recovery-snapshot-scan.py",[join(fixture.root,"snapshot.json"),String(snapshotBytes.length)],undefined,signal);
  if(metadata.sha256!==sha(snapshotBytes)||metadata.bytes!==snapshotBytes.length)return undefined;
  const heads:Record<string,any>={},origins:Record<string,any>={},captured:{origin:string;name:string;blob:Blob}[]=[]; let total=0,count=0;
  for(const origin of spec.roster){
   const start=spec.starts[origin]!,disposition=spec.dispositions[origin];
   if(!start||Object.keys(start).sort().join()!=="bytes,segment"||!Number.isSafeInteger(start.segment)||!Number.isSafeInteger(start.bytes)||start.segment<0||start.bytes<0)return undefined;
   if(disposition==="empty"){
    if(start.segment!==0||start.bytes!==0)return undefined;
    heads[origin]={kind:"empty"}; origins[origin]={start,earlier:[]}; continue;
   }
   if(disposition!=="head")return undefined;
   const dir=["store","v1","origins",origin],headBlob=await frozen(fixture.root,[...dir,"head.json"],4096),headBytes=new Uint8Array(await headBlob.arrayBuffer()),head=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(headBytes));
   captured.push(Object.freeze({origin,name:"head.json",blob:headBlob}));
   if(!Number.isSafeInteger(head.segment)||head.segment<start.segment||head.segment-start.segment>128)return undefined;
   const earlier=[];
   for(let segment=start.segment;segment<=head.segment;segment++){
    const blob=await frozen(fixture.root,[...dir,"segments",String(segment).padStart(12,"0")+".jsonl"],8*1024*1024),bytes=new Uint8Array(await blob.arrayBuffer());
    captured.push(Object.freeze({origin,name:String(segment).padStart(12,"0")+".jsonl",blob}));
    total+=bytes.length; if(total>64*1024*1024||++count>160)return undefined;
    if(segment===head.segment)heads[origin]={kind:"head",sha256:sha(headBytes),segmentSha256:sha(bytes),segment:head.segment,bytes:head.bytes,events:head.events,hlc:head.hlc};
    else earlier.push({segment,bytes:bytes.length,sha256:sha(bytes)});
   }
   origins[origin]={start,earlier};
  }
  const now=Date.now(),document:RecoveryCheckpointV1={version:1,group:"scratch-group",authority:"scratch-group-server",origin:"scratch-local",ownerGeneration:fixture.ownerGeneration,rosterEpoch:"scratch-epoch",policyDigest:"c".repeat(64),nonce:fixture.nonce,issuedAtMs:now,expiresAtMs:now+30000,snapshot:{sha256:sha(snapshotBytes),bytes:snapshotBytes.length},heads,catchup:{baseSha256:spec.baseSha256,origins}};
  if(validateJsonSchemaSubset(schema,document,schema).length)return undefined;
  const evidence=await scanner("recovery-journal-scan.py",[join(fixture.root,"store")],JSON.stringify(document),signal);
  if(evidence?.verified!==true||evidence.catchup!==true||evidence.origins!==spec.roster.length||signal.aborted)return undefined;
  const finalSnapshot=await frozen(fixture.root,["snapshot.json"],16*1024*1024);
  if(sha(new Uint8Array(await finalSnapshot.arrayBuffer()))!==document.snapshot.sha256)return undefined;
  const cursors=metadata.metadata.cursors;
  if(Object.keys(cursors).sort().join()!==[...spec.roster].sort().join()||spec.roster.some(origin=>{const h=heads[origin],c=cursors[origin];return !c||c.segment!==(h.kind==="empty"?0:h.segment)||c.bytes!==(h.kind==="empty"?0:h.bytes);}))return undefined;
  const freeze=(value:any):any=>{if(value&&typeof value==="object"&&!Object.isFrozen(value)){for(const item of Object.values(value))freeze(item);Object.freeze(value);}return value;};
  return {document:freeze(document),text:recoveryCheckpointTextV1(document),snapshot,captured:Object.freeze(captured)};
 }catch{return undefined;}
}
