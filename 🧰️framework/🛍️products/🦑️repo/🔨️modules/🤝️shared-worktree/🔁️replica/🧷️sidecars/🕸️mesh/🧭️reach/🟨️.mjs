/** 🧭️ The reach rules of the fleet mesh as pure functions, installed beside the gate (a companion of its import closure): the cause of an unreachable peer and the fix the product orders for it, the addresses to try with the last good one first, the back-off of a failed probe, the doubling connect timeout, the plan of the self-enrolment of a machine, the loopback self-check of the own listener, the scheduling class of the service and the signature of a roster entry. Node built-ins only. Rust twin: `🦀️.rs`; cases: `🧪️tests/🧫️fixtures/🧭️reach.json`.
 * @see ../🧬️schema/🔣️.json
 * @see https://man.openbsd.org/ssh#SSH_PROTOCOL
 * @see https://www.rfc-editor.org/rfc/rfc8032 */
import {createPrivateKey,createPublicKey,sign,verify} from "node:crypto";

/** 🧪️ The cause of one peer from the view of this machine, in the order of the table (an entry that is stale but whose peer answered a probe within the stale window is `reachable`: a live gate beats an old entry): `parked`, `never-enrolled`, `not-in-roster`, `stale-entry`, `unprobed`, `reachable`, `gate-crash`, `sshd-off`, `key-not-authorized`, `host-key`, `host-down`, `sshd-overloaded`, `sshd-wedged`, `address-stale`, `no-address`, `error`. */
export function meshReachCauseV1(row,nowMs,policy){
 const text=String(row.probe?.error??""),attest=row.attestAgeMs;
 if(row.parked===true)return "parked";
 if(row.entry===undefined||row.entry===null)return attest===null||attest===undefined?"never-enrolled":"not-in-roster";
 const stale=nowMs-row.entry.wallMs>=policy.reach.entryStaleMilliseconds,answered=row.probe?.ok===true&&Number.isFinite(row.probe.atMs)&&nowMs-row.probe.atMs<policy.reach.entryStaleMilliseconds;
 if(stale&&!answered)return "stale-entry";
 if(row.probe===undefined||row.probe===null)return "unprobed";
 if(row.probe.ok===true)return "reachable";
 if(/Cannot find module/iu.test(text))return "gate-crash";
 const fresh=attest!==null&&attest!==undefined&&attest<policy.reach.attestFreshMilliseconds;
 switch(row.probe.reason){
  case "refused":return "sshd-off";
  case "denied":return "key-not-authorized";
  case "host-key":return "host-key";
  case "no-route":return fresh?"address-stale":"host-down";
  case "no-address":return "no-address";
  case "timeout":return /banner exchange/iu.test(text)?"sshd-overloaded":fresh?"address-stale":"host-down";
  case "error":return /kex_exchange_identification|reset by peer/iu.test(text)?"sshd-wedged":"error";
  default:return "error";
 }
}

/** 🗺️ The matrix of this machine: one row per known origin but itself, sorted by origin, with the cause and the fix of `policy.reach.fix[cause]` (`none`, `enrol`, `restart-mesh`, `reinstall-gate`, `wait`, `operator`). */
export function meshReachMatrixV1(input){
 const rows=[];
 for(const originId of [...input.origins].sort()){
  if(originId===input.self)continue;
  const cause=meshReachCauseV1({entry:input.roster.find(entry=>entry.originId===originId),parked:input.parked.includes(originId),attestAgeMs:input.attestAgeMs[originId]??null,probe:input.probes[originId]},input.nowMs,input.policy);
  rows.push({originId,cause,fix:input.policy.reach.fix[cause]});
 }
 return rows;
}

/** 📮️ The addresses to try for a peer: the last good one first, then the addresses of its store row when that row is newer than the roster entry (the attest path carries them although the entry is old), then those of the entry, no duplicates, at most `policy.reach.addressLimit`. The host key stays pinned by alias, so a wrong address can only fail, never be trusted. */
export function meshAddressUnionV1(entry,store,policy,lastOk){
 const fromStore=store!==undefined&&store!==null&&store.observedAtMs>entry.wallMs?store.addresses:[],all=[...fromStore,...entry.addresses],first=lastOk!==undefined&&lastOk!==null&&all.includes(lastOk)?[lastOk]:[];
 return [...new Set([...first,...all])].slice(0,policy.reach.addressLimit);
}

/** ⏱️ When the next probe of a peer is due after `failures` failed probes in a row: the probe period when it answered, else the base doubling per failure up to the period; a changed address row makes it due at once. */
export function meshProbeNextV1(input){
 if(input.addressChanged===true)return input.atMs;
 if(input.failures===0)return input.atMs+input.policy.probe.everyMilliseconds;
 return input.atMs+Math.min(input.policy.probe.everyMilliseconds,input.policy.reach.backoffBaseMilliseconds*2**Math.min(input.failures-1,20));
}

/** 🕰️ The connect timeout in seconds of attempt `attempt` (0 based) of a call: the policy base doubled per attempt up to `reach.connectTimeoutMaxSeconds`, so a peer whose sshd answers the banner slowly under load is reached by a later attempt instead of being reported down. */
export function meshConnectTimeoutV1(attempt,policy){
 return Math.min(policy.reach.connectTimeoutMaxSeconds,policy.connectTimeoutSeconds*2**attempt);
}

