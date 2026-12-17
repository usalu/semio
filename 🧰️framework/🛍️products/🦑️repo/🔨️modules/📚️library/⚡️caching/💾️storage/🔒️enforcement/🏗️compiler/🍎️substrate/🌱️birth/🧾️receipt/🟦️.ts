import {createHash} from "node:crypto";
import {closeSync,constants,fstatSync,lstatSync,openSync,type BigIntStats} from "node:fs";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📄️retirement-file/🟦️.ts";
import {nativeImageCommitmentLayoutFitsV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧮️commitment/🟦️.ts";
import {nativeStorageBackingFilenameV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import {nativeStorageFundedChildChargeV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🟦️.ts";
import funding from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/🧬️schema/🔣️.json" with {type:"json"};
import {readNativeStorageReservationPolicyV1,withNativeStorageReadCustodyV1,type NativeStorageReservationV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {nativeStorageSiblingParentDirectoryV1,requireNativeStorageSiblingV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
import {requireResourceLeaseWriterProofV1,resourceLeasePathV1,type ResourceLeaseControl,type ResourceLeaseWriterProofV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import birth from "../🧬️schema/🔣️.json" with {type:"json"};
import substrate from "../../🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const protocol=schema.definitions.Protocol.const;
const birthProtocol=birth.definitions.Protocol.const;
const substrateProtocol=substrate.definitions.Protocol.const;
/** 🧾️ Names the one funded compiler-state child that can hold this receipt. */
const metadataBytes=funding.definitions.FundedFactoryProtocol.const.minimumMetadataBytes;
export const DARWIN_RUST_SUBSTRATE_RECEIPT_V1=Object.freeze({...protocol,metadataBytes,policySha256:createHash("sha256").update(JSON.stringify([protocol,birthProtocol,metadataBytes])).digest("hex")});
type ReceiptV1=Readonly<{version:1;intent:string;state:"staged";backing:Readonly<{identity:string;format:"UDRW";filesystemBytes:number;allocatedBytes:number}>}>;
type SelectV1=Readonly<{directory:string;purpose:string}>;
type CaptureV1=SelectV1&Readonly<{intent:string}>;

function receiptDigest(bytes:Buffer):string{return createHash("sha256").update(bytes).digest("hex");}
function physicalDirectory(directory:string):string{
 const row=lstatSync(directory,{bigint:true}),parent=lstatSync(dirname(directory),{bigint:true});
 if(!row.isDirectory()||row.isSymbolicLink()||!parent.isDirectory()||parent.isSymbolicLink()||row.dev!==parent.dev)throw Error("Exact ordinary funded substrate sibling required");
 return row.dev+":"+row.ino;
}
function backingStamp(row:BigIntStats):string{
 if(!row.isFile()||row.isSymbolicLink()||row.nlink!==1n)throw Error("Original single-link detached backing required");
 return [row.dev,row.ino,row.mode,row.nlink,row.size,row.blocks,row.mtimeNs,row.ctimeNs].join(":");
}

function bindFundedSubstrate(reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,control:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1,request:SelectV1){
 if(request.purpose!==substrateProtocol.purpose||request.purpose!==protocol.purpose)throw Error("Exact Darwin compiler child purpose required");
 const policy=readNativeStorageReservationPolicyV1(reservation,issuance),{allocation,backing:parent}=reservation,child=allocation.child;
 if(!child||allocation.kind!=="compiler-state"||allocation.phase!=="reserved"||allocation.owner!==protocol.owner||child.policySha256!==DARWIN_RUST_SUBSTRATE_RECEIPT_V1.policySha256
  ||child.allocation!==allocation.id||child.parentIdentity!==parent.identity||allocation.bytes!==nativeStorageFundedChildChargeV1({version:1,maximumPhysicalBytes:child.maximumPhysicalBytes,metadataBytes})
  ||request.directory!==child.directory)
  throw Error("Exact funded Darwin substrate receipt owner required");
 if(!nativeImageCommitmentLayoutFitsV1(substrateProtocol.platform,child.maximumPhysicalBytes))throw Error("Darwin compiler child exceeds the physical birth cap");
 const directory=child.directory;
 requireNativeStorageSiblingV1(nativeStorageSiblingParentDirectoryV1(parent.root),directory);
 const resource="native-fixed-image:"+directory,binding={directory:policy.leaseDirectory,resource,path:resourceLeasePathV1(policy.leaseDirectory,resource)};
 const check=()=>requireResourceLeaseWriterProofV1(writer,binding,control);
 check();
 const selection=Object.freeze({version:protocol.version,purpose:protocol.purpose,backend:protocol.backend,caseMode:protocol.caseMode,
  allocation:allocation.id,parentIdentity:parent.identity,policySha256:child.policySha256,totalChargeBytes:allocation.bytes});
 if(validateJsonSchemaSubset(schema.definitions.Selection,selection,schema).length)throw Error("Exact recovered Darwin compiler child selection required");
 const opposite=join(directory,nativeStorageBackingFilenameV1(substrateProtocol.backend));
 const observe=()=>{check();const identity=physicalDirectory(directory);
  if(lstatSync(opposite,{throwIfNoEntry:false}))throw Error("Conflicting Native directory backing");
  return identity;
 };
 return {child,selection,observe};
}

/** 🧭️ Selects the APFSX receipt purpose under an exact funded sibling and its still-held writer. */
export async function selectFundedDarwinSubstrateV1(
 reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,control:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1,request:SelectV1,
){
 const {selection,observe}=bindFundedSubstrate(reservation,issuance,control,writer,request);
 return withNativeStorageReadCustodyV1(reservation,control,2,async recheck=>{
  await recheck();const identity=observe();
  await recheck();if(observe()!==identity)throw Error("Original funded selection directory changed");
  return selection;
 });
}

/** 📌️ Captures staged receipt and file identity under both the live funding row and its exact sibling writer.
 * Mounted observation allows live allocation to move within the original funded cap. */
export async function captureFundedDarwinSubstrateReceiptV1(
 reservation:NativeStorageReservationV1,issuance:ResourceLeaseControl,control:ResourceLeaseControl,writer:ResourceLeaseWriterProofV1,request:CaptureV1,attachment:"detached"|"mounted"="detached",
):Promise<Readonly<{receiptSha256:string;backingIdentity:string;allocation:string}>>{
 const {child,selection,observe}=bindFundedSubstrate(reservation,issuance,control,writer,request),{directory,intent}=request;
 if(!/^[a-f0-9]{64}$/u.test(intent))throw Error("Exact staged Darwin substrate receipt required");
 return withNativeStorageReadCustodyV1(reservation,control,2,async recheck=>{
  await recheck();
  const identity=observe(),record=join(directory,protocol.receipt),image=join(directory,birthProtocol.backing);
  const first=readNativeImageRetirementFileV1(record,protocol.maximumReceiptBytes),value:unknown=JSON.parse(first.bytes.toString("utf8"));
  if(validateJsonSchemaSubset(schema.definitions.Receipt,value,schema).length)throw Error("Exact recovered Darwin compiler child selection required");
  const envelope=value as {selection:typeof selection;birth:ReceiptV1};
  if(Object.keys(selection).some(key=>envelope.selection[key as keyof typeof selection]!==selection[key as keyof typeof selection]))
   throw Error("Exact recovered Darwin compiler child selection required");
  const receipt=envelope.birth;
  if(validateJsonSchemaSubset(birth.definitions.Receipt,receipt,birth).length||receipt.state!=="staged"||receipt.intent!==intent)
   throw Error("Exact staged Darwin substrate receipt required");
  const before=lstatSync(image,{bigint:true}),stamp=backingStamp(before),backingIdentity=before.dev+":"+before.ino;
  const allocated=before.blocks*512n,staged=BigInt(receipt.backing.allocatedBytes),maximum=BigInt(child.maximumPhysicalBytes);
  if(receipt.backing.identity!==backingIdentity||receipt.backing.filesystemBytes!==child.filesystemBytes
   ||(attachment!=="mounted"&&staged!==allocated)||staged>maximum||allocated>maximum
   ||backingIdentity.split(":")[0]!==identity.split(":")[0])throw Error("Staged Darwin substrate backing identity changed");
  const file=openSync(image,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
  try{
   if(backingStamp(fstatSync(file,{bigint:true}))!==stamp)throw Error("Staged Darwin substrate backing changed");
   await recheck();
   const after=readNativeImageRetirementFileV1(record,protocol.maximumReceiptBytes);
   if(observe()!==identity||after.stamp!==first.stamp||!after.bytes.equals(first.bytes)
    ||backingStamp(fstatSync(file,{bigint:true}))!==stamp||backingStamp(lstatSync(image,{bigint:true}))!==stamp)throw Error("Original funded receipt observation changed");
   return Object.freeze({receiptSha256:receiptDigest(first.bytes),backingIdentity,allocation:selection.allocation});
  }finally{closeSync(file);}
 });
}
