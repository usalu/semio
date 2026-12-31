import { cancelLocalMutationIngress } from "../../♻️artifact-lifecycle/📨️mutation-ingress.ts";
import { retireLocalAtomicDocumentFrames } from "../../🧩️atomic-document-relay/🟦️.ts";
import { trackLegacySendV1, TRACKED_LEGACY_SEND_MAXIMUM_V1 } from "../../📬️tracked-legacy-send/🟦️.ts";
import { fetchWithTimeout, type FetchTimeoutResponse } from "@semio-tech/framework";
import type { PersistenceBinding } from "../../../../../🟦️";
import { decodeDocumentArchiveBytes, DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "../../../../../🟦️";
import { FOLDER_ENDPOINT_PATH, FOLDER_FETCH_TIMEOUT_MS } from "../../⚙️constants/🟦️.ts";
import { type ArtifactState, emitEvent } from "../../🧾️document-state/🟦️.ts";
import { retireFolderCanonicalBootstrapMirror } from "../../🌉️wire-bridge/🟦️.ts";
import { hubBinding } from "../../🧩️actor-wire-helpers/🟦️.ts";
import { operationId, releaseDocumentBackboneOwnership } from "../../📮️hub-outbox/🟦️.ts";
import { equalByteArrays } from "../../../🧮️bytes/🟦️.ts";
import { ownedArrayBuffer } from "../../📥️execution-target-read/🟦️.ts";
import type { MutationEnvelope } from "@semio-tech/framework-replication";
import { discardAtomicHubEdits } from "../../📦️atomic-hub-group/🟦️.ts";
import { archiveBinding, setStatus, type ArchiveBinding } from "../../🚦️document-status/🟦️.ts";
import { BrowserStoreErrorV1 } from "../../../🌐️browser-store/🟦️.ts";
import { ARCHIVE_REFUSAL_HEADER_V1, browserArchiveLaneV1 } from "../../../🌐️browser-store/🛤️archive-lane/🟦️.ts";
import { keepBrowserImagesV1 } from "../../../🌐️browser-store/🫧️images/🟦️.ts";
import { atomicHubRows } from "../../📦️atomic-hub-group/🚿️queue/🟦️.ts";
import { folderImagePorts, noteFolderImages, writeFolderImages, folderImageBlobs, folderImageLines } from "../🫧️images/🟦️.ts";
import { isBrowserFolderPathV1 } from "../🌐️browser/🟦️.ts";
import { sharedBrowserFolderV1 } from "../🌐️browser/🗄️indexed-db/🟦️.ts";

/** 🌉️ `fetchWithTimeout` only declares the structural subset every OTHER call site in this file
 * needs (`ok`/`status`/`headers.get`/`json`/`text`) so its own module never requires the ambient
 * `Response` type — the folder/blob reads here are the only callers that also need raw bytes, so
 * that one extra method is added locally instead of widening the shared interface for everyone. */
export type BinaryFetchTimeoutResponse = FetchTimeoutResponse & { arrayBuffer(): Promise<ArrayBuffer> };

/** ✍️ Folder envelope writes: the envelope URL, the retirement of the held canonical bootstrap mirror and the archive write that every folder lane (watch, config facet, lifecycle) shares. */
export function folderEnvelopeUrl(binding: Extract<PersistenceBinding, { kind: "folder", dataClass: "persistedLocalOnly" }>, documentId: string): string {
  return `${FOLDER_ENDPOINT_PATH}?uri=${encodeURIComponent(`folder://${binding.path}`)}&documentId=${encodeURIComponent(documentId)}`;
}

type FolderBinding = Extract<PersistenceBinding, { kind: "folder", dataClass: "persistedLocalOnly" }>;

/** 🔀️ One folder request, answered by the server's folder route or, under the browser data folder, by browser storage; `opening` marks the first read of a document, which a route keeping recovery copies counts as a load attempt. */
export async function folderRequest(state: ArtifactState, binding: FolderBinding, init?: Readonly<{ method: "PUT"; headers: Record<string, string>; body: ArrayBuffer }>, opening = false): Promise<BinaryFetchTimeoutResponse> {
  const url = `${folderEnvelopeUrl(binding, state.config.documentId)}${opening ? "&attempt=1" : ""}`;
  if (isBrowserFolderPathV1(binding.path)) return (await sharedBrowserFolderV1().request(url, init, state.openClientInstanceId)) as unknown as BinaryFetchTimeoutResponse;
  return (await fetchWithTimeout(url, init, { timeoutMs: FOLDER_FETCH_TIMEOUT_MS, signal: state.docAbort.signal })) as BinaryFetchTimeoutResponse;
}

/** 🚨️ The save failure a refused write's status stands for. */
export function folderWriteFailureCodeV1(error: unknown): "open-elsewhere" | "quota-exceeded" | "folder-write-failed" {
  const message = error instanceof Error ? error.message : "";
  return message.endsWith("(423)") ? "open-elsewhere" : message.endsWith("(507)") ? "quota-exceeded" : "folder-write-failed";
}

/** 🛤️ Reads an archive through the dev server's folder route or the browser store. */
export async function archiveRequest(state: ArtifactState, binding: ArchiveBinding, opening = false): Promise<BinaryFetchTimeoutResponse> {
  if (binding.kind === "browser") return browserArchiveLaneV1().request(binding.key ?? state.config.documentId);
  return folderRequest(state, binding, undefined, opening);
}

/** 🩺️ A refused request as an error that carries the store's own reason, when it gave one. */
export function archiveFailure(message: string, response: BinaryFetchTimeoutResponse): Error {
  const reason = response.headers.get(ARCHIVE_REFUSAL_HEADER_V1);
  return Object.assign(new Error(`${message} (${response.status})`), reason === null ? {} : { saveFailureCode: "browser-" + reason });
}

export async function retireCurrentFolderCanonicalBootstrapMirror(state: ArtifactState): Promise<void> {
  const owner = state.canonicalFolderMirror;
  if (!owner) return;
  if (!(await retireFolderCanonicalBootstrapMirror(owner))) throw new Error("folder canonical bootstrap retirement failed");
  if (state.canonicalFolderMirror === owner) state.canonicalFolderMirror = null;
}

export async function writeFolder(state: ArtifactState, binding: ArchiveBinding, archive: Uint8Array): Promise<void> {
  await retireCurrentFolderCanonicalBootstrapMirror(state);
  const bytes = archive;
  if (bytes.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("document archive exceeds its fixed byte authority");
  decodeDocumentArchiveBytes(bytes);
  if (binding.kind === "folder" && state.folderArchive !== null && equalByteArrays(state.folderArchive, bytes)) {
    emitEvent(state, { kind: "documentArchiveHeld", archive: bytes });
    return;
  }
  const acknowledge = async (response: BinaryFetchTimeoutResponse): Promise<void> => {
    if (!response.ok) throw archiveFailure("folder backbone write failed", response);
    await response.text();
  };
  if (binding.kind === "browser") {
    const { epoch } = binding;
    if (epoch === undefined) throw new BrowserStoreErrorV1("follower");
    const id = binding.key ?? state.config.documentId;
    const lane = browserArchiveLaneV1();
    const lines = folderImageLines(state);
    const signal = state.docAbort.signal;
    await lane.withWriterCustody(id, epoch, async ({ custody }) => {
      signal.throwIfAborted();
      const references = await keepBrowserImagesV1(folderImageBlobs, id, lines, signal, hashes => lane.announce(id, hashes), undefined, hash => console.warn(`[store] a listed file is not on this device: ${hash}`), custody);
      signal.throwIfAborted();
      await acknowledge(await lane.request(id, { method: "PUT", body: bytes, schema: state.config.schema, references, epoch, custody }));
    });
  } else {
    await acknowledge(await folderRequest(state, binding, { method: "PUT", headers: { "content-type": "application/octet-stream" }, body: ownedArrayBuffer(bytes) }));
  }
  setHeldFolderArchiveV1(state, bytes);
  state.folderBootstrapped = true;
  emitEvent(state, { kind: "documentArchiveHeld", archive: bytes });
}

type ArchiveWrite = Readonly<{ archive: Uint8Array; covered: readonly MutationEnvelope[] }>;
type ArchiveWriteQueue = { running: Promise<void> | null; next: ArchiveWrite | null; followed: ArchiveWrite | null; failures: number; retry: ReturnType<typeof setTimeout> | null };
const archiveWriteQueues = new WeakMap<ArtifactState, ArchiveWriteQueue>();
/** 🗄️ Edits the folder already holds that still await the hub: they stay pending and in the durable outbox until the hub acknowledges them. */
const folderHeld = new WeakSet<MutationEnvelope>();
const capturedCoverage = new WeakMap<ArtifactState, readonly MutationEnvelope[]>();
const capturedArchiveBase = new WeakMap<readonly MutationEnvelope[], object>();
const archiveBases = new WeakMap<ArtifactState, object>();
const ARCHIVE_RETRY_BASE_MS = 200;
const ARCHIVE_RETRY_MAXIMUM_MS = 5_000;
const STORED_EDIT_IDS_MAXIMUM = 4_096;

function archiveBase(state: ArtifactState): object {
  const prior = archiveBases.get(state);
  if (prior !== undefined) return prior;
  const base = {};
  archiveBases.set(state, base);
  return base;
}

/** 📍️ Changes the archive base without retaining earlier archive bytes in pending writes. */
export function setHeldFolderArchiveV1(state: ArtifactState, archive: Uint8Array | null): void {
  if (state.folderArchive === archive) return;
  state.folderArchive = archive;
  archiveBases.set(state, {});
}

/** 💾️ The one acknowledged archive write of a folder document. Writes of one document run one at a time in submission order and a newer archive supersedes a queued older one, so a slower older PUT can never land after a newer one. Only the mutations the archive covered leave `pendingMutations`, and `persisted` turns true only when none remain; an edit admitted while the write was in flight stays unsaved. A refused write keeps the edit pending, reports `persisted: false` and retries the newest archive with backoff until the folder acknowledges it. */
export function persistFolderArchive(state: ArtifactState, binding: ArchiveBinding, archive: Uint8Array, covered: readonly MutationEnvelope[] = [...state.pendingMutations]): Promise<void> {
  if (!capturedArchiveBase.has(covered)) capturedArchiveBase.set(covered, archiveBase(state));
  return trackLegacySendV1(state, state.openClientInstanceId, () => persistFolderArchiveOwnedV1(state, binding, archive, covered), TRACKED_LEGACY_SEND_MAXIMUM_V1, () => {
    const queue = archiveWriteQueues.get(state);
    return !state.closed && !state.docAbort.signal.aborted && state.folderArchive !== null && state.status.writeFailure === undefined
      && !folderWorkUnacknowledged(state) && (queue === undefined || queue.followed === null);
  });
}

function persistFolderArchiveOwnedV1(state: ArtifactState, binding: ArchiveBinding, archive: Uint8Array, covered: readonly MutationEnvelope[]): Promise<void> {
  if (state.closed || state.docAbort.signal.aborted) return Promise.resolve();
  if (binding.kind === "browser" && binding.epoch === undefined) {
    if (state.status.writeFailure?.code !== "browser-follower") setStatus(state, { writeFailure: { code: "browser-follower" } });
    return Promise.resolve();
  }
  const following = state.follows();
  if ((following || state.followedPeer) && capturedArchiveBase.get(covered) !== archiveBase(state)) return Promise.resolve();
  const queue = archiveWriteQueues.get(state) ?? { running: null, next: null, followed: null, failures: 0, retry: null };
  archiveWriteQueues.set(state, queue);
  if (queue.retry !== null) clearTimeout(queue.retry);
  queue.retry = null;
  noteFolderImages(state, covered.map((envelope) => state.exactLocalEnvelopes.get(envelope)?.envelope.references));
  if (following) {
    leaveToWriter(state, queue, { archive, covered });
    return Promise.resolve();
  }
  queue.followed = null;
  queue.next = { archive, covered };
  queue.running ??= drainArchiveWrites(state, binding, queue).finally(() => {
    queue.running = null;
    if (queue.next !== null && queue.retry === null && !state.closed && (state.status.writeFailure === undefined || state.status.writeFailure.code === "edit-not-stored" || state.status.writeFailure.code === "draft-recovery-deferred" || state.status.writeFailure.code === "hub-rejected")) {
      const next = queue.next;
      return persistFolderArchive(state, binding, next.archive, next.covered);
    }
  });
  return queue.running;
}

async function drainArchiveWrites(state: ArtifactState, binding: ArchiveBinding, queue: ArchiveWriteQueue): Promise<void> {
  while (queue.next !== null && !state.closed) {
    const write = queue.next;
    queue.next = null;
    try {
      if (binding.kind === "folder" && await folderDivergedFromHeld(state, binding)) {
        queue.next ??= write;
        setStatus(state, { writeFailure: { code: "external-divergence" } });
        return;
      }
      if (binding.kind === "folder") await writeFolderImages(state, state.docAbort.signal, folderImagePorts(binding.path, state.config.documentId));
      await writeFolder(state, binding, write.archive);
    } catch (error) {
      if (state.closed || state.docAbort.signal.aborted) return;
      if (state.follows()) return leaveToWriter(state, queue, queue.next ?? write);
      const archiveFailureCode = (error as { saveFailureCode?: string }).saveFailureCode ?? (binding.kind === "browser" && error instanceof BrowserStoreErrorV1 ? "browser-" + error.reason : undefined);
      if (archiveFailureCode === "browser-conflict") {
        queue.next ??= write;
        setStatus(state, { writeFailure: { code: "external-divergence" } });
        return;
      }
      console.error("[backbone-worker] folder write failed", state.config.documentId, error);
      queue.failures += 1;
      queue.next ??= write;
      setStatus(state, { writeFailure: { code: archiveFailureCode ?? (binding.kind === "folder" ? folderWriteFailureCodeV1(error) : (error as { code?: string }).code === "storage.full" ? "browser-quota" : "browser-failed") } });
      queue.retry = setTimeout(() => {
        queue.retry = null;
        const retained = queue.next;
        queue.next = null;
        if (retained !== null && !state.closed) void persistFolderArchive(state, binding, retained.archive, retained.covered);
      }, Math.min(ARCHIVE_RETRY_BASE_MS * 2 ** (queue.failures - 1), ARCHIVE_RETRY_MAXIMUM_MS));
      return;
    }
    if (state.closed) return;
    queue.failures = 0;
    state.followedPeer = false;
    await lateCoverage.get(write.covered);
    if (state.closed) return;
    acknowledgeStoredFolderMutationsV1(state, write.covered);
  }
}

/** 🧾️ Names the edits a durable archive now holds, so the program's host stops keeping them for a successor. */
function emitStoredEdits(state: ArtifactState, stored: readonly MutationEnvelope[]): void {
  const ids = [...new Set(stored.map((envelope) => operationId(state, envelope)))];
  for (let start = 0; start < ids.length; start += STORED_EDIT_IDS_MAXIMUM) emitEvent(state, { kind: "documentEditsStored", ids: ids.slice(start, start + STORED_EDIT_IDS_MAXIMUM) });
}

/** 📥️ Releases only mutations covered by a durable archive and keeps a separate Hub acknowledgement when one is owed. */
export function acknowledgeStoredFolderMutationsV1(state: ArtifactState, covered: readonly MutationEnvelope[]): void {
  const written = new Set(covered);
  const awaitingHub = new Set(hubBinding(state.config) === null ? [] : [...state.outbox, ...[...state.pendingBatches.values()].flat(), ...atomicHubRows(state)]);
  for (const envelope of written) if (awaitingHub.has(envelope)) folderHeld.add(envelope);
  emitStoredEdits(state, state.pendingMutations.filter((envelope) => written.has(envelope)));
  const released = state.pendingMutations.filter((envelope) => written.has(envelope) && !awaitingHub.has(envelope));
  const settled = new Set(released);
  state.pendingMutations = state.pendingMutations.filter((envelope) => !settled.has(envelope));
  releaseDocumentBackboneOwnership(state, released);
  if (hubBinding(state.config) === null) {
    const ids = [...new Set(released.map(envelope => envelope.id))].filter(id => id.length > 0 && id.length <= 512);
    for (let at = 0; at < ids.length; at += 4096) emitEvent(state, { kind: "documentEditsStored", ids: ids.slice(at, at + 4096) });
  }
  setStatus(state, { pendingMutations: state.pendingMutations.length, writeFailure: state.followedPeer && state.status.writeFailure?.code !== "browser-follower" ? state.status.writeFailure : undefined });
}

/** 👥️ Another tab writes this document: nothing failed. Its archive takes these edits in; the newest archive of this tab waits
 * for the case that the writer leaves before it stored them. */
function leaveToWriter(state: ArtifactState, queue: ArchiveWriteQueue, write: ArchiveWrite): void {
  if (queue.retry !== null) clearTimeout(queue.retry);
  queue.retry = null;
  queue.next = null;
  queue.followed = write;
  state.followedPeer = true;
  if (state.status.writeFailure !== undefined && state.status.writeFailure.code !== "edit-not-stored" && state.status.writeFailure.code !== "draft-recovery-deferred") setStatus(state, { writeFailure: undefined });
}

/** ✍️ This tab took the writing over while the stored archive is still the one it read: what waited for the writer is stored now. */
export function resumeFollowedArchive(state: ArtifactState, binding: ArchiveBinding): void {
  const queue = archiveWriteQueues.get(state);
  const waiting = queue?.followed;
  if (!waiting || state.follows()) return;
  queue.followed = null;
  if (state.pendingMutations.length === 0 || capturedArchiveBase.get(waiting.covered) !== archiveBase(state)) return;
  void persistFolderArchive(state, binding, waiting.archive, waiting.covered);
}

const sealingEdits = new WeakMap<ArtifactState, Set<Promise<readonly MutationEnvelope[]>>>();
const lateCoverage = new WeakMap<readonly MutationEnvelope[], Promise<void>>();

type FolderCapture = { permit: string; phase: "preparing" | "ready" | "writing"; covered: readonly MutationEnvelope[]; retired: Promise<void>; retire: () => void; callbacks: Set<() => void> };
const folderCaptures = new WeakMap<ArtifactState, FolderCapture>();

/** 🚦️ Reports a capture already held by another automatic request. */
export class FolderArchiveCaptureBusyV1 extends Error {
  constructor() { super("folder archive capture busy"); }
}

/** 🧹️ Runs cleanup after the active capture can no longer retain document state. */
export function afterFolderCaptureRetirementV1(state: ArtifactState, callback: () => void): void {
  const capture = folderCaptures.get(state);
  if (capture) capture.callbacks.add(callback);
  else callback();
}

/** 🔐️ Grants one exact archive capture at a time for the lifetime of the document. */
export function createFolderArchiveCustodyV1(state: ArtifactState) {
  return {
    async prepare(source: "auto" | "manual", signal?: AbortSignal): Promise<string> {
      while (folderCaptures.has(state)) {
        if (source === "auto") throw new FolderArchiveCaptureBusyV1();
        const held = folderCaptures.get(state)!;
        await new Promise<void>((resolve, reject) => {
          const abort = () => { cleanup(); reject(new Error("folder capture cancelled")); };
          const cleanup = () => { signal?.removeEventListener("abort", abort); state.docAbort.signal.removeEventListener("abort", abort); };
          if (signal?.aborted || state.docAbort.signal.aborted) return abort();
          signal?.addEventListener("abort", abort, { once: true });
          state.docAbort.signal.addEventListener("abort", abort, { once: true });
          void held.retired.then(() => { cleanup(); resolve(); });
        });
      }
      if (state.closed || state.docAbort.signal.aborted || signal?.aborted) throw new Error("folder capture unavailable");
      let finish!: () => void;
      const retired = new Promise<void>(resolve => { finish = resolve; });
      const capture: FolderCapture = { permit: crypto.randomUUID().replaceAll("-", ""), phase: "preparing", covered: [], retired, callbacks: new Set(), retire: () => {
        if (folderCaptures.get(state) !== capture) return;
        folderCaptures.delete(state);
        state.docAbort.signal.removeEventListener("abort", onClose);
        state.folderCaptureUnsettled = false;
        if (!state.closed) setStatus(state, {});
        for (const callback of capture.callbacks) {
          try { callback(); } catch (error) { console.error("[backbone-worker] folder capture retirement failed", error); }
        }
        capture.callbacks.clear();
        finish();
      } };
      const onClose = () => { if (capture.phase === "ready") capture.retire(); };
      folderCaptures.set(state, capture);
      state.folderCaptureUnsettled = true;
      setStatus(state, {});
      state.docAbort.signal.addEventListener("abort", onClose, { once: true });
      try {
        const seals = await Promise.allSettled([...(sealingEdits.get(state) ?? [])]);
        if (seals.some(result => result.status === "rejected")) throw new Error("folder capture seal failed");
        if (state.closed || state.docAbort.signal.aborted || signal?.aborted) throw new Error("folder capture unavailable");
        capture.covered = coverageNow(state);
        capture.phase = "ready";
        return capture.permit;
      } catch (error) { capture.retire(); throw error; }
    },
    async cancel(permit: string): Promise<boolean> {
      const capture = folderCaptures.get(state);
      if (!capture || capture.permit !== permit || capture.phase !== "ready") return false;
      capture.retire();
      return true;
    },
    async submit(permit: string, binding: ArchiveBinding, archive: Uint8Array): Promise<{ kind: "released" }> {
      const capture = folderCaptures.get(state);
      if (!capture || capture.permit !== permit || capture.phase !== "ready" || state.closed || state.docAbort.signal.aborted) throw new Error("folder capture unavailable");
      capture.phase = "writing";
      try {
        await persistFolderArchive(state, binding, archive, capture.covered);
        const queue = archiveWriteQueues.get(state);
        if (state.closed || state.docAbort.signal.aborted || state.status.writeFailure !== undefined || state.follows() || queue?.next || queue?.followed || state.folderArchive === null || !equalByteArrays(state.folderArchive, archive)) throw new Error("folder capture not stored");
        return { kind: "released" };
      } finally { capture.retire(); }
    },
  };
}

/** ⏳️ Notes an atomic part being sealed: an archive captured meanwhile covers the rows it seals into. */
export function trackSealingEdit(state: ArtifactState, sealed: Promise<readonly MutationEnvelope[]>): void {
  const sealing = sealingEdits.get(state) ?? new Set();
  sealingEdits.set(state, sealing.add(sealed));
  const done = () => void sealing.delete(sealed);
  void sealed.then(done, done);
}

function coverageNow(state: ArtifactState): readonly MutationEnvelope[] {
  const covered = [...state.pendingMutations];
  capturedArchiveBase.set(covered, archiveBase(state));
  const sealing = [...(sealingEdits.get(state) ?? [])];
  if (sealing.length) lateCoverage.set(covered, Promise.allSettled(sealing).then((results) => results.forEach((result) => result.status === "fulfilled" && covered.push(...result.value))));
  return covered;
}

/** 📸️ Fixes the edits the next archive of this document covers, before the program encodes it: an edit admitted afterwards never counts as written. */
export function captureFolderCoverage(state: ArtifactState): void {
  capturedCoverage.set(state, coverageNow(state));
}

export function takeFolderCoverage(state: ArtifactState): readonly MutationEnvelope[] {
  const covered = capturedCoverage.get(state) ?? coverageNow(state);
  capturedCoverage.delete(state);
  return covered;
}

/** 🚮️ A person gave the unsaved edits up: they leave the queued archive write, the outbox and the durable outbox. */
export function discardUnsavedEdits(state: ArtifactState): void {
  cancelLocalMutationIngress(state);
  retireLocalAtomicDocumentFrames(state);
  const queue = archiveWriteQueues.get(state);
  if (queue !== undefined) {
    if (queue.retry !== null) clearTimeout(queue.retry);
    queue.retry = null;
    queue.next = null;
    queue.followed = null;
  }
  capturedCoverage.delete(state);
  releaseDocumentBackboneOwnership(state, [...new Set([...state.pendingMutations, ...state.outbox, ...[...state.pendingBatches.values()].flat()])]);
  discardAtomicHubEdits(state);
  state.pendingMutations = [];
  state.outbox = [];
  state.pendingBatches.clear();
  setStatus(state, { pendingMutations: 0, writeFailure: undefined });
}

/** 🔎️ Whether the folder holds an archive other than the one this document last read or wrote: its content changed under unsaved edits, so the write is refused instead of overwriting it. */
async function folderDivergedFromHeld(state: ArtifactState, binding: ArchiveBinding): Promise<boolean> {
  const held = state.folderArchive;
  const response = await archiveRequest(state, binding);
  if (response.status === 204 || response.status === 404) {
    if (state.folderArchive !== held && state.folderArchive !== null) throw new Error("folder archive changed during preflight");
    setHeldFolderArchiveV1(state, null);
    return false;
  }
  if (!response.ok) throw archiveFailure("folder backbone read failed", response);
  const bytes = new Uint8Array(await response.arrayBuffer());
  return state.folderArchive === null || !equalByteArrays(state.folderArchive, bytes);
}

/** 🔁️ Writes the archive that waited behind an `external-divergence` or `folder-unreadable` failure once the folder matches again. */
export function resumeBlockedFolderArchive(state: ArtifactState, binding: ArchiveBinding): void {
  const queue = archiveWriteQueues.get(state);
  const code = state.status.writeFailure?.code;
  if (queue === undefined || queue.running !== null || queue.next === null || (code !== "external-divergence" && code !== "folder-unreadable")) return;
  const waiting = queue.next;
  queue.next = null;
  void persistFolderArchive(state, binding, waiting.archive, waiting.covered);
}

/** 💾️ Whether a folder document still holds work the folder has not acknowledged: admitted mutations, a queued or in-flight archive or a retry waiting. */
export function folderWorkUnacknowledged(state: ArtifactState): boolean {
  if (archiveBinding(state.config) === null) return false;
  const queue = archiveWriteQueues.get(state);
  return state.pendingMutations.some((envelope) => !folderHeld.has(envelope)) || (queue !== undefined && (queue.running !== null || queue.next !== null || queue.retry !== null));
}

/** 🛑️ Waits until the folder acknowledged everything admitted so far; `false` when the deadline passed, the caller cancelled or the work cannot be saved (nothing was ever offered to the folder). Status events report the progress; nothing is discarded here. */
export async function settleFolderArchive(state: ArtifactState, timeoutMs: number, signal?: AbortSignal): Promise<boolean> {
  const deadline = Date.now() + timeoutMs;
  while (folderWorkUnacknowledged(state)) {
    const queue = archiveWriteQueues.get(state);
    const idle = queue === undefined || (queue.running === null && queue.next === null && queue.retry === null);
    if (signal?.aborted === true || Date.now() >= deadline || (idle && !(state.follows() && state.pendingMutations.length > 0))) return false;
    await new Promise((resolve) => setTimeout(resolve, 25));
  }
  return true;
}
