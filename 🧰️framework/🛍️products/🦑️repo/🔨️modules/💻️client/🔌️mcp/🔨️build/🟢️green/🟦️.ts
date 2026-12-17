import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {mkdir,rename,rm,writeFile} from "node:fs/promises";
import {spawnSync} from "node:child_process";
import {basename,dirname,join} from "node:path";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {createFleetRegistryV1,readFleetMachineV1,verifyFleetDocumentV1} from "../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {publishBuiltArtifactsV1,readBuiltArtifactsManifestV1,shareBuiltArtifactsV1,type BuiltArtifactsPublicationV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {type FleetFetchContextV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenPayloadPresentV1,greenPublishV1,greenReceiptOfBuildV1,greenReceiptsV1,greenSelectV1,greenSignV1,greenTextV1,greenTripleV1,greenVerifiedV1,type GreenReceiptV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {GREEN_CONTRACTS_V1,greenContractsV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {type SetupHostV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts";
import {nativeRepoLayoutV1} from "../../📥️installation/✅️verification/🟨️.mjs";
import release from "../📦️release/🔣️.json" with {type:"json"};
import generation from "../../📥️installation/🧬️schema/🧬️generation.json" with {type:"json"};

const protocol=generation.$defs.Protocol.const,sha256=(path:string):string|undefined=>{try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return undefined;}};

/** 🔐️ Verifies green receipts against the registered fleet's pinned cache-write keys. */
export function greenRegistryVerifyV1(options:Readonly<{root:string;storeRoot?:string;environment?:Readonly<Record<string,string|undefined>>}>):(origin:string,text:string,signature:string)=>Promise<boolean>{
 const machine=readFleetMachineV1(options.root),environment=options.environment??process.env,storeRoot=options.storeRoot||environment.SEMIO_FLEET_STORE_ROOT||machine?.storeRoot;
 if(machine===undefined||!storeRoot)return async()=>false;
 const registry=createFleetRegistryV1({storeRoot,group:machine.group,pinsPath:machinePathV1(options.root,".cache","f","identity","pins-green.json")});
 return (origin,text,signature)=>verifyFleetDocumentV1(registry,origin,P.signatureRole as "cache-write",P.signatureLabel,text,signature);
}

/** 🧬️ The binary digest of the generation the installation activates now (the frontend its pair receipt records), `undefined` when none is installed or a record cannot be read. */
export function greenInstalledV1(home:string,environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform):Readonly<{generation:string;binary:string}>|undefined{
 try{
  const root=nativeRepoLayoutV1(platform,home,environment.LOCALAPPDATA??"").root,id=JSON.parse(readFileSync(join(root,protocol.pointer),"utf8")).generation,frontend=JSON.parse(readFileSync(join(root,protocol.directory,id,protocol.receipt),"utf8")).frontend;
  return typeof id==="string"&&/^[a-f0-9]{64}$/u.test(id)&&typeof frontend==="string"&&/^[a-f0-9]{64}$/u.test(frontend)?{generation:id,binary:frontend}:undefined;
 }catch{return undefined;}
}

/** 🔬️ The smoke of a staged binary: it prints its help and exits cleanly within the declared time. */
export function greenSmokeV1(binary:string):boolean{
 const run=spawnSync(binary,["--help"],{stdio:"ignore",timeout:P.smokeProbeMilliseconds});
 return run.status===0&&run.signal===null;
}

/** 🗂️ Where the contract record of a binary lives: beside the artifact folder, keyed by the digest of the binary, because the folder belongs to the artifact publication and holds nothing but its files. */
function greenContractsRecordV1(binary:string,digest:string):string{return join(dirname(dirname(binary)),P.contractsDirectory,digest+".json");}

/** 📝️ Records the contract digests of the source cut a binary was compiled from next to the binary, bound to its digest: the build knows its cut, a later publication must never ask the live tree, which moves on while an install runs. Returns whether the record was written (the binary embeds every contract file of the cut verbatim). Never throws.
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts */
export async function recordGreenContractsV1(options:Readonly<{root:string;binary:string}>):Promise<boolean>{
 try{
  const bytes=readFileSync(options.binary),contracts=greenContractsV1(options.root,bytes);
  if(contracts===undefined)return false;
  const digest=createHash("sha256").update(bytes).digest("hex"),target=greenContractsRecordV1(options.binary,digest),temporary=`${target}.${process.pid}.tmp`;
  await mkdir(dirname(target),{recursive:true});await writeFile(temporary,JSON.stringify({version:1,binary:digest,contracts})+"\n");
  await rename(temporary,target);
  return true;
 }catch{return false;}
}

