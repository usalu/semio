import { afterAll, expect, test } from "bun:test";
import { encodeBackboneMessage } from "../../../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { decodeClientFrame } from "../../../../../../../../../🧰️framework/🔨️modules/📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";
import { handleAck } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧮️hub-ack/🟦️.ts";

afterAll(() => setWorkerPostTestSink(null));

test("the real worker sends a picked image as an ordinary batch and rolls it back when the hub refuses it", async () => {
  const posted: unknown[] = [];
  setWorkerPostTestSink((message) => { posted.push(message); });
  const sent: Uint8Array[] = [];
  const state = newArtifactState({
    actorIdentityGrant: { maximumItems: 1024, maximumCopyBytes: 65536, maximumCapacityBytes: 65536, maximumReleaseBytes: 65536, maximumDepth: 64 },
    documentId: "document", schema: "s.stdio.pdf", actor: "author", watchExternal: false,
    bindings: [{ kind: "hub", dataClass: "persistedShared", baseUrl: "http://image.test", spaceId: "space" }],
  }, "space/document", { postMessage() {}, close() {} } as unknown as BroadcastChannel, "client");
  artifacts.set("space/document", state);
  state.socket = { readyState: WebSocket.OPEN, send: (bytes: Uint8Array) => { sent.push(Uint8Array.from(bytes)); }, close() {} } as unknown as WebSocket;
  state.hubActorReady = true;
  state.actor = "author";
  state.currentPack = new Uint8Array([1]);
  state.currentSpr = new Uint8Array([1]);
  state.frontier = { document_id: "document", head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) };
  state.verifiedColdPair = { assertCurrent() {}, drop() {} } as never;
  const batch = encodeDocumentBackboneEnvelopeBatchExact([{
    mutation_id: "mutation-1", document_id: "document", actor: "author", dependencies: [], observed: null, target: [],
    diff: { schema: "s.stdio.pdf", payload: new Uint8Array(180 * 1024) }, inverse: { schema: "s.stdio.pdf", payload: new Uint8Array(64) },
    timestamp: { actor: 1n, physical_ms: 1n, logical: 1n }, transaction: { id: "tx-0000000000000001", tool: "s.stdio.pdf@1.7/*#editor#original-media" }, verb: "insert-image", line: null,
  }]);

  await handleLocalMsg(state, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: batch }) } as never);

  expect(sent.length).toBe(1);
  const frame = decodeClientFrame(sent[0]!).frame as { Commands: { batch_id: number; envelopes: { transaction: { tool: string } | null }[] } };
  expect(frame.Commands.envelopes.map((envelope) => envelope.transaction?.tool)).toEqual(["s.stdio.pdf@1.7/*#editor#original-media"]);
  expect(state.pendingMutations.length).toBe(1);
  posted.length = 0;

  await handleAck(state, frame.Commands.batch_id, [{ Applied: { outcome: { Rejected: { reason: "invalid argument: original media rows require authenticated atomic admission", messages: [] } } } }] as never);

  expect(state.pendingMutations.length).toBe(0);
  const events = (posted as { kind: string; event?: { kind: string; outcome?: { kind: string; code: string } } }[]).filter((row) => row.kind === "event").map((row) => row.event!);
  expect(events.map((event) => event.kind)).toContain("commandOutcome");
  expect(events.find((event) => event.kind === "commandOutcome")!.outcome).toMatchObject({ kind: "rejected", code: "hub.refused" });
  console.log("events the window receives:", events.map((event) => event.kind).join(", "));
});
