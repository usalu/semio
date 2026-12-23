/** ⏳️ The deferred-call cases under an independent race of the call against its wait. */
import { test, expect } from "bun:test";
import Ajv from "ajv";
import law from "./🧫️fixtures/⏳️deferred-call/🔣️.json";

const shape = { type: "object", additionalProperties: false, required: ["version", "cases"], properties: { version: { const: 1 }, cases: { type: "array", minItems: 4, items: { type: "object", additionalProperties: false, required: ["name", "delayMs", "waitMs", "answer", "cancel", "jobStatus"], properties: { name: { type: "string" }, delayMs: { type: "integer", minimum: 0 }, waitMs: { type: "integer", minimum: 1 }, answer: { enum: ["ok", "error"] }, cancel: { type: "boolean" }, jobStatus: { enum: ["succeeded", "failed", "cancelled", null] } } } } } };

test("a call becomes a job exactly when its wait ends first, and the job ends as the call does", async () => {
  expect(new Ajv({ strict: false }).compile(shape)(law)).toBe(true);
  for (const row of law.cases) {
    const stop = new AbortController();
    const call = new Promise<string>(resolve => {
      const timer = setTimeout(() => resolve(row.answer === "error" ? "failed" : "succeeded"), Math.min(row.delayMs, 1000));
      stop.signal.addEventListener("abort", () => { clearTimeout(timer); resolve("cancelled"); });
    });
    const deferred = await Promise.race([call.then(() => false), Bun.sleep(row.waitMs).then(() => true)]);
    if (deferred && row.cancel) stop.abort();
    expect(deferred ? await call : null, row.name).toBe(row.jobStatus);
  }
});
