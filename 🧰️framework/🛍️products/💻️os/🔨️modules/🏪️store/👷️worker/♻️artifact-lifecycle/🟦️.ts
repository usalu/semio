import { enqueueLocalMutation, LocalMutationIngressCapacityV1, type LocalMutationResult } from "./📨️mutation-ingress.ts";
import { relayAtomicHubPart } from "../📦️atomic-hub-group/🟦️.ts";
import { parseDocumentBackboneTransportMessage } from "../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import type { ArtifactActorConfig, ArtifactActorMsg } from "../../../../🟦️";
import { BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES, HUB_RECONNECT_MIN_MS, noteAuthoredEnvelopeIds, localCommandRejectionV1 } from "../../../../🟦️";
import { DocumentBackboneBatchError } from "@semio-tech/framework-replication";
import { DOCUMENT_ACTOR_RECOVERY_FRESH_V1 } from "../🚑️actor-recovery/🟦️.ts";
import type { MutationEnvelope, ExactWireMutationEnvelope } from "@semio-tech/framework-replication";
import { DOCUMENT_BACKBONE_RETENTION_LIMITS, encodePresencePeer } from "@semio-tech/framework-replication";
import { type ArtifactState, artifactRuntimeKey, artifacts, emitEvent } from "../🧾️document-state/🟦️.ts";
import { CONFIG_FACETS, foldConfigFacet } from "../🗂️config-lane/🟦️.ts";
import { hubBinding } from "../🧩️actor-wire-helpers/🟦️.ts";
import { closeArtifactRuntime } from "../🛑️session-teardown/🟦️.ts";
import { admitAtomicEdit, documentBackboneAdmissionReady, rejectDocumentBackboneBootstrapAdmission, rejectDocumentBackboneCapacity, rejectLocally, rejectMutationQueueOverflow, rejectReadOnlyExecutionTarget } from "../📮️hub-outbox/🟦️.ts";
import { PENDING_MUTATIONS_QUEUE_LIMIT } from "../⚙️constants/🟦️.ts";
import { relayMutationsToHub, sendWireFrame } from "../🛰️hub-relay/🟦️.ts";
import { opaqueEnvelopeFromWire, stampSession } from "../🌉️wire-bridge/🟦️.ts";
import { captureFolderCoverage, discardUnsavedEdits, folderWorkUnacknowledged, persistFolderArchive, settleFolderArchive, takeFolderCoverage, trackSealingEdit } from "../📁️folder/✍️write/🟦️.ts";
import { noteArchiveImages } from "../📁️folder/🫧️images/🟦️.ts";
import { setBlobUploadPaused } from "../🫧️blob-transfer/🚚️document/🟦️.ts";

/** 🌱️ A just-opened document's runtime state: nothing linked, nothing pending, no pair, no lease. The ONE constructor —
 * {@link openArtifact} and every law's hand-built state go through it, so a new field is never missing from a test state.
 * `revalidateFolder` is a no-op until {@link openArtifact} binds a folder. */
