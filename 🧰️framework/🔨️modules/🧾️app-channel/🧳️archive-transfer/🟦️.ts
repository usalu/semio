/** 🧳️ App channel archive transfer: reading the document archive and driving a whole-document load or merge to its acknowledged end. */

import { decodePackValue } from "../../🎁️packs/🟦️.ts";
import { DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS, type AppFrameValue, type DocumentArchiveLoadStatus, type DocumentArchivePack } from "../../🪢️wire-contracts/🟦️.ts";
import { requireShardCommandIngressPageCountV1 } from "../../🎭️actor/📮️shard-client/📜️wire/🟦️.ts";
import { DOCUMENT_ARCHIVE_UNMERGEABLE_CODES, DocumentArchiveFaultError, type DocumentArchiveLoadAnswer, DocumentArchiveLoadHost, documentArchiveLoadReplyV1, type DocumentArchiveMergeV1, nextArchivePollTurnV1, archiveStallWatchV1, ARCHIVE_STALL_PATIENCE_MS_V1, DocumentArchiveStalledError } from "../🗃️archive-load-host/🟦️.ts";
import type { DocumentPackCache } from "../📦️document-pack-cache/🟦️.ts";
import { channelLabel, throwOnFault } from "../🧯️reply-faults/🟦️.ts";
import { decodeFaultFromWire, faultDisplayMessage } from "../📋️report-decoders/🟦️.ts";
import type { ReplyLedger } from "../📮️reply-ledger/🟦️.ts";

//#region 🔖️AppChannelClient
/** ⏹️ `reply`, or the signal's reason as soon as it aborts — the caller stops waiting while the reply settles unheard. */
function abandonedOnAbort<T>(reply: Promise<T>, signal: AbortSignal | undefined): Promise<T> {
  if (signal === undefined) return reply;
  return new Promise<T>((resolve, reject) => {
    const abandon = (): void => reject(signal.reason);
    if (signal.aborted) abandon();
    else signal.addEventListener("abort", abandon, { once: true });
    reply.then(resolve, reject).finally(() => signal.removeEventListener("abort", abandon));
  });
}

/** 🧾️ The admitted operation may still own guest resources after its reply failed. */
export class DocumentArchiveCustodyUncertainError extends Error {
  readonly custodyUnresolved = true;
  readonly operation: bigint;
  constructor(operation: bigint, cause: unknown) {
    super(`archive operation ${operation} has unresolved custody`, { cause });
    this.operation = operation;
    this.name = "DocumentArchiveCustodyUncertainError";
  }
}

function snapshotArchive(archive: DocumentArchivePack, kind: number): DocumentArchivePack {
  if (archive.members.length > DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS) throw new Error("document archive exceeds its fixed 1024-member authority");
  requireShardCommandIngressPageCountV1(kind, 5 + archive.parent_pack.length + archive.parent_spr.length);
  return { parent_pack: Uint8Array.from(archive.parent_pack), parent_spr: Uint8Array.from(archive.parent_spr), members: archive.members.map(entry => ({ ordinal: entry.ordinal, reference: { ...entry.reference }, owner: { ...entry.owner, parent: { ...entry.owner.parent } }, envelope_pack: Uint8Array.from(entry.envelope_pack) })) };
}

/** 🚚️ Moves whole documents in and out of one app instance, keeping the document pack cache in step with what it loaded or read. */
export class ArchiveTransfer {
  private readonly ledger: ReplyLedger;
  private readonly cache: DocumentPackCache;
  private readonly appId: string;

  constructor(ledger: ReplyLedger, cache: DocumentPackCache, appId: string) {
    this.ledger = ledger;
    this.cache = cache;
    this.appId = appId;
  }

  /** 🗃️ Restores one root envelope and its complete recursive owned-member closure atomically, stepped through
   * {@link DocumentArchiveLoadHost}: `progress` hears every polled status, `signal` cancels. A cancel before admission sends
   * nothing; after it the guest restores the previous document, and the load rejects with the signal's reason — or an
   * `AbortError` when the guest cancelled on its own (a person's Cancel in the history body). A cancel that lost the race
   * resolves, because the document did load. A refusal or a guest fault rejects with the guest's own fault text. Driven by
   * {@link drive}, like a merge. */
  async load(
    archive: DocumentArchivePack,
    signal?: AbortSignal,
    progress?: (status: DocumentArchiveLoadStatus) => void,
  ): Promise<void> {
    if (signal?.aborted) { await this.drive("loadDocumentArchive", new DocumentArchiveLoadHost({ parent_pack: [], parent_spr: [], members: [] }), [], signal, progress); return; }
    const snapshot = snapshotArchive(archive, 32);
    await this.drive("loadDocumentArchive", new DocumentArchiveLoadHost(snapshot), [], signal, progress);
    this.cache.remember(Uint8Array.from(snapshot.parent_pack), Uint8Array.from(snapshot.parent_spr));
  }

