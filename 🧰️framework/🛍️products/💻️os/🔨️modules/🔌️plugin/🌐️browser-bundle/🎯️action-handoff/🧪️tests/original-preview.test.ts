import { expect, test } from "bun:test";
import Ajv from "ajv";
import { parseBrowserActorActionRequestV1, parseBrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import cases from "./🧫️fixtures/original-preview.json";

const validate = new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/result" });
for (const law of cases.receipts) test(law.name, () => {
  const result = {
    ...fixture.acknowledged, mutationCount: law.mutationCount ?? 0, commit: law.commit ?? null,
    originalMediaReceipt: {
      operationId: "0000000000000001", phase: law.phase ?? "complete", result: law.result ?? "pending",
      ...(law.pageIndex === undefined ? {} : { pageIndex: law.pageIndex }), preview: law.preview,
    },
  };
  expect(validate(result)).toBe(law.schema);
  if (law.accepted) expect(parseBrowserActorActionResultV1(result).originalMediaReceipt?.preview).toEqual(law.preview);
  else expect(() => parseBrowserActorActionResultV1(result)).toThrow();
});

test("only signed completion can explicitly request a preview", () => {
  const validRequest = new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/request" });
  const owner = fixture.request;
  const issued = { kind: 1, maximumFileBytes: 4096, loan: {
    operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0,
    documentId: owner.scope.documentId, baseRevision: "00".repeat(32),
  } };
  for (const { frame, valid } of cases.requests) {
    const request = { ...owner, payload: { kind: "original-media", issued, frame } };
    expect(validRequest(request)).toBe(valid);
    if (valid) expect(parseBrowserActorActionRequestV1(request).payload).toEqual(request.payload);
    else expect(() => parseBrowserActorActionRequestV1(request)).toThrow();
  }
});
