import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { decodeBackboneWorkerRequest, encodeBackboneWorkerResponse } from "@semio-tech/framework/backbone";
import { closeVerifiedFolderV1 } from "../../🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🟠️close-document/🛑️folder-close.ts";
import fixture from "./🧫️fixtures/folder-close.json";

const address = {documentId: "model", clientInstanceId: "tab", requestId: "attempt", spaceId: "space"};

test.each(fixture)("$name", async row => {
  const requests: string[] = [], controller = new AbortController();
  const worker = Object.assign(new EventTarget(), {postMessage({wire}: {wire: Uint8Array}) {
    const request = decodeBackboneWorkerRequest(wire);
    expect(request).toEqual({kind: request.kind, ...address});
    requests.push(request.kind);
  }});
  const result = closeVerifiedFolderV1(worker as unknown as Worker, address, () => true, controller.signal, 500);
  for (const reply of row.replies) {
    if (reply === "abort") controller.abort();
    else {
      const requestId = reply === "foreign-ready" ? "other" : address.requestId;
      const status = reply === "foreign-ready" ? "ready" : reply as "ready" | "unsaved" | "closed";
      const wire = encodeBackboneWorkerResponse({kind: "closeReceipt", ...address, requestId, status});
      worker.dispatchEvent(new MessageEvent("message", {data: {wire}}));
    }
  }
  const database = new Database(":memory:");
  try {
    const commitment = database.query("SELECT value FROM json_each(?1) WHERE value = 'commitClose'").get(JSON.stringify(requests));
    const outcome = await result;
    expect(outcome).toBe(row.result);
    expect(outcome === "closed" && commitment === null).toBe(false);
    expect(requests).toEqual(row.requests);
  } finally {database.close();}
});
