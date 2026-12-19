import {requireDarwinRustBirthAuthorityV1} from "./🎟️authority.ts";
import {createHash} from "node:crypto";
import {lstatSync,opendirSync} from "node:fs";
import {dirname,isAbsolute,join,relative,sep} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {checkResourceLeaseControl,requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1,type ScriptInvocation} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {nativeDirectoryProtocolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🟦️.ts";
import {nativeImageCommitmentAdmitV1,nativeImageCommitmentLayoutFitsV1,nativeImageCommitmentRequestCostBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {nativeImageSeededCreateArgumentsV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageGrowRetryV1,nativeImageSparseAdmissionBytesV1,nativeImageSparseGrowArgumentsV1,nativeImageSparseInitialBytesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {repositoryStrictStorageV1} from "../../../🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../📦️budget/📥️opening/🟦️.ts";
import {repositoryPartitionBaseDirectoryV1} from "../../../📦️budget/🟦️.ts";
import {readNativeStorageReservationPolicyV1,withNativeStorageReadCustodyV1,type NativeStorageReservationV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {NATIVE_STORAGE_SIBLING_V1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {requireDarwinFundedCompilerLayoutV1} from "../📍️layout/🟦️.ts";
import {captureFundedDarwinSubstrateReceiptV1,DARWIN_RUST_SUBSTRATE_RECEIPT_V1,selectFundedDarwinSubstrateV1} from "./🧾️receipt/🟦️.ts";
import fundedReceiptSchema from "./🧾️receipt/🧬️schema/🔣️.json" with {type:"json"};
import {DARWIN_RUST_COMPILER_PARTITION_V1,DARWIN_RUST_COMPILER_SUBSTRATE_V1 as purpose} from "../🟦️.ts";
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

type FundedSelectionV1=Awaited<ReturnType<typeof selectFundedDarwinSubstrateV1>>;
type FundedReceiptV1=Readonly<{selection:FundedSelectionV1;birth:ReceiptV1}>;
type BirthGeometryV1=Pick<RequestV1,"directory"|"leaseDirectory"|"leaseResource"|"filesystemBytes"|"maximumPhysicalBytes">&Readonly<{
 slot:string;observe:()=>string;selection?:FundedSelectionV1;
}>;
/** 🔒️ Holds the accepted host commitment and writes the authenticated funded selection around every durable birth state. */
export type DarwinFundedRustSubstrateBirthPortV1=Readonly<{withReservation(
 request:RequestV1&Readonly<{selection:FundedSelectionV1;receipt:string}>,control:ResourceLeaseControl,
 body:(candidate:Omit<CandidateV1,"publish">&Readonly<{publish:(old:FundedReceiptV1|undefined,next:FundedReceiptV1)=>Promise<void>}>)=>Promise<StagedV1>,
):Promise<StagedV1>}>;

function containsBirthPathV1(parent:string,child:string):boolean{
 const path=relative(parent,child);return path===""||!isAbsolute(path)&&path!==".."&&!path.startsWith(".."+sep);
}

function rustBirthBindingV1(leaseDirectory:string,directory:string){
 const resource=purpose.resourcePrefix+directory;
 return {directory:leaseDirectory,resource,path:resourceLeasePathV1(leaseDirectory,resource)};
}

function birthDirectoryContainsOnlyV1(directory:string,member?:string):boolean{
 const handle=opendirSync(directory,{bufferSize:1});
 try{
  const first=handle.readSync();
  return first===null||first.name===member&&handle.readSync()===null;
 }finally{handle.closeSync();}
}

function freshDirectory(directory:string):string{
 const row=lstatSync(directory,{bigint:true,throwIfNoEntry:false});
 if(row===undefined)return "absent";
 const member=nativeDirectoryProtocolV1().root,root=lstatSync(join(directory,member),{bigint:true,throwIfNoEntry:false});
 if(!row.isDirectory()||row.isSymbolicLink()||!birthDirectoryContainsOnlyV1(directory,member)
  ||root&&(!root.isDirectory()||root.isSymbolicLink()||root.dev!==row.dev||!birthDirectoryContainsOnlyV1(join(directory,member))))throw Error("Empty unpublished Rust partition required");
 return [row.dev,row.ino,root?.ino??"absent"].join(":");
}

function readBacking(value:unknown,request:RequestV1):BackingV1|undefined{
 if(value===undefined)return;
 if(validateJsonSchemaSubset(schema.definitions.Backing,value,schema).length)throw Error("Exact detached APFSX candidate required");
 const backing=value as BackingV1;
 if((backing.filesystemBytes!==request.filesystemBytes&&backing.filesystemBytes!==request.initialBytes)||backing.allocatedBytes>request.maximumPhysicalBytes)throw Error("Reserved detached APFSX geometry required");
 return Object.freeze({identity:backing.identity,format:backing.format,filesystemBytes:backing.filesystemBytes,allocatedBytes:backing.allocatedBytes});
}

/** 🌱️ Stages the authored unfunded fresh Rust partition without changing its in-flight receipt identity. */
export async function stageDarwinRustCompilerSubstrateBirthV1(invocation:ScriptInvocation,control:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1,port:DarwinRustSubstrateBirthPortV1):Promise<StagedV1>{
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control),reservation=repositoryStrictStorageV1(workspace);
 const {directory,leaseDirectory,filesystemBytes,capacityBytes:maximumPhysicalBytes}=reservation;
 if(directory!==repositoryPartitionBaseDirectoryV1(workspace,DARWIN_RUST_COMPILER_PARTITION_V1)||leaseDirectory!==repositoryLeaseDirectoryV1(workspace)
  ||filesystemBytes%purpose.allocationUnitBytes!==0||maximumPhysicalBytes-filesystemBytes!==purpose.allocationUnitBytes)throw Error("Original Rust partition reservation and lease namespace required");
 const binding=rustBirthBindingV1(leaseDirectory,directory);
 const check=()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(writer,binding,control);};
 return stageDarwinRustCompilerSubstrateBirthBodyV1(workspace,control,{
  directory,leaseDirectory,leaseResource:binding.resource,filesystemBytes,maximumPhysicalBytes,slot:join(dirname(directory),protocol.directory),observe:()=>freshDirectory(directory),
 },check,port);
}

async function stageDarwinRustCompilerSubstrateBirthBodyV1(
 workspace:string,control:ResourceLeaseControl,geometry:BirthGeometryV1,check:()=>void,port:DarwinRustSubstrateBirthPortV1,
):Promise<StagedV1>{
 const {directory,leaseDirectory,leaseResource,filesystemBytes,maximumPhysicalBytes,slot,observe,selection}=geometry;
 check();
 if(!nativeImageCommitmentLayoutFitsV1(purpose.platform,maximumPhysicalBytes))throw Error("Declared Rust reservation exceeds the Darwin single-image birth limit");
 const fresh=observe(),sameFresh=()=>{check();if(observe()!==fresh)throw Error("Original fresh Rust partition changed");};
 const request=Object.freeze({purpose:purpose.purpose,directory,leaseDirectory,leaseResource,filesystemBytes,maximumPhysicalBytes,commitmentBytes:nativeImageCommitmentRequestCostBytesV1(maximumPhysicalBytes),
  minimumFreeBytes:nativeImageSparseAdmissionBytesV1(maximumPhysicalBytes),initialBytes:nativeImageSparseInitialBytesV1(filesystemBytes),image:join(slot,protocol.backing),seed:join(slot,protocol.seed)});
 const intentParts=selection===undefined?[workspace,fresh,request]:[workspace,fresh,request,selection];
 const intent=createHash("sha256").update(JSON.stringify(intentParts)).digest("hex");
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
   if(!backing||backing.filesystemBytes!==filesystemBytes||JSON.stringify(backing)!==JSON.stringify(receipt.backing))throw Error("Original detached Rust substrate changed");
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

/** 🪙️ Stages the admitted sibling at its own funded geometry while the original Rust writer and sibling writer both remain held. */
export async function stageFundedDarwinRustCompilerSubstrateBirthV1(
 invocation:ScriptInvocation,control:ResourceLeaseControl,rustWriter:ResourceLeaseWriterProofV1,reservation:NativeStorageReservationV1,
 issuance:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1,port:DarwinFundedRustSubstrateBirthPortV1,
):Promise<Readonly<{staged:StagedV1;observation:Awaited<ReturnType<typeof captureFundedDarwinSubstrateReceiptV1>>}>>{
 const workspace=requireDarwinRustBirthAuthorityV1(invocation,control);
 requireIssuedResourceControlInvocationV1(issuance,invocation);
 requireIssuedResourceControlRefinementV1(issuance,control);
 const policy=readNativeStorageReservationPolicyV1(reservation,issuance),child=reservation.allocation.child;
 if(!child)throw Error("Exact admitted funded compiler child required");
 const {directory,filesystemBytes,maximumPhysicalBytes}=child,leaseDirectory=repositoryLeaseDirectoryV1(workspace);
 const rustDirectory=repositoryPartitionBaseDirectoryV1(workspace,DARWIN_RUST_COMPILER_PARTITION_V1),legacy=dirname(rustDirectory);
 if(policy.leaseDirectory!==leaseDirectory||!Number.isSafeInteger(filesystemBytes)||!Number.isSafeInteger(maximumPhysicalBytes)||
  filesystemBytes<=0||filesystemBytes%purpose.allocationUnitBytes!==0||maximumPhysicalBytes-filesystemBytes!==purpose.allocationUnitBytes)
  throw Error("Exact funded Rust compiler geometry required");
 if(!nativeImageCommitmentLayoutFitsV1(purpose.platform,maximumPhysicalBytes))throw Error("Declared Rust reservation exceeds the Darwin single-image birth limit");
 if(containsBirthPathV1(legacy,directory)||containsBirthPathV1(directory,legacy))throw Error("Funded compiler child overlaps the original Rust partition");
 const mount=join(directory,NATIVE_STORAGE_SIBLING_V1.mountDirectory);
 requireDarwinFundedCompilerLayoutV1({version:1,parentRoot:reservation.backing.root,childDirectory:directory,compilerDirectory:join(mount,"r")});
 const rustBinding=rustBirthBindingV1(leaseDirectory,rustDirectory),binding=rustBirthBindingV1(leaseDirectory,directory);
 const check=()=>{checkResourceLeaseControl(control);requireResourceLeaseWriterProofV1(rustWriter,rustBinding,control);requireResourceLeaseWriterProofV1(writer,binding,control);};
 const observe=()=>{
  const child=lstatSync(directory,{bigint:true}),parent=lstatSync(dirname(directory),{bigint:true}),root=lstatSync(mount,{bigint:true,throwIfNoEntry:false});
  if(!child.isDirectory()||child.isSymbolicLink()||!parent.isDirectory()||parent.isSymbolicLink()||child.dev!==parent.dev||
   root&&(!root.isDirectory()||root.isSymbolicLink()||root.dev!==child.dev||!birthDirectoryContainsOnlyV1(mount)))throw Error("Original detached funded compiler sibling required");
  return [parent.dev,parent.ino,child.ino,root?.ino??"absent"].join(":");
 };
 check();const original=observe(),sameSibling=()=>{check();if(observe()!==original)throw Error("Original detached funded compiler sibling changed");};
 const select={directory,purpose:purpose.purpose};
 const selection=await selectFundedDarwinSubstrateV1(reservation,issuance,control,writer,select);
 sameSibling();
 const readBirth=(raw:unknown):ReceiptV1|undefined=>{
  if(raw===undefined)return undefined;
  if(validateJsonSchemaSubset(fundedReceiptSchema.definitions.Receipt,raw,fundedReceiptSchema).length)throw Error("Exact funded Rust birth receipt required");
  const envelope=raw as FundedReceiptV1;
  if(Object.keys(selection).some(key=>envelope.selection[key as keyof FundedSelectionV1]!==selection[key as keyof FundedSelectionV1]))throw Error("Original funded Rust birth selection required");
  return envelope.birth;
 };
 const envelope=(birth:ReceiptV1):FundedReceiptV1=>Object.freeze({selection,birth});
 const adapter:DarwinRustSubstrateBirthPortV1={withReservation:(request,phase,body)=>port.withReservation(Object.freeze({
  ...request,selection,receipt:join(directory,DARWIN_RUST_SUBSTRATE_RECEIPT_V1.receipt),
 }),phase,owner=>body({
  control:owner.control,check:()=>owner.check(),funding:()=>owner.funding(),
  readReceipt:async()=>readBirth(await owner.readReceipt()),
  publish:(previous,next)=>owner.publish(previous===undefined?undefined:envelope(previous),envelope(next)),
  detachedBacking:()=>owner.detachedBacking(),run:(program,args,signal)=>owner.run(program,args,signal),pause:(ms,signal)=>owner.pause(ms,signal),
 }))};
 const staged=await withNativeStorageReadCustodyV1(reservation,control,2,async recheck=>{
  await recheck();sameSibling();
  const result=await stageDarwinRustCompilerSubstrateBirthBodyV1(workspace,control,{
   directory,leaseDirectory,leaseResource:binding.resource,filesystemBytes,maximumPhysicalBytes,slot:directory,observe,selection,
  },sameSibling,adapter);
  await recheck();sameSibling();return result;
 });
 const observation=await captureFundedDarwinSubstrateReceiptV1(reservation,issuance,control,writer,{...select,intent:staged.intent});
 sameSibling();
 if(observation.allocation!==selection.allocation||observation.backingIdentity!==staged.backing.identity)throw Error("Original funded Rust stage result required");
 return Object.freeze({staged,observation});
}
