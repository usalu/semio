import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️stream.json" with { type: "json" };
import { OriginalJobFunds } from "../🟦️.ts";

const schema = { type: "object", required: ["pages", "maximumBytes", "maximumPageBytes"], additionalProperties: false, properties: { pages: { type: "array", items: { type: "array", items: { type: "integer" } } }, maximumBytes: { type: "integer" }, maximumPageBytes: { type: "integer" } } };
const receipt = (budget: any) => ({ input: budget.input, spent: { copiedItems: 0n, copiedBytes: 0n, retainedCapacityBytes: 0n, releasedBytes: 0n }, workUnitsSpent: 0n, refusal: undefined });
function harness(mode = "normal") {
 const events: string[] = []; let at = 0; let offset = 0n;
 const jobs: any = { readJobOutput: async (_job: bigint, budget: any, signal?: AbortSignal) => {
  events.push("read");
  if (mode === "delay") return await new Promise((_resolve, reject) => signal?.addEventListener("abort", () => reject(Error("aborted")), { once: true }));
  const page = fixture.pages[at++]; const chunk = page ? { offset, bytes: Uint8Array.from(page), outputClosed: false } : { offset, bytes: undefined, outputClosed: true }; offset += BigInt(page?.length ?? 0); return { ...receipt(budget), chunk };
 }, acknowledgeJobOutput: async (_job: bigint, budget: any) => { events.push("ack"); return { ...receipt(budget), acknowledged: true }; } };
 jobs.stepJob = async (_job: bigint, budget: any) => ({ ...receipt(budget), outcome: { state: "done", byteLength: 3n } });
 return { events, jobs, funds: new OriginalJobFunds(17n, 0n, 100000n) };
}
describe("retained job output streaming", () => {
 test("writes bounded pages before one ACK", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true); const h = harness();
  await h.funds.streamOutput(h.jobs, 19n, 3n, { maximumBytes: fixture.maximumBytes, maximumPageBytes: fixture.maximumPageBytes, write: async (bytes: Uint8Array) => { h.events.push(`write:${bytes.length}`); } });
  expect(h.events).toEqual(["read","write:2","read","write:1","read","ack"]);
 });
 test("enforces caller byte and page bounds before ACK", async () => {
  for (const [maximumBytes,maximumPageBytes] of [[2,2],[3,1]]) { const h=harness(); await expect(h.funds.streamOutput(h.jobs,19n,3n,{maximumBytes,maximumPageBytes,write:async()=>{}})).rejects.toThrow(); expect(h.events).not.toContain("ack"); }
 });
 test("normal aggregated jobs use the same path", async () => { const h=harness(); const result=await h.funds.step(h.jobs,19n); expect([...result.value!]).toEqual([1,2,3]); expect(h.events).toEqual(["read","read","read","ack"]); });
 test("refuses foreign receipt and failed write without ACK", async () => { const h=harness(); const read=h.jobs.readJobOutput; h.jobs.readJobOutput=async (...args:any[])=>{const r=await read(...args); return {...r,input:{...r.input,epoch:99n}}}; await expect(h.funds.streamOutput(h.jobs,19n,3n,{maximumBytes:3,maximumPageBytes:2,write:async()=>{}})).rejects.toThrow("foreign-receipt"); expect(h.events).not.toContain("ack"); const other=harness(); await expect(other.funds.streamOutput(other.jobs,19n,3n,{maximumBytes:3,maximumPageBytes:2,write:async()=>{throw Error("sink")}})).rejects.toThrow("sink"); expect(other.events).not.toContain("ack"); });
 test("propagates cancellation to an outstanding read", async () => { const h=harness("delay"), controller=new AbortController(); const task=h.funds.streamOutput(h.jobs,19n,3n,{maximumBytes:3,maximumPageBytes:2,signal:controller.signal,write:async()=>{}}); await Promise.resolve(); controller.abort(); await expect(task).rejects.toThrow(); expect(h.events).toEqual(["read"]); });
});
