import{lstat,opendir,rmdir,unlink}from"node:fs/promises";
import{randomBytes}from"node:crypto";
import{createHash}from"node:crypto";
import{dirname,join,sep}from"node:path";
import{validateJsonSchemaSubset}from"../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{acquireQueuedResourceLease,captureResourceLeaseWriterProofV1,checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl}from"../../../🔒️leases/🟦️.ts";
import{requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1}from"../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import type{ScriptInvocation}from"../../../🧭️routing/📥️invocation/🟦️.ts";
import{observeNativeStorageMaintenanceJournalV1,observeNativeStorageStateV1,releaseNativeStoragePersistentStateAllocationV1,type NativeStoragePortV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import type{NativeStorageAllocationV1,NativeStorageBackingV1,NativeStoragePolicyV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";
import{readNativePlatformImageBackingV1,requireNativePlatformImageV1,requireNativePlatformImageWriterV1,type NativeImageStorageV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import type{NativeImageMaintenanceCustodyV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{persistentStateHandoffLayoutV1,persistentStateLayoutV1,persistentStatePolicyV1}from"../../📋️layout/🟦️.ts";
import{readPersistentStateRecordV1,writePersistentStateRecordV1}from"../../🧾️records/🟦️.ts";
import{persistentStateChargeOwnerV1}from"../../📥️recovery/🟦️.ts";
import{retirePersistentStateTransferMarkersV1}from"../📤️publication/🧹️markers/🟦️.ts";
import{observePhysicalFileV1}from"../../../../📁️filesystem/🧾️observation/🟦️.ts";
import{readNativeImageInformationV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts";
import{syncNativeImageMetadataV1,withNativeImageMetadataV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🧾️metadata/🟦️.ts";
import stateSchema from"../../🧬️schema/🔣️.json" with{type:"json"};
import intentSchema from"./🧬️schema/📜️intent.json" with{type:"json"};
import{readNativePersistentStateTransferCompletionV1,type NativePersistentStateTransferCompletionV1}from"../📤️publication/🧾️settlement/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with{type:"json"};

declare const releaseBrand:unique symbol;
/** 🪪️ Names the genuine old Products backing after its exact persistent State release. */
export interface NativePersistentStateReleaseProofV1{readonly[releaseBrand]:true}
type RecordV1=Readonly<{version:1;allocation:string;productsRoot:string;productsInode:string;sourceReceipt:string;sourceSha256:string;sourceBytes:number;destinationSha256:string}>;
type Scope={invocation:ScriptInvocation;control:ResourceLeaseControl;policy:NativeStoragePolicyV1;completion:NativePersistentStateTransferCompletionV1;record:RecordV1;digest:string;live:boolean};
type Maintenance=Readonly<{port:NativeStoragePortV1;custody:NativeImageMaintenanceCustodyV1}>;
const scopes=new WeakMap<NativePersistentStateReleaseProofV1,Scope>(),policy=persistentStatePolicyV1();
const hash=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex");

async function missing(path:string,control:ResourceLeaseControl):Promise<boolean>{
 checkResourceLeaseControl(control);
 try{await lstat(path);checkResourceLeaseControl(control);return false;}
 catch(error){checkResourceLeaseControl(control);if((error as NodeJS.ErrnoException).code==="ENOENT")return true;throw error;}
}

function releasePath(root:string):string{return persistentStateHandoffLayoutV1(root).released;}

async function releaseRecord(root:string,control:ResourceLeaseControl){
 const path=releasePath(root),bytes=await readPersistentStateRecordV1(path,control);
 if(!bytes||await readPersistentStateRecordV1(path+".new",control))throw Error("Durable original State release required");
 const value:unknown=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));
 if(validateJsonSchemaSubset(schema,value,schema).length)throw Error("Closed original State release receipt required");
 return {record:Object.freeze(value as RecordV1),digest:hash(bytes)};
}

/** 🔏️ Rechecks the released row and physical source absence under the actual Products owner. */
export async function recheckNativePersistentStateReleaseProofV1(token:NativePersistentStateReleaseProofV1,parent:NativeImageStorageV1,invocation:ScriptInvocation,control:ResourceLeaseControl,maintenance?:Maintenance):Promise<void>{
 const scope=token&&scopes.get(token);
 if(!scope?.live||scope.invocation!==invocation)throw Error("Actual old State release proof required");
 requireIssuedResourceControlInvocationV1(control,invocation);
 requireIssuedResourceControlRefinementV1(scope.control,control);
 requireNativePlatformImageV1(parent,control);
 if(scope.policy.root!==parent.root||scope.record.productsRoot!==parent.root||scope.policy.capacityBytes!==parent.maximumPhysicalBytes)throw Error("Exact released Products parent required");
 if(maintenance){
  if(maintenance.custody.kind!=="kernel-ex")throw Error("Actual old State maintenance writer required");
  requireNativePlatformImageWriterV1(parent,maintenance.custody);
  requireIssuedResourceControlRefinementV1(maintenance.custody.control,control);
  if(maintenance.port!==parent.port)throw Error("Exact released Products maintenance port required");
 }else await parent.recheck();
 const observation=await readNativePersistentStateTransferCompletionV1(scope.completion,invocation,control),released=await releaseRecord(parent.root,control),image=await lstat(parent.image,{bigint:true});
 if(observation.destinationSha256!==scope.record.destinationSha256||observation.source.sha256!==scope.record.sourceSha256||observation.source.byteLength!==scope.record.sourceBytes||released.digest!==scope.digest||!image.isFile()||image.isSymbolicLink()||String(image.ino)!==scope.record.productsInode)throw Error("Released State transfer evidence changed");
 const source=persistentStateLayoutV1(parent.root);
 if(!(await Promise.all([source.directory,source.binding,source.binding+".new",source.intent,source.intent+".new"].map(path=>missing(path,control)))).every(Boolean))throw Error("Original State physical release changed");
 const options={policy:scope.policy,control,port:parent.port};
 const port=parent.port;
 const check=port.check?.bind(port);
 if(maintenance&&!check)throw Error("Actual old State journal check required");
 const current=maintenance&&check?(await observeNativeStorageMaintenanceJournalV1({...options,port:{withOperation:port.withOperation.bind(port),observe:port.observe.bind(port),recheck:port.recheck.bind(port),check}})).state:await observeNativeStorageStateV1(options);
 if(current.allocations.some(row=>row.id===scope.record.allocation||row.owner===policy.owner||row.owner.startsWith(policy.owner+":")))throw Error("Original State allocation remains in Products");
 if(!scope.live)throw Error("Old State release proof ended");
}

/** 🪢️ Lends the settled original release only while the completed destination is held live. */
export async function withNativePersistentStateReleaseProofV1<T>(request:Readonly<{parent:NativeImageStorageV1;parentPolicy:NativeStoragePolicyV1;completion:NativePersistentStateTransferCompletionV1;invocation:ScriptInvocation;control:ResourceLeaseControl}>,body:(proof:NativePersistentStateReleaseProofV1,actual:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 const {parent,invocation,control,completion}=request;
 requireIssuedResourceControlInvocationV1(control,invocation);
 requireNativePlatformImageV1(parent,control);
 if(typeof body!=="function")throw Error("Actual Products State release callback required");
 const {record,digest}=await releaseRecord(parent.root,control),token=Object.freeze({}) as NativePersistentStateReleaseProofV1;
 const scope:Scope={invocation,control,policy:Object.freeze({...request.parentPolicy}),completion,record,digest,live:true};
 scopes.set(token,scope);
 try{
  await recheckNativePersistentStateReleaseProofV1(token,parent,invocation,control);
  return await body(token,control);
 }finally{scope.live=false;}
}

declare const removedBrand:unique symbol;
/** 🧾️ Binds physical old State removal to one exact Products allocation and completed destination. */
export interface NativePersistentStateSourceRemovedV1{readonly[removedBrand]:true}
type RemovedScope={control:ResourceLeaseControl;backing:NativeStorageBackingV1;allocation:NativeStorageAllocationV1;destinationSha256:string;live:boolean;verify:(control:ResourceLeaseControl)=>Promise<void>};
const removedScopes=new WeakMap<NativePersistentStateSourceRemovedV1,RemovedScope>();

/** 🔒️ Requires real physical source removal before the Native journal can release its charge. */
export async function requireNativePersistentStateSourceRemovedV1(token:NativePersistentStateSourceRemovedV1,backing:NativeStorageBackingV1,allocation:NativeStorageAllocationV1,destinationSha256:string,control:ResourceLeaseControl):Promise<void>{
 const scope=token&&removedScopes.get(token);
 if(!scope?.live||scope.backing.identity!==backing.identity||scope.backing.root!==backing.root||scope.backing.maximumPhysicalBytes!==backing.maximumPhysicalBytes||scope.allocation.id!==allocation.id||scope.allocation.owner!==allocation.owner||scope.allocation.kind!==allocation.kind||scope.allocation.bytes!==allocation.bytes||scope.allocation.phase!==allocation.phase||allocation.child||allocation.funding||scope.destinationSha256!==destinationSha256)throw Error("Actual removed original State required");
 requireIssuedResourceControlRefinementV1(scope.control,control);
 await scope.verify(control);
 if(!scope.live)throw Error("Original State removal proof ended");
}

type RemovalIntent=Readonly<{version:1;release:RecordV1;binding:string;intent:string;directoryInode:string;mountInode:string;imageInode:string;imageModified:string}>;
type SourceRequest=Readonly<{parent:NativeImageStorageV1;parentPolicy:NativeStoragePolicyV1;completion:NativePersistentStateTransferCompletionV1;invocation:ScriptInvocation;control:ResourceLeaseControl;progress?:(bytes:number,totalBytes:number)=>void}>;

async function status(path:string,check:()=>void){
 check();
 try{const row=await lstat(path,{bigint:true});check();return row;}
 catch(error){check();if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}
}

async function entries(path:string,allowed:readonly string[],check:()=>void):Promise<void>{
 check();
 const dir=await opendir(path);
 for await(const row of dir){check();if(!allowed.includes(row.name))throw Error("Foreign original State child entry retained");}
 check();
}

async function requireInactive(parentRoot:string,layout:ReturnType<typeof persistentStateLayoutV1>,control:ResourceLeaseControl,check:()=>void):Promise<void>{
 check();
 const {images}=await readNativeImageInformationV1(parentRoot,control);
 const image=join(layout.directory,"fixed.dmg");
 if(!Array.isArray(images))throw Error("Complete old State kernel inventory required");
 for(const item of images){
  if(!item||typeof item!=="object"||Array.isArray(item))throw Error("Closed old State kernel inventory required");
  const row=item as Record<string,unknown>,entities=row["system-entities"];
  if(row["image-path"]===image)throw Error("Original State backing remains attached");
  if(!Array.isArray(entities))throw Error("Complete kernel entity inventory required");
  for(const entry of entities){
   if(!entry||typeof entry!=="object"||Array.isArray(entry))throw Error("Closed kernel entity inventory required");
   const mount=(entry as Record<string,unknown>)["mount-point"];
   if(typeof mount==="string"&&(mount===layout.root||mount.startsWith(layout.root+sep)))throw Error("Original State mount remains active");
  }
 }
 check();
}

async function withWriter<T>(directory:string,resource:string,control:ResourceLeaseControl,body:(check:()=>void)=>Promise<T>):Promise<T>{
 const lease=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:randomBytes(12).toString("hex"),signal:control.signal,control});
 let failed=false,failure:unknown;
 try{
  const proof=captureResourceLeaseWriterProofV1(lease,directory,resource,control),binding={directory,resource,path:resourceLeasePathV1(directory,resource)};
  return await body(()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(proof,binding,control);});
 }catch(error){failed=true;failure=error;throw error;}
 finally{try{lease.release();}catch(error){if(failed&&!Object.is(error,failure))throw new AggregateError([failure,error],"Old State release and writer close failed");throw error;}}
}

async function exactRecord(path:string,control:ResourceLeaseControl):Promise<Uint8Array>{
 const bytes=await readPersistentStateRecordV1(path,control);
 if(!bytes||await readPersistentStateRecordV1(path+".new",control))throw Error("Exact settled original State record required");
 return bytes;
}

async function captureRemovalIntent(request:SourceRequest,layout:ReturnType<typeof persistentStateLayoutV1>,allocation:NativeStorageAllocationV1,productsInode:string,control:ResourceLeaseControl,check:()=>void):Promise<RemovalIntent>{
 const {parent,completion,invocation,progress}=request;
 const accepted=await readNativePersistentStateTransferCompletionV1(completion,invocation,control);
 const image=join(layout.directory,"fixed.dmg"),receiptPath=join(layout.directory,"image.json");
 const [file,directory,mount,root,receipt,bindingBytes,intentBytes]=await Promise.all([status(image,check),status(layout.directory,check),status(layout.root,check),status(parent.root,check),exactRecord(receiptPath,control),exactRecord(layout.binding,control),exactRecord(layout.intent,control)]);
 const intent=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(intentBytes)),binding=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bindingBytes));
 const policyDigest=createHash("sha256").update(JSON.stringify(policy)).digest("hex");
 if(validateJsonSchemaSubset(stateSchema.definitions.Binding,binding,stateSchema).length||validateJsonSchemaSubset(stateSchema.definitions.Intent,intent,stateSchema).length||binding.allocation!==allocation.id||intent.allocation!==allocation.id||binding.owner!==allocation.owner||binding.bytes!==allocation.bytes||binding.directory!==layout.directory||intent.directory!==layout.directory||binding.policy!==policyDigest||intent.policy!==policyDigest||binding.receipt!==hash(receipt))throw Error("Exact original State binding does not authorize removal");
 if(!root?.isDirectory()||root.isSymbolicLink()||!directory?.isDirectory()||directory.isSymbolicLink()||directory.dev!==root.dev||!mount?.isDirectory()||mount.isSymbolicLink()||mount.dev!==root.dev||!file?.isFile()||file.isSymbolicLink()||file.nlink!==1n||file.dev!==root.dev||String(file.ino)!==String(binding.ino)||file.size!==BigInt(binding.size)||file.size!==BigInt(accepted.source.byteLength))throw Error("Exact inactive original State envelope required");
 await requireInactive(parent.root,layout,control,check);
 await entries(layout.directory,["m","fixed.dmg","image.json"],check);
 await entries(layout.root,[],check);
 const chunkBytes=1048576,claimed=await observePhysicalFileV1(image,{maxBytes:policy.maximumBackingBytes,maxWork:2*Math.ceil(policy.maximumBackingBytes/chunkBytes)+8,chunkBytes,cancelled:()=>control.signal.aborted,remainingMs:()=>control.remainingMilliseconds()??Number.MAX_SAFE_INTEGER,onProgress:row=>{check();progress?.(row.bytes,row.totalBytes);}});
 if(claimed.sha256!==accepted.source.sha256||claimed.byteLength!==accepted.source.byteLength)throw Error("Original State contents differ from completed destination");
 const current=await status(image,check);
 if(!current||current.dev!==file.dev||current.ino!==file.ino||current.mtimeNs!==file.mtimeNs||current.ctimeNs!==file.ctimeNs)throw Error("Original State backing changed before release intent");
 const release:RecordV1={version:1,allocation:allocation.id,productsRoot:parent.root,productsInode,sourceReceipt:binding.receipt,sourceSha256:claimed.sha256,sourceBytes:claimed.byteLength,destinationSha256:accepted.destinationSha256};
 return {version:1,release,binding:hash(bindingBytes),intent:hash(intentBytes),directoryInode:String(directory.ino),mountInode:String(mount.ino),imageInode:String(file.ino),imageModified:String(file.mtimeNs)};
}

