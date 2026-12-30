import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {copyFile,lstat,mkdir,mkdtemp,readFile,rename,rm,writeFile} from "node:fs/promises";
import {spawnSync} from "node:child_process";
import {basename,dirname,join,resolve} from "node:path";
import {observePhysicalFileV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createFleetRegistryV1,readFleetMachineV1,verifyFleetDocumentV1} from "../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {BUILT_ARTIFACTS_POLICY_V1,publishBuiltArtifactsV1,readBuiltArtifactsManifestV1,shareBuiltArtifactsV1,type BuiltArtifactsManifestV1,type BuiltArtifactsPublicationV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {type FleetFetchContextV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {type GreenAdoptionMarkV1,GREEN_GENERATION_POLICY_V1 as P,greenInstallSourcePolicyV1,greenPayloadArtifactsV1,greenPayloadIdentityV1,greenExclusionTextV1,greenExclusionsV1,greenPayloadPresentV1,greenPublishV1,greenReceiptOfBuildV1,greenReceiptsV1,greenSelectV1,greenSignV1,greenTextV1,greenTripleV1,greenVerifiedV1,type GreenReceiptV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1,greenContractDocumentsV1,greenContractsV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {greenAcceptedDigestsV1,greenWitnessesWriteV1,type GreenWitnessV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts";
import {type SetupHostV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts";
import {nativeRepoLayoutV1} from "../../📥️installation/✅️verification/🟨️.mjs";
import release from "../📦️release/🔣️.json" with {type:"json"};
import generation from "../../📥️installation/🧬️schema/🧬️generation.json" with {type:"json"};
import {publicationRefusedV1} from "../../../../📚️library/🏗️build/✋️holds/📤️publication/🟦️.ts";
import type {GreenFrontendClaimV1,NativeGreenContractReaderV1} from "./🔬️observation/🟦️.ts";
import {verifyNativeReleaseReceiptV1} from "../../📥️installation/✅️verification/🟨️.mjs";
import {greenAdoptionRefusalV1,NativeAdoptionRefusalErrorV1,NATIVE_ADOPTION_POLICY_V1,resignReleasePairV1,type GreenAdoptionTrustV1,type NativeAdoptionReasonV1} from "../../📥️installation/🛬️adoption/🟦️.ts";

const protocol=generation.$defs.Protocol.const,sha256=(path:string):string|undefined=>{try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return undefined;}};

/** 🔐️ Verifies green receipts against the registered fleet's pinned cache-write keys. */
export function greenRegistryVerifyV1(options:Readonly<{root:string;storeRoot?:string;environment?:Readonly<Record<string,string|undefined>>}>):(origin:string,text:string,signature:string)=>Promise<boolean>{
 const machine=readFleetMachineV1(options.root),environment=options.environment??process.env,storeRoot=options.storeRoot||environment.SEMIO_FLEET_STORE_ROOT||machine?.storeRoot;
 if(machine===undefined||!storeRoot)return async()=>false;
 const registry=createFleetRegistryV1({storeRoot,group:machine.group,pinsPath:machinePathV1(options.root,".cache","f","identity","pins-green.json")});
 return (origin,text,signature)=>verifyFleetDocumentV1(registry,origin,P.signatureRole as "cache-write",P.signatureLabel,text,signature);
}

/** 🧬️ The binary digest of the generation the installation activates now (the frontend its pair receipt records), `undefined` when none is installed or a record cannot be read. */
export function greenInstalledV1(home:string,environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform):Readonly<{generation:string;binary:string;release?:string;adoption?:GreenAdoptionMarkV1}>|undefined{
 try{
  const root=nativeRepoLayoutV1(platform,home,environment.LOCALAPPDATA??"").root,id=JSON.parse(readFileSync(join(root,protocol.pointer),"utf8")).generation,pair=JSON.parse(readFileSync(join(root,protocol.directory,id,protocol.receipt),"utf8")) as {frontend?:unknown;release?:unknown},frontend=pair.frontend,digest=(value:unknown):value is string=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value);
  if(!digest(id)||!digest(frontend))return undefined;
  const adoption=digest(pair.release)?greenAdoptionOfReceiptV1(join(root,protocol.directory,id,release.definitions.publication.const.filename),pair.release):undefined;
  return {generation:id,binary:frontend,...digest(pair.release)?{release:pair.release}:{},...adoption===undefined?{}:{adoption}};
 }catch{return undefined;}
}