export function newArtifactState(config: ArtifactActorConfig, runtimeKey: string, channel: BroadcastChannel, openClientInstanceId: string): ArtifactState {
  const hub = hubBinding(config);
  return {
    runtimeKey,
    config,
    openClientInstanceId,
    actor: hub === null ? config.actor : "",
    hubActorReady: hub === null,
    pendingSocketActorId: null,
    channel,
    socket: null,
    presenceAuthority: null,
    docAbort: new AbortController(),
    executionTargetOpen: null,
    executionTargetLease: null,
    browserActorReservation: null,
    browserActorBackboneBeforeReservation: [],
    remoteFoldedOverLocal: false,
    link: { kind: "linked" },
    linkShortageTimer: null,
    transientRefusal: null,
    browserActorViewState: null,
    sanityPollTimer: null,
    watchHealthy: false,
    revalidateFolder: async () => {},
    folderArchive: null,
    folderCaptureUnsettled: false,
    folderBootstrapped: false,
        facetValue: undefined,
    facetBacklog: [],
reconnectDelayMs: HUB_RECONNECT_MIN_MS,
    outbox: [],
    localOnly: new Map(),
    pendingMutations: [],
    follows: () => false,
    followedPeer: false,
    exactLocalEnvelopes: new WeakMap(),
    pendingDocumentBackboneBytes: 0,
    pendingDocumentBackboneMessages: 0,
    status: { persisted: false, pendingMutations: 0, remote: { kind: "detached" } },
    frontier: null,
    pendingResumeToken: null,
    requiredTailFrontier: null,
    artifactBootstrap: null,
    artifactBootstrapOwner: null,
    artifactBootstrapDeadlineMs: null,
    artifactBootstrapDeadlineTimer: null,
    artifactRebootstrapOwner: null,
    artifactRebootstrapDeadlineMs: null,
    artifactRebootstrapDeadlineTimer: null,
    artifactRebootstrapRequired: false,
    actorRecovery: DOCUMENT_ACTOR_RECOVERY_FRESH_V1,
    actorRecoveryRequested: false,
    artifactBootstrapProgress: [],
    canonicalFolderMirror: null,
    verifiedColdPair: null,
    currentPack: null,
    currentSpr: null,
    hubFrameChain: Promise.resolve(),
    resumeToken: null,
    sessionColor: null,
    pendingBatches: new Map(),
    nextBatchId: 0,
    ingestedMutationIds: new Set(),
    hlcCounter: 0,
    closed: false,
  };
}

export function retireArtifactBeforeReplacement(runtimeKey: string): void {
  if (!artifacts.has(runtimeKey)) return;
  closeArtifactRuntime(runtimeKey);
  if (artifacts.has(runtimeKey)) throw new Error("artifact replacement: prior owner did not retire");
}

export function closeArtifact(documentId: string, spaceId?: string, clientInstanceId?: string): void {
  const runtimeKey = artifactRuntimeKey(documentId, spaceId);
  if (runtimeKey === null) return;
  const state = artifacts.get(runtimeKey);
  if (state !== undefined && clientInstanceId !== undefined && state.openClientInstanceId !== clientInstanceId) return;
  if (state !== undefined && folderWorkUnacknowledged(state)) {
    emitEvent(state, { kind: "conflict", code: "closeWithUnsavedState", message: "the document closed with edits the folder never acknowledged", unsavedMutations: state.pendingMutations.length });
  }
  closeArtifactRuntime(runtimeKey);
}

const CLOSE_FLUSH_TIMEOUT_MS = 10_000;

/** 🛑️ Closes a document after the folder acknowledged everything admitted; unsaved work is waited for (status events show the progress, `signal` cancels the wait) and, when it cannot be saved, reported as the `closeWithUnsavedState` conflict instead of being dropped silently. */
export async function closeArtifactFlushed(documentId: string, spaceId?: string, clientInstanceId?: string, signal?: AbortSignal): Promise<void> {
  const runtimeKey = artifactRuntimeKey(documentId, spaceId);
  const state = runtimeKey === null ? undefined : artifacts.get(runtimeKey);
  if (state !== undefined && (clientInstanceId === undefined || state.openClientInstanceId === clientInstanceId)) await settleFolderArchive(state, CLOSE_FLUSH_TIMEOUT_MS, signal);
  closeArtifact(documentId, spaceId, clientInstanceId);
}

