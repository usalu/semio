import{createHash}from"node:crypto";
import{constants,type Stats}from"node:fs";
import{lstat,open,readdir}from"node:fs/promises";
import{join}from"node:path";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../🔒️leases/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{withNativePlatformExistingImageReadV1,requireNativePlatformExistingImageReadV1,type NativeExistingImageReadV1,type NativeExistingJournalProofV1}from"../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import type{NativeStoragePolicyV1}from"../../📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import type{NativeStorageExistingSnapshotV1}from"../../📦️artifacts/🏗️native-build/💾️storage/👁️existing/🟦️.ts";
import{persistentStateLayoutV1,persistentStatePolicyV1}from"../📋️layout/🟦️.ts";
import{persistentStateChargeOwnerV1}from"../📥️recovery/🟦️.ts";
import{readPersistentStateRecordV1}from"../🧾️records/🟦️.ts";
import stateSchema from"../🧬️schema/🔣️.json"with{type:"json"};
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const protocol=schema.definitions.Protocol.const,policy=persistentStatePolicyV1(),chargeOwner=persistentStateChargeOwnerV1();
const hash=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex"),policyDigest=hash(JSON.stringify(policy));
type Request=Readonly<{read:NativeExistingImageReadV1;parentPolicy:NativeStoragePolicyV1;invocation:ScriptInvocation;control:ResourceLeaseControl}>;
type Binding=Readonly<{allocation:string;owner:string;bytes:number;directory:string;policy:string;receipt:string;ino:number;size:number}>;
type Facts=Readonly<{binding:Binding;ino:number;size:number;receipt:string}>;
/** 📦️ Content evidence of the retained State backing bytes. */
export type NativePersistentStateExistingBackingContentV1=Readonly<{sha256:string;byteLength:number}>;
/** 📂️ Content evidence of the State data tree. */
export type NativePersistentStateExistingContentsV1=Readonly<{sha256:string;files:number;directories:number;bytes:string}>;
declare const boundBrand:unique symbol;
/** 🔐️ A live strict proof that the original State backing is bound under its mounted parent and child journals. */
export interface NativePersistentStateExistingBoundBackingV1{readonly[boundBrand]:true}
/** 📂️ Strict mounted State data exposed only inside its read. */
export interface NativePersistentStateExistingDataV1{readonly directory:string;recheck(control:ResourceLeaseControl):Promise<void>;captureContents(control:ResourceLeaseControl):Promise<NativePersistentStateExistingContentsV1>}
type Scope={read:NativeExistingImageReadV1;invocation:ScriptInvocation;live:boolean;recheck:(control:ResourceLeaseControl)=>Promise<void>};
const scopes=new WeakMap<NativePersistentStateExistingBoundBackingV1,Scope>();
const same=(left:Stats,right:Stats)=>left.dev===right.dev&&left.ino===right.ino&&left.nlink===right.nlink&&left.size===right.size&&left.mtimeMs===right.mtimeMs&&left.ctimeMs===right.ctimeMs&&left.mode===right.mode;
const requireRequest=(request:Request):Readonly<{read:NativeExistingImageReadV1;parentPolicy:NativeStoragePolicyV1;invocation:ScriptInvocation;control:ResourceLeaseControl}>=>{
 const{read,invocation,control}=request,parentPolicy=Object.freeze({...request.parentPolicy});
 requireIssuedResourceControlInvocationV1(control,invocation);requireNativePlatformExistingImageReadV1(read,control);
 if(parentPolicy.root!==read.root||parentPolicy.capacityBytes!==read.maximumPhysicalBytes||parentPolicy.maximumArtifactBytes<policy.chargeBytes)throw Error("Exact existing persistent parent envelope required");
 return Object.freeze({read,parentPolicy,invocation,control});
};
async function observeBinding(journal:NativeStorageExistingSnapshotV1,root:string,control:ResourceLeaseControl):Promise<Facts>{
 const layout=persistentStateLayoutV1(root),rows=journal.state.allocations.filter(row=>row.owner===policy.owner||row.owner.startsWith(policy.owner+":"));
 if(rows.length!==1)throw Error("Exactly one committed persistent state charge required");
 const row=rows[0]!;
 if(row.kind!=="persistent-state"||row.owner!==chargeOwner||row.bytes!==policy.chargeBytes||row.phase!=="committed")throw Error("Exact committed persistent state parent charge required");
 const bytes=await readPersistentStateRecordV1(layout.binding,control);if(!bytes)throw Error("Existing persistent state binding required");
 const binding:unknown=JSON.parse(new TextDecoder().decode(bytes));
 if(validateJsonSchemaSubset(stateSchema.definitions.Binding,binding,stateSchema).length)throw Error("Closed persistent state Binding required");
 const bound=binding as Binding;
 if(bound.allocation!==row.id||bound.owner!==chargeOwner||bound.bytes!==policy.chargeBytes||bound.directory!==layout.directory||bound.policy!==policyDigest)throw Error("Persistent state binding differs from its parent charge");
 const receipt=await readPersistentStateRecordV1(join(layout.directory,"image.json"),control);
 if(!receipt||hash(receipt)!==bound.receipt)throw Error("Persistent state receipt differs from its binding");
 const file=await lstat(join(layout.directory,"fixed.dmg"));
 if(!file.isFile()||file.isSymbolicLink()||file.nlink!==1||file.ino!==bound.ino||file.size!==bound.size||file.size>policy.maximumBackingBytes)throw Error("Persistent state backing differs from its binding");
 checkResourceLeaseControl(control);
 return Object.freeze({binding:bound,ino:file.ino,size:file.size,receipt:bound.receipt});
}
const mountedState=async(root:string,backing:string):Promise<boolean>=>{const layout=persistentStateLayoutV1(root),mount=await lstat(layout.root),file=await lstat(backing);if(!mount.isDirectory()||mount.isSymbolicLink())throw Error("Persistent state mount directory required");return mount.dev!==file.dev;};
const bindParent=<T>(request:Request,body:(facts:Facts,journal:NativeStorageExistingSnapshotV1,proof:NativeExistingJournalProofV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>=>{
 const{read,parentPolicy,control}=requireRequest(request);
 return read.withJournal(parentPolicy,control,async(proof,journal,actual)=>body(await observeBinding(journal,read.root,actual),journal,proof,actual));
};

/** 🪪️ Captures complete bytes of the detached original State backing under the shared parent read. */
export function captureNativePersistentStateExistingBackingContentV1(request:Request):Promise<NativePersistentStateExistingBackingContentV1>{return streamNativePersistentStateExistingBackingV1(request);}
/** 🪣️ Streams the detached original State backing in order to a sink and returns its content evidence. */
export function streamNativePersistentStateExistingBackingV1(request:Request,sink?:(chunk:Uint8Array,position:number)=>Promise<void>|void,progress?:(bytes:number,totalBytes:number)=>void):Promise<NativePersistentStateExistingBackingContentV1>{
 return bindParent(request,async(facts,_journal,proof,actual)=>{
  const{read}=request,layout=persistentStateLayoutV1(read.root),path=join(layout.directory,"fixed.dmg");
  if(await mountedState(read.root,path))throw Error("Detached persistent state backing required");
  const before=await lstat(path),handle=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW);
  try{
   const opened=await handle.stat();
   if(!opened.isFile()||opened.ino!==facts.ino||opened.size!==facts.size||opened.dev!==before.dev)throw Error("Persistent state backing changed while opening");
   const digest=createHash("sha256"),buffer=Buffer.alloc(protocol.chunkBytes);let position=0;
   while(position<facts.size){
    checkResourceLeaseControl(actual);
    const want=Math.min(buffer.length,facts.size-position),row=await handle.read(buffer,0,want,position);
    if(!row.bytesRead)throw Error("Persistent state backing shortened while reading");
    const chunk=buffer.subarray(0,row.bytesRead);digest.update(chunk);
    if(sink)await sink(chunk,position);
    position+=row.bytesRead;progress?.(position,facts.size);
   }
   if(!same(before,await lstat(path)))throw Error("Persistent state backing changed while reading");
   await read.recheckJournal(proof,actual);
   return Object.freeze({sha256:digest.digest("hex"),byteLength:position});
  }finally{await handle.close();}
 });
}

/** 🔐️ Holds the original State backing bound under its mounted parent and child journals for one body. */
export function withNativePersistentStateExistingMountedBoundBackingV1<T>(request:Request,body:(proof:NativePersistentStateExistingBoundBackingV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 return bindParent(request,async(facts,journal,parentProof,actual)=>{
  const{read,parentPolicy,invocation}=request,layout=persistentStateLayoutV1(read.root),backing=join(layout.directory,"fixed.dmg");
  if(!await mountedState(read.root,backing))throw Error("Mounted persistent state backing required");
  return withNativePlatformExistingImageReadV1({directory:layout.directory,leaseDirectory:parentPolicy.leaseDirectory,filesystemBytes:policy.filesystemBytes,maximumPhysicalBytes:policy.maximumBackingBytes,control:actual},async child=>{
   if(child.root!==layout.root)throw Error("Exact persistent state child root required");
   const inner:NativeStoragePolicyV1={version:1,root:child.root,leaseDirectory:parentPolicy.leaseDirectory,capacityBytes:policy.maximumBackingBytes,maximumWorkspaceBytes:policy.filesystemBytes,maximumArtifactBytes:policy.filesystemBytes};
   return child.withJournal(inner,actual,async(childProof,childJournal,childActual)=>{
    if(childJournal.state.allocations.length>1||childJournal.state.allocations.some(row=>row.owner!==policy.dataOwner||row.kind!=="persistent-state"||row.bytes!==policy.filesystemBytes||row.phase!=="committed"))throw Error("Exact committed persistent data charge required");
    const scope:Scope={read,invocation,live:true,recheck:async control=>{
     checkResourceLeaseControl(control);requireNativePlatformExistingImageReadV1(read,control);
     await read.recheckJournal(parentProof,control);await child.recheckJournal(childProof,control);
     const current=await observeBinding(journal,read.root,control);
     if(JSON.stringify(current)!==JSON.stringify(facts)||!await mountedState(read.root,backing))throw Error("Persistent state custody changed under its shared read");
     checkResourceLeaseControl(control);
    }},token=Object.freeze({})as NativePersistentStateExistingBoundBackingV1;
    scopes.set(token,scope);
    try{await scope.recheck(childActual);return await body(token,childActual);}finally{scope.live=false;}
   });
  });
 });
}

/** ✅️ Rechecks the whole retained custody of one live strict bound proof. */
export async function requireNativePersistentStateExistingBoundBackingV1(proof:NativePersistentStateExistingBoundBackingV1,read:NativeExistingImageReadV1,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<void>{
 const scope=scopes.get(proof);
 if(!scope?.live||scope.read!==read||scope.invocation!==invocation)throw Error("Actual live existing persistent state proof required");
 requireIssuedResourceControlInvocationV1(control,invocation);await scope.recheck(control);
}

type Entry=Readonly<{path:string;kind:"directory"|"file";mode:number;bytes?:string;sha256?:string}>;
async function hashFile(path:string,expected:Stats,control:ResourceLeaseControl):Promise<string>{
 const handle=await open(path,constants.O_RDONLY|constants.O_NOFOLLOW);
 try{
  const opened=await handle.stat();if(!opened.isFile()||opened.ino!==expected.ino||opened.dev!==expected.dev)throw Error("Persistent state file changed while opening");
  const digest=createHash("sha256"),buffer=Buffer.alloc(protocol.chunkBytes);let position=0;
  while(position<expected.size){checkResourceLeaseControl(control);const row=await handle.read(buffer,0,Math.min(buffer.length,expected.size-position),position);if(!row.bytesRead)throw Error("Persistent state file shortened while reading");digest.update(buffer.subarray(0,row.bytesRead));position+=row.bytesRead;}
  return digest.digest("hex");
 }finally{await handle.close();}
}
/** 🧮️ Digests a directory tree as sorted compact JSON lines of its directories and files; any other entry kind is refused. */
export async function captureNativePersistentStateTreeContentsV1(root:string,control:ResourceLeaseControl):Promise<NativePersistentStateExistingContentsV1>{
 const entries:Entry[]=[];let bytes=0n;
 const walk=async(path:string,relative:string,depth:number)=>{
  checkResourceLeaseControl(control);
  if(depth>protocol.maximumDepth||entries.length>=protocol.maximumEntries)throw Error("Bounded persistent state tree required");
  const facts=await lstat(path);
  if(facts.isSymbolicLink())throw Error("Persistent state tree refuses symbolic links");
  if(facts.isDirectory()){
   entries.push({path:relative,kind:"directory",mode:facts.mode&0o7777});
   for(const name of await readdir(path))await walk(join(path,name),relative?relative+"/"+name:name,depth+1);
   if(!same(facts,await lstat(path)))throw Error("Persistent state directory changed while reading");
  }else if(facts.isFile()){
   const sha256=await hashFile(path,facts,control);
   if(!same(facts,await lstat(path)))throw Error("Persistent state file changed while reading");
   bytes+=BigInt(facts.size);entries.push({path:relative,kind:"file",mode:facts.mode&0o7777,bytes:String(facts.size),sha256});
  }else throw Error("Persistent state tree refuses special files");
 };
 await walk(root,"",0);
 entries.sort((a,b)=>Buffer.compare(Buffer.from(a.path),Buffer.from(b.path)));
 const text=entries.map(row=>JSON.stringify(row)+"\n").join("");
 return Object.freeze({sha256:hash(text),files:entries.filter(row=>row.kind==="file").length,directories:entries.filter(row=>row.kind==="directory").length,bytes:String(bytes)});
}

/** 📂️ Exposes the mounted State data directory read-only inside the strict bound custody. */
export function withNativePersistentStateExistingDataV1<T>(request:Request,body:(data:NativePersistentStateExistingDataV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 return withNativePersistentStateExistingMountedBoundBackingV1(request,async(proof,actual)=>{
  const{read,invocation}=request,layout=persistentStateLayoutV1(read.root),identity=await lstat(layout.data);
  if(!identity.isDirectory()||identity.isSymbolicLink())throw Error("Persistent state data directory required");
  const recheck=async(control:ResourceLeaseControl)=>{await requireNativePersistentStateExistingBoundBackingV1(proof,read,invocation,control);const current=await lstat(layout.data);if(current.dev!==identity.dev||current.ino!==identity.ino||!current.isDirectory())throw Error("Persistent state data directory changed");};
  const data:NativePersistentStateExistingDataV1=Object.freeze({directory:layout.data,recheck,async captureContents(control:ResourceLeaseControl){await recheck(control);const value=await captureNativePersistentStateTreeContentsV1(layout.data,control);await recheck(control);return value;}});
  return body(data,actual);
 });
}