/** 🛂️ What the release receipt `file` (whose sha256 must be `expected`) says this machine adopted and re-signed (`adopted` of the release receipt schema: the server frontend and the server receipt), `undefined` for a receipt of a build of its own or one that cannot be read. */
function greenAdoptionOfReceiptV1(file:string,expected:string):GreenAdoptionMarkV1|undefined{
 try{
  const bytes=readFileSync(file);
  if(createHash("sha256").update(bytes).digest("hex")!==expected)return undefined;
  const adopted=(JSON.parse(bytes.toString("utf8")) as {adopted?:{binary?:unknown;release?:unknown}}).adopted,digest=(value:unknown):value is string=>typeof value==="string"&&/^[a-f0-9]{64}$/u.test(value);
  return adopted!==undefined&&digest(adopted.binary)&&digest(adopted.release)?{binary:adopted.binary,release:adopted.release}:undefined;
 }catch{return undefined;}
}

/** 🛂️ The digest of the frontend in `output` when the output already holds this machine's own re-signature of the payload of `receipt`: its own release receipt binds the frontend and dispatcher bytes there and names in `adopted` exactly that generation, server frontend and server receipt, and `verify` (this machine's pin) proves the executables. `undefined` otherwise. */
function greenAdoptedHereV1(output:string,binary:string,receipt:GreenReceiptV1,platform:string,executables:readonly string[],verify?:(base:string,executables:readonly string[])=>boolean):string|undefined{
 try{
  const text=readFileSync(join(output,receipt.release.name),"utf8"),bytes=readFileSync(binary),local=createHash("sha256").update(bytes).digest("hex");
  const facts=verifyNativeReleaseReceiptV1(text,platform,local,bytes.length),adopted=facts.adopted;
  if(adopted===undefined||adopted.generation!==receipt.generation||adopted.binary!==receipt.binary.sha256||adopted.release!==receipt.release.sha256)return undefined;
  if(facts.dispatcher!==undefined&&sha256(join(output,facts.dispatcher.name))!==facts.dispatcher.sha256)return undefined;
  return verify===undefined||verify(output,executables)?local:undefined;
 }catch{return undefined;}
}

/** 🔬️ The smoke of a staged binary: it prints its help and exits cleanly within the declared time. */
export function greenSmokeV1(binary:string):boolean{
 const run=spawnSync(binary,["--help"],{stdio:"ignore",env:process.env,timeout:P.smokeProbeMilliseconds});
 return run.status===0&&run.signal===null;
}

/** 🗂️ Where the contract record of a binary lives: beside the artifact folder, keyed by the digest of the binary, because the folder belongs to the artifact publication and holds nothing but its files. */
function greenContractsRecordV1(binary:string,digest:string):string{return join(dirname(dirname(binary)),P.contractsDirectory,digest+".json");}

/** 🧾️ Writes the contract record of the binary with `digest` by temporary file and rename; throws when the record cannot be written. */
async function writeGreenContractsRecordV1(binary:string,digest:string,contracts:Readonly<Record<string,string>>,witnesses?:Readonly<Record<string,string>>):Promise<void>{
 const target=greenContractsRecordV1(binary,digest),temporary=`${target}.${process.pid}.tmp`;
 await mkdir(dirname(target),{recursive:true});await writeFile(temporary,JSON.stringify({version:1,binary:digest,contracts,...witnesses===undefined?{}:{witnesses}})+"\n");
 await rename(temporary,target);
}