function admitLocalMutations(
  state: ArtifactState,
  envelopes: readonly MutationEnvelope[],
  channelMessage: unknown,
  exactEnvelopes: readonly ExactWireMutationEnvelope[] | null = null,
  exactMessageBytes = 0,
): boolean {
  if (envelopes.length === 0) return false;
  if (exactEnvelopes !== null && exactEnvelopes.length !== envelopes.length) throw new Error("document backbone: exact batch cardinality mismatch");
  if (state.executionTargetLease !== null && state.executionTargetLease.live && !state.executionTargetLease.fields().grant.write) {
    rejectReadOnlyExecutionTarget(state, envelopes);
    return false;
  }
  if (exactEnvelopes !== null && (!Number.isSafeInteger(exactMessageBytes) || exactMessageBytes < 1 || exactMessageBytes > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes)) throw new Error("document backbone: invalid retained byte charge");
  if (exactEnvelopes !== null && (state.pendingDocumentBackboneMessages >= DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumMessages || exactMessageBytes > DOCUMENT_BACKBONE_RETENTION_LIMITS.maximumBytes - state.pendingDocumentBackboneBytes)) {
    rejectDocumentBackboneCapacity(state, envelopes, exactMessageBytes);
    return false;
  }
  if (state.pendingMutations.length + envelopes.length > PENDING_MUTATIONS_QUEUE_LIMIT) {
    rejectMutationQueueOverflow(state, envelopes);
    return false;
  }
  if (exactEnvelopes !== null) {
    envelopes.forEach((envelope, index) => state.exactLocalEnvelopes.set(envelope, { envelope: exactEnvelopes[index]!, bytes: index === 0 ? exactMessageBytes : 0, messages: index === 0 ? 1 : 0 }));
    state.pendingDocumentBackboneBytes += exactMessageBytes;
    state.pendingDocumentBackboneMessages += 1;
  }
  noteAuthoredEnvelopeIds(state.ingestedMutationIds, envelopes.map((envelope, index) => exactEnvelopes?.[index]?.mutation_id ?? envelope.id));
  state.pendingMutations.push(...envelopes);
  setStatus(state, { pendingMutations: state.pendingMutations.length });
  if (exactEnvelopes === null || !hubBinding(state.config)) state.channel.postMessage(channelMessage);
  relayMutationsToHub(state, envelopes);
  if (archiveBinding(state.config)) setStatus(state, {});
  return true;
}

import { localAtomicDocumentFrames } from "../🧩️atomic-document-relay/🟦️.ts";
import { archiveBinding, setStatus } from "../🚦️document-status/🟦️.ts";
import { setPayloadTransferPaused } from "../🫥️payload-transfer/🚚️document/🟦️.ts";

/** 🧷️ The folder lane's half of {@link relayAtomicHubPart}: the last part seals the group, stores it durably and relays it. */
async function admitLocalAtomicPart(state: ArtifactState, part: Parameters<typeof localAtomicDocumentFrames>[1]): Promise<readonly MutationEnvelope[]> {
  const sealed = await localAtomicDocumentFrames(state, part, "outgoing");
  if (!sealed) return [];
  const edit = admitAtomicEdit(state, sealed.editId, sealed.envelopes, sealed.parts, sealed.bytes, sealed.messages);
  const ids = sealed.envelopes.map(envelope => envelope.mutation_id);
  if (ids.length > 0 && ids.length <= 32_768 && ids.every(id => id.length > 0 && id.length <= 512) && new Set(ids).size === ids.length) {
    const digest = Array.from(sealed.parts[0]!.subarray(4, 36), byte => byte.toString(16).padStart(2, "0")).join("");
    emitEvent(state, { kind: "documentEditGroup", digest, ids });
  }
  setStatus(state, { pendingMutations: state.pendingMutations.length });
  for (const physical of sealed.frames) state.channel.postMessage({ kind: "documentBackbone", message: physical });
  return edit.rows;
}

/** 📥️ Validates and ingests a message when it reaches the document write owner. */
async function receiveLocalDocumentBackbone(state: ArtifactState, bytes: Uint8Array): Promise<LocalMutationResult> {
  if (hubBinding(state.config) !== null && !documentBackboneAdmissionReady(state)) {
    rejectDocumentBackboneBootstrapAdmission(state, bytes.byteLength);
    return null;
  }
  let parsed: ReturnType<typeof parseDocumentBackboneTransportMessage>;
  try {
    parsed = parseDocumentBackboneTransportMessage(bytes);
  } catch (error) {
    const tooLarge = bytes.byteLength > BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES || (error instanceof DocumentBackboneBatchError && error.outcome === "limit");
    rejectLocally(state, localCommandRejectionV1(tooLarge ? "local.backbone-capacity" : "local.backbone-malformed", error instanceof Error ? error.message : String(error), { bytes: bytes.byteLength }));
    return null;
  }
  if (parsed.kind === "atomic-part") {
    const hub = hubBinding(state.config) !== null;
    if (!hub && state.executionTargetLease?.live && !state.executionTargetLease.fields().grant.write) {
      rejectLocally(state, localCommandRejectionV1("local.backbone-scope-mismatch", "document backbone write authority is unavailable"));
      return null;
    }
    return hub ? relayAtomicHubPart(state, parsed) : admitLocalAtomicPart(state, parsed);
  }
  if (parsed.envelopes.some((envelope) => envelope.document_id !== state.config.documentId)) {
    rejectLocally(state, localCommandRejectionV1("local.backbone-scope-mismatch", "document backbone scope mismatch", { envelopes: parsed.envelopes.length }));
    return null;
  }
  const rows = parsed.envelopes.map(opaqueEnvelopeFromWire);
  return admitLocalMutations(state, rows, { kind: "documentBackbone", message: parsed.message }, parsed.envelopes, parsed.message.byteLength) ? rows : null;
}

