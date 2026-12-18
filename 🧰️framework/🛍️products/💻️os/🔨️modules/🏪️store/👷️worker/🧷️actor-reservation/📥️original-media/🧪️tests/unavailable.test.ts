import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../../../../🔨️modules/🛰️backbone/🧱️worker-wire/📥️signed-original-media/🔣️reply.schema.json" with { type: "json" };
import { unavailableOriginalMediaReply } from "../unavailable.ts";

test("unavailable original media replies preserve request identity without claiming effects", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  for (const kind of ["signed-original-media-open", "signed-original-media-cancel", "signed-original-media-cross", "signed-original-media-applied"]) {
    const request = { kind, spaceId: "space", documentId: "document", clientInstanceId: "client", requestId: kind };
    const reply = unavailableOriginalMediaReply(request);
    expect(validate(reply)).toBe(true);
    expect(reply).toEqual({ kind: "signed-original-media-reply", spaceId: request.spaceId, documentId: request.documentId, clientInstanceId: request.clientInstanceId, requestId: request.requestId, status: "refused", mutationCount: 0, hostEffects: [], historyPatches: [] });
  }
});
