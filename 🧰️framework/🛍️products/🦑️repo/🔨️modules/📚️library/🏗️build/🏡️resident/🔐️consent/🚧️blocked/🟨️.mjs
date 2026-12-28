/** 🚧️ The consent probe of every repo door and the typed fault `consent-blocked`: a bounded read of one file of the protected checkout plus a write below `.cache`, run by a throwaway child that has the access of the door, ends within a bound with `ok`, `denied` (EPERM) or `timeout` (a consent dialog parks the call and nothing ends it), and a blocked door ends with a fault in English and German that names the binary to give the consent to and the one step to take.
 * @see ./🧬️schema/🔣️.json the policy, the verdict, the fault and the grant pin
 * @see ../🟨️.mjs the listing probes this one completes
 * @see https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.files.user-selected.read-write the consent of the protected folders */
import {execFileSync,fork} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {isAbsolute,join} from "node:path";
import {fileURLToPath} from "node:url";
import catalog from "../../../📖️texts/🔣️.json" with {type:"json"};
import {refuseBuildV1} from "../../../📖️texts/🟦️.ts";
import {accessDirectoryV1,consentIdentityV1,protectedFolderOfV1} from "../🟨️.mjs";
import {identityDigestV1,signatureClassV1} from "../🔏️identity/🟨️.mjs";
import {isHostExecutableV1} from "../🏠️host/🟨️.mjs";
import {responsiblePidV1} from "../🧷️responsibility/🟨️.mjs";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=Object.freeze({...schema.definitions.Policy.const}),generation=new RegExp(policy.generationPattern,"u");

/** 📜️ The policy of the consent door, from the schema. */
export const CONSENT_BLOCKED_POLICY_V1=policy;

/** 🕰️ The bound of the probe: the environment value when it is a whole number of at least 50 ms, else the schema's. */
export function consentBlockedWindowV1(environment=process.env){
 const value=Number(environment[policy.timeoutEnvironment]);
 return Number.isSafeInteger(value)&&value>=50?value:policy.timeoutMilliseconds;
}

/** 🔬️ Judges what the probe child reported: an EPERM of the read or of the write is `denied` with `cause: "denied"` (the answer of the consent; EACCES and a missing file are ordinary and no consent problem), everything else is `ok`. Pure, the vectors of `🧪️tests/🚧️consent-blocked` pin it. */
export function judgeConsentChildV1(message,{root,folder}){
 const place={read:join(root,policy.readFile),write:join(root,policy.writeDirectory)};
 for(const step of["read","write"])if(message?.[step]==="EPERM")return{state:"denied",folder,cause:"denied",step,place:place[step],error:"EPERM"};
 return{state:"ok",folder};
}

/** 🚪️ Probes the checkout the way the work reads and writes it and never blocks: a checkout that needs no consent is `unprotected` and is not touched, a child that reports EPERM gives `denied` (`cause: "denied"`), a child that has not finished within `timeoutMilliseconds` gives `waiting` (`cause: "timeout"`) and the step it hung in (it is killed and never awaited, it may stay parked until the dialog is answered), a child that cannot start or ends without an answer is `ok` because nothing proves a refusal. `start(script,[root],options)` replaces the fork in tests; the states are those of the listing probes (`unprotected`, `ok`, `denied`, `waiting`). */
export function probeConsentBlockedV1(root,{platform=process.platform,home=homedir(),timeoutMilliseconds=consentBlockedWindowV1(),start=fork,script=fileURLToPath(new URL("./🔎️child/🟨️.mjs",import.meta.url)),environment=process.env,execPath=process.execPath}={}){
 const folder=protectedFolderOfV1(root,{platform,home});
 if(folder===undefined)return Promise.resolve({state:"unprotected",folder:""});
 return new Promise(done=>{
  let child,timer,settled=false,step="start";
  const finish=verdict=>{
   if(settled)return;settled=true;clearTimeout(timer);
   try{child?.kill?.("SIGKILL");}catch{}
   try{child?.unref?.();child?.channel?.unref?.();}catch{}
   done(verdict);
  };
  try{child=start(script,[root],{execPath,env:environment,detached:process.platform!=="win32",windowsHide:true,stdio:["ignore","ignore","ignore","ipc"]});}catch{finish({state:"ok",folder});return;}
  child.on("message",message=>{
   if(typeof message?.at==="string"&&schema.definitions.Step.enum.includes(message.at))step=message.at;
   else if(message?.done===true)finish(judgeConsentChildV1(message,{root,folder}));
  });
  child.once("error",()=>finish({state:"ok",folder}));
  child.once("exit",()=>{setTimeout(()=>finish({state:"ok",folder}),policy.settleMilliseconds);});
  timer=setTimeout(()=>finish({state:"waiting",folder,cause:"timeout",step,place:step==="read"?join(root,policy.readFile):step==="write"?join(root,policy.writeDirectory):root,error:"no answer"}),timeoutMilliseconds);
 });
}

