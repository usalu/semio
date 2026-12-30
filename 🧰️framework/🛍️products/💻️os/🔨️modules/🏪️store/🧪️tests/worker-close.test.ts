/** 🛑️ The mounted worker retains the document until its exact close request is committed. */
import {afterEach, expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {encodeDocumentArchiveBytes} from "../../../🟦️.ts";
import {documentWorkerTestDependenciesV1} from "../👷️worker/🟦️.ts";
import {setWorkerPostTestSink} from "../👷️worker/🧾️document-state/🟦️.ts";

const worker = documentWorkerTestDependenciesV1();
const clientInstanceId = "00000000-0000-4000-8000-000000000001";
const channel = {close() {}, postMessage() {}} as unknown as BroadcastChannel;
const actorIdentityGrant = {maximumItems: 1, maximumCopyBytes: 0, maximumCapacityBytes: 0, maximumReleaseBytes: 0, maximumDepth: 1};

afterEach(() => {
  for (const key of worker.artifacts.keys()) worker.closeArtifactRuntime(key);
  worker.documentExecutionOwners.clear();
  setWorkerPostTestSink(null);
});

test("the mounted close waits for the real folder acknowledgement", async () => {
  const config = {kind: "open", documentId: "close-held", clientInstanceId, schema: "fixture", actor: "author", actorIdentityGrant, bindings: [{kind: "folder", dataClass: "persistedLocalOnly", path: "/test"}]} as const;
  const runtimeKey = worker.documentRuntimeKeyForConfig(config), state = worker.newArtifactState(config, runtimeKey, channel, clientInstanceId);
  state.pendingMutations.push({id: "pending", deps: []} as never);
  worker.artifacts.set(runtimeKey, state);
  const replies: {kind: string; status?: string}[] = [], entered = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
  const original = globalThis.fetch;
  setWorkerPostTestSink(message => {if (message.kind === "closeReceipt") replies.push(message);});
  globalThis.fetch = (async (_url, init) => {
    if (init?.method !== "PUT") return new Response(null, {status: 204});
    entered.resolve();
    await release.promise;
    return new Response(null, {status: 200});
  }) as typeof fetch;
  try {
    worker.dispatchBackboneWorkerRequest(config, null, () => {});
    const archive = encodeDocumentArchiveBytes({parent_pack: new TextEncoder().encode("model"), parent_spr: [], members: []});
    worker.dispatchBackboneWorkerRequest({kind: "send", documentId: config.documentId, clientInstanceId, message: {kind: "localDocumentArchive", archive}}, null);
    await entered.promise;
    const address = {documentId: config.documentId, clientInstanceId, requestId: "held"};
    worker.dispatchBackboneWorkerRequest({kind: "prepareClose", ...address}, null);
    await new Promise(resolve => setTimeout(resolve, 30));
    expect(replies).toEqual([]);
    expect(state.closed).toBe(false);
    release.resolve();
    for (let turn = 0; turn < 200 && replies.length === 0; turn++) await new Promise(resolve => setTimeout(resolve, 5));
    expect(replies.map(reply => reply.status)).toEqual(["ready"]);
    worker.dispatchBackboneWorkerRequest({kind: "commitClose", ...address}, null);
    expect(replies.map(reply => reply.status)).toEqual(["ready", "closed"]);
    expect(state.closed).toBe(true);
  } finally {release.resolve(); globalThis.fetch = original;}
});

for (const row of [
  {name: "committed", pending: false, late: false, expected: "closed"},
  {name: "unsaved", pending: true, late: false, expected: "stale"},
  {name: "late input", pending: false, late: true, expected: "stale"},
  {name: "clean follower", pending: false, late: false, expected: "closed", failure: "browser-follower"},
  {name: "pending follower", pending: true, late: false, expected: "stale", failure: "browser-follower"},
  {name: "failed browser writer", pending: false, late: false, expected: "stale", failure: "browser-quota"},
]) test(`mounted close ${row.name}`, async () => {
  const bindings = "failure" in row ? [{kind: "browser", dataClass: "persistedLocalOnly"} as const] : [{kind: "folder", dataClass: "persistedLocalOnly", path: "/test"} as const];
  const config = {kind: "open", documentId: `close-${row.name}`, clientInstanceId, schema: "fixture", actor: "author", actorIdentityGrant, bindings} as const;
  const runtimeKey = worker.documentRuntimeKeyForConfig(config);
  const state = worker.newArtifactState(config, runtimeKey, channel, clientInstanceId);
  state.folderArchive = new Uint8Array([1]);
  if ("failure" in row) state.status = {...state.status, writeFailure: {code: row.failure}};
  if (row.pending) state.pendingMutations.push({id: "pending", deps: []} as never);
  worker.artifacts.set(runtimeKey, state);
  const replies: {kind: string; status?: string}[] = [];
  setWorkerPostTestSink(message => {if (message.kind === "closeReceipt") replies.push(message);});
  worker.dispatchBackboneWorkerRequest(config, null, () => {});
  const address = {documentId: config.documentId, clientInstanceId, requestId: "request"};
  worker.dispatchBackboneWorkerRequest({kind: "prepareClose", ...address, clientInstanceId: "another-client"}, null);
  expect(replies.pop()?.status).toBe("stale");
  worker.dispatchBackboneWorkerRequest({kind: "prepareClose", ...address}, null);
  for (let turn = 0; turn < 30 && replies.length === 0; turn++) await new Promise(resolve => setTimeout(resolve, 1));
  worker.dispatchBackboneWorkerRequest({kind: "commitClose", ...address, requestId: "another-request"}, null);
  expect(replies.pop()?.status).toBe("stale");
  expect(state.closed).toBe(false);
  if (row.late) worker.dispatchBackboneWorkerRequest({kind: "send", documentId: config.documentId, clientInstanceId, message: {kind: "externalChanged"}}, null);
  worker.dispatchBackboneWorkerRequest({kind: "commitClose", ...address}, null);
  const database = new Database(":memory:");
  try {
    const {close} = database.query("SELECT NOT ?1 AND NOT ?2 AND (?3 IS NULL OR ?3 = 'browser-follower') AS close").get(Number(row.pending), Number(row.late), "failure" in row ? row.failure : null) as {close:number};
    expect(replies.at(-1)?.status).toBe(row.expected);
    expect(state.closed).toBe(Boolean(close));
    expect(worker.artifacts.has(runtimeKey)).toBe(!close);
    expect(worker.documentExecutionOwners.has(runtimeKey)).toBe(!close);
  } finally {database.close();}
});