  /** 🔎️ Returns the inspection operation after the disposable instance acknowledges Ready. */
  async inspect(archive: DocumentArchivePack, signal?: AbortSignal, progress?: (status: DocumentArchiveLoadStatus) => void): Promise<number> {
    signal?.throwIfAborted();
    const host = DocumentArchiveLoadHost.inspecting(snapshotArchive(archive, 53));
    await this.drive("inspectDocumentArchive", host, [], signal, progress);
    const operation = host.operation;
    if (operation === null) throw new Error("Missing acknowledged inspection operation");
    return Number(operation);
  }

  /** 📋️ Copies an archive into an independently identified document. */
  async copy(archive: DocumentArchivePack, signal?: AbortSignal, progress?: (status: DocumentArchiveLoadStatus) => void): Promise<void> {
    signal?.throwIfAborted();
    await this.drive("copyDocumentArchive", DocumentArchiveLoadHost.copying(snapshotArchive(archive, 52)), [], signal, progress);
    this.cache.forget();
  }

  /** 📋️ Settles an operation admitted by the guest and retains uncertainty on failed custody. */
  async finishAdmitted(operation: bigint, signal?: AbortSignal, progress?: (status: DocumentArchiveLoadStatus) => void): Promise<void> {
    const host = DocumentArchiveLoadHost.admitted(operation);
    try { await this.drive("finishAdmitted", host, [], signal, progress, false); }
    catch (failure) { if (!host.settled) throw new DocumentArchiveCustodyUncertainError(operation, failure); throw failure; }
    this.cache.forget();
  }

  /** 🔀️ Merges a read-back of the document this program already shows (design §22.22), stepped through
   * {@link DocumentArchiveLoadHost.merging}: the archive's events join the program's log, nothing is replaced, an open history
   * edit and the program's viewed alternative stay. Resolves `merged` with the events it took and the events the program is
   * `ahead` of the archive by — the cached root pair is dropped when it took any — or `unmergeable` with the guest's code
   * ({@link DOCUMENT_ARCHIVE_UNMERGEABLE_CODES}), which touched nothing. Cancels, refusals and every other fault reject like
   * {@link load}'s. */
  async merge(
    archive: DocumentArchivePack,
    signal?: AbortSignal,
    progress?: (status: DocumentArchiveLoadStatus) => void,
  ): Promise<DocumentArchiveMergeV1> {
    signal?.throwIfAborted();
    const merge = DocumentArchiveLoadHost.merging(snapshotArchive(archive, 43));
    const ended = await this.drive("mergeDocumentArchive", merge, DOCUMENT_ARCHIVE_UNMERGEABLE_CODES, signal, progress);
    if ("code" in ended) return { kind: "unmergeable", code: ended.code };
    if (ended.completed > 0) this.cache.forget();
    return { kind: "merged", merged: ended.completed, ahead: merge.ahead };
  }

  /** 🚶️ Drives one whole-document load or merge to its acknowledged end: resolves with the count its ready terminal completed,
   * or with the guest's fault code when it is one of `unmergeable`. A cancelled operation rejects with the signal's reason
   * (an `AbortError` when the guest cancelled on its own); a refusal and every other fault reject with a
   * {@link DocumentArchiveFaultError} carrying the guest's own fault, a reply that answers nothing with a plain error. */
  private async drive(
    name: string,
    host: DocumentArchiveLoadHost,
    unmergeable: readonly string[],
    signal?: AbortSignal,
    progress?: (status: DocumentArchiveLoadStatus) => void,
    releaseOnStall = true,
  ): Promise<{ readonly completed: number } | { readonly code: string }> {
    const label = channelLabel(name, this.appId);
    let completed = 0;
    let advanced = false;
    let cancelObserved = false;
    let turns = 0;
    const started = performance.now();
    const watch = archiveStallWatchV1(ARCHIVE_STALL_PATIENCE_MS_V1);
    try {
    for (;;) {
      if (signal?.aborted) { host.requestCancel(); cancelObserved = true; }
      const step = host.step(() => this.ledger.nextSeq());
      if (step.kind === "finished") {
        if (step.outcome.kind === "ready") return { completed };
        if (step.outcome.kind === "cancelled") throw signal?.reason ?? new DOMException(`${label}: cancelled`, "AbortError");
        const code = decodeFaultFromWire(step.outcome.fault, decodePackValue)?.code;
        if (typeof code === "string" && unmergeable.includes(code)) return { code };
        throw new DocumentArchiveFaultError(`${label}: ${faultDisplayMessage(step.outcome.fault, decodePackValue)}`, decodeFaultFromWire(step.outcome.fault, decodePackValue));
      }
      const seq = step.seq;
      turns++;
      const replyFrames = await watch.bound(this.ledger.send(step.command)).catch((failure: unknown) => {
        if (releaseOnStall && failure instanceof DocumentArchiveStalledError) void this.release(host).catch(() => {});
        throw failure;
      });
      const frame = documentArchiveLoadReplyV1(replyFrames, seq);
      const answer: DocumentArchiveLoadAnswer = frame ? host.answer(seq, frame) : { kind: "unanswered" };
      if (answer.kind === "refused") throw new DocumentArchiveFaultError(`${label}: ${faultDisplayMessage(answer.fault, decodePackValue)}`, decodeFaultFromWire(answer.fault, decodePackValue));
      if (answer.kind === "unanswered") throw new Error(`${label}: no answer to seq ${seq} of operation ${host.operation}`);
      if (answer.status) {
        advanced = answer.status.completed > completed;
        completed = answer.status.completed;
        progress?.(answer.status);
      }
      try {
        watch.observe(answer.status);
      } catch (stalled) {
        if (releaseOnStall) void this.release(host).catch(() => {});
        throw stalled;
      }
      if (answer.status ? answer.status.state === "pending" || answer.status.state === "running" : frame !== undefined && "Error" in frame) {
        if (signal?.aborted && !cancelObserved) continue;
        await nextArchivePollTurnV1(answer.status ? advanced : false, cancelObserved ? undefined : signal);
      }
    }
    } finally {
      try { performance.measure("semio.document.archive.transfer", { start: started, end: performance.now(), detail: { name, turns } }); } catch {}
    }
  }

