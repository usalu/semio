/** 🔏️ The stable code identity of the repo binaries: macOS keeps a consent only for a binary whose designated requirement is the same after a rebuild, so every binary the repo installs or produces for execution is signed with the self-signed certificate of this machine and a fixed identifier; the requirement `identifier "<fixed>" and certificate leaf = H"<sha1>"` names neither bytes nor build. Everything here is a no-op off macOS; the login keychain, the trust settings and the consent database are never touched.
 * @see ./🧬️schema/🔣️.json the policy and the classes
 * @see ./🗝️machine/🟨️.mjs the certificate of the machine
 * @see https://developer.apple.com/library/archive/documentation/Security/Conceptual/CodeSigningGuide/RequirementLang/RequirementLang.html the requirement language */
import {createHash} from "node:crypto";
import {spawnSync} from "node:child_process";
import {copyFileSync,readFileSync,renameSync,rmSync,statSync} from "node:fs";
import {homedir} from "node:os";
import {basename,dirname,join} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=Object.freeze({...schema.definitions.Policy.const});

/** 📜️ The policy of the stable identity, from the schema. */
export const STABLE_IDENTITY_POLICY_V1=policy;

const PREFIX="designated => ",escape=text=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&"),
 identityPolicyReadyV1=()=>policy.identifiers!==null&&typeof policy.identifiers==="object"&&["repo","host","status"].every(kind=>typeof policy.identifiers[kind]==="string"&&/^[a-z0-9][a-z0-9.-]{0,127}$/u.test(policy.identifiers[kind]))&&policy.requirement==='designated => identifier "{identifier}" and certificate leaf = H"{sha1}"',
 stableLine=identityPolicyReadyV1()?new RegExp(`^${escape(PREFIX)}identifier "(?:${Object.values(policy.identifiers).map(escape).join("|")})" and certificate leaf = H"[0-9a-f]{40}"$`,"u"):undefined;

const runToolV1=(file,args)=>{const result=spawnSync(file,args,{encoding:"utf8",timeout:policy.timeoutMilliseconds,maxBuffer:1048576});return{status:result.status??-1,output:(result.stdout??"")+(result.stderr??"")};};

/** 🧮️ The designated requirement of a kind of binary (`repo`, `host`, `status`) for the certificate hash of a machine (pure; the vectors of `🧪️tests/🔏️identity` pin it and the Python oracle derives it independently). */
export function requirementV1(kind,sha1){
 if(!identityPolicyReadyV1())throw Error("Complete machine signing policy required");
 const identifier=policy.identifiers[kind];
 if(identifier===undefined)throw Error(`Known identity kind required: ${Object.keys(policy.identifiers).join(", ")}`);
 if(typeof sha1!=="string"||!/^[0-9a-f]{40}$/u.test(sha1))throw Error("Lower-case SHA-1 of 40 hex digits required");
 return policy.requirement.replace("{identifier}",identifier).replace("{sha1}",sha1);
}

/** ✅️ The expression `codesign --verify -R=` takes: the requirement without its `designated =>` prefix. */
export const verifyExpressionV1=requirement=>requirement.startsWith(PREFIX)?requirement.slice(PREFIX.length):requirement;

