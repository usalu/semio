/** 🔏️ The stable code identity of the repo binaries: macOS keeps a consent only for a binary whose designated requirement is the same after a rebuild, so the binaries that hold the consent are signed ad hoc with a fixed identifier and a fixed requirement (`identifier "semio.repo"`) instead of the code directory hash the linker leaves. Everything here is a no-op off macOS; nothing touches the keychain, a signing identity or the consent database.
 * @see ./🧬️schema/🔣️.json the policy and the classes
 * @see https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/RequirementLang/RequirementLang.html the requirement language */
import {execFileSync} from "node:child_process";
import {createHash} from "node:crypto";
import {copyFileSync,readFileSync,renameSync,rmSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=Object.freeze({...schema.definitions.Policy.const});

/** 📜️ The policy of the stable identity, from the schema. */
export const STABLE_IDENTITY_POLICY_V1=policy;

/** 🔬️ Classifies the output of `codesign -d -r-` (pure; the vectors of `🧪️tests/🔏️identity` pin it, the Rust twin reads the same vectors). */
export function classifyRequirementV1(text){
 if(typeof text!=="string"||/code object is not signed|not signed at all/iu.test(text))return"unsigned";
 const line=text.split(/\r?\n/u).map(row=>row.replace(/^#\s*/u,"").trim()).find(row=>row.startsWith("designated =>"));
 if(line===undefined)return"unknown";
 if(line===policy.requirement)return"stable";
 if(/\b(anchor|certificate)\b/u.test(line))return"certificate";
 return/^designated => (cdhash H"[0-9a-f]+"(?: or )?)+$/u.test(line)?"cdhash":"unknown";
}

const supportedV1=platform=>policy.platforms.includes(platform);
const runV1=(file,args)=>{try{return execFileSync(file,args,{encoding:"utf8",timeout:policy.timeoutMilliseconds,stdio:["ignore","pipe","pipe"]});}catch(error){return String(error?.stdout??"")+String(error?.stderr??"");}};
const cacheV1=new Map();

/** 🪪️ The class of a binary's designated requirement; `unknown` off macOS or when `codesign` does not answer. Answers are remembered per path while size and modification time are the same (one process asks a few milliseconds once). `run` replaces the tool in tests. */
export function signatureClassV1(path,{platform=process.platform,run=runV1}={}){
 if(!supportedV1(platform))return"unknown";
 let key;try{const info=statSync(path);key=`${path}:${info.size}:${Math.trunc(info.mtimeMs)}`;}catch{return"unknown";}
 const known=cacheV1.get(key);if(known!==undefined)return known;
 const found=classifyRequirementV1(run(policy.tool,["-d","-r-",path]));
 cacheV1.set(key,found);return found;
}

/** 🧬️ The digest that stands for the consent identity of a binary: for a requirement that does not name the bytes (`stable`, `certificate`) the digest of the requirement, so a rebuild keeps it; otherwise the sha-256 of the file (the bytes are the identity). `undefined` when the file cannot be read. */
export function identityDigestV1(path,options={}){
 const found=signatureClassV1(path,options);
 if(found==="stable")return createHash("sha256").update(policy.requirement).digest("hex");
 if(found==="certificate")return createHash("sha256").update(`certificate:${policy.identifier}`).digest("hex");
 try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return undefined;}
}

/** ✍️ Gives a binary the stable identity: signs a copy next to it (a signed copy never replaces bytes in place, the running image of an in-place overwrite is killed by macOS), proves the copy satisfies the requirement and renames it over the original. Idempotent (`already`), `unsupported` off macOS or when the mode is `off`, `failed` with the reason when the tool refuses; the original is untouched on every failure. `run` and `environment` replace the system in tests. */
export function signStableIdentityV1(path,{platform=process.platform,environment=process.env,run=runV1}={}){
 if(!supportedV1(platform)||environment[policy.environment]==="off")return{state:"unsupported"};
 if(signatureClassV1(path,{platform,run})==="stable")return{state:"already"};
 const staged=join(dirname(path),`.${policy.identifier}-sign-${process.pid}`);
 try{
  copyFileSync(path,staged);
  const out=run(policy.tool,["--force","--sign","-","--identifier",policy.identifier,"-r="+policy.requirement,staged]);
  if(classifyRequirementV1(run(policy.tool,["-d","-r-",staged]))!=="stable")return{state:"failed",reason:String(out).trim().slice(0,400)||"requirement not applied"};
  renameSync(staged,path);cacheV1.clear();
  return{state:"signed"};
 }catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
 finally{rmSync(staged,{force:true});}
}
