import {basename,dirname} from "node:path";
import {comparePhysicalSourceExtentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {processRecordAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requirePublishedArtifactGenerationV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import extentSchema from "../🧊️frozen/🗺️extent/🔣️.json" with {type:"json"};
import {createHash,randomBytes} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,openSync,readSync,realpathSync,unlinkSync,writeFileSync,type BigIntStats} from "node:fs";
import {join,resolve} from "node:path";
import {compileJsonSchemaSubset,validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {snapshotRequireLeaseV1} from "../🔒️lease/🟦️.ts";
import {snapshotOriginOfRootV1,snapshotReceiptFileOfLaneV1} from "../🧷️origin/🟨️.mjs";
import {snapshotSiteSelectionV1} from "../🪪️site-grant/🟦️.ts";
import type {snapshotHoldCutV1} from "../🧊️frozen/🟦️.ts";
import snapshotPolicy from "../🔣️.json" with {type:"json"};
import {recordTaskPublishedGenerationV1,withTaskGenerationReceiptSetV1,type TaskGenerationReceiptReferenceV1} from "../../🔧️tools/🐙️semio/🏁️scheduler/🎫️generation/📬️receipts/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
const policy=schema.definitions.policy.const,validate=compileJsonSchemaSubset(schema),sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex"),sameIdentity=(a:BigIntStats,b:BigIntStats|undefined)=>!!b&&a.dev===b.dev&&a.ino===b.ino,sameFile=(a:BigIntStats,b:BigIntStats|undefined)=>!!b?.isFile()&&b.nlink===1n&&sameIdentity(a,b)&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
function bounded(path:string,maximum:number):Readonly<{bytes:Buffer;facts:BigIntStats}>|undefined{
 const named=lstatSync(path,{bigint:true,throwIfNoEntry:false});if(!named?.isFile()||named.nlink!==1n||named.size>BigInt(maximum))return;
 const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 try{if(!sameFile(named,fstatSync(fd,{bigint:true})))return;const bytes=Buffer.alloc(Number(named.size));for(let offset=0;offset<bytes.length;){const count=readSync(fd,bytes,offset,bytes.length-offset,offset);if(!count)return;offset+=count}if(sameFile(named,fstatSync(fd,{bigint:true}))&&sameFile(named,lstatSync(path,{bigint:true,throwIfNoEntry:false})))return {bytes,facts:named};}finally{closeSync(fd)}
}
type Issue=Readonly<{base:string;lane:string;release:()=>void;receipt:string;held:ReturnType<typeof snapshotHoldCutV1>;args:readonly string[];sourceDigest:string;origin:string;signal:AbortSignal}>;
/** 🎟️ Issues a separate Flow producer reference under the actual held parent snapshot lease. */
export async function issueSnapshotFlowGrantV1(request:Issue):Promise<Readonly<{holder:string;close:()=>void}>|undefined>{
 const selected=snapshotSiteSelectionV1(request.args),{base,lane,release,receipt,held,signal}=request,suffix=snapshotPolicy.storage.lockSuffix;signal.throwIfAborted();
 if(!selected||!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(lane)||resolve(receipt)!==resolve(snapshotReceiptFileOfLaneV1(base,lane)))return;
 const parent=realpathSync(base),root=join(parent,lane),lock=join(parent,lane+suffix),origin=realpathSync(request.origin),lockFacts=lstatSync(lock,{bigint:true,throwIfNoEntry:false});
 if(!lockFacts?.isDirectory()||realpathSync(lock)!==lock||realpathSync(root)!==root)return;
 const owner=snapshotRequireLeaseV1(release,base,lane,suffix),document=bounded(receipt,policy.maximumReceiptBytes),source=document&&snapshotOriginOfRootV1(root,()=>document.bytes.toString("utf8"));
 if(!source||source.digest!==request.sourceDigest||realpathSync(source.liveRoot)!==origin||JSON.parse(document!.bytes.toString("utf8")).consistent!==true)return;
 const measured=await held.physicalExtent({base,lane,release},{version:1,entries:[{path:policy.anchor,kind:"file",required:true}]},source.digest,signal);if(!measured)return;
 const extent=JSON.stringify({version:measured.version,binding:measured.binding,entries:measured.entries}),holder=randomBytes(policy.holderBytes).toString("hex"),path=join(lock,policy.prefix+holder+policy.suffix);
 const grant={version:1,holder,owner,lane,root,origin,sourceDigest:source.digest,receiptDigest:sha(document!.bytes),extentDigest:sha(extent),extent,lockIdentity:[String(lockFacts.dev),String(lockFacts.ino)],target:selected.target,producer:schema.properties.producer.const};
 if(path.length>256||validate.validate(grant).length)return;
 const check=()=>{signal.throwIfAborted();const current=snapshotRequireLeaseV1(release,base,lane,suffix);return current.generation===owner.generation&&sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))&&sameFile(document!.facts,lstatSync(receipt,{bigint:true,throwIfNoEntry:false}))};
 if(!check())return;
 const fd=openSync(path,constants.O_CREAT|constants.O_EXCL|constants.O_WRONLY,0o600);let facts:BigIntStats|undefined,open=true;
 const close=()=>{if(!open)return;open=false;if(facts&&sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))&&sameIdentity(facts,lstatSync(path,{bigint:true,throwIfNoEntry:false})))unlinkSync(path)};
 try{try{facts=fstatSync(fd,{bigint:true});writeFileSync(fd,JSON.stringify(grant))}finally{closeSync(fd)}if(check())return Object.freeze({holder,close})}catch(error){close();throw error}close();
}
export const SNAPSHOT_FLOW_GRANT_ENVIRONMENT_V1=policy.environment;

