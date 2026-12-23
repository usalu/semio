/** 🧰️ One browser tab of one hub document, built from the worker's own outbox, ack and restore code over a socket that records
 * nothing: a batch in flight is what `pendingBatches` holds. Shared by the Bun test and the headless browser check. */
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { installHubSessionCapability } from "../../../🔐️hub-session/🟦️.ts";
import { newArtifactState } from "../../../♻️artifact-lifecycle/🟦️.ts";
import { setWorkerPostTestSink, type ArtifactState } from "../../../🧾️document-state/🟦️.ts";
import { relayMutationsToHub } from "../../../🛰️hub-relay/🟦️.ts";
import { handleAck } from "../../../🧮️hub-ack/🟦️.ts";
import { exactWireEnvelope, opaqueEnvelopeFromWire, toWireEnvelope } from "../../../🌉️wire-bridge/🟦️.ts";
import { acknowledgeAtomicHubGroup, atomicHubBackbone, relayAtomicHubPart } from "../../../📦️atomic-hub-group/🟦️.ts";
import { artifacts } from "../../../🧾️document-state/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { restoreHubOutbox } from "../../🔁️restore/🟦️.ts";
import { flushMutationsToHubIfReady } from "../../🟦️.ts";
import { durableOutboxBound } from "../../🗄️durable/🔗️binding/🟦️.ts";

export type HubOperation = Readonly<{ id: string; content: string; dependencies: readonly string[] }>;

export const signIn = () => installHubSessionCapability(`session.v1.${"a".repeat(32)}.${"b".repeat(64)}`);

/** 🪪️ The body `/auth/sessions/me` answers for `userId`. */
export const authorityBody = (userId: string): string =>
  JSON.stringify({ schema: "semio.directory.session-authority.v1", sessionBindingSha256: "1".repeat(64), authorizationGeneration: 1, userId, email: "person@example.test", displayName: "Person", expiresAt: 4_102_444_800_000, sessionKind: "external" });

const ACTOR = "hub.v1.person";
const PART_BYTES = 64 * 1024;

/** 🧩️ The physical parts a plugin host hands over for one original-media edit, in order. */
async function originalParts(documentId: string, editId: string, bytes: number): Promise<Uint8Array[]> {
  const row = exactWireEnvelope(toWireEnvelope({ id: `${editId}-row`, actor: ACTOR, document: documentId, schemaVersion: "fixture.schema", deps: [], payloadHash: "0", diff: { schemaId: "fixture.schema", payload: { media: noise(bytes) } }, inverse: { targetOperation: `${editId}-row`, inverseDiff: { schemaId: "fixture.schema", payload: null }, baseVersion: 0, dependencies: [], undoPolicy: "exactBaseOnly" } }, { actor: 1, physical_ms: 1, logical: 1 }));
  const batch = encodeDocumentBackboneEnvelopeBatchExact([{ ...row, actor: ACTOR, transaction: { id: editId, tool: "fixture#original-media" } }]);
  const id = new TextEncoder().encode(editId);
  const full = new Uint8Array([0x80, 0, 0x47, 0, id.length, ...id, ...batch]);
  const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", full));
  return Array.from({ length: Math.ceil(full.length / PART_BYTES) }, (_, ordinal) => {
    const body = full.subarray(ordinal * PART_BYTES, (ordinal + 1) * PART_BYTES);
    const part = new Uint8Array(42 + body.length);
    part.set([0x80, 0, 0x47, 1]);
    part.set(digest, 4);
    new DataView(part.buffer).setUint32(36, full.length, true);
    new DataView(part.buffer).setUint16(40, ordinal, true);
    part.set(body, 42);
    return part;
  });
}

export type Tab = Readonly<{
  state: ArtifactState;
  notices: (string | undefined)[];
  edit(id: string, dependencies?: readonly string[], bytes?: number): number;
  online(restore?: boolean): Promise<void>;
  inFlight(): HubOperation[];
  importOriginal(editId: string, bytes: number, parts?: number): Promise<number>;
  atomicFlight(): Readonly<{ batch: number; parts: number; bytes: number }> | undefined;
  answerAtomic(rejected?: boolean): void;
  restoredAtomicParts(): number;
  acknowledge(rejected?: boolean): Promise<void>;
  settled(): Promise<void>;
  close(): Promise<void>;
}>;

const operationId = (state: ArtifactState, envelope: MutationEnvelope) => state.exactLocalEnvelopes.get(envelope)?.envelope.mutation_id ?? envelope.id;
const tabs = new Map<ArtifactState, (string | undefined)[]>();

const noise = (length: number) => Array.from({ length }, () => String.fromCharCode(33 + Math.floor(Math.random() * 90))).join("");

