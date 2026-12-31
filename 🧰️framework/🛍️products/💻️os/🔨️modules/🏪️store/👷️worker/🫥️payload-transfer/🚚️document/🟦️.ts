/** 🚚️ The document link's half of referenced payloads: what a `Commands` batch needs before it leaves and before it applies. */
import { decodeDocumentBackboneEnvelopeBatchExact, encodeClientCommandsFrameExact, encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import {
  referencePayloads,
  REFERENCED_PAYLOAD_SCHEMA_PREFIX,
} from "../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🫥️payload-reference/🟦️.ts";
import type { ExactWireMutationEnvelope } from "../../../../../../../🔨️modules/📡️replication/🔖️sync-protocol/🟦️.ts";
import type { ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { hubBinding } from "../../🧩️actor-wire-helpers/🟦️.ts";
import { setStatus } from "../../🚦️document-status/🟦️.ts";
import { hubPayloadStore, restoreReferencedBatch, uploadPayloads, type PayloadControl, type PayloadStore } from "../🟦️.ts";

type HubPayloadTransportV1 = Readonly<{
  request: (state: ArtifactState, path: string, init: RequestInit) => ReturnType<Parameters<typeof hubPayloadStore>[1]>;
  reject: (state: ArtifactState, batchId: number, error: unknown) => void;
}>;

let transport: HubPayloadTransportV1 | undefined;

/** 🔌️ Registers the worker's authenticated payload requests and batch rejection handler. */
export function bindHubPayloadTransportV1(owner: HubPayloadTransportV1): void {
  if (transport) throw new Error("payload transfer: document transport already bound");
  if (typeof owner?.request !== "function" || typeof owner.reject !== "function") throw new Error("payload transfer: invalid document transport");
  transport = Object.freeze({ request: owner.request, reject: owner.reject });
}

function requireHubPayloadTransportV1(): HubPayloadTransportV1 {
  if (!transport) throw new Error("payload transfer: document transport has no owner");
  return transport;
}

function spaceStore(state: ArtifactState, owner: HubPayloadTransportV1): PayloadStore {
  const binding = hubBinding(state.config);
  if (binding === null) throw new Error("payload transfer: document has no space");
  return hubPayloadStore(binding.spaceId, (path, init) => owner.request(state, path, init));
}

const paused = new WeakSet<ArtifactState>();

/** ⏸️ Stops or resumes the payload transfer of one document; a stopped change stays on this device until resumed. */
export function setPayloadTransferPaused(state: ArtifactState, stopped: boolean): void {
  if (stopped) paused.add(state);
  else paused.delete(state);
  if (state.status.payloadTransfer) setStatus(state, { payloadTransfer: { ...state.status.payloadTransfer, paused: stopped } });
}

function linkControl(state: ArtifactState, direction: "upload" | "fetch", current: () => boolean): PayloadControl {
  return {
    current,
    paused: () => paused.has(state),
    progress: ({ completed, total, completedBytes, totalBytes, waiting }) =>
      setStatus(state, { payloadTransfer: completed === total ? undefined : { direction, completedBytes, totalBytes, waiting, paused: paused.has(state) } }),
    pause: (milliseconds) => new Promise((resolve) => globalThis.setTimeout(resolve, milliseconds)),
  };
}

/** 🧹️ Drops the progress of a transfer its link abandoned. */
function abandoned(state: ArtifactState): void {
  if (state.status.payloadTransfer) setStatus(state, { payloadTransfer: undefined });
}

/** 📤️ Sends one pending batch; a batch over the cut first stores its payloads, and leaves only if it is still the pending one. */
export function submitHubBatch(state: ArtifactState, batchId: number, wire: readonly ExactWireMutationEnvelope[], encodedBytes: number): void {
  const socket = state.socket;
  const pending = state.pendingBatches.get(batchId);
  const { envelopes, blobs } = referencePayloads(wire, encodedBytes);
  const send = (): void => {
    if (state.socket === socket && socket?.readyState === WebSocket.OPEN) socket.send(Uint8Array.from(encodeClientCommandsFrameExact(batchId, envelopes, "command")));
  };
  if (blobs.size === 0) return send();
  const owner = requireHubPayloadTransportV1();
  const current = (): boolean => state.socket === socket && state.pendingBatches.get(batchId) === pending;
  void uploadPayloads(spaceStore(state, owner), blobs, linkControl(state, "upload", current)).then(
    (stored) => {
      if (stored && current()) send();
      else abandoned(state);
    },
    (error: unknown) => {
      abandoned(state);
      if (current()) owner.reject(state, batchId, error);
    },
  );
}

/** 📥️ The server batch with its payloads inline; `undefined` when the socket was replaced while blobs were still missing. */
export async function restoreServerBatch(
  state: ArtifactState,
  envelopes: readonly Readonly<{ diff: Readonly<{ schema: string }>; inverse: Readonly<{ schema: string }> }>[],
  batch: Uint8Array,
): Promise<Uint8Array | undefined> {
  if (!envelopes.some((row) => row.diff.schema.startsWith(REFERENCED_PAYLOAD_SCHEMA_PREFIX) || row.inverse.schema.startsWith(REFERENCED_PAYLOAD_SCHEMA_PREFIX))) return batch;
  const socket = state.socket;
  const rows = await restoreReferencedBatch(spaceStore(state, requireHubPayloadTransportV1()), decodeDocumentBackboneEnvelopeBatchExact(batch), (id) => state.ingestedMutationIds.has(id), linkControl(state, "fetch", () => state.socket === socket));
  if (rows === undefined) abandoned(state);
  return rows && encodeDocumentBackboneEnvelopeBatchExact(rows);
}
