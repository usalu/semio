import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parseSignedOriginalMediaWorkerRequest } from "../🟦️.ts";
import schema from "../🔣️schema.json" with { type: "json" };
import fixture from "../🧫️applied.json" with { type: "json" };
import retryPolicy from "../🔣️retry-policy.json" with { type: "json" };
import retrySchema from "../🔣️retry-policy.schema.json" with { type: "json" };

test("applied disposition names the exact issued request and rejects extra frame or missing identity", () => {
 const validate = new Ajv({ strict: false }).compile(schema);
 expect(validate(fixture)).toBe(true); expect(parseSignedOriginalMediaWorkerRequest(fixture)).toEqual(fixture);
 for (const bad of [{ ...fixture, requestId: "" }, { ...fixture, clientInstanceId: "" }, { ...fixture, frame: { kind: "complete" } }, { ...fixture, issued: { ...fixture.issued, loan: { ...fixture.issued.loan, documentId: "other" } } }]) {
   if (bad.issued.loan.documentId === fixture.documentId) expect(validate(bad)).toBe(false);
   expect(() => parseSignedOriginalMediaWorkerRequest(bad)).toThrow();
 }
});

test("terminal retry policy has a finite schema-validated work bound", () => {
 const validate = new Ajv({ strict: true }).compile(retrySchema);
 expect(validate(retryPolicy)).toBe(true);
 expect(validate({ ...retryPolicy, attempts: 0 })).toBe(false);
 expect(retryPolicy.attempts * retryPolicy.receiptMs + (retryPolicy.attempts - 1) * retryPolicy.delayMs).toBe(15_200);
});
