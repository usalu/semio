import {createHash} from "node:crypto";
import {copyFile,readFile,stat} from "node:fs/promises";
import {join} from "node:path";
import {signStableIdentityV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";

/** 🔏️ The binary a release publishes, with the stable code identity: on macOS a copy of the compiler's executable is signed ad hoc with the fixed requirement `identifier "semio.repo"` and the digest and size of the signed bytes replace the compiler's in the receipt, so the receipt, the generation pair and the dispatcher all record the digest of the signed file and the next install copies the signature byte for byte. Elsewhere, with `SEMIO_REPO_SIGNING=off`, or when the tool refuses (a bilingual line says so), the compiler's executable and receipt are returned unchanged.
 * @see ../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs the signing */
export async function signedReleaseBinaryV1<Facts extends Readonly<{binary:Readonly<{name:string;sha256:string;bytes:number}>}>>(source:string,facts:Facts,directory:string,options:Readonly<{platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>string;say?:(line:string)=>void}>={}):Promise<Readonly<{source:string;facts:Facts}>>{
 const copy=join(directory,"signed-"+facts.binary.name),probe={...options.platform===undefined?{}:{platform:options.platform},...options.environment===undefined?{}:{environment:options.environment},...options.run===undefined?{}:{run:options.run}};
 const unchanged={source,facts};
 await copyFile(source,copy);
 const result=signStableIdentityV1(copy,probe);
 if(result.state==="failed"){options.say?.(`The release binary keeps its code-hash identity (${result.reason}) / Das Release-Binary behält seine Code-Hash-Identität (${result.reason})`);return unchanged;}
 if(result.state==="unsupported")return unchanged;
 const bytes=await readFile(copy),size=(await stat(copy)).size;
 return {source:copy,facts:{...facts,binary:{...facts.binary,sha256:createHash("sha256").update(bytes).digest("hex"),bytes:size}}};
}
