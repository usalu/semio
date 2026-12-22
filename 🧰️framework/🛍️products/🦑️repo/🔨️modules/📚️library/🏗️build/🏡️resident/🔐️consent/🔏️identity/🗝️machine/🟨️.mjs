/** 🗝️ The per-machine code-signing identity: a self-signed certificate with the code-signing extended key usage, kept with its key in a dedicated keychain whose password is a 0600 file, created once without any prompt and reused for ever. The certificate hash is the machine state (`identity.json`, written last). Nothing here touches the login keychain, its search list or the trust settings; off macOS every call is a no-op.
 * @see ../🧬️schema/🔣️.json the policy and the state
 * @see https://developer.apple.com/documentation/security/certificate_key_and_trust_services/keys/storing_keys_in_the_keychain keychains
 * @see https://www.openssl.org/docs/man3.0/man1/openssl-req.html the certificate request */
import {execFileSync} from "node:child_process";
import {X509Certificate,randomBytes} from "node:crypto";
import {closeSync,constants,existsSync,fstatSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {homedir,hostname} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const policy=Object.freeze(schema.definitions.Policy.const),machine=policy.machine;

/** 🧰️ Runs a tool and answers its exit status and its text; a missing tool or a timeout is a non-zero status, never an exception. */
export const runToolV1=(file,args,{timeout=policy.timeoutMilliseconds}={})=>{
 try{return{status:0,output:execFileSync(file,args,{encoding:"utf8",timeout,stdio:["ignore","pipe","pipe"]})};}
 catch(error){return{status:typeof error?.status==="number"?error.status:1,output:String(error?.stdout??"")+String(error?.stderr??"")+(error?.code==="ENOENT"?`not found: ${file}`:"")};}
};

/** 📂️ The signing directory of an account (outside every protected folder, so a launchd job reads it without a consent). */
export const machineDirectoryV1=(home=homedir())=>join(home,...machine.directory);

const pathsV1=home=>{const directory=machineDirectoryV1(home);return{directory,keychain:join(directory,machine.keychain),password:join(directory,machine.password),state:join(directory,machine.state),certificate:join(directory,machine.certificate),lock:join(directory,machine.lock)};};

/** 🔬️ The SHA-1 of the DER of a PEM certificate as 40 lower-case hex digits (the value `certificate leaf = H"…"` names; `openssl x509 -fingerprint -sha1` prints the same). */
export const certificateSha1V1=pem=>new X509Certificate(pem).fingerprint.replaceAll(":","").toLowerCase();

/** 🏷️ The subject of the certificate of a host: the host name reduced to letters, digits, dot and dash and cut so the whole common name stays within the 64 characters of X.509 (`ub-common-name`).
 * @see https://www.rfc-editor.org/rfc/rfc5280#appendix-A.1 */
export const subjectV1=name=>machine.subject.replace("{host}",String(name).replace(/[^A-Za-z0-9.-]/gu,"-").slice(0,Math.max(1,64-machine.subject.replace("{host}","").length))||"machine");

/** 📜️ The OpenSSL configuration of the certificate: a distinguished name and the extensions of the policy (not a CA, digital signature, code signing, all critical). */
export const certificateConfigurationV1=subject=>["[req]","distinguished_name=dn","x509_extensions=ext","prompt=no","[dn]",`CN=${subject}`,"[ext]",...machine.extensions,""].join("\n");

const stateOf=paths=>{
 try{
  const value=JSON.parse(readFileSync(paths.state,"utf8"));
  return value?.version===2&&/^[0-9a-f]{40}$/u.test(value.sha1)&&typeof value.keychain==="string"?value:undefined;
 }catch{return undefined;}
};

/** 🪪️ Reads the published public fingerprint from a bounded, unchanged physical state file. */
export function readMachineSigningFingerprintV1({home=homedir(),platform=process.platform}={}){
 if(!policy.platforms.includes(platform))return undefined;
 const file=pathsV1(home).state;
 let fd;
 try{
  const original=lstatSync(file);
  if(!original.isFile()||constants.O_NOFOLLOW===undefined)return undefined;
  fd=openSync(file,constants.O_RDONLY|constants.O_NOFOLLOW);
  const before=fstatSync(fd),same=(a,b)=>a.isFile()&&b.isFile()&&a.dev===b.dev&&a.ino===b.ino&&a.size===b.size&&a.mtimeMs===b.mtimeMs&&a.ctimeMs===b.ctimeMs;
  if(!same(original,before)||before.size<2||before.size>machine.stateMaximumBytes)return undefined;
  const bytes=Buffer.alloc(before.size);
  let offset=0;
  while(offset<bytes.length){const count=readSync(fd,bytes,offset,bytes.length-offset,offset);if(!count)return undefined;offset+=count;}
  if(!same(before,fstatSync(fd))||!same(before,lstatSync(file)))return undefined;
  const value=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)),required=schema.definitions.State.required;
  if(!value||typeof value!=="object"||Array.isArray(value)||Object.keys(value).length!==required.length||!required.every(key=>Object.hasOwn(value,key))||value.version!==policy.version||typeof value.sha1!=="string"||!/^[0-9a-f]{40}$/u.test(value.sha1)||typeof value.subject!=="string"||typeof value.keychain!=="string"||typeof value.notAfter!=="string"||!Number.isSafeInteger(value.createdAtMs))return undefined;
  return value.sha1;
 }catch{return undefined;}finally{if(fd!==undefined)closeSync(fd);}
}

