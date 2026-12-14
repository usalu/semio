import type{BigIntStats}from"node:fs";
import{link,lstat,realpath,unlink}from"node:fs/promises";
import{dirname,isAbsolute,join,relative,sep}from"node:path";
import{observePhysicalFileV1}from"../../../../../../📁️filesystem/🧾️observation/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{checkResourceLeaseControl,requireMaterializedPathV1,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1}from"../../../../../🔒️leases/🟦️.ts";
import{syncNativeCleanupDirectoryV1}from"../../🧹️cleanup/♻️retirement/💾️durability/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};

type Claim=Readonly<{version:number;sha256:string;byteLength:number;dev:string;ino:string;mtimeNs:string}>;
type Request=Readonly<{root:string;stage:string;directory:string;leaseDirectory:string;claim:Claim;writer:ResourceLeaseWriterProofV1;control:ResourceLeaseControl}>;
const chunkBytes=1048576;

async function entry(path:string,check:()=>void):Promise<BigIntStats|undefined>{
 check();
 try{const row=await lstat(path,{bigint:true});check();return row;}
 catch(error){check();if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
}

function matches(row:BigIntStats,claim:Claim,links:bigint):boolean{
 return row.isFile()&&!row.isSymbolicLink()&&row.nlink===links&&String(row.dev)===claim.dev&&String(row.ino)===claim.ino&&row.size===BigInt(claim.byteLength)&&String(row.mtimeNs)===claim.mtimeNs;
}

/** 🪝️ Installs the verified Native inode with no replacement and recovers the exact two-link transition. */
export async function installVerifiedNativeBackingV1(input:Request,requirePublication:()=>void):Promise<void>{
 const {writer,control}=input,claim=Object.freeze({...input.claim}),root=requireMaterializedPathV1(input.root),stage=requireMaterializedPathV1(input.stage),directory=requireMaterializedPathV1(input.directory),leaseDirectory=requireMaterializedPathV1(input.leaseDirectory);
 const destination=requireMaterializedPathV1(join(directory,"fixed.dmg")),suffix=relative(root,directory);
 if(validateJsonSchemaSubset(schema,claim,schema).length||dirname(stage)!==root||stage===destination||!suffix||suffix===".."||suffix.startsWith(".."+sep)||isAbsolute(suffix)||typeof requirePublication!=="function")throw Error("Closed Native backing import request required");
 const resource="native-fixed-image:"+directory,binding={directory:leaseDirectory,resource,path:resourceLeasePathV1(leaseDirectory,resource)};
 const check=()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(writer,binding,control);requirePublication();};
 const [rootOwner,directoryOwner]=await Promise.all([entry(root,check),entry(directory,check)]);
 if(!rootOwner?.isDirectory()||rootOwner.isSymbolicLink()||!directoryOwner?.isDirectory()||directoryOwner.isSymbolicLink()||String(rootOwner.dev)!==claim.dev||directoryOwner.dev!==rootOwner.dev||await realpath(root)!==root||await realpath(directory)!==directory)throw Error("Exact same-volume Native import directories required");
 const observe=async()=>{
  const [a,b,source,target]=await Promise.all([entry(root,check),entry(directory,check),entry(stage,check),entry(destination,check)]);
  check();
  if(!a?.isDirectory()||a.isSymbolicLink()||a.ino!==rootOwner.ino||a.dev!==rootOwner.dev||!b?.isDirectory()||b.isSymbolicLink()||b.ino!==directoryOwner.ino||b.dev!==directoryOwner.dev||await realpath(directory)!==directory)throw Error("Native import directories changed");
  const links=source&&target?2n:1n;
  if(!source&&!target||source&&!matches(source,claim,links)||target&&!matches(target,claim,links))throw Error("Foreign or missing Native import backing retained");
  return {source:!!source,target:!!target};
 };
 const verifyContent=async(path:string)=>{
  const observed=await observePhysicalFileV1(path,{maxBytes:claim.byteLength,maxWork:2*Math.ceil(claim.byteLength/chunkBytes)+8,chunkBytes,cancelled:()=>control.signal.aborted,remainingMs:()=>control.remainingMilliseconds()??Number.MAX_SAFE_INTEGER,onProgress:check});
  if(observed.sha256!==claim.sha256||observed.byteLength!==claim.byteLength)throw Error("Verified Native import content changed");
 };
 let state=await observe();
 if(!state.target){
  await verifyContent(stage);
  state=await observe();
  if(!state.source||state.target)throw Error("Native import changed before linking");
  check();await link(stage,destination);check();
  state=await observe();
 }
 if(!state.target)throw Error("Native import target missing");
 await syncNativeCleanupDirectoryV1(root,directory,check);
 await verifyContent(destination);
 state=await observe();
 if(!state.target)throw Error("Native import target changed before settlement");
 if(state.source){
  check();await unlink(stage);check();
 }
 await syncNativeCleanupDirectoryV1(root,root,check);
 const installed=await observe();
 if(installed.source||!installed.target)throw Error("Native import did not settle");
 check();
}
