import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./📬️durable-edits.schema.json";
import groupSchema from "./📬️atomic-edit.schema.json";
import { encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../🧱️worker-wire/🟦️.ts";

test("exact durable edits round trip and invalid receipts are refused", () => {
  const owner = { kind: "event", documentId: "drawing", clientInstanceId: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa" } as const;
  const valid = new Ajv2020().compile(schema);
  const event = { kind: "documentEditsStored", ids: ["first", "second"] } as const;
  expect(valid(event)).toBe(true);
  expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...owner, event }))).toEqual({ ...owner, event });
  for (const badOwner of [{ ...owner, scope: { spaceId: "space", documentId: "drawing" }, event }, { ...owner, extra: true, event }, { ...owner, clientInstanceId: "", event }]) expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(badOwner as never))).toThrow();
  for (const bad of [{ ...event, ids: [] }, { ...event, ids: ["first", "first"] }, { ...event, ids: [""] }, { ...event, extra: true }]) {
    expect(valid(bad)).toBe(false);
    expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...owner, event: bad } as never))).toThrow();
  }
});

test("sealed group binding has an exact owner and validated digest", () => {
  const valid = new Ajv2020().compile(groupSchema), owner = { kind: "event", documentId: "drawing", clientInstanceId: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa" } as const;
  const event = { kind: "documentEditGroup", digest: "ab".repeat(32), ids: ["m1", "m2"] } as const;
  expect(valid(event)).toBe(true);
  expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...owner, event }))).toEqual({ ...owner, event });
  for (const bad of [{ ...event, digest: "xyz" }, { ...event, ids: [] }, { ...event, ids: ["m1", "m1"] }, { ...event, extra: true }]) {
    expect(valid(bad)).toBe(false);
    expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...owner, event: bad } as never))).toThrow();
  }
  expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse({ ...owner, event, scope: { documentId: "drawing", spaceId: "space" } } as never))).toThrow();
});
