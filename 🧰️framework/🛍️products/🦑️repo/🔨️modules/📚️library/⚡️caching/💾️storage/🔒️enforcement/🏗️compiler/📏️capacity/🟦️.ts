import{LANE_STAMPS_TEXTS_V1,LANE_STAMPS_V1,pruneLaneStampsV1}from"../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🟦️.ts";
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";
import{requireIssuedResourceControlV1,requireIssuedResourceControlRefinementV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{withRetainedOperationsV1,withRetainedOperationV1,requireRetainedOperationLifetimeV1,requireRetainedOperationFrameV1,type RetainedOperationLifetimeV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/📥️invocation/🏃️process/🪢️lifetime/🟦️.ts";
import{withNativeImageTerminalCloseV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/📋️state/🟦️.ts";
import{AsyncLocalStorage}from"node:async_hooks";
import{nativeStatfsV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{dirname,resolve,join}from"node:path";
import{randomBytes}from"node:crypto";
import{acquireFreshResourceLeaseV1,acquireQueuedResourceLease,acquireResourceLease,checkResourceLeaseControl,ResourceLeaseTimeoutErrorV1,type ResourceLeaseControl}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type{NativeImageStorageV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{waitingDelayV1 as sleepV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{resolveLanguageV1}from"../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📐️ Physical initial headroom is independent from persistent logical compiler charges. */
export function compilerHeadroomAdmittedV1(value:unknown):boolean{if(validateJsonSchemaSubset(schema.definitions.Observation,value,schema).length)throw Error("Closed physical compiler headroom required");const row=value as{availableBytes:number;requiredBytes:number};return row.availableBytes>=row.requiredBytes;}
type WriterScope={root:string;mode?:"shared"|"exclusive";control:ResourceLeaseControl;lifetime:RetainedOperationLifetimeV1;live:boolean;recover?:(control:ResourceLeaseControl)=>Promise<void>;relieve?:(demandBytes:number,signal?:AbortSignal)=>Promise<unknown>;waitForHeadroom?:boolean};
const writers=new AsyncLocalStorage<WriterScope>(),owners=new WeakMap<NativeStorageReservationV1,WriterScope>();
function writerOperation<T>(scope:WriterScope,control:ResourceLeaseControl,body:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{if(!scope.live)throw Error("Original compiler writer scope retired");return withRetainedOperationV1(scope.lifetime,control,body);}
function workspaceOwner(storage:NativeStorageReservationV1,control:ResourceLeaseControl):WriterScope{requireIssuedResourceControlV1(control);requireNativeStorageReservationV1(storage,control);const owner=owners.get(storage);if(!owner?.live||storage.allocation.kind!=="compiler-workspace")throw Error("Original compiler workspace writer lifetime retired");requireNativeStorageReservationV1(storage,owner.control);requireIssuedResourceControlRefinementV1(owner.control,control);return owner;}
type HeadroomAdmissionV1<T>=Readonly<{admitted:true;value:T}>|Readonly<{admitted:false;availableBytes:number}>;
/** ⏳️ Queues a short image with progress and cancellation instead of failing while other compiles or maintenance still free it; only an impossible or long-expired requirement refuses. */
async function admitCompilerHeadroomV1<T>(image:Pick<NativeImageStorageV1,"maximumPhysicalBytes"|"root">,control:ResourceLeaseControl,requiredBytes:number,request:Readonly<{wait:boolean;maximumWaitMilliseconds?:number}>,attempt:(remainingMilliseconds:number)=>Promise<HeadroomAdmissionV1<T>>,relieve?:(missingBytes:number,signal?:AbortSignal)=>Promise<unknown>,collector:{busy:boolean}={busy:false}):Promise<T>{
 const pace=schema.definitions.Wait.const,language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language,start=Date.now(),size=(bytes:number)=>bytes>=2**30?(Math.floor(bytes/2**30*100)/100).toFixed(2)+" GiB":bytes>=2**20?(Math.floor(bytes/2**20*10)/10).toFixed(1)+" MiB":bytes+" B",format=(key:"waiting"|"waitingCollector"|"refused",availableBytes:number,seconds:number,hostFreeBytes?:number)=>pace.messages[language][key].replace("{seconds}",String(seconds)).replace("{available}",size(availableBytes)+(availableBytes<requiredBytes&&size(availableBytes)===size(requiredBytes)?" ("+availableBytes+" B)":"")).replace("{required}",size(requiredBytes)+(availableBytes<requiredBytes&&size(availableBytes)===size(requiredBytes)?" ("+requiredBytes+" B)":"")).replace("{hostFree}",hostFreeBytes===undefined?"unknown":size(hostFreeBytes)).replace("{imageMaximum}",size(image.maximumPhysicalBytes));
 let interval=pace.minimumMilliseconds,reported=-pace.reportMilliseconds,freedStamps=false;
 for(;;){
  const budget=Math.min(pace.maximumMilliseconds,request.maximumWaitMilliseconds??pace.maximumMilliseconds),outcome=await attempt(Math.max(1,budget-(Date.now()-start)));if(outcome.admitted)return outcome.value;
  const elapsed=Date.now()-start;
  if(!request.wait||requiredBytes>image.maximumPhysicalBytes||elapsed>=budget)throw Error(format("refused",outcome.availableBytes,Math.round(elapsed/1000),await nativeStatfsV1(dirname(image.root),{bigint:true}).then(host=>Number(host.bavail*host.bsize),()=>undefined)));
  if(relieve){try{collector.busy=await relieve(requiredBytes-outcome.availableBytes,control.signal)==="running";}catch(error){control.signal.throwIfAborted();}}
  if(!freedStamps&&!collector.busy&&elapsed>=LANE_STAMPS_V1.sayAfterMilliseconds){freedStamps=true;try{const freed=pruneLaneStampsV1(join(image.root,"u"),{dryRun:false,nowMs:Date.now(),...control.signal===undefined?{}:{signal:control.signal}});process.stderr.write(LANE_STAMPS_TEXTS_V1[language].replace("{files}",String(freed.files)).replace("{size}",size(freed.bytes))+"\n");}catch(error){control.signal.throwIfAborted();}}
  const remaining=checkResourceLeaseControl(control);await control.publish({resource:schema.definitions.Protocol.const.resource+":headroom",mode:"shared",elapsedMs:elapsed});
  if(elapsed-reported>=pace.reportMilliseconds){reported=elapsed;process.stderr.write(format(collector.busy?"waitingCollector":"waiting",outcome.availableBytes,Math.round(elapsed/1000))+"\n");}
  await sleepV1(Math.min(interval,remaining??interval),undefined,{signal:control.signal}).catch(error=>{control.signal.throwIfAborted();throw error;});interval=Math.min(interval*2,pace.maximumIntervalMilliseconds);
 }
}
/** 🚪️ Checks physical space (the requirement plus the declared admission margin, so a small concurrent write between this probe and the compiler's own check never refuses a started compile) under a short image read, releases a failed probe, lets `relieve` free or grow space for the missing bytes and waits. */
export function withCompilerImageAdmissionV1<Image extends Pick<NativeImageStorageV1,"root"|"maximumPhysicalBytes"|"recheck">,T>(
 expected:Pick<NativeImageStorageV1,"root"|"maximumPhysicalBytes">,control:ResourceLeaseControl,requiredBytes:number,
 open:<R>(body:(image:Image)=>Promise<R>)=>Promise<R>,body:(image:Image)=>Promise<T>,
 observe=async(image:Image)=>{const fs=await nativeStatfsV1(image.root,{bigint:true});return Number(fs.bavail*fs.bsize);},
 relieve?:(missingBytes:number,signal?:AbortSignal)=>Promise<unknown>
):Promise<T>{
 requireIssuedResourceControlV1(control);const margin=schema.definitions.Protocol.const.admissionMarginBytes;requiredBytes+=margin;
 return admitCompilerHeadroomV1(expected,control,requiredBytes,{wait:true},()=>open(async(image):Promise<HeadroomAdmissionV1<T>>=>{
  if(image.root!==expected.root)throw Error("Original compiler image root required");
  await image.recheck();checkResourceLeaseControl(control);
  const availableBytes=await observe(image);checkResourceLeaseControl(control);
  if(!Number.isSafeInteger(availableBytes)||availableBytes<0)throw Error("Actual compiler image headroom required");
  if(!compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes}))return {admitted:false,availableBytes};
  return {admitted:true,value:await body(image)};
 }),relieve);
}

/** 🧹️ Retains and rechecks the exact compiler image around pressure relief. */
export function withCompilerReliefImageV1<Image extends Pick<NativeImageStorageV1,"root"|"recheck">,T>(root:string,open:<R>(body:(image:Image)=>Promise<R>)=>Promise<R>,relieve:()=>Promise<T>):Promise<T>{
 return open(async image=>{if(image.root!==root)throw Error("Original compiler image root required");await image.recheck();const result=await relieve();await image.recheck();return result;});
}

/** 🔒️ Serializes cold compiler growth and maintenance while artifact readers retain their separate custody. */
export async function withCompilerWriterCustodyV1<T>(image:Pick<NativeImageStorageV1,"root"|"maximumPhysicalBytes"|"recheck">,leaseDirectory:string,control:ResourceLeaseControl,request:Readonly<{version:1;wait:boolean;mode?:"exclusive"|"shared";maximumWaitMilliseconds?:number}>,body:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlV1(control);if(validateJsonSchemaSubset(schema.definitions.WriterRequest,request,schema).length)throw Error("Closed compiler writer request required");checkResourceLeaseControl(control);const root=resolve(image.root),current=writers.getStore();if(current?.root===root)return writerOperation(current,control,body);await image.recheck();const options={directory:leaseDirectory,resource:schema.definitions.Protocol.const.resource+":"+root,mode:(request.mode??"exclusive") as "exclusive"|"shared",...(request.mode==="shared"?{sharedCohort:true}:{}),owner:randomBytes(16).toString("base64url"),control,signal:control.signal},lease=request.wait?await acquireQueuedResourceLease(request.maximumWaitMilliseconds===undefined?options:{...options,timeoutMs:request.maximumWaitMilliseconds}):request.mode==="shared"?await acquireFreshResourceLeaseV1(options):await acquireResourceLease({...options,timeoutMs:0});
 let scope:WriterScope|undefined;return withNativeImageTerminalCloseV1(async()=>{await image.recheck();const result=await withRetainedOperationsV1(control,schema.definitions.Protocol.const.maximumOperations,(lifetime,actual)=>{scope={root,mode:options.mode,control,lifetime,live:true};return writers.run(scope,()=>body(actual));});checkResourceLeaseControl(control);await image.recheck();return result;},async()=>{if(scope)scope.live=false;lease.release();});
}
/** 🏪️ Retains writer exclusion through the actual callback and refuses before compiler-side writes; the declared `maximumWaitMilliseconds` bounds the whole admission, so a writer queued behind a custody holder that outlasts it is refused with the physical headroom it observes, never held by the queue beyond its declared wait. */
export function withCompilerInitialHeadroomV1<T>(image:Pick<NativeImageStorageV1,"root"|"maximumPhysicalBytes"|"recheck">,leaseDirectory:string,control:ResourceLeaseControl,requiredBytes:number,request:Readonly<{version:1;wait:boolean;maximumWaitMilliseconds?:number}>,body:(control:ResourceLeaseControl)=>Promise<T>,recover?:(control:ResourceLeaseControl)=>Promise<void>,waitForHeadroom=request.wait):Promise<T>{
 return admitCompilerHeadroomV1(image,control,requiredBytes,{...request,wait:waitForHeadroom},remaining=>{let entered=false;return withCompilerWriterCustodyV1(image,leaseDirectory,control,request.wait&&request.maximumWaitMilliseconds!==undefined?{...request,maximumWaitMilliseconds:remaining}:request,async(actual):Promise<HeadroomAdmissionV1<T>>=>{entered=true;let fs=await nativeStatfsV1(image.root,{bigint:true}),availableBytes=Number(fs.bavail*fs.bsize);checkResourceLeaseControl(actual);if(!compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes})&&recover){await recover(actual);await image.recheck();fs=await nativeStatfsV1(image.root,{bigint:true});availableBytes=Number(fs.bavail*fs.bsize);}checkResourceLeaseControl(actual);if(!compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes}))return{admitted:false,availableBytes};return{admitted:true,value:await body(actual)};}).catch(async(error):Promise<HeadroomAdmissionV1<T>>=>{if(entered||!(error instanceof ResourceLeaseTimeoutErrorV1))throw error;checkResourceLeaseControl(control);const fs=await nativeStatfsV1(image.root,{bigint:true});return{admitted:false,availableBytes:Number(fs.bavail*fs.bsize)};});});
}

import{requireNativeStorageReservationV1,type NativeStorageReservationV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
/** 🧷️ Retains the authenticated Native allocation through every accepted workspace operation; `recover` is handed the control of the live writer custody it runs under (never a control captured above it: the writer's own control may carry a deadline between, and a control above it is no refinement of that custody). */
export async function withCompilerWorkspaceLifetimeV1<T>(storage:NativeStorageReservationV1,control:ResourceLeaseControl,body:(control:ResourceLeaseControl)=>Promise<T>,recover?:(control:ResourceLeaseControl)=>Promise<void>,relieve?:(demandBytes:number,signal?:AbortSignal)=>Promise<unknown>,waitForHeadroom=true):Promise<T>{
 requireIssuedResourceControlV1(control);requireNativeStorageReservationV1(storage,control);if(typeof body!=="function")throw Error("Actual compiler workspace callback required");if(storage.allocation.kind!=="compiler-workspace"||owners.get(storage)?.live)throw Error("Original compiler workspace lifetime required");let scope:WriterScope|undefined;return withNativeImageTerminalCloseV1(()=>withRetainedOperationsV1(control,schema.definitions.Protocol.const.maximumOperations,async(lifetime,actual)=>{scope={root:resolve(storage.backing.root),control,lifetime,live:true,recover,relieve,waitForHeadroom};owners.set(storage,scope);await storage.recheck();return body(actual);}),async()=>{try{await storage.recheck();}finally{if(scope)scope.live=false;}});
}
/** 🪡️ Retains only the actual compiler allocation while independent context producers own their writers. */
export function withCompilerWorkspaceBorrowV1<T>(storage:NativeStorageReservationV1,control:ResourceLeaseControl,body:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{const owner=workspaceOwner(storage,control);return withRetainedOperationV1(owner.lifetime,control,async actual=>{await storage.recheck();checkResourceLeaseControl(actual);return body(actual);},async()=>{await storage.recheck();});}
/** 🎟️ Enrolls an existing writer before waiting, then checks real headroom for the exact retained allocation. */
export function withCompilerWorkspaceWriteV1<T>(storage:NativeStorageReservationV1,leaseDirectory:string,control:ResourceLeaseControl,body:(control:ResourceLeaseControl)=>Promise<T>,options?:Readonly<{maximumWaitMilliseconds?:number}>):Promise<T>{const owner=workspaceOwner(storage,control),current=writers.getStore(),write=(actual:ResourceLeaseControl)=>withCompilerWorkspaceBorrowV1(storage,actual,phase=>withCompilerInitialHeadroomV1({root:storage.backing.root,maximumPhysicalBytes:storage.backing.maximumPhysicalBytes,recheck:storage.recheck},leaseDirectory,phase,storage.allocation.bytes,{version:1,wait:true,...options?.maximumWaitMilliseconds===undefined?{}:{maximumWaitMilliseconds:options.maximumWaitMilliseconds}},body,owner.recover,owner.waitForHeadroom));return current?.root===owner.root?writerOperation(current,control,write):write(control);}

/** 🟢️ Admits free headroom under a SHARED writer custody, so concurrent compiles never wait for each other, and escalates to an exclusive custody only to recover missing headroom and only when it is free at once (never queued: a queued exclusive request in front of long shared holders convoyed the whole machine for an hour); otherwise the admission loop waits and retries; before escalating, `relieve(demandBytes)` (the unit-cache collector, which is single-flight and needs no custody) frees idle lanes for the missing bytes; the body then runs shared. Cargo compiles use this; maintenance keeps the exclusive custody of `withCompilerInitialHeadroomV1`. */
export async function withCompilerSharedHeadroomV1<T>(image:Pick<NativeImageStorageV1,"root"|"maximumPhysicalBytes"|"recheck">,leaseDirectory:string,control:ResourceLeaseControl,requiredBytes:number,request:Readonly<{version:1;wait:boolean}>,body:(control:ResourceLeaseControl)=>Promise<T>,recover?:(control:ResourceLeaseControl)=>Promise<void>,measure?:()=>Promise<number>,relieve?:(demandBytes:number,signal?:AbortSignal)=>Promise<unknown>,waitForHeadroom=request.wait):Promise<T>{
 const available=measure??(async():Promise<number>=>{const fs=await nativeStatfsV1(image.root,{bigint:true});return Number(fs.bavail*fs.bsize);}),collector={busy:false};
 await admitCompilerHeadroomV1(image,control,requiredBytes,{...request,wait:waitForHeadroom},async():Promise<HeadroomAdmissionV1<void>>=>{
  let availableBytes=0;const enough=await withCompilerWriterCustodyV1(image,leaseDirectory,control,{...request,mode:"shared"},async actual=>{checkResourceLeaseControl(actual);availableBytes=await available();return compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes});});
  if(enough)return{admitted:true,value:undefined};
  if(relieve){try{collector.busy=await relieve(requiredBytes-availableBytes,control.signal)==="running";await image.recheck();}catch(error){control.signal.throwIfAborted();}availableBytes=await available();if(compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes}))return{admitted:true,value:undefined};}
  let recovered=false;
  try{recovered=await withCompilerWriterCustodyV1(image,leaseDirectory,control,{...request,wait:false,mode:"exclusive"},async actual=>{checkResourceLeaseControl(actual);availableBytes=await available();if(!compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes})&&recover){await recover(actual);await image.recheck();availableBytes=await available();}checkResourceLeaseControl(actual);return compilerHeadroomAdmittedV1({version:1,availableBytes,requiredBytes});});}catch(error){if(!(error instanceof Error)||!error.message.startsWith("Resource lease timed out: "))throw error;}
  return recovered?{admitted:true,value:undefined}:{admitted:false,availableBytes};
 },undefined,collector);
 return withCompilerWriterCustodyV1(image,leaseDirectory,control,{...request,mode:"shared"},body);
}
/** 📝️ Admits an issued shared image writer for the physical growth its operation requires: the whole allocation for a compiler, the publication metadata for an offline workspace lock, and for a stage the bytes learned for its input (`stageBytes`), never more than the allocation. */
export function withCompilerWorkspaceSharedWriteV1<T>(
 storage: NativeStorageReservationV1, leaseDirectory: string, control: ResourceLeaseControl,
 body: (control: ResourceLeaseControl) => Promise<T>, operation: "compiler" | "offline-workspace-lock" | Readonly<{ stageBytes: number }> = "compiler"
): Promise<T> {
 const owner = workspaceOwner(storage,control), current = writers.getStore();
 if (typeof operation === "object" && !(Number.isSafeInteger(operation.stageBytes) && operation.stageBytes > 0)) throw Error("Actual stage headroom required");
 const requiredBytes = operation === "offline-workspace-lock" ? schema.definitions.Protocol.const.nativePublicationMetadataBytes : operation === "compiler" ? storage.allocation.bytes : Math.min(operation.stageBytes, storage.allocation.bytes);
 const write = (actual: ResourceLeaseControl) => withCompilerWorkspaceBorrowV1(storage,actual,phase =>
  withCompilerSharedHeadroomV1({root:storage.backing.root,maximumPhysicalBytes:storage.backing.maximumPhysicalBytes,recheck:storage.recheck},leaseDirectory,phase,requiredBytes,{version:1,wait:true},body,owner.recover,undefined,owner.relieve,owner.waitForHeadroom));
 return current?.root === owner.root ? writerOperation(current,control,write) : write(control);
}