declare const flowSourceBrand:unique symbol;
export type SnapshotFlowSourceV1=Readonly<{readonly [flowSourceBrand]:true}>;
type Scope=Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;root:string;digest:string;receiptPath:string;check:()=>void;verify:()=>Promise<void>}>;
const scopes=new WeakMap<object,Scope>(),validateExtent=compileJsonSchemaSubset(extentSchema);

/** 🪪️ Borrows the live Flow-specific source scope only under its Original and issued descendant control. */
export function requireSnapshotFlowSourceV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):Readonly<{sourceRoot:string;sourceDigest:string;verify:()=>Promise<void>}>{
 const scope=value&&typeof value==="object"?scopes.get(value):undefined;if(!scope||scope.invocation!==invocation)throw Error("Live Flow snapshot source custody required");
 requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlDescendantV1(scope.control,control);checkResourceLeaseControl(scope.control);checkResourceLeaseControl(control);scope.check();
 return Object.freeze({sourceRoot:scope.root,sourceDigest:scope.digest,verify:async()=>{checkResourceLeaseControl(control);await scope.verify();checkResourceLeaseControl(control)}});
}

/** 👁️ Rechecks the distinct Flow grant, controller lease and physical snapshot anchor. */
export async function withSnapshotFlowSourceV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,holder:string,body:(value:SnapshotFlowSourceV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);const authority=readNativeCallerAuthorityV1(invocation.capabilities),original=authority.original,reference=(original as {flowSourceGrant?:{version:number;holder:string;target:string;producer:string}}).flowSourceGrant;
 if(authority.role!=="build-orchestration"||original.buildMode!=="release"||authority.repositoryRoot!==authority.sourceRoot||authority.codeRoot!==authority.repositoryRoot||authority.originalRoot===authority.repositoryRoot||!("selection" in original)||typeof body!=="function"||!/^[a-f0-9]{32}$/u.test(holder)||reference?.version!==1||reference.holder!==holder||reference.producer!==schema.properties.producer.const)throw Error("Issued Flow snapshot Original required");
 const selected=snapshotSiteSelectionV1(original.selection);if(!selected||selected.target!==reference.target)throw Error("Exact Flow parent site selection required");
 const root=realpathSync(authority.repositoryRoot),origin=realpathSync(authority.originalRoot),lane=basename(root),base=dirname(root),lock=join(base,lane+snapshotPolicy.storage.lockSuffix),path=join(lock,policy.prefix+holder+policy.suffix),receipt=snapshotReceiptFileOfLaneV1(base,lane);
 if(root!==resolve(authority.repositoryRoot)||origin!==resolve(authority.originalRoot)||basename(base)!==snapshotPolicy.storage.directory)throw Error("Exact snapshot lane required");
 const lockFacts=lstatSync(lock,{bigint:true,throwIfNoEntry:false}),document=bounded(path,policy.maximumBytes),receiptFile=bounded(receipt,policy.maximumReceiptBytes);
 if(!lockFacts?.isDirectory()||realpathSync(lock)!==lock||!document||!receiptFile)throw Error("Live Flow snapshot grant required");
 const grant=JSON.parse(document.bytes.toString("utf8"));if(validate.validate(grant).length||grant.holder!==holder||grant.root!==root||grant.origin!==origin||grant.lane!==lane||grant.target!==selected.target||grant.producer!==reference.producer||grant.lockIdentity[0]!==String(lockFacts.dev)||grant.lockIdentity[1]!==String(lockFacts.ino)||grant.receiptDigest!==sha(receiptFile.bytes)||grant.extentDigest!==sha(grant.extent))throw Error("Exact Flow snapshot grant required");
 const source=snapshotOriginOfRootV1(root,()=>receiptFile.bytes.toString("utf8")),extent=JSON.parse(grant.extent);
 if(!source||source.digest!==grant.sourceDigest||realpathSync(source.liveRoot)!==origin||JSON.parse(receiptFile.bytes.toString("utf8")).consistent!==true||validateExtent.validate(extent).length||extent.binding.lane!==lane||extent.entries.length!==1||extent.entries[0].path!==policy.anchor||extent.entries[0].kind!=="file"||extent.entries[0].present!==true)throw Error("Exact Flow snapshot evidence required");
 const ownerPaths=["owner","started-at","generation"].map(name=>join(lock,name)),owners=ownerPaths.map(name=>bounded(name,1024));if(owners.some(value=>!value))throw Error("Live snapshot lease owner required");
 const check=()=>{checkResourceLeaseControl(control);if(!sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))||!sameFile(document.facts,lstatSync(path,{bigint:true,throwIfNoEntry:false}))||!sameFile(receiptFile.facts,lstatSync(receipt,{bigint:true,throwIfNoEntry:false}))||owners.some((item,index)=>!sameFile(item!.facts,lstatSync(ownerPaths[index]!,{bigint:true,throwIfNoEntry:false})))||owners[0]!.bytes.toString()!==String(grant.owner.pid)||owners[1]!.bytes.toString()!==String(grant.owner.startMs)||owners[2]!.bytes.toString()!==grant.owner.generation||!processRecordAliveV1(grant.owner.pid,grant.owner.startMs))throw Error("Flow snapshot lease changed");};
 const verifyPhysical=async()=>{check();if(!await comparePhysicalSourceExtentV1(root,root,extent.entries,control.signal,check))throw Error("Flow snapshot anchor changed");check()};
 await verifyPhysical();let active=true;const verify=async()=>{if(!active)throw Error("Live Flow snapshot source custody required");await verifyPhysical();if(!active)throw Error("Live Flow snapshot source custody required")};
 const token=Object.freeze({}) as SnapshotFlowSourceV1;scopes.set(token,{invocation,control,root,digest:grant.sourceDigest,receiptPath:path,check,verify});
 try{const result=await body(token);await verify();return result}finally{active=false;scopes.delete(token)}
}

