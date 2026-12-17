import { expect, test } from "bun:test";
import { stagedGuest } from "../🟦️.ts";
test("a job signal never replaces the staged original budget", async () => {
 const events: unknown[]=[]; const raw={jobs:{stageJobBudget:(budget:unknown)=>events.push(budget),readJobOutput:async (job:bigint)=>{events.push(job);return true}}};
 const guest=stagedGuest(raw,[{stage:["jobs","stageJobBudget"],consumers:{jobs:["readJobOutput"]}}]);
 const budget={input:{operation:1n}}, controller=new AbortController(); await guest.jobs.readJobOutput(7n,budget,controller.signal); expect(events).toEqual([budget,7n]);
 controller.abort(); await expect(guest.jobs.readJobOutput(7n,budget,controller.signal)).rejects.toThrow(); expect(events).toEqual([budget,7n]);
});
