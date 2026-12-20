import {constants} from "node:fs";
import {lstat,mkdir,open,opendir,realpath,rm} from "node:fs/promises";
import {dirname,join} from "node:path";
import {randomBytes} from "node:crypto";
import {publishFileDurablySyncV1,syncDirectorySyncV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {acquireResourceLease} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

export const RETAINED_RUST_NONCE_POLICY_V1=Object.freeze(schema.definitions.RetainedWorkerReplayPolicy.const);

const marker=/^[0-9a-f]{32}\.json(?![\s\S])/u,staged=/^\.claim-[a-f0-9]{16}(?![\s\S])/u,expires=/^[1-9][0-9]{0,15}(?![\s\S])/u;

async function readNonceDeadlineV1(path:string):Promise<number>{
 const before=await lstat(path,{bigint:true});
 if(!before.isFile()||before.size<1n||before.size>16n)throw Error("Closed retained Rust worker nonce required");
 const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
 try{
  const actual=await file.stat({bigint:true}),buffer=Buffer.alloc(17);
  if(!actual.isFile()||actual.ino!==before.ino||actual.dev!==before.dev||actual.size!==before.size)throw Error("Closed retained Rust worker nonce required");
  const {bytesRead}=await file.read(buffer,0,buffer.length,0),raw=buffer.subarray(0,bytesRead).toString("utf8"),deadline=Number(raw);
  if(BigInt(bytesRead)!==before.size||!expires.test(raw)||!Number.isSafeInteger(deadline))throw Error("Closed retained Rust worker nonce required");
  return deadline;
 }finally{await file.close();}
}

/** 🔒️ Consumes one authenticated job nonce across dedicated worker process lifetimes. */
export async function consumeRetainedRustWorkerNonceV1(workspace:string,nonce:string,expiresAtMs:number,signal:AbortSignal):Promise<void>{
 signal.throwIfAborted();
 if(!/^[a-f0-9]{32}(?![\s\S])/u.test(nonce)||!Number.isSafeInteger(expiresAtMs)||expiresAtMs<=Date.now())throw Error("Fresh retained Rust worker nonce required");
 const root=machinePathV1(workspace,".cache","f","retained-rust-nonces"),directory=join(root,"leases");
 await mkdir(root,{recursive:true,mode:0o700});
 const facts=await lstat(root);
 if(!facts.isDirectory()||await realpath(root)!==root||(process.platform!=="win32"&&(facts.mode&0o077)!==0))throw Error("Private retained Rust worker nonce store required");
 await mkdir(directory,{recursive:true,mode:0o700});
 const control=(await lstat(directory));
 if(!control.isDirectory()||await realpath(directory)!==directory||(process.platform!=="win32"&&(control.mode&0o077)!==0))throw Error("Private retained Rust worker nonce control directory required");
 syncDirectorySyncV1(dirname(root));
 const lease=await acquireResourceLease({directory,resource:"retained-rust-worker-nonces",mode:"exclusive",signal,timeoutMs:3000});
 try{
  const path=join(root,nonce+".json"),now=Date.now();
  const {maximumNonces,maximumAbandonedStages}=RETAINED_RUST_NONCE_POLICY_V1;
  let active=0,seen=0,staging=0;
  for await(const entry of await opendir(root)){
   signal.throwIfAborted();
   if(entry.name==="leases"&&entry.isDirectory())continue;
   const candidate=join(root,entry.name);
   if(staged.test(entry.name)&&entry.isFile()){
    if(++staging>maximumAbandonedStages)throw Error("Retained Rust worker nonce staging limit exceeded");
    await rm(candidate);continue;
   }
   if(!marker.test(entry.name)||++seen>maximumNonces)throw Error("Closed bounded retained Rust worker nonce roster required");
   const deadline=await readNonceDeadlineV1(candidate);
   if(deadline>now){
    if(candidate===path)throw Error("Fresh retained Rust worker nonce required");
    active++;
   }else await rm(candidate);
  }
  signal.throwIfAborted();
  if(active>=maximumNonces||expiresAtMs<=Date.now())throw Error("Fresh retained Rust worker nonce required");
  const temporary=join(root,".claim-"+randomBytes(8).toString("hex"));
  publishFileDurablySyncV1(temporary,path,new TextEncoder().encode(String(expiresAtMs)));
 }finally{lease.release();}
}
