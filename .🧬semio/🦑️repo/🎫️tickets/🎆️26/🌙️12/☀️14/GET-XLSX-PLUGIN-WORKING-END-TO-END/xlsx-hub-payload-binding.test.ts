/** 📬 Verifies that the document payload link uses its one worker-owned transport. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import ts from "typescript";
import rows from "./xlsx-hub-payload-binding.json";

const file = ts.createSourceFile("transport.ts", readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🫥️payload-transfer/🚚️document/🟦️.ts", "utf8"), ts.ScriptTarget.Latest, true);
const names = ["bindHubPayloadTransportV1", "requireHubPayloadTransportV1", "spaceStore", "submitHubBatch"];
const owned = file.statements.filter(node => ts.isFunctionDeclaration(node) && names.includes(node.name?.text ?? ""));
assert.equal(owned.length, names.length);
const code = ts.transpileModule("let transport;\n" + owned.map(node => node.getText(file).replace(/^export /m, "")).join("\n") +
  "\nreturn {bindHubPayloadTransportV1, submitHubBatch};", { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;

for (const row of rows) {
  const events: string[] = [];
  const socket = { readyState: 1, send: () => { events.push("send"); } };
  const pending = new Map([[1, {}]]);
  const state = { config: { spaceId: "space-one" }, socket, pendingBatches: pending };
  const ports = {
    hubBinding: (config: unknown) => config,
    hubPayloadStore: (space: string, request: Function) => ({ store: () => request("/space/" + space, { method: "PUT" }) }),
    linkControl: () => ({}), abandoned: () => {},
    WebSocket: { OPEN: 1 }, encodeClientCommandsFrameExact: () => new Uint8Array(),
    referencePayloads: () => ({ envelopes: [], blobs: new Map(row.upload ? [["payload", 1]] : []) }),
    uploadPayloads: async (store: { store: () => Promise<void> }) => { await store.store(); if (row.obsolete) pending.delete(1); return true; }
  };
  const { bindHubPayloadTransportV1, submitHubBatch } = new Function(...Object.keys(ports), code)(...Object.values(ports));
  const owner = {
    request: async (actual: unknown, path: string, init: RequestInit) => {
      assert.equal(actual, state);
      events.push(init.method + " " + path);
      if (row.reject) {
        if (row.obsolete) pending.delete(1);
        throw Error("payload refused");
      }
    },
    reject: (actual: unknown, batch: number, error: Error) => {
      assert.equal(actual, state);
      assert.equal(batch, 1);
      events.push(error.message);
    }
  };
  bindHubPayloadTransportV1(owner);
  assert.throws(() => bindHubPayloadTransportV1(owner));
  submitHubBatch(state, 1, [], 0);
  await new Promise(resolve => setImmediate(resolve));
  assert.deepEqual(events, row.events);
}
console.log("The document payload link uses the worker transport and ignores a retired rejection");
