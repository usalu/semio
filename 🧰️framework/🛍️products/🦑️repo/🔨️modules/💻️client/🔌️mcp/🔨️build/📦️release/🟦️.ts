import {nativeRepoPublicationV1} from "../📍️publication/🟦️.ts";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,realpath,rm,writeFile} from "node:fs/promises";
import {basename,dirname,join,normalize,relative,resolve} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {
 checkoutSnapshotBaseV1,readCheckoutSnapshotRowsV1,requireCheckoutSnapshotRootV1,verifyCheckoutSnapshotV1,
 type CheckoutSnapshotV1,
} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {withCapturedCargoArtifactsTaskV1,type CapturedCargoArtifactsV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import {decodeCargoProvenanceV1,type CargoProvenanceV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {stageVerifiedArtifactsV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {requireIssuedResourceControlV1,type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {withRepositoryCargoArtifactPlanV1} from "../../../../📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts";
import {withRepositoryPublishedCargoExecutableV1,type PublishedCargoExecutableReceiptV1} from "../../../../📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts";
import {capturedCargoExecutableReceiptV1} from "../../../../📚️library/🏃️process/🦀️cargo/📦️acquisition/🧾️receipt/🟦️.ts";
import {repositoryCargoNetworkV1} from "../../../../📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts";
import {repositoryLeaseDirectoryV1} from "../../../../📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import {projectRepoUiRustInputsV1,publishRepoUiRustInputsV1} from "../🎚️ui-inputs/🟦️.ts";
import type {NativeReleaseReceiptV1} from "../../📥️installation/✅️verification/🟨️.mjs";
import {captureFrozenRepoReleaseSourceV1,priorRepoReleaseForSourceVerificationV1} from "./checkout.ts";
import {selectNativeSourceFileReaderV1,SOURCE_DIGEST_WORKER_V1} from "../../../../📚️library/🏗️build/📥️source/🔬️observation/🟦️.ts";
import {profileMarkV1} from "../../../../📚️library/🏗️build/⏱️profile/🟨️.mjs";
import {builtArtifactsIdentityV1,shareBuiltArtifactsV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {fleetFetchContextV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {homedir} from "node:os";
import {signedReleaseBinaryV1} from "./🔏️signed/🟦️.ts";
import {runSealedPhaseV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🔒️sealed/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

export {priorRepoReleaseForSourceVerificationV1} from "./checkout.ts";

const receiptName=schema.definitions.publication.const.filename;

const inputs=["Cargo.lock",".cargo/config.toml","rust-toolchain.toml"] as const;
const sha256=(value:string)=>createHash("sha256").update(value).digest("hex");
type SourceCut=Pick<CheckoutSnapshotV1,"root"|"origin"|"state"|"digest">;
type ReleaseFacts=NativeReleaseReceiptV1;

/** 🔏️ Binds the exact immutable lock, configuration and toolchain consumed by the compiler. */
export async function repoReleaseInputsV1(cut:SourceCut,manifest:string,observation:Pick<CargoProvenanceV1,"status"|"cancelled"|"cwd"|"manifest"|"invocationInputs">):Promise<readonly [string,string,string]>{
 if(observation.status!==0||observation.cancelled||resolve(observation.cwd)!==cut.root||resolve(observation.manifest)!==manifest)throw Error("Completed Cargo observation must belong to the frozen checkout");
 const seal=await requireCheckoutSnapshotRootV1(cut.root,cut.origin);
 if(seal.digest!==cut.digest)throw Error("Frozen release source digest changed");
 const rows=await readCheckoutSnapshotRowsV1(cut.root);
 const witnessed=(path:typeof inputs[number]):string=>{
  const expected=rows.get(path),matches=observation.invocationInputs.filter(row=>row.path===join(cut.root,path));
  if(expected===undefined||matches.length!==1||matches[0]?.sha256!==expected)throw Error("Frozen release compiler input differs: "+path);
  return expected;
 };
 return [witnessed(inputs[0]),witnessed(inputs[1]),witnessed(inputs[2])];
}

type PriorRelease=NonNullable<ReturnType<typeof priorRepoReleaseForSourceVerificationV1>>;
type ReleaseVerifier=Readonly<{invocation:ScriptInvocation;prior:PriorRelease}>;

/** 🔬️ Checks the sealed source against the captured digest and complete strict tree, using prior Rust file observations when qualified. */
export async function verifyFrozenRepoReleaseSourceV1(cut:SourceCut,source:string,destination:string,control:ResourceLeaseControl,verification?:ReleaseVerifier):Promise<number>{
 checkResourceLeaseControl(control);
 const held=verification?.prior,current=held&&priorRepoReleaseForSourceVerificationV1();
 const prior=held&&current&&current.executable===held.executable&&current.digest===held.digest&&current.releaseDigest===held.releaseDigest
  &&current.executable!==source&&dirname(current.executable)!==destination?current:undefined;
 const started=performance.now();
 const native=verification&&prior?await selectNativeSourceFileReaderV1(prior.executable,verification.invocation,control,cut.root,control.signal):undefined;
 let published=-Infinity,observed=0;
 const verified=await verifyCheckoutSnapshotV1(cut.root,{signal:control.signal,strictLinks:true,...native?{fileObserver:{
  maximumFiles:SOURCE_DIGEST_WORKER_V1.maximumFiles,
  pendingBatches:2,
  read:async(paths:readonly string[],signal:AbortSignal)=>{
   const files=await native(cut.root,paths,signal);
   if(files)observed+=files.filter(file=>file!==null).length;
   return files;
  },
 }}:{},onProgress:async files=>{
  if(files!==1&&files%256!==0)return;
  const now=performance.now();
  if(now-published>=1000){
   await control.publish({resource:"repo:release-source",mode:"shared",elapsedMs:now-started});
   published=now;
  }
  await control.yieldContinuation();
 }});
 if(!verified.ok||verified.extra.length||verified.digest!==cut.digest){
  const describe=(rows:readonly string[])=>rows.length===0?"0":`${rows.length} (${rows.slice(0,4).map(row=>JSON.stringify(row.slice(0,256))).join(", ")})`;
  throw Error(`Frozen release source changed before publication. Digest match ${verified.digest===cut.digest}. Changed ${describe(verified.changed)}. Extra ${describe(verified.extra)}.`);
 }
 checkResourceLeaseControl(control);
 if(observed)profileMarkV1("repo.release-source.native-observed",JSON.stringify({files:observed}));
 return observed;
}

/** 📦️ Publishes the exact binary and its source receipt together through the artifact owner. */
export async function stageFrozenRepoReleaseV1(options:Readonly<{cut:SourceCut;facts:ReleaseFacts;source:string;destination:string;owner:string;leaseDirectory:string;control:ResourceLeaseControl;verification?:ReleaseVerifier}>):Promise<void>{
 const {cut,facts,source,destination,owner,leaseDirectory,control}=options;
 if(validateJsonSchemaSubset(schema,facts).length||facts.source!==cut.digest)throw Error("Closed frozen release receipt required");
 requireIssuedResourceControlV1(control);
 checkResourceLeaseControl(control);
 const seal=await requireCheckoutSnapshotRootV1(cut.root,cut.origin);
 if(dirname(cut.root)!==checkoutSnapshotBaseV1(cut.origin)||seal.digest!==cut.digest)throw Error("Exact frozen checkout state required");
 const file=await lstat(source);
 if(!file.isFile()||file.nlink!==1||file.size!==facts.binary.bytes)throw Error("Frozen release executable extent differs from compiler capture");
 await mkdir(cut.state,{recursive:true});
 const scratch=await mkdtemp(join(cut.state,"fr-"));
 try{
  const signed=await signedReleaseBinaryV1(source,facts,scratch,{say:line=>console.log(line)}),published=signed.facts;
  const receipt=join(scratch,receiptName),text=JSON.stringify(published)+"\n";
  await writeFile(receipt,text,{flag:"wx"});
  await stageVerifiedArtifactsV1(destination,owner,new Map([[published.binary.name,signed.source],[receiptName,receipt]]),new Map([[published.binary.name,published.binary.sha256],[receiptName,sha256(text)]]),{leaseDirectory,control,beforeCommit:async()=>{await verifyFrozenRepoReleaseSourceV1(cut,source,destination,control,options.verification);}});
 }finally{await rm(scratch,{recursive:true,force:true});}
}

/** 🧭️ Resolves the release producer's canonical paths from the held original before it prepares any files. */
export function repoReleasePlacementV1(workspace:string,invocation:ScriptInvocation,control:ResourceLeaseControl){
 const {mode,binary}=nativeRepoPublicationV1(workspace,invocation,control);
 if(mode!=="release")throw Error("Release build requires the held original checkout");
 const tail="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust/Cargo.toml";
 return {tail,binary,name:basename(binary),owner:join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp")+":native:release"};
}

/** 🏭️ Produces a release through Cargo's admitted immutable source and retains its exact publication. */
export async function buildFrozenRepoReleaseV1(options:Readonly<{workspace:string;invocation:ScriptInvocation;control:ResourceLeaseControl}>):Promise<void>{
 const {workspace,invocation,control}=options;
 const {tail,binary,name,owner}=repoReleasePlacementV1(workspace,invocation,control);
 const prior=priorRepoReleaseForSourceVerificationV1();
 const leaseDirectory=repositoryLeaseDirectoryV1(workspace);
 const check=()=>checkResourceLeaseControl(control);
 if([GREEN_GENERATION_POLICY_V1.sourceGreen,GREEN_GENERATION_POLICY_V1.sourceHeal].includes(process.env[GREEN_GENERATION_POLICY_V1.sourceEnvironment]??"")){
  const {adoptGreenRepoReleaseV1}=await import("../🟢️green/🟦️.ts");
  if((await adoptGreenRepoReleaseV1({binary,publication:{owner,leaseDirectory,control},context:fleetFetchContextV1(process.env,workspace),home:homedir(),check,stale:process.env[GREEN_GENERATION_POLICY_V1.sourceEnvironment]===GREEN_GENERATION_POLICY_V1.sourceHeal})).state!=="build")return;
 }
 publishRepoUiRustInputsV1(workspace,projectRepoUiRustInputsV1(workspace),check);
 const cut=await captureFrozenRepoReleaseSourceV1(workspace,tail,invocation,control,prior);
 const sourceManifest=join(cut.root,tail);
 if(relative(await realpath(cut.root),await realpath(sourceManifest))!==normalize(tail))throw Error("Release Cargo manifest must be physically contained in the frozen checkout");
 const compile=async():Promise<void>=>{
  let result:Readonly<{receipt:PublishedCargoExecutableReceiptV1;facts:ReleaseFacts}>|undefined;
  let consume:((capture:CapturedCargoArtifactsV1)=>Promise<void>)|undefined;
  await withRepositoryCargoArtifactPlanV1(sourceManifest,["--bin","repo"],workspace,{producer:"artifact",sourceRoot:cut.root,invocation,control,network:repositoryCargoNetworkV1(invocation,workspace),deliverables:[name],consume(capture){if(!consume)throw Error("Live frozen release plan required");return consume(capture);}},"produce",async plan=>{
   if(plan.facts.mode!=="release"||resolve(plan.facts.root)!==cut.root||plan.execution.manifest!==sourceManifest)throw Error("Release compilation must use the frozen checkout");
   consume=async capture=>{
    const receipt=await capturedCargoExecutableReceiptV1(capture,name);
    result=await withCapturedCargoArtifactsTaskV1(capture,async view=>{
     const [lock,configuration,toolchain]=await repoReleaseInputsV1(cut,sourceManifest,decodeCargoProvenanceV1(view.observation));
     return {receipt,facts:{version:1,source:cut.digest,lock,configuration,toolchain,toolchainIdentity:sha256(plan.facts.toolchain),recipe:plan.facts.configuration,plan:plan.identity,observation:view.observationSha256,binary:{name:basename(binary),sha256:receipt.digest,bytes:receipt.bytes}}};
    });
   };
   await plan.produce();
  });
  const held=result;
  if(!held)throw Error("Actual frozen release compiler publication required");
  await withRepositoryPublishedCargoExecutableV1(sourceManifest,name,workspace,"release",invocation,control,async(artifact,reader)=>{
   if(artifact.receipt.digest!==held.receipt.digest||artifact.receipt.bytes!==held.receipt.bytes||artifact.receipt.permissions!==held.receipt.permissions)throw Error("Frozen release binary differs from the compiler capture");
   await stageFrozenRepoReleaseV1({cut,facts:held.facts,source:artifact.path,destination:dirname(binary),owner,leaseDirectory,control:reader,...prior?{verification:{invocation,prior}}:{}});
  },{sourceRoot:cut.root});
 };
 await shareBuiltArtifactsV1({kind:"native-repo",name:"repo-release",sourceClosure:cut.digest,identity:builtArtifactsIdentityV1(cut.root,["rust-toolchain.toml",".cargo/config.toml"]),base:dirname(binary),artifacts:[name,receiptName],executables:[name],publication:{owner,leaseDirectory,control},context:fleetFetchContextV1(process.env,workspace),say:line=>console.log(line)},()=>runSealedPhaseV1(compile,{signal:control.signal}));
 await (await import("../🟢️green/🟦️.ts")).recordGreenContractsV1({root:cut.root,binary});
}
