import {basename,dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readPhysicalFileV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {checkResourceLeaseControl,withResourceLeases,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {nativeRepoExecutableEvidenceV1,nativeRepoDigestV1} from "../🟨️.mjs";
import schema from "../../../🔨️build/📦️release/🔣️.json" with {type:"json"};

export type ExpectedNativeRepoReleaseV1=Readonly<{binaryDigest:string;receiptDigest:string}>;
const digestPattern=/^[a-f0-9]{64}$/u;
const diagnose=(cause?:unknown)=>Error("Verified native release receipt required / Verifizierter nativer Release-Nachweis erforderlich",{cause});

async function observeReleasePairV1(source:string,platform:string,control:ResourceLeaseControl,check:()=>void,expected?:ExpectedNativeRepoReleaseV1):Promise<ExpectedNativeRepoReleaseV1>{
 const policy=schema.definitions.publication.const,path=join(dirname(source),policy.filename),maximum=policy.maximumReceiptBytes;
 try{
  const {claim,bytes}=await readPhysicalFileV1(path,{maxBytes:maximum,maxWork:16,chunkBytes:maximum,cancelled:()=>control.signal.aborted,remainingMs:()=>checkResourceLeaseControl(control)??Number.MAX_SAFE_INTEGER,onProgress:check});
  const text=new TextDecoder("utf-8",{fatal:true,ignoreBOM:true}).decode(bytes);
  const value=JSON.parse(text);
  if(validateJsonSchemaSubset(schema,value).length||text!==JSON.stringify(value)+"\n"||value.binary.name!==basename(source)||expected&&expected.receiptDigest!==claim.sha256)throw Error("Release receipt identity changed");
  const executable=nativeRepoExecutableEvidenceV1(source,check,platform);
  if(value.binary.bytes!==executable.bytes||value.binary.sha256!==executable.digest||expected&&expected.binaryDigest!==executable.digest)throw Error("Release receipt does not bind executable bytes");
  return Object.freeze({binaryDigest:executable.digest,receiptDigest:claim.sha256});
 }catch(error){
  check();
  throw diagnose(error);
 }
}

/** 🔐️ Holds the artifact reader through verification, probing and the exact native publication. */
export function withNativeRepoInstallationArtifactV1<T>(options:Readonly<{source:string;mode:string;platform:string;leaseDirectory:string;control:ResourceLeaseControl;check:()=>void;expectedRelease?:ExpectedNativeRepoReleaseV1}>,probe:(digest:string)=>Promise<T>,publish:(digest:string,receiptDigest?:string)=>Promise<void>):Promise<T>{
 const {source,mode,platform,leaseDirectory,control,check}=options,expected=options.expectedRelease&&Object.freeze({...options.expectedRelease});
 if(expected&&(mode!=="release"||!digestPattern.test(expected.binaryDigest)||!digestPattern.test(expected.receiptDigest)))throw diagnose();
 return withResourceLeases({directory:leaseDirectory,resources:[{resource:"artifact:"+dirname(source),mode:"shared"}],signal:control.signal,control},async()=>{
  const release=mode==="release"?await observeReleasePairV1(source,platform,control,check,expected):undefined;
  const digest=release?.binaryDigest??nativeRepoDigestV1(source,check,platform);
  const plan=await probe(digest);
  if(release)await observeReleasePairV1(source,platform,control,check,release);
  check();
  await publish(digest,release?.receiptDigest);
  return plan;
 });
}
