#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {processRecordAliveV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostCapacityDirectoryV1,readGrants} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const identity='"receiptSha256":"095ce4f2f2b522478ac21f19ad49c524aa40a4094b656dd214ca121af468a5ef","activeNativeRetryHold":true';
for(const name of ["keep-canonical-rust-open-wasi-396e-one-hop.log","keep-canonical-rust-open-wasi-dispatch-renewed.log"]){
 const log=await readFile(new URL("./🗑️generated/"+name,import.meta.url),"utf8");
 assert.ok(log.includes(identity));
}
const grants=readGrants(hostCapacityDirectoryV1(),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1,undefined,undefined,false);
const admitted=grants.find(row=>row.id==="VMRQom7HOdL-S-pNKe_48w"&&row.pid===19974&&row.startMs===1797501924193);
const duplicate=grants.find(row=>row.id==="sPvmkiPoglsvomRDRR-shg"&&row.pid===49887&&row.startMs===1797502941270);
assert.ok(admitted?.operation==="command"&&admitted.reservedMegabytes===256&&processRecordAliveV1(admitted.pid,admitted.startMs));
assert.ok(duplicate?.operation==="unadmitted-run"&&duplicate.label?.includes("recover-strande")&&processRecordAliveV1(duplicate.pid,duplicate.startMs));
process.kill(duplicate.pid,"SIGINT");
console.log(JSON.stringify({retained:admitted.pid,released:duplicate.pid,requested:"SIGINT"}));
