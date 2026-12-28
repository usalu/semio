import {createHash,randomBytes} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,openSync,readSync,realpathSync,unlinkSync,writeFileSync,type BigIntStats} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {compileJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {comparePhysicalSourceExtentV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {processRecordAliveV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlDescendantV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {snapshotRequireLeaseV1} from "../🔒️lease/🟦️.ts";
import {snapshotOriginOfRootV1,snapshotReceiptFileOfLaneV1} from "../🧷️origin/🟨️.mjs";
import type {snapshotHoldCutV1} from "../🧊️frozen/🟦️.ts";
import extentSchema from "../🧊️frozen/🗺️extent/🔣️.json" with {type:"json"};
import snapshotPolicy from "../🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.definitions.policy.const,validate=compileJsonSchemaSubset(schema),validateExtent=compileJsonSchemaSubset(extentSchema);
const sha=(data:string|Uint8Array)=>createHash("sha256").update(data).digest("hex"),sameIdentity=(a:BigIntStats,b:BigIntStats|undefined)=>!!b&&a.dev===b.dev&&a.ino===b.ino;
const sameFile=(a:BigIntStats,b:BigIntStats|undefined)=>!!b?.isFile()&&b.nlink===1n&&sameIdentity(a,b)&&a.size===b.size&&a.mtimeNs===b.mtimeNs&&a.ctimeNs===b.ctimeNs;
const anchor=Object.freeze({version:1,entries:[{path:policy.anchor,kind:"file",required:true}]});

/** 🎯️ The exact named release-site selection, never an ambient path or an additional target. */
export function snapshotSiteSelectionV1(args:readonly string[]):Readonly<{target:string;variant:string}>|undefined{
 if(!Array.isArray(args)||args.length<3||args.length>policy.maximumArguments||args[0]!=="repo"||args[1]!=="run"||args.slice(3).some(value=>typeof value!=="string"||!(/^--[a-z][a-z0-9-]*(?:=[a-z0-9-]+)?$/u.test(value)||/^--snapshot=sha256:[a-f0-9]{64}$/u.test(value))))return;
 const match=/^@semio-tech\/framework-os-dev:build-local-site-([a-z0-9]+(?:-[a-z0-9]+)*)-react-release$/u.exec(args[2]??"");
 if(!match||match[1]!.length>64)return;
 return Object.freeze({target:args[2]!,variant:match[1]!});
}

function bounded(path:string,maximum:number):Readonly<{bytes:Buffer;facts:BigIntStats}>|undefined{
 const named=lstatSync(path,{bigint:true,throwIfNoEntry:false});if(!named?.isFile()||named.nlink!==1n||named.size>BigInt(maximum))return;
 const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0));
 try{if(!sameFile(named,fstatSync(fd,{bigint:true})))return;const bytes=Buffer.alloc(Number(named.size));for(let offset=0;offset<bytes.length;){const count=readSync(fd,bytes,offset,bytes.length-offset,offset);if(!count)return;offset+=count}if(sameFile(named,fstatSync(fd,{bigint:true}))&&sameFile(named,lstatSync(path,{bigint:true,throwIfNoEntry:false})))return {bytes,facts:named};}finally{closeSync(fd)}
}

type Issue=Readonly<{base:string;lane:string;release:()=>void;receipt:string;held:ReturnType<typeof snapshotHoldCutV1>;args:readonly string[];sourceDigest:string;origin:string;signal:AbortSignal}>;
/** 🎟️ Issues one revocable site grant only while the controller holds its private lane lease and source manifest. */
export async function issueSnapshotSiteGrantV1(request:Issue):Promise<Readonly<{holder:string;close:()=>void}>|undefined>{
 const selected=snapshotSiteSelectionV1(request.args),{base,lane,release,receipt,held,signal}=request,suffix=snapshotPolicy.storage.lockSuffix;signal.throwIfAborted();
 if(!selected||!/^[A-Za-z0-9][A-Za-z0-9._-]*$/u.test(lane)||resolve(receipt)!==resolve(snapshotReceiptFileOfLaneV1(base,lane)))return;
 const parent=realpathSync(base),root=join(parent,lane),lock=join(parent,lane+suffix),origin=realpathSync(request.origin),lockFacts=lstatSync(lock,{bigint:true,throwIfNoEntry:false});
 if(!lockFacts?.isDirectory()||realpathSync(lock)!==lock||realpathSync(root)!==root)return;
 const owner=snapshotRequireLeaseV1(release,base,lane,suffix),document=bounded(receipt,policy.maximumReceiptBytes),source=document&&snapshotOriginOfRootV1(root,()=>document.bytes.toString("utf8"));
 if(!source||source.digest!==request.sourceDigest||realpathSync(source.liveRoot)!==origin||JSON.parse(document!.bytes.toString("utf8")).consistent!==true)return;
 const measured=await held.physicalExtent({base,lane,release},anchor,source.digest,signal);if(!measured)return;
 const extent=JSON.stringify({version:measured.version,binding:measured.binding,entries:measured.entries}),holder=randomBytes(policy.holderBytes).toString("hex"),path=join(lock,policy.prefix+holder+policy.suffix);
 const grant={version:1,holder,owner,lane,root,origin,sourceDigest:source.digest,receiptDigest:sha(document!.bytes),extentDigest:sha(extent),extent,lockIdentity:[String(lockFacts.dev),String(lockFacts.ino)],target:selected.target};
 if(path.length>256||validate.validate(grant).length)return;
 const check=()=>{signal.throwIfAborted();const current=snapshotRequireLeaseV1(release,base,lane,suffix);return current.generation===owner.generation&&sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))&&sameFile(document!.facts,lstatSync(receipt,{bigint:true,throwIfNoEntry:false}))};
 if(!check())return;
 const fd=openSync(path,constants.O_CREAT|constants.O_EXCL|constants.O_WRONLY,0o600);let facts:BigIntStats|undefined,open=true;
 const close=()=>{if(!open)return;open=false;if(facts&&sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))&&sameIdentity(facts,lstatSync(path,{bigint:true,throwIfNoEntry:false})))unlinkSync(path)};
 try{try{facts=fstatSync(fd,{bigint:true});writeFileSync(fd,JSON.stringify(grant))}finally{closeSync(fd)}if(check())return Object.freeze({holder,close})}catch(error){close();throw error}close();
}