/** 🛟️ Releases only an exact, inactive original State after its destination is durably admitted. */
export async function releaseNativePersistentStateSourceV1(request:SourceRequest):Promise<void>{
 const {parent,completion,invocation,control}=request,parentPolicy=Object.freeze({...request.parentPolicy}),leaseDirectory=parentPolicy.leaseDirectory;
 requireIssuedResourceControlInvocationV1(control,invocation);
 requireNativePlatformImageV1(parent,control);
 if(process.platform!=="darwin"||parentPolicy.root!==parent.root||parentPolicy.capacityBytes!==parent.maximumPhysicalBytes||typeof request.progress!=="undefined"&&typeof request.progress!=="function")throw Error("Actual Darwin State source parent required");
 const layout=persistentStateLayoutV1(parent.root),paths=persistentStateHandoffLayoutV1(parent.root);
 return withNativeImageMetadataV1(parent,control,(metadata,actual)=>withWriter(leaseDirectory,"persistent-state:"+parent.root,actual,stateGate=>withWriter(leaseDirectory,"native-fixed-image:"+layout.directory,actual,async childGate=>{
  const check=()=>{stateGate();childGate();requireNativePlatformImageV1(parent,actual);};
  const accepted=await readNativePersistentStateTransferCompletionV1(completion,invocation,actual);
  const parentBacking=await status(parent.image,check),root=await status(parent.root,check);
  if(!parentBacking?.isFile()||parentBacking.isSymbolicLink()||parentBacking.nlink!==1n||!root?.isDirectory()||root.isSymbolicLink())throw Error("Exact original Products backing required");
  const options={policy:parentPolicy,control:actual,port:parent.port},observe=()=>observeNativeStorageStateV1(options);
  const current=await observe(),rows=current.allocations.filter(row=>row.owner===policy.owner||row.owner.startsWith(policy.owner+":")),allocation=rows[0];
  const old=await readPersistentStateRecordV1(paths.releaseIntent,actual);
  let intent:RemovalIntent;
  if(old){
   intent=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(old));
   if(validateJsonSchemaSubset(intentSchema,intent,intentSchema).length)throw Error("Foreign old State removal intent retained");
  }else{
   if(rows.length!==1||!allocation)throw Error("Exact existing committed old State charge required");
   intent=await captureRemovalIntent(request,layout,allocation,String(parentBacking.ino),actual,check);
  }
  const release=intent.release,owner=persistentStateChargeOwnerV1();
  if(release.productsRoot!==parent.root||release.productsInode!==String(parentBacking.ino)||release.destinationSha256!==accepted.destinationSha256||release.sourceSha256!==accepted.source.sha256||release.sourceBytes!==accepted.source.byteLength||rows.length>1||allocation&&(allocation.id!==release.allocation||allocation.owner!==owner||allocation.kind!=="persistent-state"||allocation.bytes!==policy.chargeBytes||allocation.phase!=="committed"||allocation.child||allocation.funding))throw Error("Original State source release identity changed");
  const finalBytes=await readPersistentStateRecordV1(paths.released,actual),expected=Buffer.from(JSON.stringify(release)+"\n");
  if(finalBytes&&(allocation||!Buffer.from(finalBytes).equals(expected)))throw Error("Foreign old State release receipt retained");
  if(!allocation&&!old)throw Error("Unclaimed old State allocation cannot be released");
  await writePersistentStateRecordV1(paths.releaseIntent,intent,actual,metadata);
  const physical=[layout.directory,layout.binding,layout.binding+".new",layout.intent,layout.intent+".new"];
  const verifyAbsent=async(phase:ResourceLeaseControl)=>{
   check();requireIssuedResourceControlRefinementV1(actual,phase);
   const completed=await readNativePersistentStateTransferCompletionV1(completion,invocation,phase);
   if(completed.destinationSha256!==release.destinationSha256||!(await Promise.all(physical.map(path=>missing(path,phase)))).every(Boolean))throw Error("Original State release physical effect is not settled");
   const marker=await exactRecord(paths.releaseIntent,phase);
   if(!Buffer.from(marker).equals(Buffer.from(JSON.stringify(intent)+"\n")))throw Error("Original State release intent changed");
   check();
  };
  if(allocation){
   await requireInactive(parent.root,layout,actual,check);
   const directory=await status(layout.directory,check),image=join(layout.directory,"fixed.dmg"),receiptPath=join(layout.directory,"image.json");
   if(directory){
    if(!directory.isDirectory()||directory.isSymbolicLink()||directory.dev!==root.dev||String(directory.ino)!==intent.directoryInode)throw Error("Original release directory changed");
    await entries(layout.directory,["m","fixed.dmg","image.json"],check);
    const file=await status(image,check),mount=await status(layout.root,check),receipt=await readPersistentStateRecordV1(receiptPath,actual);
    if(receipt&&hash(receipt)!==release.sourceReceipt||mount&&(!mount.isDirectory()||mount.isSymbolicLink()||mount.dev!==root.dev||String(mount.ino)!==intent.mountInode))throw Error("Original release receipt or underlying mount changed");
    if(mount)await entries(layout.root,[],check);
    if(file){
     const [binding,record]=await Promise.all([exactRecord(layout.binding,actual),exactRecord(layout.intent,actual)]);
     if(!receipt||!mount||hash(binding)!==intent.binding||hash(record)!==intent.intent||!file.isFile()||file.isSymbolicLink()||file.nlink!==1n||file.dev!==root.dev||String(file.ino)!==intent.imageInode||String(file.mtimeNs)!==intent.imageModified||file.size!==BigInt(release.sourceBytes))throw Error("Verified original release image changed");
     check();await unlink(image);check();
    }
    await retirePersistentStateTransferMarkersV1([{path:receiptPath,sha256:release.sourceReceipt}],actual,metadata,check);
    if(mount){check();await rmdir(layout.root);check();}
    await syncNativeImageMetadataV1(metadata,layout.directory,actual);
    check();await rmdir(layout.directory);check();
   }
   await syncNativeImageMetadataV1(metadata,dirname(layout.directory),actual);
   await retirePersistentStateTransferMarkersV1([{path:layout.binding,sha256:intent.binding},{path:layout.intent,sha256:intent.intent}],actual,metadata,check);
   await verifyAbsent(actual);
   const backing=await readNativePlatformImageBackingV1(parent,actual),token=Object.freeze({}) as NativePersistentStateSourceRemovedV1;
   const scope:RemovedScope={control:actual,backing,allocation,destinationSha256:release.destinationSha256,live:true,verify:verifyAbsent};
   removedScopes.set(token,scope);
   try{await releaseNativeStoragePersistentStateAllocationV1(options,token,allocation,release.destinationSha256);}
   finally{scope.live=false;}
  }
  await verifyAbsent(actual);
  if((await observe()).allocations.some(row=>row.id===release.allocation||row.owner===policy.owner||row.owner.startsWith(policy.owner+":")))throw Error("Original persistent State charge remains after release");
  await writePersistentStateRecordV1(paths.released,release,actual,metadata);
  const final=await releaseRecord(parent.root,actual);
  if(final.digest!==hash(expected))throw Error("Original State release receipt changed");
  check();
 })));
}
