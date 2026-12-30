import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const root = process.cwd();
const modulePath = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts");
const { SCHEDULER_POLICY_V1: policy, emptySchedulerStateV1, decideSubmitV1, applySchedulerEventV1 } = await import(modulePath);
const cases = JSON.parse(await readFile(new URL("./receipt-flight-cases.json", import.meta.url), "utf8"));
const state = emptySchedulerStateV1();
const request = (id: string) => ({ id, agent: id, workspace: root, class: "compile", priority: "agent", depth: 0, key: "same-receipt", estimate: { class: "phase:compile", floorMegabytes: 0, limitMegabytes: 1024 } });
const submit = (id: string, time: number) => {
  const decision = decideSubmitV1(policy, state, request(id), time);
  for (const event of decision.events) applySchedulerEventV1(policy, state, event);
  return decision.outcome.kind;
};
assert.equal(submit("owner", 1), "queued");
assert.equal(submit("early", 2), cases.beforeStart);
applySchedulerEventV1(policy, state, { type: "started", at: 3, jobId: "owner", runner: "owner", reserveMegabytes: 1024 });
assert.equal(submit("late", 4), cases.afterStart);
console.log("Scheduler attaches both queued and already-running equal-key followers.");
