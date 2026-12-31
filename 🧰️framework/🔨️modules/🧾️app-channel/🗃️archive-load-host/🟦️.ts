/** 🗃️ App channel document archive load host: the archive load steps, outcomes, fault error and the host that drives a load to its answer. */

import { unthrottledPause, unthrottledTimeout } from "../../⏳️async/🪃️continuation/🟦️.ts";
import type { Fault } from "@semio-tech/framework";
import { type AppCommandValue, type AppFrameValue, type DocumentArchiveLoadStatus, type DocumentArchivePack } from "../../🪢️wire-contracts/🟦️.ts";

//#region 🔖️AppChannelClient
//#region 🗃️DocumentArchiveLoadHost
/** 🏁️ How one host-driven whole-document load ended (`📓️api-stepped-document-load.md` §2.3): twin of the Rust
 * `DocumentArchiveLoadOutcome`. `cancelled` and `fault` both left the previous document exactly as it was. */
export type DocumentArchiveLoadOutcome = { readonly kind: "ready" } | { readonly kind: "cancelled" } | { readonly kind: "fault"; readonly fault: readonly number[] };

/** 🧭️ The next command to send, stamped with the sequence the host minted for it, or the outcome once the load is over. */
export type DocumentArchiveLoadStep = { readonly kind: "send"; readonly seq: number; readonly command: AppCommandValue } | { readonly kind: "finished"; readonly outcome: DocumentArchiveLoadOutcome };

/** 📬️ What one answer moved the load to: the polled status (`null` for every other command), or what it cannot go on from —
 * the guest's encoded refusal, or a frame that answers another command. */
export type DocumentArchiveLoadAnswer = { readonly kind: "status"; readonly status: DocumentArchiveLoadStatus | null } | { readonly kind: "refused"; readonly fault: readonly number[] } | { readonly kind: "unanswered" };

/** 🔀️ How one read-back merge ended (design §22.22): `merged` events of the archive joined the program's log and the program
 * holds `ahead` events the archive lacks — or the program cannot merge the archive into the document it shows and `code` is
 * its own refusal ({@link DOCUMENT_ARCHIVE_UNMERGEABLE_CODES}); nothing was touched, and loading the archive is the way on. */
export type DocumentArchiveMergeV1 = { readonly kind: "merged"; readonly merged: number; readonly ahead: number } | { readonly kind: "unmergeable"; readonly code: string };

/** 🧯️ A whole-document load or merge the program refused or faulted. `fault` is the program's own fault when its bytes decode
 * — its code names the notice a person is told — and `message` keeps the engineering text for a log, never for a person. */
export class DocumentArchiveFaultError extends Error {
  readonly fault: Fault | null;

  constructor(message: string, fault: Fault | null) {
    super(message);
    this.name = "DocumentArchiveFaultError";
    this.fault = fault;
  }
}

/** 🚫️ The guest's refusals of a read-back merge that leave a load as the way on: the archive is another document's, or its
 * members differ from the live ones (twins of `DOCUMENT_LOAD_OTHER_DOCUMENT_CODE` and `DOCUMENT_LOAD_MEMBERS_DIFFER_CODE`,
 * `🔨️modules/🔌️plugin/🦀️.rs`). */
export const DOCUMENT_ARCHIVE_UNMERGEABLE_CODES: readonly string[] = ["plugin.document-load.other-document", "plugin.document-load.members-differ"];

type DocumentArchiveLoadSent = "admit" | "poll" | "cancel" | "acknowledge";

/** 🗃️ The host half of the stepped, ACK-owned whole-document load: the TS twin of the Rust `DocumentArchiveLoadHost`
 * (`🔨️modules/📡️spr/🧵️channel/🦀️.rs`), a transport-free state machine both replay against one corpus
 * (`🔨️modules/📡️spr/🧵️channel/🧫️fixtures/🧫️document-archive-load-host/🔣️.json`). The admission's own sequence is the operation, a
 * host's sequence is minted only for a command that is sent, and steps and answers alternate. A cancel before admission sends nothing; after admission it is sent once and polling goes on
 * until the guest's terminal status says whether the previous document was restored (a refused cancel lost the race). A
 * cancelled terminal whose acknowledgement is refused still owns retained input, so it is polled again. A read-back of the
 * document the program already shows is a merge ({@link merging}): the same exchange under its own admission command. */
export class DocumentArchiveLoadHost {
  private archive: DocumentArchivePack | null;
  private admitted: bigint | null = null;
  private sent: { readonly seq: number; readonly kind: DocumentArchiveLoadSent } | null = null;
  private cancelRequested = false;
  private cancelSent = false;
  private terminal: DocumentArchiveLoadStatus | null = null;
  private outcome: DocumentArchiveLoadOutcome | null = null;
  private mode: "load" | "merge" | "copy" | "inspect" = "load";
  private aheadOfArchive = 0;