/** 📝️ Records the contract digests of the source cut a binary was compiled from next to the binary, bound to its digest: the build knows its cut, a later publication must never ask the live tree, which moves on while an install runs. Returns whether the record was written (the binary embeds every contract file of the cut verbatim). `confirm` runs after the evidence and before the record is written (a recovery proves there that its source cut and signed release still hold); when it throws nothing is written. Never throws.
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts
 * @see ./📎️recovery.ts */
export async function recordGreenContractsV1(options:Readonly<{root:string;binary:string;expected?:GreenFrontendClaimV1;signal?:AbortSignal;remainingMs?:()=>number;selectNative?:()=>Promise<NativeGreenContractReaderV1|undefined>;confirm?:()=>Promise<void>}>):Promise<boolean>{
 try{
  const {root,binary,expected,signal,remainingMs=()=>Number.MAX_SAFE_INTEGER}=options;
  if(signal?.aborted||remainingMs()<=0)return false;
  const documents=greenContractDocumentsV1(root);
  if(documents===undefined)return false;
  const contracts=Object.fromEntries(documents.map(document=>[document.path,document.digest])),texts=Object.fromEntries(documents.map(document=>[document.path,document.bytes.toString("utf8")]));
  const native=expected&&await options.selectNative?.();
  if(native&&expected){
   const evidence=await native(documents.map(document=>document.bytes));
   if(!evidence||evidence.frontend.byteLength!==expected.bytes||evidence.frontend.sha256!==expected.sha256||evidence.matches.length!==documents.length||!evidence.matches.every(match=>match===true)||signal?.aborted||remainingMs()<=0)return false;
   await options.confirm?.();
   await writeGreenContractsRecordV1(binary,evidence.frontend.sha256,contracts,texts);
   return true;
  }
  const maxBytes=expected?.bytes??(await lstat(binary)).size,chunkBytes=65536;
  const unmatched=new Set(documents.map(document=>document.bytes).filter(bytes=>bytes.length>0));
  const overlap=Math.max(0,...Array.from(unmatched,bytes=>bytes.length-1)),window=Buffer.alloc(chunkBytes+overlap);
  let carry=0;
  const observed=await observePhysicalFileV1(resolve(binary),{
   maxBytes,maxWork:Math.ceil(maxBytes/chunkBytes)+5,chunkBytes,cancelled:()=>signal?.aborted??false,remainingMs,onProgress:()=>{},
  },bytes=>{
   if(unmatched.size===0)return;
   window.set(bytes,carry);
   const length=carry+bytes.length,search=window.subarray(0,length);
   for(const pattern of unmatched)if(search.indexOf(pattern)>=0)unmatched.delete(pattern);
   carry=Math.min(overlap,length);
   window.copyWithin(0,length-carry,length);
  });
  if(unmatched.size>0||(expected&&(observed.sha256!==expected.sha256||observed.byteLength!==expected.bytes))||signal?.aborted||remainingMs()<=0)return false;
  await options.confirm?.();
  await writeGreenContractsRecordV1(binary,observed.sha256,contracts,texts);
  return true;
 }catch{return false;}
}

/** 🧾️ Joins the retained frontend to its frozen cut before selecting any worker or publishing a record. */
export async function recordRetainedGreenContractsV1(options:Readonly<{cut:Readonly<{root:string;digest:string}>;identity:string;binary:string;retained?:BuiltArtifactsManifestV1;signal?:AbortSignal;remainingMs?:()=>number;selectNative?:(expected:GreenFrontendClaimV1)=>Promise<NativeGreenContractReaderV1|undefined>;confirm?:()=>Promise<void>}>):Promise<boolean>{
 const {cut,identity,binary,retained,signal,remainingMs,selectNative,confirm}=options;
 if(retained?.sourceClosure!==cut.digest||retained.identity!==identity||retained.kind!=="native-repo"||retained.name!=="repo-release")return false;
 const matches=retained.artifacts.filter(artifact=>artifact.path===basename(binary)),expected=matches[0];
 if(matches.length!==1||!expected)return false;
 return recordGreenContractsV1({root:cut.root,binary,expected,signal,remainingMs,selectNative:selectNative&&(()=>selectNative(expected)),...confirm===undefined?{}:{confirm}});
}