/** 🪪️ The identity of this machine as recorded: `{sha1,keychain,password,subject,notAfter}`, `undefined` when it was never created or a part is missing. Reads three small files, runs nothing. */
export function readMachineIdentityV1({home=homedir(),platform=process.platform}={}){
 if(!policy.platforms.includes(platform))return undefined;
 const paths=pathsV1(home),state=stateOf(paths);
 if(state===undefined||!existsSync(paths.keychain))return undefined;
 try{return Object.freeze({sha1:state.sha1,keychain:paths.keychain,password:readFileSync(paths.password,"utf8").trim(),subject:state.subject,notAfter:state.notAfter});}catch{return undefined;}
}

const lockedV1=async(paths,{now,sleep})=>{
 const started=now();
 for(;;){
  try{mkdirSync(paths.lock,{mode:0o700});return;}catch(error){
   if(error?.code!=="EEXIST")throw error;
   try{if(now()-statSync(paths.lock).mtimeMs>machine.lockStaleMilliseconds){rmSync(paths.lock,{recursive:true,force:true});continue;}}catch{continue;}
   if(now()-started>machine.lockWaitMilliseconds)throw Error("the signing identity is being created by another process for too long");
   await sleep(200);
  }
 }
};

const exportV1=(run,openssl,staging,passphrase)=>{
 const base=["pkcs12","-export","-inkey",join(staging,"key.pem"),"-in",join(staging,"certificate.pem"),"-out",join(staging,"identity.p12"),"-passout",`pass:${passphrase}`];
 const legacy=run(openssl,[...base,"-keypbe","PBE-SHA1-3DES","-certpbe","PBE-SHA1-3DES","-macalg","sha1"]);
 return legacy.status===0?legacy:run(openssl,base);
};

