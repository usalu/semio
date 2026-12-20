import { expect, it } from "vitest";
import Ajv from "ajv";
import schema from "./📤️original-upload.schema.json";
import type { BackboneWorkerRequest, BackboneWorkerResponse } from "./🟦️.ts";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../🧱️worker-wire/🟦️.ts";

it("round trips each bounded upload request and reply", () => {
  const owner = { documentId: "doc", spaceId: "space", clientInstanceId: "client", operationId: "upload" };
  const requests: BackboneWorkerRequest[] = [
    { kind: "original-upload-open", ...owner, length: 3, mediaType: "image/png" },
    { kind: "original-upload-page", ...owner, offset: 0, bytes: [1, 3, 7] },
    { kind: "original-upload-commit", ...owner },
    { kind: "original-upload-cancel", ...owner },
  ];
  const { spaceId: _, ...replyOwner } = owner;
  const replies: BackboneWorkerResponse[] = [
    { kind: "original-upload-reply", ...replyOwner, status: "opened" },
    { kind: "original-upload-reply", ...replyOwner, status: "accepted", nextOffset: 3 },
    { kind: "original-upload-reply", ...replyOwner, status: "committed", length: 3, hash: Array(32).fill(42) },
    { kind: "original-upload-reply", ...replyOwner, status: "closed" },
    { kind: "original-upload-reply", ...replyOwner, status: "failed" },
  ];
  const validate = new Ajv().compile(schema);
  for (const request of requests) {
    expect(validate(request)).toBe(true);
    expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request))).toEqual(request);
  }
  for (const reply of replies) {
    expect(validate(reply)).toBe(true);
    expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(reply))).toEqual(reply);
  }
  expect(validate({ ...requests[1], bytes: [] })).toBe(false);
  expect(validate({ ...requests[0], clientInstanceId: "" })).toBe(false);
  expect(validate({ ...replies[2], hash: [1] })).toBe(false);
});