/** 📖️ The contract digests recorded for exactly this binary, `undefined` when there is no record, it is of another binary or not of the shape. */
export function recordedGreenContractsV1(binary:string):Readonly<Record<string,string>>|undefined{
 const digest=sha256(binary);return digest===undefined?undefined:recordedGreenContractsOfV1(binary,digest);
}

/** 🧾️ The contract digests recorded for the binary `digest` beside the release output of `binary`, whatever that output holds now: how an installed generation that the output moved past still says what it embeds. */
export function recordedGreenContractsOfV1(binary:string,digest:string):Readonly<Record<string,string>>|undefined{
 try{
  const record=JSON.parse(readFileSync(greenContractsRecordV1(binary,digest),"utf8")) as {version?:unknown;binary?:unknown;contracts?:Record<string,unknown>};
  if(record.version!==1||record.binary!==digest||typeof record.contracts!=="object"||record.contracts===null)return undefined;
  const out:Record<string,string>={};
  for(const row of GREEN_CONTRACTS_V1){const digest=record.contracts[row.path];if(typeof digest!=="string"||!/^[a-f0-9]{64}$/u.test(digest))return undefined;out[row.path]=digest;}
  return out;
 }catch{return undefined;}
}

/** 🧾️ The texts of the contract files recorded for exactly this binary (what it embeds), each with the digest the record names; empty when there is no record or none was kept. A reader of the fleet files them as witnesses.
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🧾️witness/🟦️.ts */
export function recordedGreenWitnessesV1(binary:string):readonly GreenWitnessV1[]{
 try{
  const digest=sha256(binary);if(digest===undefined)return [];
  const record=JSON.parse(readFileSync(greenContractsRecordV1(binary,digest),"utf8")) as {version?:unknown;binary?:unknown;contracts?:Record<string,unknown>;witnesses?:Record<string,unknown>};
  if(record.version!==1||record.binary!==digest||typeof record.contracts!=="object"||record.contracts===null||typeof record.witnesses!=="object"||record.witnesses===null)return [];
  return GREEN_CONTRACTS_V1.flatMap(row=>{const text=record.witnesses![row.path],contract=record.contracts![row.path];return typeof text==="string"&&typeof contract==="string"?[{path:row.path,digest:contract,text}]:[];});
 }catch{return [];}
}

class RestoreOnlyV1 extends Error{}

const trustReasonV1=(reason:NativeAdoptionReasonV1)=>{const row=NATIVE_ADOPTION_POLICY_V1.reasons[reason];return `${row.en} / ${row.de}`;};

/** 🛂️ Takes the server-built payload of `receipt`, restored into `staging`, for this worker under the trust rule of the native adoption (`greenAdoptionRefusalV1`: a CLI release of the worker's group server that it did not withdraw); the server's release receipt must verify the restored bytes (`verifyNativeReleaseReceiptV1`), then the worker re-signs frontend and dispatcher with its own identity, proves them with its own pin and writes its own receipt (`resignReleasePairV1`). The re-signed files replace the restored ones in `staging` and the built-artifacts manifest names their digests. Resolves the digest of the re-signed frontend; throws the bilingual reason otherwise. A foreign signature is never kept.
 * @see ../../../../🤝️shared-worktree/🔁️replica/🔄️native/README.md */
