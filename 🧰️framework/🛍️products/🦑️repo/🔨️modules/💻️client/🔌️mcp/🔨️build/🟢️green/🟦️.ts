import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {mkdir,rm} from "node:fs/promises";
import {spawnSync} from "node:child_process";
import {basename,dirname,join} from "node:path";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {readFleetMachineV1} from "../../../../📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {BUILT_ARTIFACTS_POLICY_V1,readBuiltArtifactsManifestV1,shareBuiltArtifactsV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {type FleetFetchContextV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {GREEN_GENERATION_POLICY_V1 as P,greenPayloadPresentV1,greenPublishV1,greenReceiptOfBuildV1,greenReceiptsV1,greenSelectV1,greenTextV1,greenTripleV1,type GreenReceiptV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts";
import {greenContractsV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
import {placeSetupRootV1,type SetupHostV1} from "../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧰️setup/🟦️.ts";
import {nativeRepoLayoutV1} from "../../📥️installation/✅️verification/🟨️.mjs";
import release from "../📦️release/🔣️.json" with {type:"json"};
import generation from "../../📥️installation/🧬️schema/🧬️generation.json" with {type:"json"};

const protocol=generation.$defs.Protocol.const,sha256=(path:string):string|undefined=>{try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return undefined;}};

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

class RestoreOnlyV1 extends Error{}

/** 🏁️ What the adoption did: `adopted` (a green payload now lies in the build output), `current` (the installed binary already is the newest green one; its payload lies in the build output), `build` (nothing usable: the caller compiles). */
export type GreenAdoptionV1=Readonly<{state:"adopted"|"current"|"build";receipt?:GreenReceiptV1;reason?:string}>;

/** 🟢️ Takes the newest green generation of this host class instead of compiling the live tree: the receipts of the fleet are ranked by the selection rule, the payload of the first one that restores (every file checked against its digest and the manifest of its source cut) is staged aside, proven by the digests of its receipt and its smoke, and only then placed into the build output where the install finds it, so a failed adoption leaves the output and the installation untouched and the next receipt or the local compile follows.
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/🟦️.ts */
export async function adoptGreenRepoReleaseV1(options:Readonly<{binary:string;context:FleetFetchContextV1;home:string;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;nowMs?:number;stale?:boolean;check?:()=>void;smoke?:(binary:string)=>boolean}>):Promise<GreenAdoptionV1>{
 const environment=options.environment??process.env,say=options.say??((line:string)=>console.log(line)),check=options.check??(()=>{}),smoke=options.smoke??greenSmokeV1;
 const triple=greenTripleV1(options.host),root=options.context.root,output=dirname(options.binary);
 if(triple===undefined||options.context.storeRoot===undefined||root===undefined){const reason=triple===undefined?"no host class":"no fleet store";say(greenTextV1("build",{triple:triple??"?",reason},environment));return {state:"build",reason};}
 const contracts=greenContractsV1(root);
 if(contracts===undefined){const reason="noContracts";say(greenTextV1("build",{triple,reason},environment));return {state:"build",reason};}
 if(options.stale===true)say(greenTextV1("heal",{},environment));
 const receipts=greenReceiptsV1(options.context.storeRoot,triple),installed=greenInstalledV1(options.home,environment),decision=greenSelectV1({receipts,triple,...installed===undefined?{}:{installedBinary:installed.binary},...options.stale===true?{installedStale:true}:{},need:{contracts},nowMs:options.nowMs??Date.now()});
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
   for(const file of [BUILT_ARTIFACTS_POLICY_V1.manifestName,receipt.release.name,receipt.binary.name])await placeSetupRootV1(join(staging,file),join(output,file));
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

/** 📤️ Publishes the generation an install just activated and proved: the receipt binds the manifest of the build output (its source cut and toolchain identity), the release receipt next to it, the generation, the host class and the smoke the install passed. Never throws; says what came of it in both languages. */
export async function publishGreenRepoReleaseV1(options:Readonly<{binary:string;context:FleetFetchContextV1;generation:string;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;nowMs?:number;releaseName:string}>):Promise<Readonly<{published:boolean;reason?:string}>>{
 const environment=options.environment??process.env,say=options.say??((line:string)=>console.log(line));
 try{
  const triple=greenTripleV1(options.host),root=options.context.root,manifest=await readBuiltArtifactsManifestV1(dirname(options.binary));
  const stop=(reason:string)=>{say(greenTextV1("notPublished",{reason},environment));return {published:false,reason};};
  if(triple===undefined||root===undefined)return stop("no host class");
  if(manifest===undefined||manifest.name!==P.name||manifest.artifacts[0]?.path!==basename(options.binary)||manifest.artifacts[1]?.path!==release.definitions.publication.const.filename)return stop("the build carries no built-artifacts manifest");
  const receiptFile=JSON.parse(readFileSync(join(dirname(options.binary),release.definitions.publication.const.filename),"utf8")) as {toolchainIdentity?:string};
  const contracts=greenContractsV1(root,readFileSync(options.binary));
  if(contracts===undefined)return stop("the contract files of the checkout are not the ones the binary embeds");
  const row=greenReceiptOfBuildV1({manifest,contracts,releaseReceipt:receiptFile,generation:options.generation,triple,publisher:readFleetMachineV1(root)?.originId??"unknown",nowMs:options.nowMs??Date.now(),smoke:{help:true,toolDispatch:true}});
  if(row===undefined)return stop("the receipt is not of the schema");
  const result=await greenPublishV1(options.context,row,options.host);
  say(greenTextV1(result.published?"published":"notPublished",{generation:options.generation.slice(0,12),triple,closure:row.sourceClosure.slice(0,12),reason:result.reason??""},environment));
  return result;
 }catch(error){const reason=String((error as Error)?.message??error).slice(0,200);say(greenTextV1("notPublished",{reason},environment));return {published:false,reason};}
}