  /** 🧹️ Drives a given-up operation on to its acknowledged end, so that the program releases its load slot: cancel, poll to the
   * terminal status, acknowledge. Nobody waits for it, and it ends when the program refuses, stays silent or stands still. */
  private async release(host: DocumentArchiveLoadHost): Promise<void> {
    host.requestCancel();
    const watch = archiveStallWatchV1(ARCHIVE_STALL_PATIENCE_MS_V1);
    for (;;) {
      const step = host.step(() => this.ledger.nextSeq());
      if (step.kind === "finished") return;
      const frame = documentArchiveLoadReplyV1(await watch.bound(this.ledger.send(step.command)), step.seq);
      const answer: DocumentArchiveLoadAnswer = frame ? host.answer(step.seq, frame) : { kind: "unanswered" };
      if (answer.kind !== "status") return;
      watch.observe(answer.status);
      await nextArchivePollTurnV1(false);
    }
  }

  /** 📥️ Reads one generation-fenced root envelope and its complete recursive owned-member closure. `signal` cancels at once:
   * the read rejects with its reason without waiting for the guest, whose late reply is dropped and never cached; a cancel
   * before admission sends nothing. `progress` hears the read start with an open total and end with the archive's bytes — the
   * guest encodes the closure in one turn, so there is no count in between. */
  async read(signal?: AbortSignal, progress?: (completed: number, total: number | null) => void): Promise<DocumentArchivePack> {
    signal?.throwIfAborted();
    const seq = this.ledger.nextSeq();
    progress?.(0, null);
    signal?.throwIfAborted();
    const frames = await abandonedOnAbort(this.ledger.send({ ReadDocumentArchive: { seq } }), signal);
    await Promise.resolve();
    signal?.throwIfAborted();
    const label = channelLabel("readDocumentArchive", this.appId);
    throwOnFault(frames, label);
    const response = frames.find(
      (frame): frame is Extract<AppFrameValue, { readonly DocumentArchive: unknown }> =>
        "DocumentArchive" in frame && frame.DocumentArchive.in_reply_to === seq,
    );
    if (!response) throw new Error(`${label}: missing DocumentArchive frame for seq ${seq}`);
    const { parent_pack, parent_spr, members } = response.DocumentArchive.archive;
    const bytes = members.reduce((total, entry) => total + entry.envelope_pack.length, parent_pack.length + parent_spr.length);
    progress?.(bytes, bytes);
    signal?.throwIfAborted();
    this.cache.remember(Uint8Array.from(parent_pack), Uint8Array.from(parent_spr));
    return {
      parent_pack: Uint8Array.from(response.DocumentArchive.archive.parent_pack),
      parent_spr: Uint8Array.from(response.DocumentArchive.archive.parent_spr),
      members: response.DocumentArchive.archive.members.map((entry) => ({
        ordinal: entry.ordinal,
        reference: { ...entry.reference },
        owner: { parent: { ...entry.owner.parent }, slot: entry.owner.slot, child_id: entry.owner.child_id },
        envelope_pack: Uint8Array.from(entry.envelope_pack),
      })),
    };
  }
}
//#endregion 🔖️AppChannelClient