/** 🪪️ The binary macOS judges the consent for, from the path of the executable: a generation directory (`.../semio/repo/g/<hash>/repo`) changes with every install and the consent of an ad-hoc signed binary is bound to its code directory hash, so the stable public entry (`~/.local/bin/repo`) is named instead; every other path is its own binary. */
export function responsibleBinaryV1(executable,{platform=process.platform,home=homedir()}={}){
 if(platform==="win32"||typeof executable!=="string"||executable==="")return executable;
 return generation.test(executable)?join(home,...policy.publicEntry):executable;
}

const executableOfPidV1=pid=>{
 try{const path=execFileSync("ps",["-p",String(pid),"-o","comm="],{encoding:"utf8",timeout:2000,stdio:["ignore","pipe","ignore"]}).trim();return isAbsolute(path)?path:undefined;}catch{return undefined;}
};

/** 🧷️ The binary that macOS holds responsible for this process (the app or the binary the consent has to be given to), `undefined` where the system does not tell; `responsible` and `executableOf` replace the system calls in tests. */
export async function resolveResponsibleBinaryV1({pid=process.pid,platform=process.platform,home=homedir(),environment=process.env,responsible=responsiblePidV1,executableOf=executableOfPidV1}={}){
 const found=platform==="darwin"?await responsible(pid,{platform}):undefined,path=found===undefined?undefined:executableOf(found);
 const chosen=path??(platform==="darwin"?consentIdentityV1({platform,home,environment})?.path:undefined);
 return chosen===undefined?undefined:responsibleBinaryV1(chosen,{platform,home});
}

const stampOfV1=path=>{try{const info=statSync(path);return`${info.size}:${Math.trunc(info.mtimeMs)}`;}catch{return undefined;}};
const digestOfV1=path=>identityDigestV1(path);
const grantFileV1=(root,options)=>join(accessDirectoryV1(root,options),policy.grantFile);
const readGrantV1=(root,options)=>{try{const value=JSON.parse(readFileSync(grantFileV1(root,options),"utf8"));return value?.version===1&&typeof value.binary==="string"&&typeof value.sha256==="string"&&typeof value.stamp==="string"?value:undefined;}catch{return undefined;}};

/** ✅️ Records that this binary passed the probe for this checkout (the grant pin `grant.json` next to the access receipts); nothing is hashed while the file's size and modification time are the recorded ones, so a passing door costs one `stat`. */
export function rememberConsentGrantV1(root,binary,{platform=process.platform,home=homedir(),environment=process.env,digest=digestOfV1,stamp=stampOfV1,now=Date.now}={}){
 if(typeof binary!=="string"||binary==="")return;
 const options={platform,home,environment},current=stamp(binary),known=readGrantV1(root,options);
 if(current===undefined||known?.binary===binary&&known.stamp===current&&known.root===root&&now()-known.at<policy.freshMilliseconds/2)return;
 const sha256=digest(binary);
 if(sha256===undefined)return;
 const file=grantFileV1(root,options),temporary=`${file}.${process.pid}.tmp`;
 try{mkdirSync(join(file,".."),{recursive:true,mode:0o700});writeFileSync(temporary,JSON.stringify({version:1,binary,sha256,stamp:current,root,at:now()}),{mode:0o600});renameSync(temporary,file);}catch{rmSync(temporary,{force:true});}
}

/** ⏩️ Whether a passing probe of this checkout is recent enough to trust: the grant pin names this checkout, the binary it names still has the size and modification time that were recorded and the pin is younger than `freshMilliseconds`; the door then skips the child (the listing probes of the door still run). */
export function consentGrantFreshV1(root,{platform=process.platform,home=homedir(),environment=process.env,stamp=stampOfV1,now=Date.now}={}){
 const known=readGrantV1(root,{platform,home,environment});
 return known!==undefined&&known.root===root&&now()-known.at<policy.freshMilliseconds&&known.at<=now()&&stamp(known.binary)===known.stamp;
}

/** 🪪️ Whether the identity of a binary is the one that last passed the probe: `same`, `changed` (another sha-256 than the recorded one: the consent of the earlier identity does not carry over) or `unknown`. */
export function consentIdentityStateV1(root,binary,{platform=process.platform,home=homedir(),environment=process.env,digest=digestOfV1}={}){
 const known=readGrantV1(root,{platform,home,environment}),current=typeof binary==="string"&&binary!==""?digest(binary):undefined;
 if(known===undefined||current===undefined||known.binary!==binary)return"unknown";
 return known.sha256===current?"same":"changed";
}

