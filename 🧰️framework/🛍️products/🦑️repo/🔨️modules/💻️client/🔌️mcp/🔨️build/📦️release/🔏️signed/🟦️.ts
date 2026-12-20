import {createHash} from "node:crypto";
import {copyFile} from "node:fs/promises";
import {join} from "node:path";
import {nativeRepoExecutableEvidenceV1} from "../../../📥️installation/✅️verification/🟨️.mjs";
import {STABLE_IDENTITY_POLICY_V1,signStableIdentityV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";

/** 🎚️ Whether this release needs the stable code-signing identity. */
function releaseSigningRequiredV1(platform:string=process.platform,environment:Readonly<Record<string,string|undefined>>=process.env):boolean{
 return STABLE_IDENTITY_POLICY_V1.platforms.includes(platform)&&environment[STABLE_IDENTITY_POLICY_V1.environment]!=="off";
}

/** 🔑️ Binds the cache identity of a signed release to the stable signing policy. */
export function releaseArtifactIdentityV1(identity:string,platform:string=process.platform,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 if(!releaseSigningRequiredV1(platform,environment))return identity;
 return createHash("sha256").update(JSON.stringify([identity,STABLE_IDENTITY_POLICY_V1.version,STABLE_IDENTITY_POLICY_V1.requirement])).digest("hex");
}

/** 🔏️ Signs a verified copy, then receipts its signed bytes. Signing refusal stops the release. */
export async function signedReleaseBinaryV1<Facts extends Readonly<{binary:Readonly<{name:string;sha256:string;bytes:number}>}>>(source:string,facts:Facts,directory:string,options:Readonly<{platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>{status:number;output:string};home?:string;check?:()=>void}>={}):Promise<Readonly<{source:string;facts:Facts}>>{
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
