import {createHash,randomBytes} from "node:crypto";
import {join} from "node:path";
import {lstat,opendir} from "node:fs/promises";
import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {CompilerAdmissionControl} from "@semio-tech/process/compiler-capacity";
import {acquireResourceLease,checkResourceLeaseControl,type ResourceLease} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {retireArtifactDirectoriesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import {readArtifactPublicationManifestV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/📋️manifest/🟦️.ts";
import {readArtifactBytesV1} from "../../../🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeCallerAuthorityV1,type RepositoryArtifactRequestV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {descriptorEmitterRequestV1,type DescriptorEmitterIntentV1,type DescriptorEmitterPinV1} from "../📋️contract/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {formatStampProtocolV1} from "../../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs";

export type DescriptorEmitterReleaseRequestV1=Readonly<{version:1;id:string;callerSha256:string;platform:DescriptorEmitterIntentV1["platform"]}>;
export type DescriptorEmitterReleaseEvidenceV1=Readonly<Omit<DescriptorEmitterPinV1,"mode">&{mode:"release"}>;
export const descriptorEmitterReleaseHandoffPolicyV1=Object.freeze({...schema.definitions.Protocol.const});

function requestV1(value:unknown):DescriptorEmitterReleaseRequestV1{
 if(validateJsonSchemaSubset(schema.definitions.Request,value,schema).length)throw Error("Closed descriptor emitter release request required");
 return Object.freeze({...value as DescriptorEmitterReleaseRequestV1});
}

function releaseCallerSha256V1(invocation:ScriptInvocation):string{
 const envelope=readIssuedScriptProcessEnvelopeV1(invocation),caller=readNativeCallerAuthorityV1(envelope.capabilities);
 if(caller.original.buildMode!=="release")throw Error("Original release descriptor emitter caller required");
 return createHash("sha256").update(JSON.stringify(envelope.capabilities)).digest("hex");
}

/** 🪪️ Issues one fresh nonce carried only by this admitted release job attempt. */
export function issueDescriptorEmitterReleaseRequestV1(invocation:ScriptInvocation):DescriptorEmitterReleaseRequestV1{
 return requestV1({version:1,id:randomBytes(16).toString("hex"),callerSha256:releaseCallerSha256V1(invocation),platform:process.platform});
}

/** 🧭️ Admits only a request addressed to this same forwarded Original and platform. */
export function requireDescriptorEmitterReleaseRequestV1(value:unknown,invocation:ScriptInvocation):DescriptorEmitterReleaseRequestV1{
 const row=requestV1(value);
 if(row.platform!==process.platform||row.callerSha256!==releaseCallerSha256V1(invocation))throw Error("Descriptor emitter request differs from this Original release caller");
 return row;
}

/** 📮️ Reads the bounded private request supplied to the producer by the live native job. */
export function receivedDescriptorEmitterReleaseRequestV1(environment:NodeJS.ProcessEnv,invocation:ScriptInvocation):DescriptorEmitterReleaseRequestV1|undefined{
 const wire=environment[descriptorEmitterReleaseHandoffPolicyV1.environment];
 if(wire===undefined)return;
 if(Buffer.byteLength(wire)>descriptorEmitterReleaseHandoffPolicyV1.maximumBytes)throw Error("Descriptor emitter release request exceeds its transport extent");
 return requireDescriptorEmitterReleaseRequestV1(JSON.parse(wire),invocation);
}

/** 📁️ Derives the generation from an attempt nonce under the admitted products owner. */
function releaseArtifactRequestV1(productsRoot:string,id:string,platform:DescriptorEmitterIntentV1["platform"]):RepositoryArtifactRequestV1{
 const original=descriptorEmitterRequestV1(productsRoot,{version:1,mode:"release",platform});
 return Object.freeze({...original,owner:original.owner+":"+id,path:join(productsRoot,descriptorEmitterReleaseHandoffPolicyV1.namespace,id)});
}

export function descriptorEmitterReleaseArtifactRequestV1(productsRoot:string,value:DescriptorEmitterReleaseRequestV1):RepositoryArtifactRequestV1{
 const request=requestV1(value);return releaseArtifactRequestV1(productsRoot,request.id,request.platform);
}

function requireReleaseNonceV1(id:string):void{
 if(!/^[a-f0-9]{32}$/u.test(id))throw Error("Exact descriptor emitter nonce required");
}

/** 📇️ Names an existing handoff for verification as a predecessor, without admitting it as a new request. */
export function descriptorEmitterPredecessorArtifactRequestV1(productsRoot:string,id:string):RepositoryArtifactRequestV1{
 requireReleaseNonceV1(id);
 return releaseArtifactRequestV1(productsRoot,id,descriptorEmitterPlatformV1());
}

function descriptorEmitterPlatformV1():DescriptorEmitterIntentV1["platform"]{
 if(process.platform!=="darwin"&&process.platform!=="linux"&&process.platform!=="win32")throw Error("Descriptor emitter platform unsupported");
 return process.platform;
}

/** 🔒️ Names the attempt's custody independently of the shorter artifact reader leases. */
export function descriptorEmitterReleaseLeaseV1(productsRoot:string,id:string):string{
 requireReleaseNonceV1(id);
 return descriptorEmitterReleaseHandoffPolicyV1.leasePrefix+join(productsRoot,descriptorEmitterReleaseHandoffPolicyV1.namespace,id);
}

/** 🧹️ Retires only complete handoffs of this namespace whose lifetime and artifact leases are both free. */
export async function collectDescriptorEmitterReleaseHandoffsV1(productsRoot:string,leaseDirectory:string,control:CompilerAdmissionControl,preservePredecessor?:string):Promise<readonly string[]>{
 if(preservePredecessor!==undefined)requireReleaseNonceV1(preservePredecessor);
 const base=join(productsRoot,descriptorEmitterReleaseHandoffPolicyV1.namespace),retired:string[]=[];
 const root=await lstat(base).catch(error=>{if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;});if(!root)return retired;if(!root.isDirectory()||root.isSymbolicLink())throw Error("Physical descriptor emitter handoff namespace required");
 const entries=await opendir(base);
 let count=0;const started=Date.now();
 for await(const entry of entries){
  checkResourceLeaseControl(control);if(++count>descriptorEmitterReleaseHandoffPolicyV1.maximumCandidates)break;
  if(count%16===0){await control.publish({resource:"descriptor-emitter-handoff:collection",mode:"shared",elapsedMs:Date.now()-started});await control.yieldContinuation();checkResourceLeaseControl(control);}
  if(entry.name===preservePredecessor||!entry.isDirectory()||!/^[a-f0-9]{32}$/u.test(entry.name))continue;
  const resource=descriptorEmitterReleaseLeaseV1(productsRoot,entry.name);let lease:ResourceLease;
  try{lease=await acquireResourceLease({directory:leaseDirectory,resource,mode:"exclusive",signal:control.signal,control,timeoutMs:0});}catch(error){if(error instanceof Error&&error.message===`Resource lease timed out: ${resource}`)continue;throw error;}
  try{
   const directory=join(base,entry.name),file=join(directory,descriptorEmitterReleaseHandoffPolicyV1.file),facts=await lstat(file).catch(()=>undefined);
   if(!facts?.isFile()||facts.isSymbolicLink()||facts.size>descriptorEmitterReleaseHandoffPolicyV1.maximumBytes)continue;
   let reply:unknown;try{reply=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(await readArtifactBytesV1(file,descriptorEmitterReleaseHandoffPolicyV1.maximumBytes,control.signal)));}catch{control.signal.throwIfAborted();continue;}
   if(validateJsonSchemaSubset(schema.definitions.Reply,reply,schema).length)continue;
   const request=(reply as {request:DescriptorEmitterReleaseRequestV1}).request;if(request.id!==entry.name)continue;
   let manifest;try{manifest=await readArtifactPublicationManifestV1(directory,{control,signal:control.signal});}catch{control.signal.throwIfAborted();continue;}
   if(manifest.owner!==descriptorEmitterReleaseArtifactRequestV1(productsRoot,request).owner||!manifest.files.includes(descriptorEmitterReleaseHandoffPolicyV1.file))continue;
   const outcome=await retireArtifactDirectoriesV1([directory],{leaseDirectory,signal:control.signal,control});retired.push(...outcome.retired);
  }finally{lease.release();}
 }
 return Object.freeze(retired);
}

/** 🔏️ Reads the exact request echo and the three actual compiler artifact identities. */
export function readDescriptorEmitterReleaseReplyV1(value:unknown,expected:DescriptorEmitterReleaseRequestV1):DescriptorEmitterReleaseEvidenceV1{
 const {request,evidence}=descriptorEmitterSealedReplyV1(value);
 if(request.id!==expected.id||request.callerSha256!==expected.callerSha256||request.platform!==expected.platform||evidence.platform!==expected.platform)throw Error("Descriptor emitter reply differs from the exact admitted release request");
 return Object.freeze({...evidence});
}

/** 🔎️ Parses only the historical evidence of a published handoff. The older caller receives no authority here. */
export function readDescriptorEmitterPredecessorReplyV1(value:unknown,expectedId:string):DescriptorEmitterReleaseEvidenceV1{
 requireReleaseNonceV1(expectedId);
 const {request,evidence}=descriptorEmitterSealedReplyV1(value);
 if(request.id!==expectedId||request.platform!==descriptorEmitterPlatformV1()||evidence.platform!==request.platform)throw Error("Descriptor emitter predecessor differs from its published identity");
 return Object.freeze({...evidence});
}

function descriptorEmitterSealedReplyV1(value:unknown):Readonly<{request:DescriptorEmitterReleaseRequestV1;evidence:DescriptorEmitterReleaseEvidenceV1}>{
 if(validateJsonSchemaSubset(schema.definitions.Reply,value,schema).length)throw Error("Closed sealed descriptor emitter release reply required");
 return value as Readonly<{request:DescriptorEmitterReleaseRequestV1;evidence:DescriptorEmitterReleaseEvidenceV1}>;
}

/** 🚦️ Accepts a settled provider only after receipt verification, including a structured restart after the seal. */
export function descriptorEmitterReleaseJobAcceptsV1(exit:number,restartExit:number,sealed:boolean):boolean{return sealed&&(exit===0||exit===restartExit);}

/** 🧵️ Carries one accepted producer through this driver's subsequent descriptor stages. */
export function createDescriptorEmitterReleaseJobV1(invocation:ScriptInvocation,id:string,productsRoot:string,leaseDirectory:string,lifetime:CompilerAdmissionControl){
 let selected:DescriptorEmitterReleaseRequestV1|undefined;
 const issued=new Set<DescriptorEmitterReleaseRequestV1>();
 const leases:ResourceLease[]=[];
 return Object.freeze({
  id,
  requests:()=>Object.freeze([...issued]),
  hasSelection:()=>selected!==undefined,
  release:()=>{const failures:unknown[]=[];for(const lease of leases.splice(0))try{lease.release();}catch(error){failures.push(error);}if(failures.length)throw new AggregateError(failures,"Descriptor emitter handoff pin release failed");},
  selected:()=>{
   if(!selected)throw Error("Sealed release descriptor emitter prerequisite required");
   return requireDescriptorEmitterReleaseRequestV1(selected,invocation);
  },
  async attempt(control:CompilerAdmissionControl,verify:(request:DescriptorEmitterReleaseRequestV1)=>Promise<boolean>){
   requireIssuedResourceControlInvocationV1(control,invocation);
   const request=issueDescriptorEmitterReleaseRequestV1(invocation),restart=formatStampProtocolV1().exitCode;
   const lease=await acquireResourceLease({directory:leaseDirectory,resource:descriptorEmitterReleaseLeaseV1(productsRoot,request.id),mode:"shared",signal:lifetime.signal,control:lifetime,timeoutMs:0});
   leases.push(lease);
   issued.add(request);
   return Object.freeze({
    request,
     environment:Object.freeze({[descriptorEmitterReleaseHandoffPolicyV1.environment]:JSON.stringify(request)}),
    async settle(exit:number):Promise<number>{
     requireIssuedResourceControlInvocationV1(control,invocation);
     if(exit!==0&&exit!==restart)return exit;
     const accepted=await verify(request);
     if(!descriptorEmitterReleaseJobAcceptsV1(exit,restart,accepted)){
      if(exit===0)throw Error("Release descriptor emitter exited without a sealed same-request reply");
      return exit;
     }
     selected??=request;
     return 0;
    },
   });
  },
 });
}