/** 🏭️ Makes sure this machine has its signing identity: `present` when the state, the keychain and the password exist and the keychain still lists the certificate, `created` after a new certificate was generated (RSA 2048, valid for a century) and imported into the dedicated keychain with a generated password, the signing tool allowed to use the key and no auto-lock, `unsupported` off macOS or when the mode is `off`, `failed` with the reason. Concurrent callers wait for one creator (a lock folder, stale after two minutes); a half-made identity is rebuilt from scratch because the state file is written last. `run`, `now`, `sleep`, `host` replace the system in tests. */
export async function ensureMachineIdentityV1({home=homedir(),platform=process.platform,environment=process.env,run=runToolV1,now=Date.now,sleep=milliseconds=>new Promise(resolve=>setTimeout(resolve,milliseconds)),host=hostname()}={}){
 if(!policy.platforms.includes(platform)||environment[policy.environment]==="off")return{state:"unsupported"};
 const paths=pathsV1(home),listed=known=>run(machine.keychainTool,["find-identity","-p","codesigning",known.keychain]).output.toLowerCase().includes(known.sha1);
 const existing=readMachineIdentityV1({home,platform});
 if(existing!==undefined&&listed(existing))return{state:"present",...existing};
 let staging;
 try{
  mkdirSync(paths.directory,{recursive:true,mode:0o700});
  await lockedV1(paths,{now,sleep});
  try{
   const again=readMachineIdentityV1({home,platform});
   if(again!==undefined&&listed(again))return{state:"present",...again};
   const openssl=machine.opensslCandidates.find(candidate=>run(candidate,["version"]).status===0);
   if(openssl===undefined)return{state:"failed",reason:"openssl is not available"};
   staging=mkdtempSync(join(paths.directory,".create-"));
   const subject=subjectV1(host),passphrase=randomBytes(24).toString("hex"),configuration=join(staging,"openssl.cnf");
   writeFileSync(configuration,certificateConfigurationV1(subject));
   const made=run(openssl,["req","-x509","-newkey",`rsa:${machine.bits}`,"-nodes","-keyout",join(staging,"key.pem"),"-out",join(staging,"certificate.pem"),"-days",String(machine.days),"-config",configuration]);
   if(made.status!==0)return{state:"failed",reason:`openssl req: ${made.output.trim().slice(-300)}`};
   const pem=readFileSync(join(staging,"certificate.pem"),"utf8"),sha1=certificateSha1V1(pem),notAfter=new X509Certificate(pem).validTo;
   const packed=exportV1(run,openssl,staging,passphrase);
   if(packed.status!==0)return{state:"failed",reason:`openssl pkcs12: ${packed.output.trim().slice(-300)}`};
   rmSync(paths.state,{force:true});rmSync(paths.keychain,{force:true});
   writeFileSync(paths.password,passphrase+"\n",{mode:0o600});
   const steps=[["create-keychain","-p",passphrase,paths.keychain],["set-keychain-settings",paths.keychain],["unlock-keychain","-p",passphrase,paths.keychain],["import",join(staging,"identity.p12"),"-k",paths.keychain,"-P",passphrase,"-T","/usr/bin/codesign"],["set-key-partition-list","-S",machine.partitions,"-s","-k",passphrase,paths.keychain]];
   for(const step of steps){
    const done=run(machine.keychainTool,step);
    if(done.status!==0){rmSync(paths.keychain,{force:true});return{state:"failed",reason:`security ${step[0]}: ${done.output.trim().slice(-300)}`};}
   }
   const state={version:2,sha1,subject,keychain:paths.keychain,notAfter,createdAtMs:now()},temporary=`${paths.state}.${process.pid}.tmp`;
   const record=JSON.stringify(state)+"\n";
   if(Buffer.byteLength(record)>machine.stateMaximumBytes)throw Error("signing identity state exceeds its byte limit");
   writeFileSync(temporary,record,{mode:0o600});renameSync(temporary,paths.state);
   writeFileSync(paths.certificate,pem,{mode:0o644});
   return{state:"created",sha1,keychain:paths.keychain,password:passphrase,subject,notAfter};
  }finally{
   if(staging!==undefined)rmSync(staging,{recursive:true,force:true});
   rmSync(paths.lock,{recursive:true,force:true});
  }
 }catch(error){return{state:"failed",reason:String(error?.message??error).slice(0,400)};}
}

/** 🔓️ Unlocks the dedicated keychain so that the signing tool never asks (a locked keychain makes `codesign` fail or, worse, wait for a dialog nobody can answer). `true` when the keychain answered. */
export const unlockMachineKeychainV1=(identity,run=runToolV1)=>run(machine.keychainTool,["unlock-keychain","-p",identity.password,identity.keychain]).status===0;
