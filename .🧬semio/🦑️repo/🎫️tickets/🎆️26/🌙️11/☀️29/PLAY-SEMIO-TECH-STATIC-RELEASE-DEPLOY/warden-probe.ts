/** 🔬 Prints the warden decision for the 2026-11-29 wasm-opt incident case, with and without the grant shelter. */
import {decideHostWardenV1,grantedWardenSubjectsV1,HOST_WARDEN_POLICY_V1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🧫️fixtures/🔣️.json";
const incident=(fixture.granted as any[]).find(row=>row.name.startsWith("a subject without a grant of its own below a granted process"));
const host={totalMegabytes:16384,availableMegabytes:3442,swapUsedMegabytes:1295,swapOutMegabytesPerSecond:0,compressedMegabytes:1852,pressure:"warn",swapFreeMegabytes:2000,swapVolumeFreeMegabytes:35000} as any;
for(const previous of[{level:"calm",calmTicks:3},{level:"guard",calmTicks:0}] as any[]){
 console.log("bare",previous.level,JSON.stringify(decideHostWardenV1(HOST_WARDEN_POLICY_V1,host,incident.subjects,previous)).slice(0,700));
 console.log("shelter",previous.level,JSON.stringify(decideHostWardenV1(HOST_WARDEN_POLICY_V1,host,grantedWardenSubjectsV1(incident.rows,incident.subjects,incident.grants,incident.nowMs),previous)).slice(0,700));
}