const lineOf=text=>typeof text==="string"?text.split(/\r?\n/u).map(row=>row.replace(/^#\s*/u,"").trim()).find(row=>row.startsWith(PREFIX)):undefined;

/** 🔬️ Classifies the output of `codesign -d -r-` (pure; the vectors pin it, the Python oracle reads the same vectors). `stable` is a fixed identifier of the policy with a certificate leaf hash. */
export function classifyRequirementV1(text){
 if(typeof text!=="string"||/code object is not signed|not signed at all/iu.test(text))return"unsigned";
 const line=lineOf(text);
 if(line===undefined)return"unknown";
 if(stableLine?.test(line))return"stable";
 if(/\b(anchor|certificate)\b/u.test(line))return"certificate";
 return/^designated => (cdhash H"[0-9a-f]+"(?: or )?)+$/u.test(line)?"cdhash":"unknown";
}

const supportedV1=platform=>policy.platforms.includes(platform);
const cacheV1=new Map();
const inspectV1=(path,{platform,run})=>{
 if(!supportedV1(platform))return{signature:"unknown"};
 let key;try{const info=statSync(path);key=`${path}:${info.size}:${Math.trunc(info.mtimeMs)}`;}catch{return{signature:"unknown"};}
 const known=cacheV1.get(key);if(known!==undefined)return known;
 const text=run(policy.tool,["-d","-r-",path]).output,found={signature:classifyRequirementV1(text),requirement:lineOf(text)};
 cacheV1.set(key,found);return found;
};

/** 🪪️ The class of a binary's designated requirement; `unknown` off macOS or when `codesign` does not answer. Answers are remembered per path while size and modification time are the same. `run` replaces the tool in tests. */
export function signatureClassV1(path,{platform=process.platform,run=runToolV1}={}){return inspectV1(path,{platform,run}).signature;}

/** 🧬️ The digest that stands for the consent identity of a binary: for a requirement that does not name the bytes (`stable`, `certificate`) the digest of the requirement text, so a rebuild keeps it; otherwise the sha-256 of the file (the bytes are the identity). `undefined` when the file cannot be read. */
export function identityDigestV1(path,options={}){
 const {signature,requirement}=inspectV1(path,{platform:options.platform??process.platform,run:options.run??runToolV1});
 if((signature==="stable"||signature==="certificate")&&requirement!==undefined)return createHash("sha256").update(requirement).digest("hex");
 try{return createHash("sha256").update(readFileSync(path)).digest("hex");}catch{return undefined;}
}

/** 🔍️ Proves an installed or restored binary has the exact designated signature of the approved machine pin. */
export function verifyStableIdentityV1(path,pin,{platform=process.platform,run=(tool,args)=>runToolV1("/usr/bin/"+tool,args)}={}){
 if(!supportedV1(platform))return false;
 try{
  const requirement=requirementV1("repo",pin);
  const proof=run(policy.tool,["--verify","--strict","--all-architectures",`-R=${verifyExpressionV1(requirement)}`,path]);
  if(proof.status!==0)return false;
  const displayed=run(policy.tool,["-d","-r-",path]);
  return displayed.status===0&&lineOf(displayed.output)===requirement;
 }catch{return false;}
}

/** ✍️ Gives a binary (or, when the path is a folder such as an app bundle, the bundle in place) the stable identity of its kind: signs a copy next to a file (a signed copy never replaces bytes in place, the running image of an in-place overwrite is killed by macOS), unlocks the keychain, proves the copy satisfies the requirement with `codesign --verify -R` and renames it over the original. Idempotent (`already`), `unsupported` off macOS or when the mode is `off`, `failed` with the reason when the tool refuses; the original is untouched on every failure. The result carries the `requirement` that was applied. `run`, `environment` and `home` replace the system in tests; the function is the one entry for the install publication, the release publication and every native-build fallback.
 * @param {string} path the binary or bundle
 * @param {{kind?:"repo"|"host"|"status";platform?:string;environment?:Record<string,string|undefined>;run?:(file:string,args:string[])=>{status:number;output:string};home?:string}} [options] */
export async function signStableIdentityV1(path,{kind="repo",platform=process.platform,environment=process.env,run=runToolV1,home=homedir()}={}){
 if(!supportedV1(platform)||environment[policy.environment]==="off")return{state:"unsupported"};
 if(!identityPolicyReadyV1())return{state:"failed",reason:"complete machine signing policy required"};
 let machine;try{machine=await import("./🗝️machine/🟨️.mjs");}catch{return{state:"failed",reason:"machine signing owner unavailable"};}
 const {ensureMachineIdentityV1,readMachineIdentityV1,unlockMachineKeychainV1}=machine;
 if(typeof ensureMachineIdentityV1!=="function"||typeof readMachineIdentityV1!=="function"||typeof unlockMachineKeychainV1!=="function")return{state:"failed",reason:"machine signing owner incomplete"};
 let made;try{made=await ensureMachineIdentityV1({home,platform,environment,run});}catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
 if(!made||typeof made.state!=="string")return{state:"failed",reason:"machine signing owner returned an invalid result"};
 if(made.state==="failed")return{state:"failed",reason:made.reason};
 if(made.state==="unsupported")return{state:"unsupported"};
 let identity,requirement;try{identity=readMachineIdentityV1({home,platform});if(!identity||typeof identity.keychain!=="string"||!identity.keychain)throw Error("the signing identity of this machine is not readable");requirement=requirementV1(kind,identity.sha1);}catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
 const verify=target=>run(policy.tool,["--verify","--strict",`-R=${verifyExpressionV1(requirement)}`,target]);
 if(inspectV1(path,{platform,run}).requirement===requirement){
  const proof=verify(path);
  return proof.status===0?{state:"already",requirement}:{state:"failed",reason:proof.output.trim().slice(-400)||"existing stable signature could not be verified"};
 }
 let folder=false;try{folder=statSync(path).isDirectory();}catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
 const staged=folder?path:join(dirname(path),`.${basename(path)}-sign-${process.pid}`);
 try{
  if(!folder)copyFileSync(path,staged);
  if(!unlockMachineKeychainV1(identity,run))return{state:"failed",reason:"the signing keychain could not be unlocked"};
  const out=run(policy.tool,["--force","--keychain",identity.keychain,"--sign",identity.sha1,"--identifier",policy.identifiers[kind],"-r="+requirement,staged]);
  if(out.status!==0)return{state:"failed",reason:out.output.trim().slice(-400)||"codesign refused"};
  const proof=verify(staged);
  if(proof.status!==0||inspectV1Fresh(staged,run)!==requirement)return{state:"failed",reason:proof.output.trim().slice(-400)||"requirement not applied"};
  if(!folder)renameSync(staged,path);
  cacheV1.clear();
  return{state:"signed",requirement};
 }catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
 finally{if(!folder)rmSync(staged,{force:true});}
}

const inspectV1Fresh=(path,run)=>lineOf(run(policy.tool,["-d","-r-",path]).output);
