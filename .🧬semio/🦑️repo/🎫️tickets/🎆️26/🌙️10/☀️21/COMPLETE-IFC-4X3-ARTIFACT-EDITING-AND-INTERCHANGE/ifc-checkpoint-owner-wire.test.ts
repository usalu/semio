import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./ifc-checkpoint-owner-wire.schema.json";
import resultSchema from "./ifc-actor-checkpoint-observation.schema.json";
import { CheckpointOwnerMailboxV1, parseCheckpointOwnerWireV1 } from "./ifc-checkpoint-owner-wire";

const actor = { spaceId: "space", documentId: "document", clientInstanceId: "client", verifiedSurfaceId: "surface", activationGeneration: "4", surfaceKey: "body", surfaceRevision: 7 };
const value = { spaceId: actor.spaceId, documentId: actor.documentId, checkpointId: "a".repeat(64), descriptorDigestV1: "b".repeat(64), head: 5, aggregateSha256: "c".repeat(64) };
const reply = { kind: "checkpoint-result", owner: actor, sequence: 1, outcome: "answered", evidence: value } as const;

test("closed wire matches schema and refuses arbitrary transport or foreign evidence", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(resultSchema, "ifc-actor-checkpoint-observation.schema.json");
  expect(ajv.validate(schema, reply)).toBe(true);
  expect(parseCheckpointOwnerWireV1(reply)).toEqual(reply);
  for (const bad of [{ ...reply, url: "/arbitrary" }, { ...reply, evidence: { ...value, documentId: "foreign" } }, { ...reply, evidence: { ...value, bearer: "secret" } }, { ...reply, sequence: 0 }]) {
    expect(() => parseCheckpointOwnerWireV1(bad)).toThrow();
  }
  expect(ajv.validate(schema, { ...reply, evidence: { ...value, bearer: "secret" } })).toBe(false);
});

test("mailbox rejects stale incarnation and late replies and cancels exactly once", async () => {
  const sent: any[] = [], box = new CheckpointOwnerMailboxV1(value => sent.push(value));
  const controller = new AbortController(), pending = box.observe(actor, controller.signal);
  for (const change of [{ spaceId: "x" }, { documentId: "x" }, { clientInstanceId: "x" }, { verifiedSurfaceId: "x" }, { activationGeneration: "5" }, { surfaceKey: "x" }, { surfaceRevision: 8 }]) {
    expect(box.settle({ ...reply, owner: { ...actor, ...change } })).toBe(false);
  }
  expect(box.settle({ ...reply, sequence: 2 })).toBe(false);
  controller.abort();
  expect(await pending).toBeUndefined();
  expect(sent.map(row => row.kind)).toEqual(["checkpoint-observe", "checkpoint-cancel"]);
  expect(box.settle(reply)).toBe(false);
  box.close();
});

test("only the exact live reply settles its owner", async () => {
  const sent: any[] = [], box = new CheckpointOwnerMailboxV1(value => sent.push(value));
  const pending = box.observe(actor, new AbortController().signal);
  expect(box.settle(reply)).toBe(true);
  expect(await pending).toEqual(reply);
  expect(sent).toHaveLength(1);
  box.close();
});

test("framework UTF-8 owner bound is enforced beyond JSON Schema character limits", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(resultSchema, "ifc-actor-checkpoint-observation.schema.json");
  const oversized = { kind: "checkpoint-observe", owner: { ...actor, surfaceKey: "é".repeat(200) }, sequence: 1 };
  expect(ajv.validate(schema, oversized)).toBe(true);
  expect(() => parseCheckpointOwnerWireV1(oversized)).toThrow();
  const badGeneration = { kind: "checkpoint-observe", owner: { ...actor, activationGeneration: "18446744073709551616" }, sequence: 1 };
  expect(ajv.validate(schema, badGeneration)).toBe(true);
  expect(() => parseCheckpointOwnerWireV1(badGeneration)).toThrow();
});
