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

import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "../../🟦️.ts";
import replySchema from "../🔣️reply.schema.json" with { type: "json" };
import witnessSchema from "../../../../🌐️browser-bundle/🎯️action-handoff/🧾️commit-witness/🔀️exchange/🧬️schema/🔣️.json" with { type: "json" };

test("worker wire preserves scoped media and witness variants", () => {
 const validate = new Ajv({ strict: false }).compile(schema);
 const responseValid = new Ajv({ strict: false }).compile(replySchema);
 const witnessValid = new Ajv({ strict: false }).compile(witnessSchema);
 const crossing = { ...fixture, issued: { ...fixture.issued, loan: { ...fixture.issued.loan, instanceId: 0 as const } }, kind: "signed-original-media-cross" as const, frame: { kind: "page" as const, index: 0, bytes: [1,2,3] } };
 expect(validate(crossing)).toBe(true);
 expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(crossing))).toEqual(crossing);
 expect(() => decodeBackboneWorkerRequest(encodeBackboneWorkerRequest({ ...crossing, frame: { ...crossing.frame, bytes: [256] } }))).toThrow();
 const reply = { kind: "signed-original-media-reply" as const, spaceId: fixture.spaceId, documentId: fixture.documentId, clientInstanceId: fixture.clientInstanceId, requestId: fixture.requestId, status: "accepted" as const, mutationCount: 1, hostEffects: [[1]], historyPatches: [[2]] };
 expect(responseValid(reply)).toBe(true);
 expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(reply))).toEqual(reply);
 const owner = { scope: { spaceId: "s", documentId: "d" }, verifiedSurfaceId: "surface", appChannelVersion: 25, activationGeneration: "1", instanceId: 0, surfaceRevision: 1, actionSequence: 1 } as const;
 const answer = { kind: "browser-actor-witness-answer" as const, clientInstanceId: "client", owner, offerId: 1, accepted: true };
 const cancel = { kind: "browser-actor-witness-cancel" as const, clientInstanceId: "client", owner };
 const offer = { kind: "browser-actor-witness-offer" as const, clientInstanceId: "client", owner, offerId: 1, bytes: [1,2] };
 for (const message of [answer,cancel]) { expect(witnessValid(message)).toBe(true); expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(message))).toEqual(message); }
 expect(witnessValid(offer)).toBe(true);
 expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(offer))).toEqual(offer);
 expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...offer, bytes: [256] }))).toThrow();
});
