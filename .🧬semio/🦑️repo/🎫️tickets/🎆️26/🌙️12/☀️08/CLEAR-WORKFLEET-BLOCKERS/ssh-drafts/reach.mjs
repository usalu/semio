/** 🧭️ DRAFT for the mesh sidecar (`🕸️mesh/🟨️.mjs`), applied after FLIGHT 87 LANDED: the reachability matrix of the fleet as pure functions, the address union of roster and store, the retry backoff of a failed probe and the escalating connect timeout. Rust twin: `reach.rs`; fixture: `reach-fixture.json`. */

const MINUTE=60_000;

/** 🧪️ The cause of one peer from this machine's view, in the order of the table: `parked`, `never-enrolled`, `not-in-roster`, `stale-entry`, `unprobed`, `reachable`, `gate-crash`, `sshd-off`, `key-not-authorized`, `host-key`, `host-down`, `sshd-overloaded`, `sshd-wedged`, `address-stale`, `no-address`, `error`. A pure function shared with the Rust twin through the fixture. */
export function meshReachCauseV1(row,nowMs,policy){
 const text=String(row.probe?.error??"");
 if(row.parked===true)return "parked";
 if(row.entry===undefined)return row.attestAgeMs===null||row.attestAgeMs===undefined?"never-enrolled":"not-in-roster";
 if(nowMs-row.entry.wallMs>=policy.reach.entryStaleMilliseconds)return "stale-entry";
 if(row.probe===undefined)return "unprobed";
 if(row.probe.ok===true)return "reachable";
 if(/Cannot find module/iu.test(text))return "gate-crash";
 const fresh=row.attestAgeMs!==null&&row.attestAgeMs!==undefined&&row.attestAgeMs<policy.reach.attestFreshMilliseconds;
 switch(row.probe.reason){
  case "refused":return "sshd-off";
  case "denied":return "key-not-authorized";
  case "host-key":return "host-key";
  case "no-route":return fresh?"address-stale":"host-down";
  case "no-address":return "no-address";
  case "timeout":
   if(/banner exchange/iu.test(text))return "sshd-overloaded";
   return fresh?"address-stale":"host-down";
  case "error":
   if(/kex_exchange_identification|reset by peer/iu.test(text))return "sshd-wedged";
   return "error";
  default:return "error";
 }
}

/** 🗺️ The matrix row of every origin the fleet knows (`origins`), sorted by origin: the cause and the fix the product orders for it (`policy.reach.fix[cause]`: `none`, `enrol`, `restart-mesh`, `reinstall-gate`, `wait`, `operator`). */
export function meshReachMatrixV1(input){
 const rows=[];
 for(const originId of [...input.origins].sort()){
  if(originId===input.self)continue;
  const row={originId,entry:input.roster.find(entry=>entry.originId===originId),parked:input.parked.includes(originId),attestAgeMs:input.attestAgeMs[originId]??null,probe:input.probes[originId]},cause=meshReachCauseV1(row,input.nowMs,input.policy);
  rows.push({originId,cause,fix:input.policy.reach.fix[cause]});
 }
 return rows;
}

/** 📮️ The addresses to try for a peer: those of its roster entry first, then the IPv4 addresses of its `addresses.json` that the entry lacks when that row is newer than the entry (the attest path carries them although the entry is old), newest source first, no duplicates, at most `policy.reach.addressLimit`. Host keys stay pinned by alias, so a wrong address can only fail, never be trusted. */
export function meshAddressUnionV1(entry,store,policy){
 const fromStore=store!==undefined&&store.observedAtMs>entry.wallMs?store.addresses:[],pick=[...fromStore,...entry.addresses];
 return [...new Set(pick)].slice(0,policy.reach.addressLimit);
}

/** ⏱️ When the next probe of a peer is due after `failures` failed probes in a row: `everyMs` when it answered, else the base doubling per failure up to `everyMs`; a changed address generation (`addressChanged`) makes it due at once. */
export function meshProbeNextV1(input){
 if(input.addressChanged===true)return input.atMs;
 if(input.failures===0)return input.atMs+input.policy.probe.everyMilliseconds;
 return input.atMs+Math.min(input.policy.probe.everyMilliseconds,input.policy.reach.backoffBaseMilliseconds*2**Math.min(input.failures-1,20));
}

/** 🕰️ The connect timeout of attempt `attempt` (0 based) of a call: the policy base doubled per attempt up to `reach.connectTimeoutMaxSeconds`, so a peer whose sshd answers the banner slowly under load is reached by a later attempt instead of reported down. */
export function meshConnectTimeoutV1(attempt,policy){
 return Math.min(policy.reach.connectTimeoutMaxSeconds,policy.connectTimeoutSeconds*2**attempt);
}

/** 🚪️ What a machine does at boot and on every provisioning round to be in the mesh without an operator (`enrol`): the ordered steps, each skipped when its result already holds. A pure plan so both twins and the boot program share it. */
export function meshEnrolPlanV1(facts){
 const steps=[];
 if(!facts.directoryReady)steps.push("install-runtime");
 if(!facts.keysReady)steps.push("make-keys");
 if(!facts.entryFresh||!facts.entryMatchesKeys||!facts.addressesMatch)steps.push("write-entry");
 if(!facts.authorizedCurrent||!facts.knownHostsCurrent)steps.push("write-trust");
 if(!facts.serviceRunning)steps.push("start-service");
 if(!facts.entrySigned)steps.push("sign-entry");
 return steps;
}