/** 📤️ Guards a reserved generation's staged write independently of the compiler's CPU scope by taking an immediate shared writer alongside the active compiler. */
export function withCompilerWorkspaceStageWriteV1<T>(storage:NativeStorageReservationV1,leaseDirectory:string,control:ResourceLeaseControl,body:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{
 return withCompilerWorkspaceBorrowV1(storage,control,actual=>withCompilerWriterCustodyV1({root:storage.backing.root,maximumPhysicalBytes:storage.backing.maximumPhysicalBytes,recheck:storage.recheck},leaseDirectory,actual,{version:1,wait:false,mode:"shared"},body));
}

/** 🔏️ Requires the actual live shared compiler writer before automatic physical maintenance can start. */
export function requireCompilerWriterCustodyV1(root:string,control:ResourceLeaseControl):void{checkResourceLeaseControl(control);const current=writers.getStore();if(!current?.live||current.root!==resolve(root))throw Error("Original live compiler writer required");requireRetainedOperationLifetimeV1(current.lifetime,control);}
/** 🔐️ Requires the retained compiler writer to hold exclusive maintenance custody. */
export function requireCompilerExclusiveWriterCustodyV1(root:string,control:ResourceLeaseControl):void{requireCompilerWriterCustodyV1(root,control);if(writers.getStore()?.mode!=="exclusive")throw Error("Original exclusive compiler writer required");}
/** 🪪️ Authenticates the exact retained workspace owner separately from a genuine narrower writer phase. */
export function requireCompilerWorkspaceCustodyV1(storage:NativeStorageReservationV1,base:ResourceLeaseControl,phase:ResourceLeaseControl):void{const owner=workspaceOwner(storage,phase);if(owner.control!==base)throw refuseCachingV1("invalid","storage.exact-live-compiler-workspace-owner-required");requireRetainedOperationLifetimeV1(owner.lifetime,phase);requireCompilerWriterCustodyV1(storage.backing.root,phase);}
/** 🧬️ Requires a real accepted borrow operation in the privately authenticated Native workspace lifetime. */
export function requireCompilerWorkspaceBorrowCustodyV1(storage:NativeStorageReservationV1,base:ResourceLeaseControl,phase:ResourceLeaseControl):void{const owner=workspaceOwner(storage,phase);if(owner.control!==base)throw refuseCachingV1("invalid","storage.exact-live-compiler-workspace-owner-required");requireRetainedOperationFrameV1(owner.lifetime,phase);}
/** 🧶️ Retains an already held authentic writer and workspace without repeating cold headroom admission. */
export function withCompilerWorkspaceWriterOperationV1<T>(storage:NativeStorageReservationV1,base:ResourceLeaseControl,control:ResourceLeaseControl,body:(control:ResourceLeaseControl)=>Promise<T>):Promise<T>{const owner=workspaceOwner(storage,control);if(owner.control!==base)throw refuseCachingV1("invalid","storage.exact-live-compiler-workspace-owner-required");requireCompilerWriterCustodyV1(owner.root,control);const writer=writers.getStore()!;return writerOperation(writer,control,actual=>withCompilerWorkspaceBorrowV1(storage,actual,phase=>{requireCompilerWorkspaceCustodyV1(storage,base,phase);return body(phase);}));}
