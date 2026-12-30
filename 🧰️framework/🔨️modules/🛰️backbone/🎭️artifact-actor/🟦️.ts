/** 🎭️ Artifact actor wire: the actor configuration, messages and events with their wire forms and parsers. */

import { type RetainedCloneGrant } from "@semio-tech/value-ts/retained-clone/wire";
import type { ArtifactFrontier } from "../../📄️document/🪪️scope/🟦️.ts";
import type { ArtifactPresencePeer, MutationEnvelope } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import { decodeCausalEnvelopeBatch, encodeCausalEnvelopeBatch } from "../../📡️replication/📦️packages/🟦️typescript/🟦️.ts";
import type { DocumentScope } from "../../📇️directory/🟦️.ts";
import { replicationPackCodec } from "../../🎁️packs/🟦️.ts";
import { BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES, type CommandAckOutcome, commandAckOutcomeOfValueV1, commandBatchIdOfValueV1, decodeDocumentArchiveBytes, DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "../../🪢️wire-contracts/🟦️.ts";
import { parseStoredReferenceLine } from "../../📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import { parseDocumentBackboneTransportMessage, parseInboundDocumentBackboneMessage } from "../🔀️message/🟦️.ts";
import type { PersistenceBinding } from "../🔑️persistence-binding/🟦️.ts";

//#region 🔖️BackboneWorkerProtocol
/** 🧾️ Everything the worker needs to open one artifact's actor — mirrors `ArtifactActorConfig`. */
export type ArtifactActorConfig = {
  readonly documentId: string;
  readonly schema: string;
  readonly bindings: readonly PersistenceBinding[];
  readonly watchExternal?: boolean;
  readonly actor: string;
  readonly actorIdentityGrant: RetainedCloneGrant;
  /** 🧬️ W5.7: this document kind's `store::DocumentCodec.pack_schema_hash`, for hub schema-hash
   * validation (`ClientFrame::SocketHelloV1.pack_schema_hash`) — the shell fills this from the wasm
   * renderer's `document_pack_schema_hash(schema)` export before calling `openArtifact`. Omitted
   * (or all-zero) means "schema-agnostic client", which the hub never validates. */
  readonly packSchemaHash?: readonly number[];
};

/** 📨️ Caller→actor control messages — mirrors Rust `ArtifactActorMsg`. */
export type ArtifactActorMsg =
  | { readonly kind: "localMutations"; readonly envelopes: readonly MutationEnvelope[] }
  | { readonly kind: "documentBackbone"; readonly message: Uint8Array }
  | { readonly kind: "localDocumentArchive"; readonly archive: Uint8Array; readonly references?: readonly string[] }
  | { readonly kind: "blobUploadPaused"; readonly paused: boolean }
  | { readonly kind: "localDocumentArchiveCapture" }
  | { readonly kind: "discardUnsaved" }
  | { readonly kind: "presenceHeartbeat"; readonly peer: ArtifactPresencePeer }
  | { readonly kind: "publishPreview"; readonly key: string; readonly seq: number; readonly payload: readonly number[] }
  | { readonly kind: "externalChanged" }
  | { readonly kind: "payloadTransferPaused"; readonly paused: boolean }
  | { readonly kind: "detach" };

/** 📶️ Connection state of a document's remote (hub) transport — mirrors Rust `RemoteState`. */
export type RemoteState = { readonly kind: "detached" } | { readonly kind: "connecting" } | { readonly kind: "live"; readonly peerCount: number } | { readonly kind: "backoff"; readonly retryInMs: number };

/** 🚚️ A large change on its way to or from the space, in bytes; `paused` keeps it on this device until resumed. */
export type PayloadTransferStatus = {
  readonly direction: "upload" | "fetch";
  readonly completedBytes: number;
  readonly totalBytes: number;
  readonly waiting: boolean;
  readonly paused: boolean;
};

/** 🚦️ Sync health snapshot for status badges — mirrors Rust `ArtifactSyncStatus`. */
export type ArtifactSyncStatus = {
  readonly persisted: boolean;
  readonly pendingMutations: number;
  /** 🏠️ Edits too large to be shared: saved on this device only, missing for everyone else; absent while there are none. */
  readonly localOnly?: number;
  readonly remote: RemoteState;
  readonly payloadTransfer?: PayloadTransferStatus;
  /** 🚫️ The typed reason the newest write was not acknowledged; absent while nothing failed. `code` is a stable machine key the shell words in en and de. */
  readonly writeFailure?: { readonly code: string; readonly message?: string };
  /** 🫧️ The upload that waiting edits need before the hub can take them; absent while none waits. */
  readonly blobUpload?: { readonly completed: number; readonly total: number; readonly sentBytes: number; readonly paused: boolean; readonly fault?: string };
};

/** ⚠️ A structural sync conflict — `ArtifactEvent::Conflict` wraps a `MutationMessage` (contract
 * freeze `26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS` §C10's frozen
 * diagnostic-bag vocabulary, replacing the deleted transport-level conflict bag it used to carry),
 * loosely typed here rather than importing the full shape — the shell only needs enough to render a
 * conflict card / offer "fork alternative" vs "take theirs", and `message` alone already covers that. */
export type SyncConflict = { readonly message?: string } & Record<string, unknown>;

/** 📬️ Actor→subscriber events — mirrors Rust `ArtifactEvent`. */
export type ArtifactEvent =
  | { readonly kind: "remoteMutations"; readonly envelopes: readonly MutationEnvelope[] }
  | { readonly kind: "documentBackbone"; readonly message: Uint8Array }
  | { readonly kind: "documentArchiveReplaced"; readonly archive: Uint8Array }
  /** 🧷 The folder confirmed it holds the archive this document wrote. The open document stays; a foreign folder read still arrives as `documentArchiveReplaced`. */
  | { readonly kind: "documentArchiveHeld"; readonly archive: Uint8Array }
  /** 🫙️ The bound folder holds no archive of this document: once per open, from the bootstrap folder read alone, never
   * after an archive was read or written — mirrors Rust `ArtifactEvent::DocumentArchiveAbsent`. */
  | { readonly kind: "documentArchiveAbsent" }
  | { readonly kind: "documentEditsStored"; readonly ids: readonly string[] }
  | { readonly kind: "documentEditGroup"; readonly digest: string; readonly ids: readonly string[] }
  | ({ readonly kind: "status" } & ArtifactSyncStatus)
  | { readonly kind: "presence"; readonly peers: readonly ArtifactPresencePeer[] }
  /** 🎨️ The hub's one-time session color assignment (`ServerFrame::Session`) — mirrors Rust
   * `ArtifactEvent::Session`. Flows through the SAME generic `{kind:"event",documentId,event}`
   * wrapping every other `ArtifactEvent` variant gets (both the real wasm `👷️worker/🦀️.rs`
   * host, which wraps every `ArtifactEvent` uniformly with zero per-variant special-casing, and this
   * file's TS fallback via `emitEvent`), never a separate top-level `BackboneWorkerResponse` member. */
  | { readonly kind: "session"; readonly actor: string; readonly color: number }
  | { readonly kind: "preview"; readonly actor: string; readonly key: string; readonly seq: number; readonly payload: readonly number[] }
  | { readonly kind: "commandOutcome"; readonly batchId: number; readonly outcome: CommandAckOutcome }
  | ({ readonly kind: "conflict" } & SyncConflict);

//#region 🔖️EnvelopeCodec
export type BrowserActorUiMountedV1 = Readonly<{
  kind: "browser-actor-ui-mounted";
  scope: DocumentScope;
  clientInstanceId: string;
  activationGeneration: string;
  instanceId: number;
  verifiedSurfaceId: string;
  /** 🪟️ The lease's window: the one whose acknowledged revision `uiRevision` is. */
  windowKindId: string;
  catalogGenerationId: string;
  componentSha256: string;
  descriptorSha256: string;
  browserActorSha256: string;
  activeCheckpointId: string;
  descriptorDigestV1: string;
  frontier: ArtifactFrontier;
  uiRevision: number;
}>;

export function wireArtifactActorMsg(message: ArtifactActorMsg): unknown {
  if (message.kind === "documentBackbone") {
    return { kind: "documentBackbone", message: parseDocumentBackboneTransportMessage(message.message).message };
  }
  if (message.kind === "localMutations") {
    return { kind: "localMutations", envelopes: encodeCausalEnvelopeBatch(message.envelopes, replicationPackCodec) };
  }
  if (message.kind === "localDocumentArchive") {
    decodeDocumentArchiveBytes(message.archive);
    return message;
  }
  return message;
}

export function parseArtifactActorMsg(message: Record<string, unknown>): ArtifactActorMsg {
  if (message.kind === "documentBackbone") {
    if (Object.keys(message).sort().join(",") !== "kind,message" || !(message.message instanceof Uint8Array) || message.message.length > BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES) throw new Error("backbone worker request: invalid document backbone message");
    return { kind: "documentBackbone", message: parseDocumentBackboneTransportMessage(message.message).message };
  }
  if (message.kind === "localMutations" && Array.isArray(message.envelopes) && message.envelopes.every((entry) => typeof entry === "number")) {
    return { kind: "localMutations", envelopes: decodeCausalEnvelopeBatch(message.envelopes as readonly number[], replicationPackCodec) };
  }
  if (message.kind === "localDocumentArchive") {
    if (!["archive,kind", "archive,kind,references"].includes(Object.keys(message).sort().join(",")) || (message.references !== undefined && (!Array.isArray(message.references) || !message.references.every((line) => typeof line === "string" && parseStoredReferenceLine(line) !== null))) || !(message.archive instanceof Uint8Array) || message.archive.length === 0 || message.archive.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("backbone worker request: invalid document archive");
    decodeDocumentArchiveBytes(message.archive);
    return { kind: "localDocumentArchive", archive: message.archive, ...(message.references === undefined ? {} : { references: message.references as readonly string[] }) };
  }
  return message as ArtifactActorMsg;
}

/** 🚦️ The wire form of an event; an absent `writeFailure` stays absent instead of becoming a pack `null` the shell would read as a failure. */
export function wireArtifactEvent(event: ArtifactEvent): unknown {
  if (event.kind === "documentBackbone") {
    return { kind: "documentBackbone", message: parseInboundDocumentBackboneMessage(event.message) };
  }
  if (event.kind === "remoteMutations") {
    return { kind: "remoteMutations", envelopes: encodeCausalEnvelopeBatch(event.envelopes, replicationPackCodec) };
  }
  if (event.kind === "documentArchiveReplaced" || event.kind === "documentArchiveHeld") {
    decodeDocumentArchiveBytes(event.archive);
    return event;
  }
  if (event.kind === "status") {
    const { writeFailure, blobUpload, payloadTransfer, ...status } = event;
    return { ...status, ...(writeFailure === undefined ? {} : { writeFailure }), ...(blobUpload === undefined ? {} : { blobUpload }), ...(payloadTransfer === undefined ? {} : { payloadTransfer }) };
  }
  return event;
}

/** 🚦️ The event a wire payload carries; a `null` `writeFailure` (a twin that serializes absence as null) reads as absent. */
export function parseArtifactEvent(event: Record<string, unknown>): ArtifactEvent {
  if (event.kind === "documentBackbone") {
    if (Object.keys(event).sort().join(",") !== "kind,message" || !(event.message instanceof Uint8Array) || event.message.length > BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES) throw new Error("backbone worker response: invalid document backbone message");
    return { kind: "documentBackbone", message: parseInboundDocumentBackboneMessage(event.message) };
  }
  if (event.kind === "remoteMutations" && Array.isArray(event.envelopes) && event.envelopes.every((entry) => typeof entry === "number")) {
    return { kind: "remoteMutations", envelopes: decodeCausalEnvelopeBatch(event.envelopes as readonly number[], replicationPackCodec) };
  }
  if (event.kind === "documentArchiveReplaced" || event.kind === "documentArchiveHeld") {
    if (Object.keys(event).sort().join(",") !== "archive,kind" || !(event.archive instanceof Uint8Array) || event.archive.length === 0 || event.archive.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("backbone worker response: invalid document archive");
    decodeDocumentArchiveBytes(event.archive);
    return event.kind === "documentArchiveHeld" ? { kind: "documentArchiveHeld", archive: event.archive } : { kind: "documentArchiveReplaced", archive: event.archive };
  }
  if (event.kind === "documentEditGroup") {
    if (Object.keys(event).sort().join(",") !== "digest,ids,kind" || typeof event.digest !== "string" || !/^[a-f0-9]{64}$/u.test(event.digest) || !Array.isArray(event.ids) || event.ids.length < 1 || event.ids.length > 32768 || event.ids.some(id => typeof id !== "string" || id.length < 1 || id.length > 512) || new Set(event.ids).size !== event.ids.length) throw new Error("backbone worker response: invalid atomic edit group");
    return { kind: "documentEditGroup", digest: event.digest, ids: event.ids as string[] };
  }
  if (event.kind === "documentEditsStored") {
    if (Object.keys(event).sort().join(",") !== "ids,kind" || !Array.isArray(event.ids) || event.ids.length < 1 || event.ids.length > 4096 || event.ids.some(id => typeof id !== "string" || id.length < 1 || id.length > 512) || new Set(event.ids).size !== event.ids.length) throw new Error("backbone worker response: invalid durable edit receipt");
    return { kind: "documentEditsStored", ids: event.ids as string[] };
  }
  if (event.kind === "documentArchiveAbsent") {
    if (Object.keys(event).join(",") !== "kind") throw new Error("backbone worker response: invalid document archive absence");
    return { kind: "documentArchiveAbsent" };
  }
  if (event.kind === "status" && (event.writeFailure === null || event.blobUpload === null || event.payloadTransfer === null)) {
    const { writeFailure, blobUpload, payloadTransfer, ...status } = event;
    return { ...status, ...(writeFailure == null ? {} : { writeFailure }), ...(blobUpload == null ? {} : { blobUpload }), ...(payloadTransfer == null ? {} : { payloadTransfer }) } as ArtifactEvent;
  }
  if (event.kind === "commandOutcome") {
    const batchId = commandBatchIdOfValueV1(event.batchId);
    const outcome = commandAckOutcomeOfValueV1(event.outcome);
    if (Object.keys(event).sort().join(",") !== "batchId,kind,outcome" || batchId === null || outcome === null) throw new Error("backbone worker response: invalid command outcome");
    return { kind: "commandOutcome", batchId, outcome };
  }
  return event as ArtifactEvent;
}
//#endregion 🔖️EnvelopeCodec
//#endregion 🔖️BackboneWorkerProtocol
