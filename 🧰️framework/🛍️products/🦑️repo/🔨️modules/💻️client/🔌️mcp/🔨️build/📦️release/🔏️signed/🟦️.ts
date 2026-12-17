import {copyFile} from "node:fs/promises";
import {join} from "node:path";
import {nativeRepoExecutableEvidenceV1} from "../../../📥️installation/✅️verification/🟨️.mjs";
import {signStableIdentityV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";

/** 🔏️ The binary a release publishes, with the stable code identity: on macOS a copy of the compiler's executable is signed with the certificate of this machine and the fixed requirement `identifier "tech.semio.repo" and certificate leaf = H"<sha1>"` and the digest and size of the signed bytes replace the compiler's in the receipt, so the receipt, the generation pair and the dispatcher all record the digest of the signed file and the next install copies the signature byte for byte. Elsewhere, with `SEMIO_REPO_SIGNING=off`, or when the tool refuses (a bilingual line says so), the compiler's executable and receipt are returned unchanged.
 * @see ../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs the signing */
export async function signedReleaseBinaryV1<Facts extends Readonly<{binary:Readonly<{name:string;sha256:string;bytes:number}>}>>(source:string,facts:Facts,directory:string,options:Readonly<{platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>{status:number;output:string};home?:string;say?:(line:string)=>void;check?:()=>void}>={}):Promise<Readonly<{source:string;facts:Facts}>>{
 const copy=join(directory,"signed-"+facts.binary.name),probe={...options.platform===undefined?{}:{platform:options.platform},...options.environment===undefined?{}:{environment:options.environment},...options.run===undefined?{}:{run:options.run},...options.home===undefined?{}:{home:options.home}};
 const unchanged={source,facts};
 if(source!==copy)await copyFile(source,copy);
 const check=options.check??(()=>{}),original=nativeRepoExecutableEvidenceV1(copy,check);
 if(original.digest!==facts.binary.sha256||original.bytes!==facts.binary.bytes)throw Error("Frozen release executable bytes differ from verified compiler observation");
 const result=await signStableIdentityV1(copy,probe);
 if(result.state==="failed"){options.say?.(`The release binary keeps its code-hash identity (${result.reason}) / Das Release-Binary behält seine Code-Hash-Identität (${result.reason})`);return unchanged;}
 if(result.state==="unsupported")return unchanged;
 const signed=nativeRepoExecutableEvidenceV1(copy,check);
 return {source:copy,facts:{...facts,binary:{...facts.binary,sha256:signed.digest,bytes:signed.bytes}}};
}
