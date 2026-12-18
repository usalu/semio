import{mkdtemp,rm}from"node:fs/promises";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{createHash}from"node:crypto";
import{createNxAuthorizerReadSessionV1,NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1}from"../../../⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🔒️read-session/🟦️.ts";
import{advanceScriptInvocation,requireIssuedResourceControlInvocationV1,type ScriptInvocation}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{checkResourceLeaseControl,type ResourceLeaseControl}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{repositoryCommandKernelKeyV1,repositoryCommandKernelV1}from"../../⌨️command/🧭️selection/🟦️.ts";
import{partitionEntryKeysV1}from"../📍️establish/🟦️.ts";
import{pinOwnerTokenV1,pinScopePolicyV1}from"../🪪️pin-scope/🟦️.ts";
import{partitionGroupDigestV1,partitionGroupV1,pinPartitionCandidateV1,releasePartitionPinV1,withPartitionRootsV1}from"../🔀️partition/📌️retention/🟦️.ts";
import{promoteLiveTreeV1}from"../🔁️promoter/🟦️.ts";
import{inheritedPartitionValidV1}from"../🚦️trampoline/🟦️.ts";
import{releaseStagedSealedV1}from"../📤️promotion/🟦️.ts";
import{readLiveFileV1,sealedEntryOfV1,sealedPolicyV1}from"../🟦️.ts";
import{requireAdmittedBuildSourceBytesV1}from"../../📥️source/🔏️closure/🟦️.ts";
import{capturedGraphRootsV1,physicalGraphDigestV1,verifyGraphClosureV1}from"../📥️execution/🔐️graph/🟦️.ts";
import closureSchema from"../../📥️source/🔏️closure/🧬️schema/🔣️.json" with{type:"json"};

/** 🎫️ Holds every stage until an exact candidate pin replaces their leases and retains the pin until the consumer exits. */
export async function withStagedCandidateV1<S,P,T>(entries:readonly string[],stage:(entry:string)=>Promise<S>,pin:(staged:readonly S[])=>Promise<P>,release:(staged:S)=>void,unpin:(pin:P)=>void,body:(pin:P)=>Promise<T>):Promise<T>{
 const stages:S[]=[];let held:P|undefined;try{for(const entry of entries)stages.push(await stage(entry));held=await pin(stages);while(stages.length)release(stages.shift()!);return await body(held);}finally{try{while(stages.length)release(stages.shift()!);}finally{if(held!==undefined)unpin(held);}}
}

/** 🗜️ Retains manifest text only for entries needed by the candidate proof. */
export function compactIsolatedStageV1<P extends {readonly entry:string}>(stage:{readonly pointer:P;readonly text:string},proofEntries:ReadonlySet<string>):{readonly pointer:P;readonly text?:string}{return proofEntries.has(stage.pointer.entry)?{pointer:stage.pointer,text:stage.text}:{pointer:stage.pointer};}