declare const brand:unique symbol;
export type SnapshotSiteSourceV1=Readonly<{readonly [brand]:true}>;
type Scope=Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;root:string;digest:string;check:()=>void;verify:()=>Promise<void>}>;
const scopes=new WeakMap<object,Scope>();

/** 🪪️ Borrows a currently checked source scope only for its Original and issued descendant control. */
export function requireSnapshotSiteSourceV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):Readonly<{sourceRoot:string;sourceDigest:string;verify:()=>Promise<void>}>{
 const scope=value&&typeof value==="object"?scopes.get(value):undefined;if(!scope||scope.invocation!==invocation)throw Error("Live site snapshot source custody required");
 requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlDescendantV1(scope.control,control);checkResourceLeaseControl(scope.control);checkResourceLeaseControl(control);scope.check();
 return Object.freeze({sourceRoot:scope.root,sourceDigest:scope.digest,verify:async()=>{checkResourceLeaseControl(control);await scope.verify();checkResourceLeaseControl(control)}});
}

/** 👁️ Rechecks the parent-issued lease grant and physical anchor while the site consumer runs. */
export async function withSnapshotSiteSourceV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,variant:string,holder:string,body:(value:SnapshotSiteSourceV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);const authority=readNativeCallerAuthorityV1(invocation.capabilities),original=authority.original;
 if(authority.role!=="build-orchestration"||original.buildMode!=="release"||authority.repositoryRoot!==authority.sourceRoot||authority.codeRoot!==authority.repositoryRoot||authority.originalRoot===authority.repositoryRoot||!("selection" in original)||typeof body!=="function"||!/^[a-f0-9]{32}$/u.test(holder))throw Error("Issued snapshot site Original required");
 const selected=snapshotSiteSelectionV1(original.selection);if(!selected||selected.variant!==variant)throw Error("Exact snapshot site target required");
 return borrowSnapshotSiteSourceV1(invocation,control,authority,selected,holder,body);
}

