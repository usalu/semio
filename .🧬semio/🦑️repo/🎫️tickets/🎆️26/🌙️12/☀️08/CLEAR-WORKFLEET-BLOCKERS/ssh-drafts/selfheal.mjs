/** 🩺️ DRAFT for the mesh sidecar (`🕸️mesh/🟨️.mjs`), applied after FLIGHT 87 LANDED: the loopback self-check of the mesh listener, its escalation plan and the service priority. Rust twin: `selfheal.rs`; fixture: `selfheal-fixture.json`.
 * @see https://man.openbsd.org/ssh#SSH_PROTOCOL */

/** 🔊️ Whether the bytes a loopback connection to the own listener received are the identification line of an ssh server (`SSH-2.0-...` or `SSH-1.99-...`, ended by a line break): a listener that accepts and then resets or stays silent never sends it. */
export function meshBannerOkV1(received){
 return /^SSH-(2\.0|1\.99)-[\x21-\x7e]+(?: [\x20-\x7e]*)?\r?\n/u.test(String(received));
}

/** 🪜️ One step of the self-check of the own listener: a bad handshake counts, `policy.selfCheck.failuresToRestart` in a row restart the sshd child of the serve loop (its own child, by pid), and when it was restarted `policy.selfCheck.restartsToEscalate` times within `windowMilliseconds` the whole service is restarted (`restart-service`: the serve loop ends with a failure code and the service manager starts it again; the daemon side asks the manager with `kickstart -k`). A pure function shared with the Rust twin through the fixture. */
export function meshSelfCheckStepV1(state,ok,nowMs,policy){
 const rule=policy.selfCheck,recent=state.restarts.filter(atMs=>nowMs-atMs<rule.windowMilliseconds);
 if(ok)return {state:{failures:0,restarts:recent},action:"none"};
 const failures=state.failures+1;
 if(failures<rule.failuresToRestart)return {state:{failures,restarts:recent},action:"none"};
 if(recent.length>=rule.restartsToEscalate)return {state:{failures:0,restarts:[]},action:"restart-service"};
 return {state:{failures:0,restarts:[...recent,nowMs]},action:"restart-sshd"};
}

/** 🚦️ The scheduling class of the mesh service in its definition per platform: the listener and every login it spawns must not be starved by builds, so macOS runs it as `Interactive` (the replica service already is; `Background` made the sshd of a loaded Mac miss its banner), Linux with the highest CPU weight a user unit may set, Windows as a logon task of normal priority. The text is spliced into `meshServiceDefinitionV1`. */
export function meshServicePriorityV1(platform,policy){
 const rule=policy.priority;
 if(platform==="macos")return ` <key>ProcessType</key><string>${rule.macos}</string>\n`;
 if(platform==="linux")return `CPUWeight=${rule.linuxCpuWeight}\nIOWeight=${rule.linuxIoWeight}\n`;
 return "";
}