/** 🪟️ Captures and pins an owner-held source workspace in a private store without publishing shared pointers. */
export async function withIsolatedSealedCandidateV1<T>(source:string,ownerRoot:string,original:ScriptInvocation,control:ResourceLeaseControl,body:(environment:Readonly<Record<string,string>>)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,original);if(!inheritedPartitionValidV1(true,true,true,true,true)||inheritedPartitionValidV1(true,true,true,false,true))throw Error("Strict inherited partition admission required");const trampoline=repositoryCommandKernelKeyV1(fileURLToPath(new URL("../🚦️trampoline/🟦️.ts",import.meta.url))),expected=await physicalGraphDigestV1(source,trampoline,closureSchema.definitions.Policy.const.maximumFileBytes),bytes=readLiveFileV1(join(source,trampoline));if(!expected||createHash("sha256").update(bytes).digest("hex")!==expected)throw Error("Stable held trampoline required");requireAdmittedBuildSourceBytesV1(ownerRoot,join(ownerRoot,trampoline),bytes,original);requireIssuedResourceControlInvocationV1(control,original);const store=await mkdtemp(join(tmpdir(),"semio-seal-")),keys=partitionEntryKeysV1(),entries=[keys.door,...keys.kernels],generation=createNxAuthorizerReadSessionV1(NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1);
 try{const taskEntry=repositoryCommandKernelKeyV1(repositoryCommandKernelV1(["run","@semio-tech/example:wasm"],process.env).entry),proofEntries=new Set([keys.door,taskEntry]);return await withStagedCandidateV1(entries,async entry=>{
  checkResourceLeaseControl(control);await advanceScriptInvocation(original,"build:isolated-implementation","running");const result=await promoteLiveTreeV1(source,entry,process.env,text=>process.stderr.write(text),control.signal,{stage:true,generation,isolatedStore:store});
  if(generation.exhausted()){if(result.status==="staged")releaseStagedSealedV1(sealedEntryOfV1(store,result.pointer.entry),result.pointer.digest);throw Error("Authorizer generation byte budget exhausted");}
  if(result.status!=="staged"||result.captures!==1)throw Error("Fresh isolated staged implementation required: "+entry);return compactIsolatedStageV1(result,proofEntries);
 },async staged=>{
  if(generation.exhausted())throw Error("Authorizer generation byte budget exhausted");generation.files.clear();generation.listings.clear();generation.kinds.clear();
  checkResourceLeaseControl(control);const door=staged[0]!;if(door.text===undefined)throw Error("Captured door implementation required");const snapshot=JSON.parse(door.text) as {entry:string;files:readonly {path:string;sha256:string;imports:Readonly<Record<string,string>>}[]},required=["../📥️execution/🟦️.ts","../📥️execution/🔐️graph/🟦️.ts","../../⌨️command/🏃️invocation/🟦️.ts"].map(path=>repositoryCommandKernelKeyV1(fileURLToPath(new URL(path,import.meta.url)))),images=new Map(snapshot.files.map(row=>[row.path,row])),pending=[snapshot.entry],reachable=new Set<string>();
  while(pending.length){checkResourceLeaseControl(control);const path=pending.pop()!;if(reachable.has(path))continue;const row=images.get(path);if(!row)throw Error("Complete captured door closure required");reachable.add(path);for(const target of Object.values(row.imports))if(!target.startsWith("installed:"))pending.push(target);}
  for(const path of required){const row=images.get(path);if(!row||!reachable.has(path)||await physicalGraphDigestV1(source,path,closureSchema.definitions.Policy.const.maximumFileBytes)!==row.sha256)throw Error("Captured door lacks the source-cut implementation gate: "+path);}
  const task=staged.find(row=>row.pointer.entry===taskEntry);if(!task||task.text===undefined)throw Error("Captured task implementation required");
  const taskSnapshot=JSON.parse(task.text) as {files:readonly {path:string;sha256:string;imports:Readonly<Record<string,string>>}[]};
  await verifyGraphClosureV1(taskSnapshot.files,capturedGraphRootsV1(),path=>physicalGraphDigestV1(source,path,closureSchema.definitions.Policy.const.maximumFileBytes),()=>checkResourceLeaseControl(control));
  requireIssuedResourceControlInvocationV1(control,original);
  const group=partitionGroupV1(door.pointer,staged.slice(1).map(row=>row.pointer)),token=pinPartitionCandidateV1(store,group);if(!token)throw Error("Usable coherent isolated implementation required");return{token,group};
 },staged=>releaseStagedSealedV1(sealedEntryOfV1(store,staged.pointer.entry),staged.pointer.digest),held=>releasePartitionPinV1(store,held.token),async held=>{
  requireIssuedResourceControlInvocationV1(control,original);return body({[sealedPolicyV1.modeVariable]:"sealed",SEMIO_SEALED_PARTITION_PIN:held.token,SEMIO_SEALED_PARTITION_ROOT:store,SEMIO_SEALED_PARTITION_DIGEST:partitionGroupDigestV1(held.group),SEMIO_SEALED_DOOR_DIGEST:held.group.door.digest,[pinScopePolicyV1.owner]:pinOwnerTokenV1()});
 });}finally{generation.files.clear();generation.listings.clear();generation.kinds.clear();let empty=false;try{empty=withPartitionRootsV1(store,sealedPolicyV1,roots=>roots.length===0);}catch{}if(empty)await rm(store,{recursive:true,force:true});}
}
