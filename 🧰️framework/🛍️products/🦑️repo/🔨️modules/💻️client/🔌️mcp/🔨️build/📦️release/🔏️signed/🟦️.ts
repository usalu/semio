import {createHash} from "node:crypto";
import {copyFile} from "node:fs/promises";
import {join} from "node:path";
import {nativeRepoExecutableEvidenceV1} from "../../../📥️installation/✅️verification/🟨️.mjs";
import {STABLE_IDENTITY_POLICY_V1,requirementV1,signStableIdentityV1,verifyStableIdentityV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {readMachineSigningFingerprintV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs";
import {shareBuiltArtifactsV1,type BuiltArtifactsRequestV1} from "../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";

/** 🎚️ Whether this release needs the stable code-signing identity. */
function releaseSigningRequiredV1(platform:string=process.platform,environment:Readonly<Record<string,string|undefined>>=process.env):boolean{
 return STABLE_IDENTITY_POLICY_V1.platforms.includes(platform)&&environment[STABLE_IDENTITY_POLICY_V1.environment]!=="off";
}

/** 🔑️ Selects the signed cache identity from the exact published signer, or leaves the cache dark until the machine is enrolled. */
export function releaseArtifactIdentityV1(identity:string,platform:string=process.platform,environment:Readonly<Record<string,string|undefined>>=process.env,pin?:string):string|undefined{
 if(!releaseSigningRequiredV1(platform,environment))return identity;
 if(pin===undefined||!/^[0-9a-f]{40}$/u.test(pin))return undefined;
 return createHash("sha256").update(JSON.stringify([identity,STABLE_IDENTITY_POLICY_V1.version,requirementV1("repo",pin)])).digest("hex");
}

type SigningOptions=Readonly<{platform?:string;environment?:Readonly<Record<string,string|undefined>>;home?:string;run?:(file:string,args:string[])=>{status:number;output:string};check?:()=>void}>;

/** 🔏️ Holds the published signing identity selected for a cache or Green candidate and rechecks it across verification. */
export function releaseArtifactSigningV1(options:SigningOptions={}){
 const {platform=process.platform,environment=process.env,home,run,check=()=>{}}=options;
 if(!releaseSigningRequiredV1(platform,environment))return {identity:(base:string)=>base};
 const read=()=>readMachineSigningFingerprintV1({home,platform}),pin=read();
 if(pin===undefined)return undefined;
 return {
  identity:(base:string)=>releaseArtifactIdentityV1(base,platform,environment,pin)!,
  verify:(base:string,names:readonly string[])=>{
   check();
   if(names.length===0||read()!==pin)return false;
   for(const name of names){
    if(!verifyStableIdentityV1(join(base,name),pin,{platform,...run===undefined?{}:{run}}))return false;
    check();
   }
   return read()===pin;
  },
 };
}

/** 📦️ Reuses only locally approved signed bundles. First-run signing stays with the existing local producer. */
export async function shareReleaseArtifactsV1(request:Omit<BuiltArtifactsRequestV1,"verifyArtifact"|"publishOnly">,build:()=>Promise<void>,options:SigningOptions={}):Promise<string>{
 const selected=releaseArtifactSigningV1(options),files=request.executables??[];
 if(selected!==undefined){
  const {verify}=selected,identity=selected.identity(request.identity);
  await shareBuiltArtifactsV1({...request,identity,...verify===undefined?{}:{verifyArtifact:(base:string)=>verify(base,files)}},build);
  return identity;
 }
 await build();
 const enrolled=releaseArtifactSigningV1(options);
 if(enrolled?.verify===undefined)throw Error("Published machine signing identity required for the release bundle / Die veröffentlichte Signaturidentität dieses Rechners ist für das Release erforderlich");
 const verify=enrolled.verify,identity=enrolled.identity(request.identity);
 await shareBuiltArtifactsV1({...request,identity,verifyArtifact:base=>verify(base,files),publishOnly:true},async()=>{});
 return identity;
}

/** 🔏️ Signs a verified copy, then receipts its signed bytes. Signing refusal stops the release. */
export async function signedReleaseBinaryV1<Facts extends Readonly<{binary:Readonly<{name:string;sha256:string;bytes:number}>}>>(source:string,facts:Facts,directory:string,options:SigningOptions={}):Promise<Readonly<{source:string;facts:Facts}>>{
 const {platform=process.platform,environment=process.env,run,home,check=()=>{}}=options;
 const required=releaseSigningRequiredV1(platform,environment),copy=required?join(directory,"signed-"+facts.binary.name):source;
 if(source!==copy)await copyFile(source,copy);
 const original=nativeRepoExecutableEvidenceV1(copy,check);
 if(original.digest!==facts.binary.sha256||original.bytes!==facts.binary.bytes)throw Error("Frozen release executable bytes differ from verified compiler observation");
 if(!required)return {source,facts};
 const result=await signStableIdentityV1(copy,{platform,environment,...run===undefined?{}:{run},...home===undefined?{}:{home}});
 if(result.state==="failed")throw Error(`Release signing failed for ${facts.binary.name} (${result.reason}) / Die Release-Signatur für ${facts.binary.name} ist fehlgeschlagen (${result.reason})`);
 if(result.state==="unsupported")throw Error("Stable code signing is required for this release / Dieses Release erfordert eine stabile Code-Signatur");
 const signed=nativeRepoExecutableEvidenceV1(copy,check);
 return {source:copy,facts:{...facts,binary:{...facts.binary,sha256:signed.digest,bytes:signed.bytes}}};
}
