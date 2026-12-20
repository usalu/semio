import {basename,dirname,join} from "node:path";
import {readPhysicalFileV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {checkResourceLeaseControl,withResourceLeases,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {nativeRepoExecutableEvidenceV1,nativeRepoDigestV1,verifyNativeReleaseReceiptV1} from "../🟨️.mjs";
import schema from "../../../🔨️build/📦️release/🔣️.json" with {type:"json"};

export type ExpectedNativeRepoReleaseV1=Readonly<{binaryDigest:string;receiptDigest:string}>;
type NativeReleaseMemberV1=Readonly<{name:string;sha256:string;bytes:number}>;
type NativeReleaseArtifactProofV1=ExpectedNativeRepoReleaseV1&Readonly<{
 sourceDigest:string;receiptBytes:number;frontend:NativeReleaseMemberV1;dispatcher?:NativeReleaseMemberV1;
}>;
type ArtifactReaderV1=Readonly<{source:string;platform:string;leaseDirectory:string;control:ResourceLeaseControl;check:()=>void}>;
const digestPattern=/^[a-f0-9]{64}$/u;
const diagnose=(cause?:unknown)=>Error("Verified native release receipt required / Verifizierter nativer Release-Nachweis erforderlich",{cause});

async function observeReleasePairV1(source:string,platform:string,control:ResourceLeaseControl,check:()=>void,expected?:ExpectedNativeRepoReleaseV1):Promise<NativeReleaseArtifactProofV1>{
 const policy=schema.definitions.publication.const,path=join(dirname(source),policy.filename),maximum=policy.maximumReceiptBytes;
 try{
  const {claim,bytes}=await readPhysicalFileV1(path,{maxBytes:maximum,maxWork:16,chunkBytes:maximum,cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:check});
  const text=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(bytes);
  const executable=nativeRepoExecutableEvidenceV1(source,check,platform);
  const {source:sourceDigest,binary,dispatcher}=verifyNativeReleaseReceiptV1(text,platform,executable.digest,executable.bytes);
  if(binary.name!==basename(source)||expected&&(expected.receiptDigest!==claim.sha256||expected.binaryDigest!==executable.digest))throw Error("Release receipt identity changed");
  if(dispatcher){
   const evidence=nativeRepoExecutableEvidenceV1(join(dirname(source),dispatcher.name),check,platform);
   if(evidence.digest!==dispatcher.sha256||evidence.bytes!==dispatcher.bytes)throw Error("Release receipt does not bind dispatcher bytes");
  }
  return Object.freeze({binaryDigest:executable.digest,receiptDigest:claim.sha256,sourceDigest,receiptBytes:claim.byteLength,frontend:Object.freeze(binary),...dispatcher?{dispatcher:Object.freeze(dispatcher)}:{}});
 }catch(error){
  check();
  throw diagnose(error);
 }
}

function withNativeArtifactReaderV1<T>(options:ArtifactReaderV1,body:()=>Promise<T>):Promise<T>{
 const {source,leaseDirectory,control}=options;
 return withResourceLeases({directory:leaseDirectory,resources:[{resource:"artifact:"+dirname(source),mode:"shared"}],signal:control.signal,control},body);
}

/** 🪪️ Keeps the verified release pair readable and rechecks the exact receipt and both artifacts on request. */
export function withNativeRepoReleaseArtifactProofV1<T>(options:ArtifactReaderV1&Readonly<{expectedRelease:ExpectedNativeRepoReleaseV1}>,body:(proof:NativeReleaseArtifactProofV1,recheck:()=>Promise<void>)=>Promise<T>):Promise<T>{
 const {source,platform,control,check}=options,expected=Object.freeze({...options.expectedRelease});
 if(!digestPattern.test(expected.binaryDigest)||!digestPattern.test(expected.receiptDigest))throw diagnose();
 return withNativeArtifactReaderV1(options,async()=>{
  const proof=await observeReleasePairV1(source,platform,control,check,expected);
  const recheck=async()=>{await observeReleasePairV1(source,platform,control,check,proof);check();};
  return body(proof,recheck);
 });
}

/** 🔐️ Holds the artifact reader through verification, probing and the exact native publication. */
export function withNativeRepoInstallationArtifactV1<T>(options:Readonly<{source:string;mode:string;platform:string;leaseDirectory:string;control:ResourceLeaseControl;check:()=>void;expectedRelease?:ExpectedNativeRepoReleaseV1}>,probe:(digest:string)=>Promise<T>,publish:(digest:string,receiptDigest?:string)=>Promise<void>):Promise<T>{
 const {source,mode,platform,control,check}=options,expected=options.expectedRelease&&Object.freeze({...options.expectedRelease});
 if(expected&&(mode!=="release"||!digestPattern.test(expected.binaryDigest)||!digestPattern.test(expected.receiptDigest)))throw diagnose();
 return withNativeArtifactReaderV1(options,async()=>{
  const release=mode==="release"?await observeReleasePairV1(source,platform,control,check,expected):undefined;
  const digest=release?.binaryDigest??nativeRepoDigestV1(source,check,platform);
  const plan=await probe(digest);
  if(release)await observeReleasePairV1(source,platform,control,check,release);
  check();
  await publish(digest,release?.receiptDigest);
  return plan;
 });
}