/** 🚪️ The steps a machine takes at boot and in every provisioning round to be in the mesh without an operator (`enrol`), each only when its result does not hold yet: `install-runtime`, `heal-closure`, `make-keys`, `write-entry`, `write-trust`, `start-service`, `sign-entry`. */
export function meshEnrolPlanV1(facts){
 const steps=[];
 if(!facts.directoryReady)steps.push("install-runtime");
 if(!facts.closureComplete)steps.push("heal-closure");
 if(!facts.keysReady)steps.push("make-keys");
 if(!facts.entryFresh||!facts.entryMatchesKeys||!facts.addressesMatch)steps.push("write-entry");
 if(!facts.authorizedCurrent||!facts.knownHostsCurrent)steps.push("write-trust");
 if(!facts.serviceRunning)steps.push("start-service");
 if(!facts.entrySigned)steps.push("sign-entry");
 return steps;
}

/** 🔊️ Whether the bytes a loopback connection to the own listener received are the identification line of an ssh server (`SSH-2.0-` or `SSH-1.99-`, software token, line break): a listener that accepts and then resets or stays silent never sends it. */
export function meshBannerOkV1(received){
 return /^SSH-(?:2\.0|1\.99)-[\x21-\x7e]+(?: [\x20-\x7e]*)?\r?\n/u.test(String(received));
}

/** 🪜️ One step of the self-check of the own listener: a bad handshake counts, `selfCheck.failuresToRestart` in a row restart the sshd child of the serve loop, and when it was restarted `selfCheck.restartsToEscalate` times within `windowMilliseconds` the whole service is restarted (`restart-service`). The state is `{failures,restarts}`. */
export function meshSelfCheckStepV1(state,ok,nowMs,policy){
 const rule=policy.selfCheck,recent=state.restarts.filter(atMs=>nowMs-atMs<rule.windowMilliseconds);
 if(ok)return {state:{failures:0,restarts:recent},action:"none"};
 const failures=state.failures+1;
 if(failures<rule.failuresToRestart)return {state:{failures,restarts:recent},action:"none"};
 if(recent.length>=rule.restartsToEscalate)return {state:{failures:0,restarts:[]},action:"restart-service"};
 return {state:{failures:0,restarts:[...recent,nowMs]},action:"restart-sshd"};
}

/** 🚦️ The scheduling lines of the service definition per platform: the listener and every login it forks must not be starved by builds, so macOS runs the job as `Interactive` (as the replica job; `Background` made the sshd of a loaded Mac miss its banner), a Linux user unit gets the CPU and I/O weights of the policy, Windows none. */
export function meshServicePriorityV1(platform,policy){
 const rule=policy.priority;
 if(platform==="macos")return ` <key>ProcessType</key><string>${rule.macos}</string>\n`;
 if(platform==="linux")return `CPUWeight=${rule.linuxCpuWeight}\nIOWeight=${rule.linuxIoWeight}\n`;
 return "";
}

const canonicalV1=value=>value===null||typeof value!=="object"?JSON.stringify(value):Array.isArray(value)?`[${value.map(canonicalV1).join(",")}]`:`{${Object.keys(value).sort().filter(key=>value[key]!==undefined).map(key=>`${JSON.stringify(key)}:${canonicalV1(value[key])}`).join(",")}}`;

/** 🧾️ The bytes a roster entry is signed over: its canonical JSON (keys sorted) without `signature` and `wallMs` (a refresh changes only the clock, a change of account, addresses, port or keys grows the `sequence` and is signed again). */
export function meshEntryBodyV1(entry){
 const {signature,wallMs,...body}=entry;
 return canonicalV1(body);
}

/** ✍️ The signature (base64url, Ed25519) of the body of `entry` by the private origin key `privateKey` (PKCS8 DER, base64url) of the fleet identity of its machine. */
export function meshEntrySignV1(entry,privateKey){
 return sign(null,Buffer.from(meshEntryBodyV1(entry)),createPrivateKey({key:Buffer.from(privateKey.trim(),"base64url"),format:"der",type:"pkcs8"})).toString("base64url");
}

/** 🔏️ Whether `entry.signature` is the Ed25519 signature of its body by the public origin key `publicKey` (SPKI DER, base64url, `origin` of `fleet-auth.json` of that origin); false for no signature, no key or a bad one. */
export function meshEntryVerifyV1(entry,publicKey){
 if(typeof entry.signature!=="string"||typeof publicKey!=="string")return false;
 try{return verify(null,Buffer.from(meshEntryBodyV1(entry)),createPublicKey({key:Buffer.from(publicKey,"base64url"),format:"der",type:"spki"}),Buffer.from(entry.signature,"base64url"));}catch{return false;}
}

/** 🛂️ Whether a roster entry may be used: only a signed entry whose signature verified; an unsigned or forged entry never. `facts` is `{signed,verified}`. */
export function meshEntryAdmittedV1(facts){
 return facts.signed===true&&facts.verified===true;
}

/** 🩹️ The paths of `wanted` (the import closure of the installed gate) that `present` (the existing paths of the mesh directory) lacks, in order. */
export function meshClosureMissingPathsV1(wanted,present){
 const have=new Set(present);
 return wanted.filter(path=>!have.has(path));
}