function trackLocalMutation(state: ArtifactState, pending: Promise<LocalMutationResult>): Promise<LocalMutationResult> {
  const reported = pending.catch(error => {
    if (error instanceof LocalMutationIngressCapacityV1) rejectLocally(state, localCommandRejectionV1("local.queue-full", error.message));
    throw error;
  });
  if (archiveBinding(state.config)) trackSealingEdit(state, reported.then(rows => rows ?? []));
  return reported;
}

/** 📮️ Reports this message's local admission after earlier writes take their turn. */
export async function admitLocalDocumentBackboneV1(state: ArtifactState, bytes: Uint8Array, owner?: {
  readonly assertCurrent: () => void;
  readonly refuse: (error: unknown) => void;
}): Promise<boolean> {
  const pending = enqueueLocalMutation(state, bytes.byteLength, 0, async () => {
    owner?.assertCurrent();
    const result = await receiveLocalDocumentBackbone(state, bytes);
    if (result === null && owner) throw new Error("actor-document-port.admission-refused");
    return result;
  }, owner?.refuse);
  return await trackLocalMutation(state, pending) !== null;
}

export async function handleLocalMsg(state: ArtifactState, message: ArtifactActorMsg): Promise<void> {
  switch (message.kind) {
    case "documentBackbone":
      await admitLocalDocumentBackboneV1(state, message.message);
      break;
    case "localMutations": {
      const { envelopes } = message;
      await trackLocalMutation(state, enqueueLocalMutation(state, 0, envelopes.length, () => {
        if (hubBinding(state.config) && !documentBackboneAdmissionReady(state)) {
          rejectDocumentBackboneBootstrapAdmission(state, 0);
          return null;
        }
        if (!admitLocalMutations(state, envelopes, envelopes)) return null;
        foldConfigFacet(state, envelopes);
        return envelopes;
      }));
      break;
    }
    case "localDocumentArchive": {
            if (CONFIG_FACETS.has(state.config.schema)) {
        rejectLocally(state, localCommandRejectionV1("local.backbone-malformed", "a config facet changes by mutation, never by archive put", { bytes: message.archive.length }));
        break;
      }
const folder = archiveBinding(state.config);
      if (folder) {
        noteArchiveImages(state, message.references ?? []);
        await persistFolderArchive(state, folder, message.archive, takeFolderCoverage(state));
      }
      break;
    }
    case "blobUploadPaused":
      setBlobUploadPaused(state, message.paused);
      break;
    case "localDocumentArchiveCapture":
      captureFolderCoverage(state);
      break;
    case "discardUnsaved":
      discardUnsavedEdits(state);
      break;
    case "presenceHeartbeat":
      sendWireFrame(state, { Presence: { peer: encodePresencePeer(stampSession(message.peer, state)) } }, "preview");
      break;
    case "publishPreview":
      sendWireFrame(state, { PreviewPublish: { key: message.key, seq: message.seq, payload: message.payload } }, "preview");
      break;
    case "payloadTransferPaused":
      setPayloadTransferPaused(state, message.paused);
      break;
    case "externalChanged": {
      if (archiveBinding(state.config)) await state.revalidateFolder();
      break;
    }
    case "detach":
      closeArtifactRuntime(state.runtimeKey);
      break;
  }
}
