#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {processRecordAliveV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostCapacityDirectoryV1,readGrants} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const log=await readFile(new URL("./🗑️generated/probe-held-native-hash-19590-ordinary-load-fixed.log",import.meta.url),"utf8");
assert.ok(log.includes("/19590f953368/🧰️framework/🔨️modules/🔏️hash/")&&log.includes("snapshot (4 of 6)"));
assert.ok(!log.includes("test result: ok"));
const grants=readGrants(hostCapacityDirectoryV1(),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1,undefined,undefined,false);
const grant=grants.find(row=>row.id==="6Ri30GqaYLwGnWu6BFMqeQ"&&row.pid===9197&&row.startMs===1797504775982);
assert.ok(grant&&grant.operation==="command"&&grant.label==="native-exec");
assert.ok(processRecordAliveV1(grant.pid,grant.startMs));
process.kill(grant.pid,"SIGINT");
console.log(JSON.stringify({pid:grant.pid,reason:"repeated immutable hash manifest input drift",requested:"SIGINT"}));