  constructor(archive: DocumentArchivePack) {
    this.archive = archive;
  }

  /** 🔀️ A read-back merge of the document the program already shows (design §22.22): admitted with `MergeDocumentArchive`,
   * then polled, cancelled and acknowledged exactly like a load. Its events join the program's log and nothing is
   * replaced; {@link ahead} answers what the program then holds that the archive lacks. */
  static merging(archive: DocumentArchivePack): DocumentArchiveLoadHost {
    const host = new DocumentArchiveLoadHost(archive);
    host.mode = "merge";
    return host;
  }

  /** 📋️ Copies an archive into a new document with its own identity. */
  static copying(archive: DocumentArchivePack): DocumentArchiveLoadHost {
    const host = new DocumentArchiveLoadHost(archive);
    host.mode = "copy";
    return host;
  }

  /** 🔎️ Loads the exact archive for disposable inspection. */
  static inspecting(archive: DocumentArchivePack): DocumentArchiveLoadHost {
    const host = new DocumentArchiveLoadHost(archive);
    host.mode = "inspect";
    return host;
  }

  /** 🎞️ A load the guest admitted itself under `operation`, the host sequence of the command that started it (a `MediaIn` of a
   * whole document of the app's own schema answers its pending status): driven from its first poll like an admission this host sent. */
  static admitted(operation: bigint): DocumentArchiveLoadHost {
    if (operation < 0n || operation > 0xffff_ffff_ffff_ffffn) throw new RangeError("archive operation: u64 range");
    const host = new DocumentArchiveLoadHost({ parent_pack: [], parent_spr: [], members: [] });
    host.archive = null;
    host.admitted = operation;
    return host;
  }

  /** 🔢️ The admitted operation, once the admission was sent. */
  get operation(): bigint | null {
    return this.admitted;
  }

  get settled(): boolean { return this.outcome !== null; }

  /** ⏭️ The events the program holds that the archive lacks, as its acknowledged ready terminal counted them: what a writer
   * persists again for. 0 for a replacement and before the operation ended ready. */
  get ahead(): number {
    return this.aheadOfArchive;
  }

  /** 🛑️ Asks for the load to stop; idempotent, and a no-op once a terminal status is known. */
  requestCancel(): void {
    this.cancelRequested = true;
    if (this.admitted === null && this.outcome === null) {
      this.archive = null;
      this.outcome = { kind: "cancelled" };
    }
  }

  /** ➡️ The next command, stamped with a sequence from `nextSeq`, or the outcome once the load is over. */
  step(nextSeq: () => number): DocumentArchiveLoadStep {
    if (this.outcome) return { kind: "finished", outcome: this.outcome };
    const seq = nextSeq();
    if (!Number.isSafeInteger(seq) || seq < 0) throw new RangeError("archive sequence: safe unsigned integer required");
    const operation = this.admitted;
    const archive = this.archive ?? { parent_pack: [], parent_spr: [], members: [] };
    const [kind, command]: readonly [DocumentArchiveLoadSent, AppCommandValue] =
      operation === null ? ["admit", this.mode === "inspect" ? { InspectDocumentArchive: { seq, archive } } : this.mode === "merge" ? { MergeDocumentArchive: { seq, archive } } : this.mode === "copy" ? { CopyDocumentArchive: { seq, archive } } : { LoadDocumentArchive: { seq, archive } }]
      : this.terminal ? ["acknowledge", { AcknowledgeDocumentArchiveLoad: { seq, operation } }]
      : this.cancelRequested && !this.cancelSent ? ["cancel", { CancelDocumentArchiveLoad: { seq, operation } }]
      : ["poll", { PollDocumentArchiveLoad: { seq, operation } }];
    if (kind === "admit") {
      this.admitted = BigInt(seq);
      this.archive = null;
    }
    this.sent = { seq, kind };
    return { kind: "send", seq, command };
  }