async function borrowSnapshotSiteSourceV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,authority:ReturnType<typeof readNativeCallerAuthorityV1>,selected:Readonly<{target:string;variant:string}>,holder:string,body:(value:SnapshotSiteSourceV1)=>Promise<T>):Promise<T>{
 const root=realpathSync(authority.repositoryRoot),origin=realpathSync(authority.originalRoot),lane=basename(root),base=dirname(root),lock=join(base,lane+snapshotPolicy.storage.lockSuffix),path=join(lock,policy.prefix+holder+policy.suffix),receipt=snapshotReceiptFileOfLaneV1(base,lane);
 if(root!==resolve(authority.repositoryRoot)||origin!==resolve(authority.originalRoot)||basename(base)!==snapshotPolicy.storage.directory)throw Error("Exact snapshot lane required");
 const lockFacts=lstatSync(lock,{bigint:true,throwIfNoEntry:false}),document=bounded(path,policy.maximumBytes),receiptFile=bounded(receipt,policy.maximumReceiptBytes);
 if(!lockFacts?.isDirectory()||realpathSync(lock)!==lock||!document||!receiptFile)throw Error("Live site snapshot grant required");
 const grant=JSON.parse(document.bytes.toString("utf8"));if(validate.validate(grant).length||grant.holder!==holder||grant.root!==root||grant.origin!==origin||grant.lane!==lane||grant.target!==selected.target||grant.lockIdentity[0]!==String(lockFacts.dev)||grant.lockIdentity[1]!==String(lockFacts.ino)||grant.receiptDigest!==sha(receiptFile.bytes)||grant.extentDigest!==sha(grant.extent))throw Error("Exact site snapshot grant required");
 const source=snapshotOriginOfRootV1(root,()=>receiptFile.bytes.toString("utf8")),extent=JSON.parse(grant.extent);
 if(!source||source.digest!==grant.sourceDigest||realpathSync(source.liveRoot)!==origin||JSON.parse(receiptFile.bytes.toString("utf8")).consistent!==true||validateExtent.validate(extent).length||extent.binding.lane!==lane||extent.entries.length!==1||extent.entries[0].path!==policy.anchor||extent.entries[0].kind!=="file"||extent.entries[0].present!==true)throw Error("Exact site snapshot evidence required");
 const ownerPaths=["owner","started-at","generation"].map(name=>join(lock,name)),owners=ownerPaths.map(name=>bounded(name,1024));if(owners.some(value=>!value))throw Error("Live snapshot lease owner required");
 const check=()=>{
  checkResourceLeaseControl(control);
  if(!sameIdentity(lockFacts,lstatSync(lock,{bigint:true,throwIfNoEntry:false}))||!sameFile(document.facts,lstatSync(path,{bigint:true,throwIfNoEntry:false}))||!sameFile(receiptFile.facts,lstatSync(receipt,{bigint:true,throwIfNoEntry:false}))||owners.some((item,index)=>!sameFile(item!.facts,lstatSync(ownerPaths[index]!,{bigint:true,throwIfNoEntry:false})))||owners[0]!.bytes.toString()!==String(grant.owner.pid)||owners[1]!.bytes.toString()!==String(grant.owner.startMs)||owners[2]!.bytes.toString()!==grant.owner.generation||!processRecordAliveV1(grant.owner.pid,grant.owner.startMs))throw Error("Site snapshot lease changed");
 };
 const verifyPhysical=async()=>{check();if(!await comparePhysicalSourceExtentV1(root,root,extent.entries,control.signal,check))throw Error("Site snapshot anchor changed");check()};
 await verifyPhysical();let active=true;const verify=async()=>{if(!active)throw Error("Live site snapshot source custody required");await verifyPhysical();if(!active)throw Error("Live site snapshot source custody required")};
 const token=Object.freeze({}) as SnapshotSiteSourceV1;scopes.set(token,{invocation,control,root,digest:grant.sourceDigest,check,verify});
 try{const result=await body(token);await verify();return result}finally{active=false;scopes.delete(token)}
}

