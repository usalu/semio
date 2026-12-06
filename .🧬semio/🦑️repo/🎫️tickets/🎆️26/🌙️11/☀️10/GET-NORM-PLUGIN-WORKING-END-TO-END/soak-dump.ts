import {readFileSync} from "node:fs";
import {SCHEDULER_POLICY_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts";
import {createFileSchedulerStoreV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts";
const s=createFileSchedulerStoreV1("/tmp/soakdump",{...SCHEDULER_POLICY_V1,maxConcurrent:3,compactEveryEvents:64,maxFinished:32} as any,{host:()=>({budgetMegabytes:100000})});
const snap=await s.snapshot();console.log(JSON.stringify(snap.running.map(j=>({id:j.jobId,owner:j.owner,stopping:j.stopping,runMs:j.runMs}))));
console.log(readFileSync("/tmp/soakdump/log.ndjson","utf8").split("\n").filter(Boolean).slice(-12).join("\n").slice(0,2500));