  /** 📬️ Takes the guest's answer to the command sent under `seq`. */
  answer(seq: number, frame: AppFrameValue): DocumentArchiveLoadAnswer {
    const sent = this.sent;
    const operation = this.admitted;
    this.sent = null;
    if (sent === null || sent.seq !== seq || operation === null) return { kind: "unanswered" };
    if ("Done" in frame && frame.Done.in_reply_to === seq && sent.kind !== "poll") {
      if (sent.kind === "cancel") this.cancelSent = true;
      if (sent.kind === "acknowledge") {
        const terminal = this.terminal;
        if (!terminal) return { kind: "unanswered" };
        this.terminal = null;
        if (terminal.state === "ready") this.aheadOfArchive = terminal.ahead;
        this.outcome = terminal.state === "ready" ? { kind: "ready" } : terminal.state === "cancelled" ? { kind: "cancelled" } : { kind: "fault", fault: terminal.fault };
      }
      return { kind: "status", status: null };
    }
    if ("DocumentArchiveLoad" in frame && sent.kind === "poll" && frame.DocumentArchiveLoad.in_reply_to === seq && frame.DocumentArchiveLoad.status.operation === operation) {
      const status = frame.DocumentArchiveLoad.status;
      if (status.state === "ready" || status.state === "cancelled" || status.state === "fault") this.terminal = status;
      return { kind: "status", status };
    }
    if ("Error" in frame && frame.Error.in_reply_to === seq) {
      if (sent.kind === "cancel") {
        this.cancelSent = true;
        return { kind: "status", status: null };
      }
      if (sent.kind === "acknowledge" && this.terminal?.state === "cancelled") {
        this.terminal = null;
        return { kind: "status", status: null };
      }
      return { kind: "refused", fault: frame.Error.fault };
    }
    return { kind: "unanswered" };
  }
}

/** 🎯️ The one frame of a command's reply that answers `seq`: its refusal first, else its `Done` or archive-load status. */
export function documentArchiveLoadReplyV1(frames: readonly AppFrameValue[], seq: number): AppFrameValue | undefined {
  return frames.find((frame) => "Error" in frame && frame.Error.in_reply_to === seq)
    ?? frames.find((frame) => ("Done" in frame && frame.Done.in_reply_to === seq) || ("DocumentArchiveLoad" in frame && frame.DocumentArchiveLoad.in_reply_to === seq));
}

//#endregion 🗃️DocumentArchiveLoadHost

/** 🧊️ A load that reported no progress for its whole patience: it is given up, so nobody waits on an endless bar. */
export class DocumentArchiveStalledError extends Error {
  readonly completed: number;
  readonly total: number;
  constructor(completed: number, total: number) {
    super(`document archive load made no progress at ${completed} of ${total}`);
    this.completed = completed;
    this.total = total;
    this.name = "DocumentArchiveStalledError";
  }
}

/** 🐕️ How long a load may stand still. */
export const ARCHIVE_STALL_PATIENCE_MS_V1 = 15_000;

/** 🧮️ How long one request may stay out: a program that has not answered yet is computing. */
export const ARCHIVE_COMPUTING_PATIENCE_MS_V1 = 120_000;

/** 🧮️ An answer that took this long came out of computing, so the time spent is not standing still. */
export const ARCHIVE_COMPUTING_REPLY_MS_V1 = 1_000;

/** 🐕️ Watches one load: `observe` takes each reported count, `bound` answers a request. A load is given up when a request stays
 * out for `computingMs`, or when the program keeps answering without progress for `patienceMs`. */
export function archiveStallWatchV1(patienceMs: number, now: () => number = Date.now, computingMs: number = ARCHIVE_COMPUTING_PATIENCE_MS_V1) {
  let completed = -1, total = 0, since = now();
  const stalled = () => new DocumentArchiveStalledError(Math.max(completed, 0), total);
  return {
    observe(status: Readonly<{ completed: number; total: number }> | null | undefined): void {
      if (status && status.completed !== completed) {
        completed = status.completed;
        total = status.total;
        since = now();
      }
      if (now() - since >= patienceMs) throw stalled();
    },
    bound<Reply>(reply: Promise<Reply>): Promise<Reply> {
      return new Promise((resolve, reject) => {
        const asked = now(), timer = setTimeout(() => reject(stalled()), computingMs);
        reply.then((value) => {
          if (now() - asked >= ARCHIVE_COMPUTING_REPLY_MS_V1) since = now();
          resolve(value);
        }, reject).finally(() => clearTimeout(timer));
      });
    },
  };
}

/** ⏱️ How long the next progress request waits: not at all while the load advances, a short while when it does not. */
export const archivePollPauseMsV1 = (advanced: boolean): number => (advanced ? 0 : 32);

/** ⏳️ Lets archive maintenance run between progress requests and gives the page time to handle input and cancellation. */
export function nextArchivePollTurnV1(advanced: boolean, signal?: AbortSignal): Promise<void> {
  if (!signal) return unthrottledPause(archivePollPauseMsV1(advanced));
  if (signal.aborted) return Promise.resolve();
  return new Promise(resolve => {
    const finish = () => { cancel(); signal.removeEventListener("abort", finish); resolve(); };
    const cancel = unthrottledTimeout(finish, archivePollPauseMsV1(advanced));
    signal.addEventListener("abort", finish, { once: true });
  });
}
//#endregion 🔖️AppChannelClient