declare const producerBrand:unique symbol;
export type SnapshotProducerSourceV1=Readonly<{readonly [producerBrand]:true}>;
type ProducerScope=Readonly<{invocation:ScriptInvocation;control:ResourceLeaseControl;binding:import("../../🕸️graph/📌️retained/🎫️projection/🟦️.ts").GraphProjectionBindingV1;verify:()=>Promise<void>}>;
const producerScopes=new WeakMap<object,ProducerScope>();
/** 🪪️ Borrows only the exact live per-producer source and retained graph scope. */
export function requireSnapshotProducerSourceV1(invocation:ScriptInvocation,value:unknown,control:ResourceLeaseControl):Readonly<{binding:ProducerScope["binding"];verify:()=>Promise<void>}>{
 const scope=value&&typeof value==="object"?producerScopes.get(value):undefined;if(!scope||scope.invocation!==invocation)throw Error("Live producer source custody required");requireIssuedResourceControlInvocationV1(control,invocation);requireIssuedResourceControlDescendantV1(scope.control,control);checkResourceLeaseControl(scope.control);checkResourceLeaseControl(control);return Object.freeze({binding:scope.binding,verify:async()=>{checkResourceLeaseControl(control);await scope.verify();checkResourceLeaseControl(control)}});
}
/** 🔐️ Receives the separate task marker, its source lease and the retained graph under one scope. */
export async function withSnapshotProducerSourceV1<T>(invocation:ScriptInvocation,control:ResourceLeaseControl,body:(token:SnapshotProducerSourceV1,graph:import("../../🕸️graph/📋️model/🟦️.ts").BuildGraphV1)=>Promise<T>):Promise<T>{
 requireIssuedResourceControlInvocationV1(control,invocation);const authority=readNativeCallerAuthorityV1(invocation.capabilities),original=authority.original,reference=(original as {producerSourceGrant?:{version:number;holder:string;sourceHolder:string;target:string;producer:string};graphReadProof?:{version:1;holder:string}}).producerSourceGrant,graphReference=(original as {graphReadProof?:{version:1;holder:string}}).graphReadProof;
 if(!reference||reference.version!==1||!graphReference||typeof body!=="function")throw Error("Issued producer source and graph required");
 const selected=snapshotSiteSelectionV1(["repo","run",reference.target]);if(!selected)throw Error("Exact producer site selection required");
 const {withSnapshotProducerGrantRecordV1}=await import("../🪪️producer-grant/🟦️.ts"),{withGraphReadProofGraphV1}=await import("../../🕸️graph/📌️retained/🎫️projection/🕸️graph.ts");
 return withSnapshotProducerGrantRecordV1(invocation,control,async(marker,markerCheck)=>borrowSnapshotSiteSourceV1(invocation,control,authority,selected,reference.sourceHolder,async token=>{const source=requireSnapshotSiteSourceV1(invocation,token,control);if(marker.binding.sourceRoot!==source.sourceRoot||marker.binding.sourceDigest!==source.sourceDigest||marker.binding.sourceHolder!==reference.sourceHolder||marker.binding.taskId!==reference.producer)throw Error("Producer source differs from held snapshot");
  const sourceCheck=async()=>{await markerCheck();await source.verify()};return withGraphReadProofGraphV1(marker.binding,graphReference,control,sourceCheck,async(graph,graphCheck)=>{let live=true;const verify=async()=>{if(!live)throw Error("Live producer source custody required");await graphCheck();if(!live)throw Error("Live producer source custody required")};await verify();const producer=Object.freeze({}) as SnapshotProducerSourceV1;producerScopes.set(producer,{invocation,control,binding:marker.binding,verify});try{const result=await body(producer,graph);await verify();return result}finally{live=false;producerScopes.delete(producer)}});
 }));
}

export const SNAPSHOT_SITE_GRANT_ENVIRONMENT_V1=policy.environment;