type FlowReceiptBinding=Readonly<{producer:string;graph:string;outputs:readonly Readonly<{path:string;owner:string}>[]}>;
type FlowReceiptIdentity=Readonly<{device:string;inode:string}>;
const canonicalFlowReceipt=(digest:string,binding:FlowReceiptBinding)=>({version:1,sourceDigest:digest,binding:{producer:binding.producer,graph:binding.graph,outputs:binding.outputs.map(output=>({path:output.path,owner:output.owner}))}});
const flowReceiptPath=(scope:Scope,binding:FlowReceiptBinding)=>join(dirname(scope.receiptPath),"fr-"+sha(scope.receiptPath+JSON.stringify(canonicalFlowReceipt(scope.digest,binding))).slice(0,32));
/** 🎟️ Holds the exact Flow generation receipt only for the dispatched child. */
export async function withSnapshotFlowReceiptV1<T extends Readonly<{exitCode:number}>>(invocation:ScriptInvocation,source:SnapshotFlowSourceV1,control:ResourceLeaseControl,binding:FlowReceiptBinding,body:(receipt:FlowReceiptIdentity,publication:TaskGenerationReceiptReferenceV1)=>Promise<T>){
 const proof=requireSnapshotFlowSourceV1(invocation,source,control),scope=scopes.get(source)!;if(typeof body!=="function")throw Error("Exact Flow receipt scope required");
 const value=canonicalFlowReceipt(scope.digest,binding),text=JSON.stringify(value),path=flowReceiptPath(scope,binding);if(path.length>256)throw Error("Exact Flow receipt path required");if(validateJsonSchemaSubset(schema.definitions.FlowReceipt,value,schema).length||Buffer.byteLength(text)>policy.maximumReceiptBytes)throw Error("Exact Flow receipt binding required");
 await proof.verify();const fd=openSync(path,constants.O_CREAT|constants.O_EXCL|constants.O_WRONLY|(constants.O_NOFOLLOW??0),0o600);let facts:BigIntStats|undefined;
 try{try{facts=fstatSync(fd,{bigint:true});writeFileSync(fd,text)}finally{closeSync(fd)}const receipt=Object.freeze({device:String(facts.dev),inode:String(facts.ino)});await requireSnapshotFlowReceiptV1(invocation,source,control,binding,receipt);
  const result=await withTaskGenerationReceiptSetV1(invocation,control,dirname(path),binding,async references=>{
   if(references.length!==1)throw Error("Exactly one Flow publication receipt required");
   return body(receipt,references[0]!);
  });
  await requireSnapshotFlowReceiptV1(invocation,source,control,binding,receipt);return result
 }finally{if(facts&&sameIdentity(facts,lstatSync(path,{bigint:true,throwIfNoEntry:false})))unlinkSync(path)}
}
/** 🔐️ Verifies the physical receipt and exact generation while source custody remains live. */
export async function requireSnapshotFlowReceiptV1(invocation:ScriptInvocation,source:SnapshotFlowSourceV1,control:ResourceLeaseControl,binding:FlowReceiptBinding,receipt:FlowReceiptIdentity):Promise<void>{
 const proof=requireSnapshotFlowSourceV1(invocation,source,control),scope=scopes.get(source)!;await proof.verify();const path=flowReceiptPath(scope,binding),file=bounded(path,policy.maximumReceiptBytes);if(!file||!receipt||String(file.facts.dev)!==receipt.device||String(file.facts.ino)!==receipt.inode)throw Error("Live Flow receipt identity required");let value:unknown;try{value=JSON.parse(file.bytes.toString("utf8"))}catch{throw Error("Exact Flow receipt required")};if(validateJsonSchemaSubset(schema.definitions.FlowReceipt,value,schema).length||JSON.stringify(canonicalFlowReceipt((value as {sourceDigest:string}).sourceDigest,(value as {binding:FlowReceiptBinding}).binding))!==JSON.stringify(canonicalFlowReceipt(scope.digest,binding)))throw Error("Exact Flow receipt binding required");await proof.verify();if(!sameFile(file.facts,lstatSync(path,{bigint:true,throwIfNoEntry:false})))throw Error("Flow receipt changed");
}

/** 🧾 Records the selected Flow output while its source and publication are both held. */
export async function recordSnapshotFlowGenerationV1(invocation:ScriptInvocation,source:SnapshotFlowSourceV1,control:ResourceLeaseControl,binding:FlowReceiptBinding,receipt:FlowReceiptIdentity,publicationReceipt:TaskGenerationReceiptReferenceV1,publication:unknown):Promise<void>{
 await requireSnapshotFlowReceiptV1(invocation,source,control,binding,receipt);
 const generation=requirePublishedArtifactGenerationV1(publication,invocation),[expected]=binding.outputs;
 if(binding.outputs.length!==1||!expected||expected.path!==generation.path||expected.owner!==generation.owner)throw Error("Exact Flow publication owner required");
 await recordTaskPublishedGenerationV1(invocation,control,dirname(scopes.get(source)!.receiptPath),publicationReceipt,publication);
 await requireSnapshotFlowReceiptV1(invocation,source,control,binding,receipt);
}