/** 📖️ The contract digests recorded for exactly this binary, `undefined` when there is no record, it is of another binary or not of the shape. */
export function recordedGreenContractsV1(binary:string):Readonly<Record<string,string>>|undefined{
 try{
  const digest=sha256(binary);if(digest===undefined)return undefined;
  const record=JSON.parse(readFileSync(greenContractsRecordV1(binary,digest),"utf8")) as {version?:unknown;binary?:unknown;contracts?:Record<string,unknown>};
  if(record.version!==1||record.binary!==digest||typeof record.contracts!=="object"||record.contracts===null)return undefined;
  const out:Record<string,string>={};
  for(const row of GREEN_CONTRACTS_V1){const digest=record.contracts[row.path];if(typeof digest!=="string"||!/^[a-f0-9]{64}$/u.test(digest))return undefined;out[row.path]=digest;}
  return out;
 }catch{return undefined;}
}

class RestoreOnlyV1 extends Error{}

/** 🏁️ What the adoption did: `adopted` (a green payload now lies in the build output), `current` (the installed binary already is the newest green one; its payload lies in the build output), `build` (nothing usable: the caller compiles). */
export type GreenAdoptionV1=Readonly<{state:"adopted"|"current"|"build";receipt?:GreenReceiptV1;reason?:string}>;

/** 🟢️ Takes the newest green generation of this host class instead of compiling the live tree: the receipts of the fleet are ranked by the selection rule, the payload of the first one that restores (every file checked against its digest and the manifest of its source cut) is staged aside, proven by the digests of its receipt and its smoke, and only then placed into the build output where the install finds it, so a failed adoption leaves the output and the installation untouched and the next receipt or the local compile follows.
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts */
export async function adoptGreenRepoReleaseV1(options:Readonly<{binary:string;publication:BuiltArtifactsPublicationV1;context:FleetFetchContextV1;home:string;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;nowMs?:number;stale?:boolean;check?:()=>void;smoke?:(binary:string)=>boolean}>):Promise<GreenAdoptionV1>{
 const environment=options.environment??process.env,say=options.say??((line:string)=>console.log(line)),check=options.check??(()=>{}),smoke=options.smoke??greenSmokeV1;
 const triple=greenTripleV1(options.host),root=options.context.root,output=dirname(options.binary);
 if(triple===undefined||options.context.storeRoot===undefined||root===undefined){const reason=triple===undefined?"no host class":"no fleet store";say(greenTextV1("build",{triple:triple??"?",reason},environment));return {state:"build",reason};}
 const contracts=greenContractsV1(root);
 if(contracts===undefined){const reason="noContracts";say(greenTextV1("build",{triple,reason},environment));return {state:"build",reason};}
 if(options.stale===true)say(greenTextV1("heal",{},environment));
 const receipts=greenReceiptsV1(options.context.storeRoot,triple),verified=await greenVerifiedV1(greenRegistryVerifyV1({root,storeRoot:options.context.storeRoot,environment}),receipts),installed=greenInstalledV1(options.home,environment),decision=greenSelectV1({receipts,verified,triple,...installed===undefined?{}:{installedBinary:installed.binary},...options.stale===true?{installedStale:true}:{},need:{contracts},nowMs:options.nowMs??Date.now()});
 if(decision.action==="build"){say(greenTextV1("build",{triple,reason:decision.reason!},environment));return {state:"build",reason:decision.reason!};}
 for(const [index,digest] of decision.order.entries()){
  check();
  const receipt=receipts.find(row=>row.binary.sha256===digest)!;
  if(!await greenPayloadPresentV1(options.context,receipt,options.host))continue;
  const closure=receipt.sourceClosure.slice(0,12),name=receipt.generation.slice(0,12),values={generation:name,triple,closure};
  const here=sha256(options.binary)===receipt.binary.sha256&&sha256(join(output,receipt.release.name))===receipt.release.sha256;
  const state=index===0&&decision.action==="current"?"current":"adopted";
  if(here){say(greenTextV1(state==="current"?"current":"adopted",values,environment));return {state,receipt};}
  const staging=machinePathV1(root,...P.stagingDirectory,`${digest.slice(0,16)}-${process.pid}`);
  try{
   await rm(staging,{recursive:true,force:true});await mkdir(staging,{recursive:true});
   const outcome=await shareBuiltArtifactsV1({kind:receipt.kind,name:receipt.name,sourceClosure:receipt.sourceClosure,identity:receipt.identity,base:staging,artifacts:[receipt.binary.name,receipt.release.name],executables:[receipt.binary.name],context:options.context,environment,say:()=>{},...options.host===undefined?{}:{host:options.host}},async()=>{throw new RestoreOnlyV1();}).catch(error=>{if(error instanceof RestoreOnlyV1)return undefined;throw error;});
   if(outcome?.source!=="restored")throw Error(greenTextV1("rejected",{...values,reason:"payload not restorable"},{SEMIO_LANGUAGE:"en"}));
   if(sha256(join(staging,receipt.binary.name))!==receipt.binary.sha256||sha256(join(staging,receipt.release.name))!==receipt.release.sha256)throw Error("payload differs from its receipt");
   if(!smoke(join(staging,receipt.binary.name)))throw Error("smoke failed");
   check();
   await mkdir(output,{recursive:true});
   await publishBuiltArtifactsV1({from:staging,base:output,artifacts:[receipt.binary.name,receipt.release.name],publication:options.publication});
   say(greenTextV1(state==="current"?"current":"adopted",values,environment));
   return {state,receipt};
  }catch(error){
   check();
   say(greenTextV1("rejected",{...values,reason:String((error as Error)?.message??error).slice(0,200)},environment));
  }finally{await rm(staging,{recursive:true,force:true}).catch(()=>{});}
 }
 say(greenTextV1("build",{triple,reason:"unrestorable"},environment));
 return {state:"build",reason:"unrestorable"};
}

