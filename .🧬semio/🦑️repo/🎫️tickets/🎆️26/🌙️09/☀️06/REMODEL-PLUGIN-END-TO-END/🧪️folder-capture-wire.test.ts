import { expect, test } from "bun:test";
import { decodeBackboneWorkerRequest, decodeBackboneWorkerResponse, encodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import type { BackboneWorkerRequest, BackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🟦️.ts";
import fixture from "./🧫️folder-capture-wire.json";

test("folder capture carries its exact owner, permit and terminal result", () => {
  const { owner, permitId, retryAfterMs } = fixture;
  const requests: BackboneWorkerRequest[] = [
    { kind: "folder-capture-prepare", ...owner, source: "manual" },
    { kind: "folder-capture-submit", ...owner, permitId, archive: Uint8Array.from(fixture.archive) },
    { kind: "folder-capture-cancel", ...owner },
  ];
  const responses: BackboneWorkerResponse[] = [
    { kind: "folder-capture-prepared", ...owner, outcome: "ready", permitId },
    { kind: "folder-capture-cancelled", ...owner, outcome: "retained" },
    { kind: "folder-capture-terminal", ...owner, permitId, result: { kind: "reschedule", retryAfterMs } },
    { kind: "folder-capture-terminal", ...owner, permitId, result: { kind: "unavailable" } },
  ];
  for (const request of requests) expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request))).toEqual(request);
  for (const response of responses) expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(response))).toEqual(response);
});
