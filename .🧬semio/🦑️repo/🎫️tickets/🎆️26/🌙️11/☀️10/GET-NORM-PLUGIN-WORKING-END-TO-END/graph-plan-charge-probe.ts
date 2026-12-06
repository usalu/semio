import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {chargedHostMegabytesV1,elasticHostMegabytesV1,settledRetainedHostMegabytesV1,readHostCapacityPolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
const dir=homedir()+"/Library/Caches/semio/host-capacity/grants/UBnQ2Z01ITM32J3f2yBkvg";
const grant={...JSON.parse(readFileSync(dir+".json","utf8")),...JSON.parse(readFileSync(dir+".stats","utf8"))};
const policy=readHostCapacityPolicyV1(buildPolicy.hostCapacity),now=Date.now();
console.log(JSON.stringify({elastic:policy.memory.elastic,ageS:(now-(grant.resumedAtMs??grant.admittedAtMs))/1000,charged:chargedHostMegabytesV1(policy,grant,now),elasticCharge:elasticHostMegabytesV1(policy,grant,now),settled:settledRetainedHostMegabytesV1(policy,grant,now)}));
