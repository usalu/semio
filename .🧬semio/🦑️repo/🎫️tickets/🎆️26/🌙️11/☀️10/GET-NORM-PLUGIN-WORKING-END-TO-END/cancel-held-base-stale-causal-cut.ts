#!/usr/bin/env repo
import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {processRecordAliveV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {hostCapacityDirectoryV1,readGrants} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🎛️control/🟦️.ts";

const [logName="norm-base-wasi-immutable-issued-control.log",digest="7f20fa03fc5aaa157c03e9b66c3ad05d4c9b5e7e9039dc59d1a7e799df48aea3",pid="5919",started="1797497554202",id="DpMnvTf0lqAIQxVHdTxe9g"]=process.argv.slice(2);
assert.match(logName,/^[a-z0-9-]+\.log$/u);
assert.match(digest,/^[0-9a-f]{64}$/u);
const source="/Users/ueli/.l/3f08/c/"+digest.slice(0,12);
const log=await readFile(new URL("./🗑️generated/"+logName,import.meta.url),"utf8");
assert.ok(log.includes(JSON.stringify({sourceRoot:source,sourceDigest:digest}).slice(0,-1)));
assert.doesNotMatch(log,/^\{"profile":"prototype","package":"semio-hub-norm-component"/mu);
const grants=readGrants(hostCapacityDirectoryV1(),Date.now(),BUILD_HOST_CAPACITY_POLICY_V1,undefined,undefined,false);
const grant=grants.find(row=>row.id===id&&row.pid===Number(pid)&&row.startMs===Number(started));
assert.ok(grant&&grant.operation==="command"&&grant.label==="native-exec");
assert.ok(processRecordAliveV1(grant.pid,grant.startMs));
process.kill(grant.pid,"SIGINT");
console.log(JSON.stringify({pid:grant.pid,sourceDigest:digest,requested:"SIGINT"}));
