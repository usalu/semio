import {createHash} from "node:crypto";
import {lstatSync,readdirSync} from "node:fs";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {readIssuedScriptProcessEnvelopeV1,requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {nativeImageCommitmentAdmitV1,nativeImageCommitmentLayoutFitsV1,nativeImageCommitmentRequestCostBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {nativeImageSeededCreateArgumentsV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseInitialBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {isToolsSetupAllV1} from "../../../../../../🏗️build/🧰️tool-setup/🎯️role-scope/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../../../📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../📦️budget/📥️opening/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../📦️budget/🟦️.ts";
import {DARWIN_RUST_COMPILER_SUBSTRATE_V1 as purpose} from "../🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;
type BackingV1=Readonly<{identity:string;format:typeof protocol.format;filesystemBytes:number;allocatedBytes:number}>;
type StagedV1=Readonly<{version:1;intent:string;state:"staged";backing:BackingV1}>;
type ReceiptV1=Readonly<{version:1;intent:string;state:"armed"}>|Readonly<{version:1;intent:string;state:"seeded";backing:BackingV1}>|StagedV1;
type RequestV1=Readonly<{purpose:typeof purpose.purpose;directory:string;leaseDirectory:string;leaseResource:string;filesystemBytes:number;maximumPhysicalBytes:number;
 commitmentBytes:number;minimumFreeBytes:number;initialBytes:number;image:string;seed:string}>;
type CandidateV1=Readonly<{
 control:ResourceLeaseControl;check:()=>void;
 funding:()=>Readonly<{hostFreeBytes:number;ceilingBytes:number;committedBytes:number}>;
 readReceipt:()=>Promise<unknown>;publish:(old:ReceiptV1|undefined,next:ReceiptV1)=>Promise<void>;
 detachedBacking:()=>Promise<unknown>;
 run:(program:string,args:readonly string[],signal:AbortSignal)=>Promise<void>;pause:(milliseconds:number,signal:AbortSignal)=>Promise<void>;
}>;
/** 🔌️ Holds the accepted host commitment, private seed and candidate namespace through one staging attempt. */
export type DarwinRustSubstrateBirthPortV1=Readonly<{withReservation(request:RequestV1,control:ResourceLeaseControl,body:(candidate:CandidateV1)=>Promise<StagedV1>):Promise<StagedV1>}>;

function freshDirectory(directory:string):string{
 const row=lstatSync(directory,{bigint:true,throwIfNoEntry:false});
 if(row===undefined)return "absent";
 const member=nativeDirectoryProtocolV1().root,names=readdirSync(directory),root=lstatSync(join(directory,member),{bigint:true,throwIfNoEntry:false});
 if(!row.isDirectory()||row.isSymbolicLink()||names.some(name=>name!==member)
  ||root&&(!root.isDirectory()||root.isSymbolicLink()||root.dev!==row.dev||readdirSync(join(directory,member)).length))throw Error("Empty unpublished Rust partition required");
 return row.dev+":"+row.ino;
}

function readBacking(value:unknown,request:RequestV1):BackingV1|undefined{
 if(value===undefined)return;
 if(validateJsonSchemaSubset(schema.definitions.Backing,value,schema).length)throw Error("Exact detached APFSX candidate required");
 const backing=value as BackingV1;
 if((backing.filesystemBytes!==request.filesystemBytes&&backing.filesystemBytes!==request.initialBytes)||backing.allocatedBytes>request.maximumPhysicalBytes)throw Error("Reserved detached APFSX geometry required");
 return Object.freeze({identity:backing.identity,format:backing.format,filesystemBytes:backing.filesystemBytes,allocatedBytes:backing.allocatedBytes});
}

/** 🌱️ Stages a detached case-sensitive birth for an explicitly authorized fresh Rust partition.
 * @see ./🧬️schema/🔣️.json */
export async function stageDarwinRustCompilerSubstrateBirthV1(invocation:ScriptInvocation,control:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1,port:DarwinRustSubstrateBirthPortV1):Promise<StagedV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);
 const authority=readNativeCallerAuthorityV1(readIssuedScriptProcessEnvelopeV1(invocation).capabilities),workspace=authority.repositoryRoot;
 if(process.platform!==purpose.platform||authority.role!=="build-orchestration"||!("arguments"in authority.original)||!isToolsSetupAllV1(authority.original.arguments[0]==="repo"?authority.original.arguments.slice(1):authority.original.arguments))
  throw Error("Exact Darwin Rust partition setup authority required");
 const reservation=repositoryStrictStorageV1(workspace),{directory,leaseDirectory,filesystemBytes,capacityBytes:maximumPhysicalBytes}=reservation,leaseResource=purpose.resourcePrefix+directory;
 if(directory!==repositoryPartitionBaseDirectoryV1(workspace,purpose.partition)||leaseDirectory!==repositoryLeaseDirectoryV1(workspace)
  ||filesystemBytes%purpose.allocationUnitBytes!==0||maximumPhysicalBytes-filesystemBytes!==purpose.allocationUnitBytes)throw Error("Original Rust partition reservation and lease namespace required");
 const binding={directory:leaseDirectory,resource:leaseResource,path:resourceLeasePathV1(leaseDirectory,leaseResource)};
 const check=()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(writer,binding,control);};
 check();
 if(!nativeImageCommitmentLayoutFitsV1(purpose.platform,maximumPhysicalBytes))throw Error("Declared Rust reservation exceeds the Darwin single-image birth limit");
 const fresh=freshDirectory(directory),slot=join(dirname(directory),protocol.directory),sameFresh=()=>{check();if(freshDirectory(directory)!==fresh)throw Error("Original fresh Rust partition changed");};
 const request=Object.freeze({purpose:purpose.purpose,directory,leaseDirectory,leaseResource,filesystemBytes,maximumPhysicalBytes,commitmentBytes:nativeImageCommitmentRequestCostBytesV1(maximumPhysicalBytes),
  minimumFreeBytes:nativeImageSparseAdmissionBytesV1(maximumPhysicalBytes),initialBytes:nativeImageSparseInitialBytesV1(filesystemBytes),image:join(slot,protocol.backing),seed:join(slot,protocol.seed)});
 const intent=createHash("sha256").update(JSON.stringify([workspace,fresh,request])).digest("hex");
 let active=true,started=false,issued:StagedV1|undefined;
 try{
 const reported=await port.withReservation(request,control,async owner=>{
  if(!active||started)throw Error("One live Rust birth reservation required");
  started=true;
  requireIssuedResourceControlRefinementV1(control,owner.control);
  const verify=()=>{if(!active)throw Error("Live Rust birth reservation required");sameFresh();checkResourceLeaseControl(owner.control);owner.check();};
  const requireFunding=()=>{verify();const {hostFreeBytes,ceilingBytes,committedBytes}=owner.funding();
   if([hostFreeBytes,ceilingBytes,committedBytes].some(bytes=>!Number.isSafeInteger(bytes)||bytes<0)||hostFreeBytes<request.minimumFreeBytes
    ||!nativeImageCommitmentAdmitV1({ceilingBytes,committedBytes,requestBytes:request.commitmentBytes}).admitted)throw Error("Reserved host space for detached Rust substrate required");};
  verify();const current=await owner.readReceipt();verify();
  if(current!==undefined&&(validateJsonSchemaSubset(schema.definitions.Receipt,current,schema).length||(current as ReceiptV1).intent!==intent
   ||(current as ReceiptV1).state==="armed"&&Object.hasOwn(current as object,"backing")))throw Error("Original staged Rust birth receipt required");
  let receipt=current===undefined?undefined:Object.freeze(structuredClone(current as ReceiptV1));
  if(receipt&&receipt.state!=="armed")readBacking(receipt.backing,request);
  const publish=async(next:ReceiptV1)=>{verify();await owner.publish(receipt,next);verify();const read=await owner.readReceipt();verify();
   if(JSON.stringify(read)!==JSON.stringify(next))throw Error("Durable staged Rust receipt required");receipt=next;};
  let backing=readBacking(await owner.detachedBacking(),request);verify();
  if(!receipt){
   if(backing)throw Error("Unowned Rust substrate candidate");
   requireFunding();
   await publish(Object.freeze({version:1,intent,state:"armed"}));
  }else if(receipt.state==="staged"){
   if(!backing||JSON.stringify(backing)!==JSON.stringify(receipt.backing))throw Error("Original detached Rust substrate changed");
   return issued=Object.freeze({...receipt,backing});
  }else if(receipt.state==="seeded"&&backing?.identity!==receipt.backing.identity){
   throw Error("Original detached Rust seed changed");
  }
  const run=async(args:readonly string[])=>{requireFunding();await owner.run(nativeImageHdiutilProgramV1,args,owner.control.signal);verify();};
  if(!backing){
   await run(nativeImageSeededCreateArgumentsV1(filesystemBytes,request.image,request.seed));
   backing=readBacking(await owner.detachedBacking(),request);verify();
  }
  if(!backing)throw Error("Detached Rust substrate backing required before seal");
  if(receipt?.state==="armed")await publish(Object.freeze({version:1,intent,state:"seeded",backing}));
  if(backing.filesystemBytes!==filesystemBytes){
   const grow=nativeImageSparseGrowArgumentsV1(filesystemBytes,request.image),identity=backing.identity;
   if(!grow)throw Error("Declared Rust substrate size required");
   await nativeImageGrowRetryV1(()=>run(grow),milliseconds=>owner.pause(milliseconds,owner.control.signal));
   backing=readBacking(await owner.detachedBacking(),request);verify();
   if(backing?.identity!==identity||backing.filesystemBytes!==filesystemBytes)throw Error("Original fully sized Rust substrate required");
  }
  const staged=Object.freeze({version:1,intent,state:"staged",backing} as const);
  await publish(staged);return issued=staged;
 });
 check();
 if(!issued||reported!==issued)throw Error("Original reserved Rust stage result required");
 return issued;
 }finally{active=false;}
}
