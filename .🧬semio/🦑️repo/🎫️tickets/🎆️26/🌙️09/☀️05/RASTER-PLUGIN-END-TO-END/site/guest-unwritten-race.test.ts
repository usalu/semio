/** 🧾️ A status for an earlier edit cannot acknowledge a later edit still in transit. */
import { expect, test } from "bun:test";
import { join } from "node:path";
import law from "./guest-unwritten-race.json";

const path = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts");

test("queued prior status must not discard a later unprocessed edit", async () => {
  const { GuestUnwrittenEditsV1 } = await import(path);
  const edits = new GuestUnwrittenEditsV1();
  edits.sent(Uint8Array.from(law.first), ["first"]);
  // The worker has emitted both statuses for the first edit; they are still in transit to the host.
  edits.sent(Uint8Array.from(law.second), ["second"]);
  edits.written(["first"]);
  expect(edits.messages().map((message: Uint8Array) => [...message])).toEqual(law.expectedRetained);
});

test("durability acknowledges only exact fully covered edit identities", async () => {
  const { GuestUnwrittenEditsV1 } = await import(path);
  const edits = new GuestUnwrittenEditsV1();
  edits.sent(Uint8Array.of(1), ["a", "b"]);
  edits.sent(Uint8Array.of(2), ["c"]);
  edits.sent(Uint8Array.of(3), null);
  edits.written(["a", "unrelated"]);
  expect(edits.messages().map((x: Uint8Array) => [...x])).toEqual([[1], [2], [3]]);
  edits.written(["b"]);
  expect(edits.messages().map((x: Uint8Array) => [...x])).toEqual([[2], [3]]);
  edits.written(["c"]);
  expect(edits.messages().map((x: Uint8Array) => [...x])).toEqual([[3]]);
});

test("real local mutation bytes yield only their exact durable identities", async () => {
  const { encodeBackboneMessage } = await import("@semio-tech/framework/backbone");
  const { encodeDocumentBackboneEnvelopeBatchExact } = await import("@semio-tech/framework-replication");
  const { guestUnwrittenMutationIdsV1 } = await import(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts"));
  const envelope = (id: string) => ({ mutation_id: id, document_id: "drawing", actor: "author", dependencies: [], observed: null, target: [], diff: { schema: "raster", payload: Uint8Array.of(1) }, inverse: { schema: "raster", payload: Uint8Array.of(2) }, timestamp: { actor: 7n, physical_ms: 9n, logical: 1n }, transaction: null, verb: null, line: null });
  const message = encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact([envelope("first"), envelope("second")]) });
  expect(guestUnwrittenMutationIdsV1(message)).toEqual(["first", "second"]);
  expect(guestUnwrittenMutationIdsV1(encodeBackboneMessage({ kind: "retract", mutationIds: ["first"] }))).toBeNull();
  expect(guestUnwrittenMutationIdsV1(Uint8Array.of(255))).toBeNull();
});

test("follower coverage names only the exact current local frames proved in the archive", async () => {
  const { GuestUnwrittenEditsV1 } = await import(path);
  const edits = new GuestUnwrittenEditsV1();
  edits.sent(Uint8Array.of(1), ["first"]);
  edits.sent(Uint8Array.of(2), ["second", "third"]);
  expect(await edits.covered(async frames => {
    expect(frames).toEqual([Uint8Array.of(1), Uint8Array.of(2)]);
    return [1];
  }, () => true)).toEqual(["second", "third"]);
  expect(await edits.covered(async () => [0, 3], () => true)).toEqual([]);
  expect(edits.messages()).toHaveLength(2);
  const superseded = edits.covered(async () => [0, 1], () => true);
  edits.written(["first"]);
  edits.sent(Uint8Array.of(7), ["first"]);
  expect(await superseded).toEqual(["second", "third"]);
  let current = true;
  const retired = edits.covered(async () => [0], () => current);
  current = false;
  expect(await retired).toEqual([]);
});