async function resignGreenPayloadV1(staging:string,receipt:GreenReceiptV1,trust:GreenAdoptionTrustV1,check:()=>void):Promise<string>{
 const refused=greenAdoptionRefusalV1({publisher:receipt.publisher,binary:receipt.binary.sha256,server:trust.server,records:trust.records});
 if(refused!==null)throw Error(trustReasonV1(refused));
 let facts;
 try{facts=verifyNativeReleaseReceiptV1(await readFile(join(staging,receipt.release.name),"utf8"),trust.platform,receipt.binary.sha256,receipt.binary.bytes);}catch{throw Error(trustReasonV1("receiptRefused"));}
 const scratch=await mkdtemp(join(dirname(staging),`${basename(staging)}-sign-`));
 try{
  const signed=await resignReleasePairV1({directory:staging,receipt:facts,scratch,platform:trust.platform,signing:trust.signing,check,adopted:{generation:receipt.generation,binary:receipt.binary.sha256,release:receipt.release.sha256}}).catch(error=>{throw Error(trustReasonV1(error instanceof NativeAdoptionRefusalErrorV1?error.reason:"signing"));});
  for(const [name,path] of signed.files)await copyFile(path,join(staging,name));
  const manifest=join(staging,BUILT_ARTIFACTS_POLICY_V1.manifestName),value=JSON.parse(await readFile(manifest,"utf8")) as BuiltArtifactsManifestV1;
  const artifacts=await Promise.all(value.artifacts.map(async row=>{if(!signed.files.has(row.path))return row;const bytes=await readFile(join(staging,row.path));return {path:row.path,sha256:createHash("sha256").update(bytes).digest("hex"),bytes:bytes.length};}));
  await writeFile(manifest,JSON.stringify({...value,artifacts})+"\n");
  return signed.published.binary.sha256;
 }finally{await rm(scratch,{recursive:true,force:true});}
}

/** 🏁️ What the adoption did: `adopted` (a green payload now lies in the build output), `current` (the installed binary already is the newest green one; its payload lies in the build output), `build` (nothing usable: the caller compiles). */
export type GreenAdoptionV1=Readonly<{state:"adopted"|"current"|"build";receipt?:GreenReceiptV1;reason?:string}>;