export type GreenPublicationOutcomeV1="published"|"adopted"|"unfleeted"|"refused";
/** 🟢️ Publishes the generation an install activated, and says precisely what happened: `published` (this host built it for its class and put its receipt into the store), `adopted` (the store already holds a receipt of this very binary, so another host built and published it and this host installed it: nothing to publish), `unfleeted` (the machine belongs to no fleet: no host class or no fleet store) or `refused` (the build owes a receipt and cannot give it; `reason` says why). Only the host that built the binary publishes it.
 * @see ./🧪️tests/🟦️.ts */
export async function publishGreenRepoReleaseV1(options:Readonly<{binary:string;context:FleetFetchContextV1;generation:string;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;nowMs?:number}>):Promise<Readonly<{published:boolean;outcome:GreenPublicationOutcomeV1;reason?:string}>>{
 const environment=options.environment??process.env,say=options.say??((line:string)=>console.log(line));
 try{
  const triple=greenTripleV1(options.host),root=options.context.root,manifest=await readBuiltArtifactsManifestV1(dirname(options.binary));
  const stop=(reason:string)=>{say(greenTextV1("notPublished",{reason},environment));return {published:false,outcome:"refused" as const,reason};};
  if(triple===undefined||root===undefined||options.context.storeRoot===undefined){say(greenTextV1("unfleeted",{},environment));return {published:false,outcome:"unfleeted" as const,reason:triple===undefined?"no host class":"no fleet store"};}
  if(manifest===undefined||manifest.name!==P.name||manifest.artifacts[0]?.path!==basename(options.binary)||manifest.artifacts[1]?.path!==release.definitions.publication.const.filename)return stop("the build carries no built-artifacts manifest");
  if(greenReceiptsV1(options.context.storeRoot,triple).some(row=>row.binary.sha256===manifest.artifacts[0]!.sha256)){say(greenTextV1("alreadyPublished",{generation:options.generation.slice(0,12),triple},environment));return {published:false,outcome:"adopted" as const,reason:"adopted"};}
  const receiptFile=JSON.parse(readFileSync(join(dirname(options.binary),release.definitions.publication.const.filename),"utf8")) as {toolchainIdentity?:string};
  const contracts=recordedGreenContractsV1(options.binary);
  if(contracts===undefined)return stop("the build left no contract record of its source cut for this binary");
  const row=greenReceiptOfBuildV1({manifest,contracts,releaseReceipt:receiptFile,generation:options.generation,triple,publisher:readFleetMachineV1(root)?.originId??"unknown",nowMs:options.nowMs??Date.now(),smoke:{help:true,toolDispatch:true}});
  if(row===undefined)return stop("the receipt is not of the schema");
  const signed=greenSignV1(root,row);
  if(signed===undefined||signed.signature.origin!==row.publisher)return stop("the publisher has no matching signing identity");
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
