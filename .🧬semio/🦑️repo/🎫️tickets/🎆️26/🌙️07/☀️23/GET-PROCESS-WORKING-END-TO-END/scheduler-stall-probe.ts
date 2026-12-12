import {defaultSchedulerHostV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts";
import {SCHEDULER_POLICY_V1,decideTickV1,schedulerSnapshotV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";
import {readFileSync} from "node:fs";
const host=defaultSchedulerHostV1();
console.log(JSON.stringify({budget:host.budgetMegabytes,available:host.availableMegabytes,load:host.loadPerCore?.(),shedding:host.shedding}));
const state=JSON.parse(readFileSync(process.env.HOME+"/Library/Caches/semio/scheduler/state.json","utf8")).state;
console.log(JSON.stringify(decideTickV1(SCHEDULER_POLICY_V1,state,Date.now(),host)).slice(0,600));