/** 🟢️ Takes the newest green generation of this host class instead of compiling the live tree: the receipts of the fleet are ranked by the selection rule, the payload of the first one that restores (every file checked against its digest and the manifest of its source cut) is staged aside, proven by the digests of its receipt and its smoke, and only then placed into the build output where the install finds it, so a failed adoption leaves the output and the installation untouched and the next receipt or the local compile follows. A payload this machine's pin does not prove is rejected, unless `trust` is given (a fleet worker, `greenAdoptionTrustV1`): then server-built bytes are taken under the native trust rule and re-signed by the worker itself (`resignGreenPayloadV1`); every refusal is said once with its reason in both languages.
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts */
export async function adoptGreenRepoReleaseV1(options:Readonly<{binary:string;publication:BuiltArtifactsPublicationV1;context:FleetFetchContextV1;home:string;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;nowMs?:number;stale?:boolean;source?:string;check?:()=>void;smoke?:(binary:string)=>boolean;verifyArtifact?:(base:string,executables:readonly string[])=>boolean;trust?:GreenAdoptionTrustV1}>):Promise<GreenAdoptionV1>{
 const environment=options.environment??process.env,say=options.say??((line:string)=>console.log(line)),check=options.check??(()=>{}),smoke=options.smoke??greenSmokeV1;
 const unavailable=(triple:string,reason:string)=>say(greenTextV1(options.source===P.sourceGreenOnly?"greenOnlyRefused":"build",{triple,reason},environment));
 const triple=greenTripleV1(options.host),root=options.context.root,output=dirname(options.binary);
 if(triple===undefined||options.context.storeRoot===undefined||root===undefined){const reason=triple===undefined?"no host class":"no fleet store";unavailable(triple??"?",reason);return {state:"build",reason};}
 const contracts=greenContractsV1(root);
 if(contracts===undefined){const reason="noContracts";unavailable(triple,reason);return {state:"build",reason};}
 if(options.stale===true)say(greenTextV1("heal",{},environment));
 const receipts=greenReceiptsV1(options.context.storeRoot,triple),verified=await greenVerifiedV1(greenRegistryVerifyV1({root,storeRoot:options.context.storeRoot,environment}),receipts),installed=greenInstalledV1(options.home,environment);
 const select=(waive:readonly "incompatible"[])=>({receipts,verified,triple,...installed===undefined?{}:{installedBinary:installed.binary,...installed.release===undefined?{}:{installedRelease:installed.release},...installed.adoption===undefined?{}:{installedAdoption:installed.adoption}},...options.stale===true?{installedStale:true}:{},need:{contracts,accepts:greenAcceptedDigestsV1({root,storeRoot:options.context.storeRoot,triple,receipts,need:contracts})},nowMs:options.nowMs??Date.now(),waive});
 let decision=greenSelectV1(select([])),input=select([]);
 const exclusions=()=>{for(const row of greenExclusionsV1(input).slice(0,P.maximumExclusionLines))say(greenExclusionTextV1(row,environment));};
 if(decision.action==="build"&&decision.reason==="incompatible"&&greenInstallSourcePolicyV1(options.source??"").waive){
  const waived=select(["incompatible"]),fallback=greenSelectV1(waived);
  if(fallback.action!=="build"){exclusions();say(greenTextV1("fallback",{triple},environment));decision=fallback;input=waived;}
 }
 if(decision.action==="build"){exclusions();unavailable(triple,decision.reason!);return {state:"build",reason:decision.reason!};}
 for(const [index,digest] of decision.order.entries()){
  check();
  const receipt=receipts.find(row=>greenPayloadIdentityV1(row)===digest)!;
  if(!await greenPayloadPresentV1(options.context,receipt,options.host))continue;
  const closure=receipt.sourceClosure.slice(0,12),name=receipt.generation.slice(0,12),values={generation:name,triple,closure};
  const members=greenPayloadArtifactsV1(receipt),names=members.map(row=>row.name),executables=[receipt.binary.name,...receipt.dispatcher?[receipt.dispatcher.name]:[]],here=members.every(row=>sha256(row===receipt.binary?options.binary:join(output,row.name))===row.sha256);
  const state=index===0&&decision.action==="current"?"current":"adopted";
  const signingRefusal="payload does not satisfy the machine signing requirement / Die Nutzdaten erfüllen die Signaturanforderung dieses Rechners nicht";
  const foreign=here&&options.verifyArtifact?.(output,executables)===false;
  if(foreign&&options.trust===undefined){say(greenTextV1("rejected",{...values,reason:signingRefusal},environment));continue;}
  const resigned=here?undefined:greenAdoptedHereV1(output,options.binary,receipt,options.trust?.platform??process.platform,executables,options.verifyArtifact);
  if(resigned!==undefined&&await writeGreenContractsRecordV1(options.binary,resigned,receipt.contracts).then(()=>true,()=>false)){say(greenTextV1(state==="current"?"current":"adopted",values,environment));return {state,receipt};}
  if(here&&!foreign&&await writeGreenContractsRecordV1(options.binary,receipt.binary.sha256,receipt.contracts).then(()=>true,()=>false)){say(greenTextV1(state==="current"?"current":"adopted",values,environment));return {state,receipt};}
  const staging=machinePathV1(root,...P.stagingDirectory,`${digest.slice(0,16)}-${process.pid}`);
  try{
   await rm(staging,{recursive:true,force:true});await mkdir(staging,{recursive:true});
   const outcome=await shareBuiltArtifactsV1({kind:receipt.kind,name:receipt.name,sourceClosure:receipt.sourceClosure,identity:receipt.identity,base:staging,artifacts:names,executables,context:options.context,environment,say:()=>{},...options.host===undefined?{}:{host:options.host}},async()=>{throw new RestoreOnlyV1();}).catch(error=>{if(error instanceof RestoreOnlyV1)return undefined;throw error;});
   if(outcome?.source!=="restored")throw Error(greenTextV1("rejected",{...values,reason:"payload not restorable"},{SEMIO_LANGUAGE:"en"}));
   if(members.some(row=>sha256(join(staging,row.name))!==row.sha256))throw Error("payload differs from its receipt");
   let frontend=receipt.binary.sha256;
   if(options.verifyArtifact?.(staging,executables)===false){
    if(options.trust===undefined)throw Error(signingRefusal);
    frontend=await resignGreenPayloadV1(staging,receipt,options.trust,check);
   }
   if(!smoke(join(staging,receipt.binary.name)))throw Error("smoke failed");
   check();
   await writeGreenContractsRecordV1(options.binary,frontend,receipt.contracts);
   await mkdir(output,{recursive:true});
   await publishBuiltArtifactsV1({from:staging,base:output,artifacts:names,publication:options.publication});
   say(greenTextV1(state==="current"?"current":"adopted",values,environment));
   return {state,receipt};
  }catch(error){
   check();
   say(greenTextV1("rejected",{...values,reason:String((error as Error)?.message??error).slice(0,200)},environment));
  }finally{await rm(staging,{recursive:true,force:true}).catch(()=>{});}
 }
 unavailable(triple,"unrestorable");
 return {state:"build",reason:"unrestorable"};
}

