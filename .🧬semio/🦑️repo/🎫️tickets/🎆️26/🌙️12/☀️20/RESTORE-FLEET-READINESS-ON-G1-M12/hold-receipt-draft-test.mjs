import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { holdReceiptDecision } from "./hold-receipt-draft.mjs";

const schema = JSON.parse(readFileSync(new URL("./hold-receipt-schema.json", import.meta.url), "utf8"));
const fixture = JSON.parse(readFileSync(new URL("./hold-receipt-cases.json", import.meta.url), "utf8"));
const ajv = new Ajv();
const shape = name => ajv.compile({ definitions: schema.definitions, $ref: `#/definitions/${name}` });
const validateRequest = shape("Request");
const validateReceipt = shape("Receipt");
const request = { version: 1, nonce: "a".repeat(64), origin: "g1-test", artifact: "d".repeat(64), issuedAtMs: 1000 };
const owner = { origin: request.origin, pid: 24, startMs: 500, bootMs: 50, generation: "f".repeat(64) };
const receipt = { version: 1, nonce: request.nonce, owner, artifact: request.artifact, latch: "e".repeat(64), acknowledgedAtMs: 1100 };
const observed = {
  authenticated: true, artifactProven: true, writersDrained: true, ownerVerified: true,
  owner, latchHeld: true, latchSha256: receipt.latch, nowMs: 1200, maxAgeMs: 300,
};
assert.equal(fixture.version, 1);
assert.equal(validateRequest(request), true);
assert.equal(validateReceipt({ ...receipt, mayPublish: true }), false);
for (const [name, receiptFields, receiptOwnerFields, currentFields, mayReceive, reason] of fixture.cases) {
  const candidate = { ...receipt, ...receiptFields, owner: { ...owner, ...receiptOwnerFields } };
  assert.equal(validateReceipt(candidate), true, name);
  const decision = holdReceiptDecision(request, candidate, { ...observed, ...currentFields });
  assert.deepEqual(decision, { mayReceive, mayPublish: false, reason }, name);
}
console.log(`${fixture.cases.length} synthetic hold acknowledgement cases passed with Ajv`);
