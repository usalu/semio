import { expect, test } from "bun:test";
import { BrowserDocumentQueryMailbox } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/mailbox.ts";
import { parseBrowserDocumentQueryOwner, sameBrowserDocumentQuery } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";

const actor = parseBrowserDocumentQueryOwner({ spaceId: "space", documentId: "document", clientInstanceId: "client", verifiedSurfaceId: "surface", activationGeneration: "4", surfaceKey: "body", surfaceRevision: 7 });

test("actual actor-query correlation rejects each changed owner axis and sequence", async () => {
  const sent: any[] = [], box = new BrowserDocumentQueryMailbox(row => sent.push(row));
  const pending = box.query(actor, "ifc-checkpoint-observation-proposal", "{}", new AbortController().signal);
  for (const change of [{ spaceId: "other" }, { documentId: "other" }, { clientInstanceId: "other" }, { verifiedSurfaceId: "other" }, { activationGeneration: "5" }, { surfaceKey: "other" }, { surfaceRevision: 8 }]) {
    const other = { ...actor, ...change };
    expect(sameBrowserDocumentQuery(actor, other)).toBe(false);
    expect(box.settle({ kind: "browser-actor-document-query-result", owner: other, sequence: 1, outcome: "answered", answer: "{}" })).toBe(false);
  }
  expect(box.settle({ kind: "browser-actor-document-query-result", owner: actor, sequence: 2, outcome: "answered", answer: "{}" })).toBe(false);
  expect(box.settle({ kind: "browser-actor-document-query-result", owner: actor, sequence: 1, outcome: "answered", answer: "{}" })).toBe(true);
  expect((await pending)?.outcome).toBe("answered");
  box.close();
});

test("actual actor-query mailbox cancels and ignores late replies", async () => {
  const sent: any[] = [], box = new BrowserDocumentQueryMailbox(row => sent.push(row));
  const abort = new AbortController(), pending = box.query(actor, "ifc-checkpoint-observation-proposal", "{}", abort.signal);
  abort.abort();
  expect(await pending).toBeUndefined();
  expect(sent[1]?.kind).toBe("browser-actor-document-query-cancel");
  expect(box.settle({ kind: "browser-actor-document-query-result", owner: actor, sequence: 1, outcome: "answered", answer: "{}" })).toBe(false);
  box.close();
});