test("sealed atomic parts retire only after their exact rows are durable", async () => {
  const { createHash } = await import("node:crypto");
  const { encodeBackboneMessage } = await import("@semio-tech/framework/backbone");
  const { encodeDocumentBackboneEnvelopeBatchExact } = await import("@semio-tech/framework-replication");
  const root = join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules");
  const { GuestUnwrittenEditsV1 } = await import(join(root, "📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts"));
  const { newArtifactState, handleLocalMsg } = await import(join(root, "🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts"));
  const { artifacts, setWorkerPostTestSink } = await import(join(root, "🏪️store/👷️worker/🧾️document-state/🟦️.ts"));
  const { acknowledgeStoredFolderMutationsV1 } = await import(join(root, "🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts"));
  const envelope = { mutation_id: "m1", document_id: "drawing", actor: "actor", dependencies: [], observed: null, target: [], diff: { schema: "raster", payload: new Uint8Array(70_000).fill(1) }, inverse: { schema: "raster", payload: Uint8Array.of(2) }, timestamp: { actor: 7n, physical_ms: 9n, logical: 1n }, transaction: { id: "edit", tool: "raster#original-media" }, verb: null, line: null };
  const batch = encodeDocumentBackboneEnvelopeBatchExact([envelope]);
  const payload = new Uint8Array(6 + batch.length); payload.set([0x80, 0, 0x47, 0, 1, 0x65]); payload.set(batch, 6);
  const digest = createHash("sha256").update(payload).digest();
  const messages = Array.from({ length: Math.ceil(payload.length / 65536) }, (_, ordinal) => {
    const body = payload.subarray(ordinal * 65536, (ordinal + 1) * 65536), part = new Uint8Array(42 + body.length);
    part.set([0x80, 0, 0x47, 1]); part.set(digest, 4); const view = new DataView(part.buffer); view.setUint32(36, payload.length, true); view.setUint16(40, ordinal, true); part.set(body, 42);
    return encodeBackboneMessage({ kind: "mutations", envelopes: part });
  });
  const channel = new BroadcastChannel(`test-${crypto.randomUUID()}`), client = crypto.randomUUID();
  const state = newArtifactState({ documentId: "drawing", actor: "actor", schema: "raster", bindings: [{ kind: "browser", dataClass: "persistedLocalOnly", key: "drawing" }] }, "drawing", channel, client);
  artifacts.set("drawing", state);
  const edits = new GuestUnwrittenEditsV1(), events: any[] = []; for (const message of messages) edits.sent(message);
  setWorkerPostTestSink((value: any) => { if (value.kind === "event") events.push(value.event); });
  try {
    expect(messages).toHaveLength(2);
    await handleLocalMsg(state, { kind: "documentBackbone", message: messages[0] });
    expect(events.some(e => e.kind === "documentEditGroup")).toBe(false);
    await handleLocalMsg(state, { kind: "documentBackbone", message: messages[1] });
    const group = events.find(e => e.kind === "documentEditGroup");
    expect(group).toEqual({ kind: "documentEditGroup", digest: digest.toString("hex"), ids: ["m1"] });
    edits.bindGroup(group.digest, group.ids); edits.written(["unrelated"]);
    expect(edits.messages()).toHaveLength(2);
    acknowledgeStoredFolderMutationsV1(state, [...state.pendingMutations]);
    const stored = events.find(e => e.kind === "documentEditsStored");
    expect(stored.ids).toEqual(["m1"]); edits.written(stored.ids);
    expect(edits.messages()).toHaveLength(0);
    for (let n = 0; n < 20; n++) {
      for (const message of messages) edits.sent(message);
      edits.bindGroup(group.digest, group.ids); edits.written(stored.ids);
      expect(edits.messages()).toHaveLength(0);
    }
  } finally { artifacts.delete("drawing"); state.docAbort.abort(); channel.close(); setWorkerPostTestSink(null); }
});