/** 🛟️ Whether an install that tried to adopt a green generation is done: `true` when a generation was adopted (or is already installed), `false` when the caller compiles the live tree. An install of the source `adopt` (its live tree could not be promoted, so it runs a snapshot that is not of the live tree) never compiles: it throws the refusal that names the reason of the failed adoption, in the language of the environment (both when none resolves).
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🧬️schema/🔣️.json `sourceAdopt` */
export function requireGreenAdoptionV1(source:string,adoption:GreenAdoptionV1,options:Readonly<{environment?:Readonly<Record<string,string|undefined>>;host?:SetupHostV1}>={}):boolean{
 if(adoption.state!=="build")return true;
 if(!greenInstallSourcePolicyV1(source).refuse)return false;
 throw Error(greenTextV1(source===P.sourceGreenOnly?"greenOnlyRefused":"adoptRefused",{triple:greenTripleV1(options.host)??"?",reason:adoption.reason??"?"},options.environment));
}

export type GreenPublicationOutcomeV1="published"|"adopted"|"unfleeted"|"background"|"held"|"refused";
/** 🟢️ What a publication of a green generation did (`publishGreenRepoReleaseV1`). */
export type GreenPublicationResultV1=Readonly<{published:boolean;outcome:GreenPublicationOutcomeV1;reason?:string}>;
/** 🟢️ Publishes the generation an install activated, and says precisely what happened: `published` (this host built it for its class and put its receipt into the store), `adopted` (the store already holds a receipt of this very binary, so another host built and published it and this host installed it: nothing to publish), `unfleeted` (the machine belongs to no fleet: no host class or no fleet store), `held` (a publication hold, `../../../../📚️library/🏗️build/✋️holds/📤️publication`: nothing is written and the install goes on) or `refused` (the build owes a receipt and cannot give it; `reason` says why). Only the host that built the binary publishes it. A build whose contract record is missing is handed to `recoverMissingContracts` when given (it records the contracts of the exact signed release, `recoverRetainedGreenContractsV1`, and then runs the publication it is given once); without it the publication refuses.
 * @see ./🧪️tests/🟦️.ts
 * @see ./📎️recovery.ts */