const fillV1=(key,fields,language)=>catalog.messages[key][language].replace(/\{(\w+)\}/gu,(_all,name)=>String(fields[name]??""));

/** 🧩️ The text that names each step of the probe. */
const partKeysV1=Object.freeze({start:"resident.consent-blocked-part-start",read:"resident.consent-blocked-part-read",write:"resident.consent-blocked-part-write"});

/** 🙋️ The typed fault `consent-blocked` of a blocked verdict: the door, the cause, the part that was refused or hung, the place, the binary and what the grant pin says about its identity, with the text and the one user step in English and German (the shape `🧬️schema` `Fault`). A verdict that is not blocked is no fault. */
export function consentBlockedFaultV1(verdict,{root,binary,door,identity="unknown",signature=signatureClassV1(binary),now=Date.now,timeoutMilliseconds=consentBlockedWindowV1()}){
 if(verdict.state!=="denied"&&verdict.state!=="waiting")throw refuseBuildV1("invalid","resident.a-denied-or-waiting-probe-is-required");
 const step=verdict.step??"start",key=verdict.cause==="denied"?"resident.consent-blocked-denied":"resident.consent-blocked-timeout";
 const text=language=>({binary,folder:verdict.folder,root,place:verdict.place??root,door,seconds:Math.ceil(timeoutMilliseconds/1000),step:fillV1(partKeysV1[step],{},language)});
 const say=(name,language)=>fillV1(name,text(language),language),hint=language=>signature==="cdhash"?" "+fillV1("resident.consent-blocked-signature",{binary,script:policy.identityScript},language):"",stepOf=language=>isHostExecutableV1(binary)?fillV1("resident.consent-blocked-step-host",{app:binary.slice(0,binary.indexOf(".app/")+4),folder:verdict.folder},language):say("resident.consent-blocked-step",language)+hint(language);
 return Object.freeze({version:1,fault:"consent-blocked",door,cause:verdict.cause,step,folder:verdict.folder,root,place:verdict.place??root,binary,identity,signature,atMs:now(),exit:policy.exit,en:say(key,"en"),de:say(key,"de"),userStep:Object.freeze({en:stepOf("en"),de:stepOf("de")})});
}

/** 🚨️ The fault as the typed refusal of the command line (code `consent`, exit status 4), rendered in the language of the caller. */
export function refuseConsentBlockedV1(fault){
 const values={binary:fault.binary,folder:fault.folder,root:fault.root,place:fault.place,door:fault.door,step:fillV1(partKeysV1[fault.step],{},"en")};
 return fault.cause==="denied"?refuseBuildV1("consent","resident.consent-blocked-denied",values):refuseBuildV1("consent","resident.consent-blocked-timeout",{...values,seconds:Math.ceil(consentBlockedWindowV1()/1000)});
}

/** 🚪️ The gate of one door: probes the checkout and answers `{verdict,fault}`; a passing probe records the grant pin for the binary and answers no fault, a blocked one answers the fault with the identity state of the binary. The checkout is probed on every request: a consent can be withdrawn at any time, and only a door that opts in with `trustFreshGrant` skips the child while the grant pin is fresh, and a door that opts in with `commandTree` skips it when a parent of the same command tree (the native entry) already passed this checkout (`probedEnvironment`). `probe`, `binary`, `digest`, `now` replace the system in tests. */
export async function gateConsentBlockedV1(root,{door,binary,trustFreshGrant=false,commandTree=false,probe=probeConsentBlockedV1,platform=process.platform,home=homedir(),environment=process.env,timeoutMilliseconds=consentBlockedWindowV1(),digest=digestOfV1,stamp=stampOfV1,now=Date.now}){
 const folder=protectedFolderOfV1(root,{platform,home});
 if(folder===undefined)return{verdict:{state:"unprotected",folder:""},fault:undefined};
 if(commandTree&&environment[policy.probedEnvironment]===root)return{verdict:{state:"ok",folder},fault:undefined};
 if(trustFreshGrant&&consentGrantFreshV1(root,{platform,home,environment,stamp,now}))return{verdict:{state:"ok",folder},fault:undefined};
 const verdict=await probe(root,{platform,home,environment,timeoutMilliseconds});
 if(verdict.state==="unprotected")return{verdict,fault:undefined};
 const named=binary??await resolveResponsibleBinaryV1({platform,home,environment})??responsibleBinaryV1(process.execPath,{platform,home});
 if(verdict.state==="ok"){if(commandTree)environment[policy.probedEnvironment]=root;rememberConsentGrantV1(root,named,{platform,home,environment,digest,stamp,now});return{verdict,fault:undefined};}
 return{verdict,fault:consentBlockedFaultV1(verdict,{root,binary:named,door,identity:consentIdentityStateV1(root,named,{platform,home,environment,digest}),now,timeoutMilliseconds})};
}

