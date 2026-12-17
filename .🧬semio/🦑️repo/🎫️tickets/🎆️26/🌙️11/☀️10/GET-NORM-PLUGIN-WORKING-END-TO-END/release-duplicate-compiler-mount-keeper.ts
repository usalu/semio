#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {processRecordAliveV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostCapacityDirectoryV1,readGrants} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const identity='"receiptSha256":"095ce4f2f2b522478ac21f19ad49c524aa40a4094b656dd214ca121af468a5ef","activeNativeRetryHold":true';
for(const name of ["keep-canonical-rust-open-admitted-256-capture8e3.log","keep-canonical-rust-open-capture8e3-fallback.log"]){
 const log=await readFile(new URL("./🗑️generated/"+name,import.meta.url),"utf8");
 assert.ok(log.includes(identity));
}
const grants=readGrants(hostCapacityDirectoryV1(),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1,undefined,undefined,false);
const admitted=grants.find(row=>row.id==="T1QrRE9X30U1l8ntYzlxiA"&&row.pid===51315&&row.startMs===1797499340625);
const duplicate=grants.find(row=>row.id==="yoJfYWMtyQcZaA16iw1TRw"&&row.pid===52157&&row.startMs===1797499373971);
assert.ok(admitted?.operation==="command"&&admitted.reservedMegabytes===256&&processRecordAliveV1(admitted.pid,admitted.startMs));
assert.ok(duplicate?.operation==="unadmitted-run"&&duplicate.label?.includes("recover-strande")&&processRecordAliveV1(duplicate.pid,duplicate.startMs));
process.kill(duplicate.pid,"SIGINT");
console.log(JSON.stringify({retained:admitted.pid,released:duplicate.pid,requested:"SIGINT"}));