export async function publishGreenRepoReleaseV1(options:Readonly<{binary:string;context:FleetFetchContextV1;generation:string;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;nowMs?:number;recoverMissingContracts?:(publish:()=>Promise<GreenPublicationResultV1>)=>Promise<GreenPublicationResultV1>}>):Promise<GreenPublicationResultV1>{
 const environment=options.environment??process.env,say=options.say??((line:string)=>console.log(line));
 try{
  const{readyFitBackgroundInstallV1,readyFitTextV1}=await import("../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧲️fit/🟦️.ts");
  if(readyFitBackgroundInstallV1(environment)){say(readyFitTextV1("background",{},environment));return {published:false,outcome:"background" as const};}
  const held=()=>options.context.root!==undefined&&publicationRefusedV1(options.context.root,options.context.storeRoot!==undefined,say,environment);
  if(held())return {published:false,outcome:"held" as const};
  const triple=greenTripleV1(options.host),root=options.context.root,manifest=await readBuiltArtifactsManifestV1(dirname(options.binary));
  const stop=(reason:string)=>{say(greenTextV1("notPublished",{reason},environment));return {published:false,outcome:"refused" as const,reason};};
  if(triple===undefined||root===undefined||options.context.storeRoot===undefined){say(greenTextV1("unfleeted",{},environment));return {published:false,outcome:"unfleeted" as const,reason:triple===undefined?"no host class":"no fleet store"};}
  if(manifest===undefined||manifest.name!==P.name||manifest.artifacts[0]?.path!==basename(options.binary)||manifest.artifacts[1]?.path!==release.definitions.publication.const.filename)return stop("the build carries no built-artifacts manifest");
  if(greenReceiptsV1(options.context.storeRoot,triple).some(row=>row.binary.sha256===manifest.artifacts[0]!.sha256)){say(greenTextV1("alreadyPublished",{generation:options.generation.slice(0,12),triple},environment));return {published:false,outcome:"adopted" as const,reason:"adopted"};}
  const receiptFile=JSON.parse(readFileSync(join(dirname(options.binary),release.definitions.publication.const.filename),"utf8")) as {toolchainIdentity?:string};
  const contracts=recordedGreenContractsV1(options.binary);
  if(contracts===undefined){
   if(options.recoverMissingContracts===undefined)return stop("the build left no contract record of its source cut for this binary");
   const {recoverMissingContracts,...rest}=options;
   return await recoverMissingContracts(()=>publishGreenRepoReleaseV1(rest));
  }
  const row=greenReceiptOfBuildV1({manifest,contracts,releaseReceipt:receiptFile,generation:options.generation,triple,publisher:readFleetMachineV1(root)?.originId??"unknown",nowMs:options.nowMs??Date.now(),smoke:{help:true,toolDispatch:true}});
  if(row===undefined)return stop("the receipt is not of the schema");
  if(held())return {published:false,outcome:"held" as const};
  greenWitnessesWriteV1(options.context.storeRoot,triple,recordedGreenWitnessesV1(options.binary));
  const signed=greenSignV1(root,row);
  if(signed===undefined)return stop("this machine holds no fleet identity key to sign the receipt");
  if(signed.signature.origin!==row.publisher)return stop("the publisher has no matching signing identity");
  const result=await greenPublishV1(options.context,signed,options.host);
  say(greenTextV1(result.published?"published":"notPublished",{generation:options.generation.slice(0,12),triple,closure:row.sourceClosure.slice(0,12),reason:result.reason??""},environment));
  return {published:result.published,outcome:result.published?"published" as const:"refused" as const,...result.reason===undefined?{}:{reason:result.reason}};
 }catch(error){const reason=String((error as Error)?.message??error).slice(0,200);say(greenTextV1("notPublished",{reason},environment));return {published:false,outcome:"refused" as const,reason};}
}

/** 🛑️ The publication an install owes the fleet: the generation it activated is published as a green generation, or the install fails loudly with the reason. A machine that belongs to no fleet (`no host class`, `no fleet store`) owes none and installs locally. A refusal is never silent: the install is the only moment the build's own contract record and binary are both at hand.
 * @see ./🧪️tests/🟦️.ts */
export async function requireGreenPublicationV1(options:Parameters<typeof publishGreenRepoReleaseV1>[0]):Promise<void>{
 const result=await publishGreenRepoReleaseV1(options);
 if(result.outcome!=="refused")return;
 const environment=options.environment??process.env;
 throw Error(greenTextV1("notPublished",{reason:result.reason??""},environment)+" / "+greenTextV1("notPublished",{reason:result.reason??""},{...environment,SEMIO_LANGUAGE:"de"}));
}
