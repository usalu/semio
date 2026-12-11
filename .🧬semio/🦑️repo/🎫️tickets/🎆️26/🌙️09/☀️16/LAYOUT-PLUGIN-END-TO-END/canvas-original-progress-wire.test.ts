import Ajv from "ajv";
import { expect, it } from "vitest";
import schema from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/📨️worker-messages/🖼️canvas-original.schema.json";
import { decodeBackboneWorkerResponse, encodeBackboneWorkerResponse } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts";
import cases from "./canvas-original-progress-cases.json";

it("keeps schema and actual Pack decoder aligned on bounded Canvas progress", () => {
  const validate = new Ajv().compile(schema);
  for (const row of cases) {
    const message = { kind: "canvas-original-reply", documentId: "doc", clientInstanceId: "owner", operationId: "op", status: "progress", verified: row.verified, ...("total" in row ? { total: row.total } : {}) };
    expect(validate(message), row.name).toBe(row.schema);
    const decode = () => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(message as never));
    if (row.codec) expect(decode(), row.name).toEqual(message); else expect(decode, row.name).toThrow();
  }
});