export function openTab(documentId = "document"): Tab {
  setWorkerPostTestSink((message) => {
    if (message.kind !== "event" || message.event.kind !== "status") return;
    for (const [state, notices] of tabs) if (state.openClientInstanceId === message.clientInstanceId) notices.push(message.event.writeFailure?.code);
  });
  const config = { documentId, actor: "person", schema: "fixture.schema", bindings: [{ kind: "hub", dataClass: "persistedShared", spaceId: "space", baseUrl: "http://hub.test" }] } as unknown as ArtifactState["config"];
  const state = newArtifactState(config, `hub/space/${documentId}`, { postMessage: () => undefined, close: () => undefined } as unknown as BroadcastChannel, crypto.randomUUID());
  const notices: (string | undefined)[] = [];
  tabs.set(state, notices);
  const flights = () => [...state.pendingBatches.values()].flat();
  let atomic: { batch: number; parts: number; bytes: number } | undefined;
  const send = (frame: Uint8Array) => {
    if (frame[0] !== 0 || frame[1] !== 8) return;
    const batch = Number(new DataView(frame.buffer, frame.byteOffset).getBigUint64(2, true));
    atomic = atomic?.batch === batch ? { batch, parts: atomic.parts + 1, bytes: atomic.bytes + frame.length - 10 } : { batch, parts: 1, bytes: frame.length - 10 };
  };
  return {
    state,
    notices,
    edit(id, dependencies = [], bytes = 16) {
      const domain: MutationEnvelope = { id, actor: "person", document: documentId, schemaVersion: "fixture.schema", deps: [...dependencies], payloadHash: "0", diff: { schemaId: "fixture.schema", payload: { id, fill: noise(bytes) } }, inverse: { targetOperation: id, inverseDiff: { schemaId: "fixture.schema", payload: null }, baseVersion: 0, dependencies: [], undoPolicy: "exactBaseOnly" } };
      const exact = exactWireEnvelope(toWireEnvelope(domain, { actor: 1, physical_ms: 1, logical: 1 }));
      const envelope = opaqueEnvelopeFromWire(exact);
      state.exactLocalEnvelopes.set(envelope, { envelope: exact, bytes: 0, messages: 0 });
      const started = performance.now();
      state.pendingMutations.push(envelope);
      relayMutationsToHub(state, [envelope]);
      return performance.now() - started;
    },
    async online(restore = true) {
      state.pendingSocketActorId = ACTOR;
      if (restore) await restoreHubOutbox(state, true);
      artifacts.set(state.runtimeKey, state);
      Object.assign(state, { executionTargetLease: { fields: () => ({ grant: { write: true }, browserActor: { kind: "none" } }), drop: () => undefined }, hubActorReady: true, actor: ACTOR, currentPack: new Uint8Array(1), currentSpr: new Uint8Array(1), frontier: {}, verifiedColdPair: { assertCurrent: () => undefined, drop: () => undefined } });
      state.socket = { readyState: WebSocket.OPEN, send, close: () => undefined } as unknown as WebSocket;
      flushMutationsToHubIfReady(state);
    },
    inFlight: () => flights().map((envelope) => ({ id: operationId(state, envelope), content: JSON.stringify([Array.from(state.exactLocalEnvelopes.get(envelope)!.envelope.diff.payload), Array.from(state.exactLocalEnvelopes.get(envelope)!.envelope.inverse.payload)]), dependencies: state.exactLocalEnvelopes.get(envelope)!.envelope.dependencies })),
    async acknowledge(rejected = false) {
      const batch = [...state.pendingBatches.keys()][0];
      if (batch !== undefined) await handleAck(state, batch, [{ Applied: { outcome: rejected ? { Rejected: { reason: "refused", messages: [] } } : "Accepted" } }] as never);
    },
    async importOriginal(editId, bytes, parts) {
      const all = await originalParts(documentId, editId, bytes);
      artifacts.set(state.runtimeKey, state);
      for (const part of all.slice(0, parts)) await relayAtomicHubPart(state, { kind: "atomic-part", part, message: part } as never);
      return all.length;
    },
    atomicFlight: () => atomic,
    answerAtomic(rejected = false) {
      if (atomic === undefined) return;
      const { batch } = atomic;
      atomic = undefined;
      if (acknowledgeAtomicHubGroup(state, batch, ["Persisted", { Applied: { outcome: rejected ? { Rejected: { reason: "refused", messages: [] } } : "Accepted" } }] as never)) flushMutationsToHubIfReady(state);
    },
    restoredAtomicParts: () => atomicHubBackbone(state).length,
    settled: async () => durableOutboxBound(state)?.settled(),
    async close() {
      state.closed = true;
      state.socket = null;
      state.docAbort.abort();
      await durableOutboxBound(state)?.settled();
      tabs.delete(state);
    },
  };
}

/** 🏛️ The hub's submit law (`db` engine `submit`): a batch whose last operation was committed is answered from its receipt; else
 * a committed operation with the same content is skipped, other content and unseen dependencies refuse the batch. */
export function hubSubmit(log: HubOperation[], batch: readonly HubOperation[]): boolean {
  const committed = new Map(log.map((operation) => [operation.id, operation]));
  if (batch.length === 0 || committed.has(batch.at(-1)!.id)) return true;
  const added: HubOperation[] = [];
  for (const operation of batch) {
    const known = committed.get(operation.id);
    if (known) {
      if (known.content !== operation.content) return false;
      continue;
    }
    if (!operation.dependencies.every((id) => committed.has(id))) return false;
    committed.set(operation.id, operation);
    added.push(operation);
  }
  log.push(...added);
  return true;
}
