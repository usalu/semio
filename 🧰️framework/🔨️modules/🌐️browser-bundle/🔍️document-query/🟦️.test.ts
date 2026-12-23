import Ajv from "ajv/dist/2020";
import schema from "./🔣️.schema.json";
import { encodeBackboneWorkerRequest, decodeBackboneWorkerRequest, encodeBackboneWorkerResponse, decodeBackboneWorkerResponse } from "../../🛰️backbone/🧱️worker-wire/🟦️.ts";
import { expect, test } from "bun:test";
import { BrowserDocumentQueryMailbox, parseBrowserDocumentQuery, sameBrowserDocumentQuery } from "@semio-tech/framework/browser-bundle/document-query";
import fixture from "./🧫️.json";

test("closed browser document query authority vectors", () => {
  const ajv = new Ajv({ strict: true });
  ajv.addSchema(schema);
  const validate = ajv.getSchema("semio:browser-actor:document-query:1#/$defs/request")!;
  for (const row of fixture.requests) {
    const value = { kind: "browser-actor-document-query", owner: fixture.owner, sequence: row.sequence, capability: row.capability, payload: row.payload };
    expect(validate(value)).toBe(row.valid);
    if (row.valid) expect<string>(parseBrowserDocumentQuery(value).kind).toBe(value.kind);
    else expect(() => parseBrowserDocumentQuery(value)).toThrow();
  }
  expect(sameBrowserDocumentQuery(fixture.owner, { ...fixture.owner, surfaceRevision: 3 })).toBe(false);
  expect(() => parseBrowserDocumentQuery({ kind: "browser-actor-document-query-cancel", owner: fixture.owner, sequence: 1, extra: true })).toThrow();
});


test("late or foreign answers cannot settle a retired request", async () => {
  const sent: unknown[] = [];
  const mailbox = new BrowserDocumentQueryMailbox(request => sent.push(request));
  const abort = new AbortController();
  const result = mailbox.query(fixture.owner, "xlsx.formula-preview.v1", "{}", abort.signal);
  expect(mailbox.settle({ kind: "browser-actor-document-query-result", owner: { ...fixture.owner, documentId: "foreign" }, sequence: 1, outcome: "answered", answer: "{}" })).toBe(false);
  abort.abort();
  expect(await result).toBeUndefined();
  expect(mailbox.settle({ kind: "browser-actor-document-query-result", owner: fixture.owner, sequence: 1, outcome: "answered", answer: "{}" })).toBe(false);
  expect((sent[1] as { kind: string }).kind).toBe("browser-actor-document-query-cancel");
});


test("query and response survive the closed worker wire", () => {
  const request = { kind: "browser-actor-document-query" as const, owner: fixture.owner, sequence: 1, capability: "xlsx.formula-preview.v1", payload: "{}" };
  const answer = { kind: "browser-actor-document-query-result" as const, owner: fixture.owner, sequence: 1, outcome: "answered" as const, answer: "{}" };
  expect(decodeBackboneWorkerRequest(encodeBackboneWorkerRequest(request))).toEqual(request);
  expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(answer))).toEqual(answer);
});
