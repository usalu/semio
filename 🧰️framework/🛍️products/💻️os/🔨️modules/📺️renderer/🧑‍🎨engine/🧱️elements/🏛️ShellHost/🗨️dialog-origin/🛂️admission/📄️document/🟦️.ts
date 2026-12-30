import { latestWins } from "@semio-tech/framework";

import { unthrottledPause } from "@semio-tech/framework/async/continuation";

/** 📄️ The exact route and worker admission owned by one document-opening attempt. */
export interface DocumentOpeningAttemptV1 {
  readonly current: () => boolean;
  /** ⏭️ Whether a successor took this attempt's place; what it throws from then on is not a failure. */
  readonly superseded: () => boolean;
  readonly socket: () => Promise<unknown>;
  readonly attach: () => Promise<void>;
  readonly commit: () => void;
  readonly close: () => void;
  readonly detach: () => Promise<void>;
  readonly retire: () => void;
  readonly deadlineMs: number;
}

export type DocumentOpeningReceiptV1 = Readonly<{
  committed: true;
  runtimeKey: string;
  clientInstanceId: string;
}>;

export type BrowserDocumentMountOpeningV1 = Readonly<{
  clientInstanceId: string;
  scope?: Readonly<{ spaceId: string; documentId: string }>;
  instanceId: number;
}>;

export type BrowserDocumentMountSurfaceV1 = BrowserDocumentMountOpeningV1 & Readonly<{
  scope: Readonly<{ spaceId: string; documentId: string }>;
  activationGeneration: string;
  verifiedSurfaceId: string;
  revision: number;
}>;

/** 🖥️ Binds a native actor-zero mount to the exact current Shell session and retained revision. */
export function browserDocumentMountIsCurrentV1(opening: BrowserDocumentMountOpeningV1, retained: BrowserDocumentMountSurfaceV1, receipt: BrowserDocumentMountSurfaceV1): boolean {
  return receipt.instanceId === 0
    && opening.instanceId === retained.instanceId
    && opening.clientInstanceId === retained.clientInstanceId
    && retained.clientInstanceId === receipt.clientInstanceId
    && opening.scope?.spaceId === retained.scope.spaceId
    && opening.scope.documentId === retained.scope.documentId
    && retained.scope.spaceId === receipt.scope.spaceId
    && retained.scope.documentId === receipt.scope.documentId
    && retained.activationGeneration === receipt.activationGeneration
    && retained.verifiedSurfaceId === receipt.verifiedSurfaceId
    && retained.revision === receipt.revision;
}

export type DocumentOpeningOwnerV1<Plugin> = Readonly<{ plugin: Plugin; session: Readonly<{ instanceId: number }>; clientInstanceId: string }>;

type DocumentOpeningReplacementV1<Plugin> = Readonly<{
  runtimeKey: string;
  plugin: Plugin;
  instanceId: number;
  background: boolean;
  predecessorClientInstanceId?: string | null;
}>;

export type DocumentOpeningParkV1<Owner> = Readonly<{
  key: string;
  next: Owner;
  previous: Owner | undefined;
  superseded: ReadonlyArray<readonly [string, Owner]>;
}>;

/** 🚦️ Foreground admission may name predecessors; only a committed successor may retire them. */
export function documentOpeningPredecessorsV1<Plugin, Owner extends DocumentOpeningOwnerV1<Plugin>>(
  opening: Readonly<{ runtimeKey: string; plugin: Plugin; instanceId: number }>,
  owners: ReadonlyMap<string, Owner>,
): ReadonlyArray<readonly [string, Owner]> {
  return [...owners].filter(([key, owner]) => key === opening.runtimeKey || (owner.plugin === opening.plugin && owner.session.instanceId === opening.instanceId));
}

/** 🚦️ Background openings never replace a live document or app instance. */
export function admitDocumentOpeningV1<Plugin>(
  opening: DocumentOpeningReplacementV1<Plugin>,
  owners: ReadonlyMap<string, DocumentOpeningOwnerV1<Plugin>>,
): boolean {
  if (opening.predecessorClientInstanceId !== undefined && (owners.get(opening.runtimeKey)?.clientInstanceId ?? null) !== opening.predecessorClientInstanceId) return false;
  return !(opening.background && documentOpeningPredecessorsV1(opening, owners).length > 0);
}

/** 🧵️ Parks the successor in the owner map without retiring the predecessor until commit. */
export function parkDocumentOpeningReplacementV1<Owner extends DocumentOpeningOwnerV1<Owner["plugin"]>>(
  opening: DocumentOpeningReplacementV1<Owner["plugin"]>,
  owners: Map<string, Owner>,
  next: Owner,
): DocumentOpeningParkV1<Owner> | null {
  if (!admitDocumentOpeningV1(opening, owners)) return null;
  const superseded = documentOpeningPredecessorsV1(opening, owners);
  const previous = owners.get(opening.runtimeKey);
  owners.set(opening.runtimeKey, next);
  return {
    key: opening.runtimeKey,
    next,
    previous: previous === next ? undefined : previous,
    superseded: superseded.filter(([key, owner]) => owner !== next && (key !== opening.runtimeKey || owner !== previous)),
  };
}

/** 🧹️ Failed parks restore the predecessor; committed parks return superseded owners to retire. */
export function settleDocumentOpeningReplacementV1<Owner extends { clientInstanceId: string }>(
  owners: Map<string, Owner>,
  parked: DocumentOpeningParkV1<Owner>,
  committed: boolean,
): ReadonlyArray<readonly [string, Owner]> {
  if (!committed) {
    if (owners.get(parked.key) === parked.next) {
      if (parked.previous === undefined) owners.delete(parked.key);
      else owners.set(parked.key, parked.previous);
    }
    return [];
  }
  const retire: Array<readonly [string, Owner]> = [];
  if (parked.previous !== undefined) retire.push([parked.key, parked.previous]);
  for (const pair of parked.superseded) {
    if (pair[0] === parked.key) continue;
    if (owners.get(pair[0]) === pair[1]) {
      owners.delete(pair[0]);
      retire.push(pair);
    }
  }
  return retire;
}

/** 🧹️ Failed or retired openings release only their admission; every socket deadline is retired. */
export async function runDocumentOpeningAttemptV1(port: DocumentOpeningAttemptV1): Promise<boolean> {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let committed = false;
  let attaching = false;
  try {
    if (!Number.isFinite(port.deadlineMs) || port.deadlineMs <= 0) throw new Error("invalid document opening deadline");
    const deadline = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error("document opening deadline exceeded")), port.deadlineMs); });
    await Promise.race([port.socket(), deadline]);
    if (!port.current()) return false;
    attaching = true;
    await Promise.race([port.attach(), deadline]);
    if (!port.current()) return false;
    port.commit();
    committed = true;
    return true;
  } catch (error) {
    if (!committed && port.superseded()) return false;
    throw error;
  } finally {
    if (timer !== undefined) clearTimeout(timer);
    try {
      if (!committed) {
        try { port.close(); }
        finally { if (attaching) await port.detach(); }
      }
    }
    finally { port.retire(); }
  }
}

/** 🧵️ Orders physical attachment and retirement for one exact plugin app instance. */
export class DocumentAttachmentLaneV1 {
  #tail: Promise<unknown> = Promise.resolve();
  #desired: Readonly<{ owner: string }> | null = null;
  #attached: string | null = null;
  #pending = 0;
  readonly #detach: () => Promise<void>;

  constructor(detach: () => Promise<void>) { this.#detach = detach; }

  get idle(): boolean { return this.#pending === 0 && this.#desired === null && this.#attached === null; }

  drain(): Promise<void> { return this.#tail.then(() => {}); }

  attach(owner: string, current: () => boolean, apply: () => Promise<void>): Promise<void> {
    const intent = { owner };
    this.#desired = intent;
    return this.#append(async () => {
      if (this.#desired !== intent || !current()) return;
      if (this.#attached !== null && this.#attached !== owner) {
        await this.#detach();
        this.#attached = null;
        if (this.#desired !== intent || !current()) return;
      }
      this.#attached = owner;
      await apply();
    });
  }

  close(owner: string): Promise<void> {
    if (this.#desired?.owner === owner) this.#desired = null;
    return this.#append(async () => {
      if (this.#attached !== owner) return;
      await this.#detach();
      this.#attached = null;
    });
  }

  replace(owner: string, current: () => boolean, apply: () => Promise<void>): Promise<void> {
    const intent = { owner };
    this.#desired = intent;
    return this.#append(async () => {
      if (this.#desired !== intent || !current()) return;
      if (this.#attached !== null) {
        await this.#detach();
        this.#attached = null;
        if (this.#desired !== intent || !current()) return;
      }
      this.#attached = owner;
      try { await apply(); }
      catch (error) {
        await this.#detach();
        this.#attached = null;
        if (this.#desired === intent) this.#desired = null;
        throw error;
      }
    });
  }

  #append(operation: () => Promise<void>): Promise<void> {
    this.#pending++;
    const result = this.#tail.then(operation, operation).finally(() => { this.#pending--; });
    this.#tail = result.catch(() => {});
    return result;
  }
}

/** 🔁️ What replacing an attached document's content drives: the retirement of the port the document was bound through,
 * the load of the new content into the program, and the binding of a fresh port. */
export interface AttachedDocumentReplacementPortsV1 {
  readonly retired: Promise<void> | undefined;
  readonly load: () => Promise<void>;
  readonly loadFailed?: ((error: unknown) => void) | undefined;
  readonly bind: () => Promise<void>;
  readonly onCommitted?: (() => Promise<void>) | undefined;
}

/** 🔁️ Replaces the content of a document that stays attached (a folder read-back, a tutorial restore): the port is retired,
 * the content loaded and a fresh port bound, in the document's attachment lane. A load the program refuses, faults or
 * cancels leaves the previous document exactly as it was, so the document is bound again all the same and STAYS attached —
 * the failure is the caller's to tell, never a silent detach after which nothing the program publishes is saved (ticket
 * 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING, live fault F4). A replacement superseded while the port retired loads and binds
 * nothing; its successor does. */
export async function replaceAttachedDocumentV1(lane: DocumentAttachmentLaneV1, owner: string, exact: () => boolean, ports: AttachedDocumentReplacementPortsV1): Promise<void> {
  let failed: { readonly error: unknown } | null = null;
  await lane.replace(owner, exact, async () => {
    await ports.retired;
    if (!exact()) return;
    try {
      await ports.load();
    } catch (error) {
      failed = { error };
      if (exact()) {
        try {
          ports.loadFailed?.(error);
        } catch (reportError) {
          console.error("[os-shell] could not report an attached document load failure", reportError);
        }
      }
    }
    if (exact()) {
      await ports.bind();
      if (failed === null && exact()) await ports.onCommitted?.();
    }
  });
  if (failed !== null) throw (failed as { readonly error: unknown }).error;
}

/** 🗃️ What restoring one read-back document archive drives: its load into the owning program (through the document's
 * attachment lane, answering whether the program now holds it), the program's history re-read and a full refresh of every
 * surface the program renders. */
export interface DocumentArchiveRestorePortsV1<Archive> {
  readonly load: (archive: Archive) => Promise<boolean>;
  readonly history: () => Promise<void>;
  readonly refresh: () => Promise<void>;
}

/** 🗃️ Hydrates one restored archive exactly like a fresh load (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING follow-up
 * 3): once the program holds it — and only then, a superseded or stale restore hydrates nothing — its history is re-read, so
 * the rows, edits and supersessions are the archive's, and every surface is refreshed, so no window keeps painting the
 * document the archive replaced. Answers whether the archive became the program's current document. */
export async function restoreDocumentArchiveV1<Archive>(archive: Archive, current: () => boolean, ports: DocumentArchiveRestorePortsV1<Archive>): Promise<boolean> {
  if (!(await ports.load(archive)) || !current()) return false;
  await Promise.all([ports.history(), ports.refresh()]);
  return current();
}

export type FolderSaveClockV1 = Readonly<{ now: () => number; wait: (ms: number) => Promise<unknown> }>;
const SYSTEM_SAVE_CLOCK_V1: FolderSaveClockV1 = { now: () => performance.now(), wait: unthrottledPause };

/** 🐢️ The pause after a save that took `durationMs`: none for a quick one, else four times as long, at most eight seconds, so saving a large document takes at most a fifth of the time. */
export function folderSavePauseMsV1(durationMs: number): number {
  return durationMs < 50 ? 0 : Math.min(durationMs * 4, 8_000);
}

/** ⏰️ How long a write may go unconfirmed before the document is called not saved: longer than the longest pause between two saves. */
export const WRITE_PATIENCE_MS_V1 = 12_000;

/** 📥️ When a folder-bound document's archive is written (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING design §22.22).
 * A local folder is the document's durable copy, so it holds the document whenever this replica's log holds events the
 * folder's archive lacks: after a batch the program published, when the bind's first read found the folder empty, after
 * batches another transport delivered were folded (once, when the folds in flight drain: N batches are one write) and
 * after a read-back merge that left this replica ahead — never because a merge taught it only what the folder already held.
 * A folder binding is suspended from the attach on, until the version on disk is known.
 * Writes are single-flight with one trailing write, so the folder ends on the newest state. While the program does not
 * hold the folder's document completely ({@link FolderArchivePersistenceV1.suspend}) nothing is written; a write asked for
 * meanwhile is owed until {@link FolderArchivePersistenceV1.resume}. Corpus
 * `🧫️fixtures/🧫️folder-archive-persistence/🔣️.json`; law `💻️os/🧪️tests/🧪️folder-archive-persistence/🟦️.ts`. */
export class FolderArchivePersistenceV1 {
  readonly #save: () => Promise<void>;
  #folding = 0;
  #folded = false;
  #writable = true;
  #owed = false;
  #edited = false;
  #requested = 0;
  #sent = 0;
  #held = 0;
  #last: Uint8Array | null = null;
  /** 🕰️ When this opening began; input before it was given to another one. */
  readonly openedAt = performance.now();
  #told = false;
  #stalled = false;
  #patience: () => Promise<unknown>;
  #readyNow: () => void = () => {};
  /** 👂️ Told whenever {@link FolderArchivePersistenceV1.owing} changes. */
  onOwing: (owing: boolean) => void = () => {};

  /** 🧾️ Whether a write was asked for that the store does not hold yet. */
  get stalled(): boolean {
    return this.#stalled;
  }

  #stall(stalled: boolean): void {
    if (this.#stalled === stalled) return;
    this.#stalled = stalled;
    this.onOwing(this.owing);
  }

  get owing(): boolean {
    return this.#held < this.#requested;
  }

  /** 📤️ An archive was sent to the store, by this lane or by an explicit save. The store may skip one it holds no longer the newest of, so only the last one sent is waited for. */
  posted(bytes: Uint8Array, asked = this.#requested): void {
    this.#last = bytes;
    this.#sent = asked;
  }

  /** 📥️ The store says it holds `bytes`. */
  held(bytes: Uint8Array): void {
    const last = this.#last;
    if (last === null || last.length !== bytes.length || !last.every((byte, at) => byte === bytes[at])) return;
    this.#last = null;
    this.#held = this.#sent;
    this.#notice();
  }

  #ask(): Promise<void> {
    this.#requested += 1;
    this.#notice();
    const asked = this.#requested;
    void this.#patience().then(() => {
      if (this.#writable && this.#held < asked) this.#stall(true);
    });
    return this.#save();
  }

  #notice(): void {
    if (!this.owing) this.#stall(false);
    if (this.#told === this.owing) return;
    this.#told = this.owing;
    this.onOwing(this.#told);
  }

  /** 💾️ `write` saves the program's current archive as the folder's content. A save that took long pushes the next one back ({@link folderSavePauseMsV1}); what arrives meanwhile goes into that one. */
  constructor(write: () => Promise<Uint8Array | "nothing" | void>, clock: FolderSaveClockV1 = SYSTEM_SAVE_CLOCK_V1, patience: () => Promise<unknown> = () => new Promise((resolve) => setTimeout(resolve, WRITE_PATIENCE_MS_V1))) {
    let readyAt = 0;
    this.#patience = patience;
    this.#readyNow = () => {
      readyAt = 0;
    };
    this.#save = latestWins(async () => {
      const pause = readyAt - clock.now();
      if (pause > 0) await clock.wait(pause);
      if (!this.#writable) {
        this.#owed = true;
        return;
      }
      const started = clock.now();
      const asked = this.#requested;
      try {
        const sent = await write();
        if (sent instanceof Uint8Array) this.posted(sent, asked);
        else if (sent === "nothing") {
          this.#held = asked;
          this.#notice();
        }
      } catch (error) {
        this.#stall(true);
        throw error;
      } finally {
        const ended = clock.now();
        readyAt = ended + folderSavePauseMsV1(ended - started);
      }
    });
  }

  /** 🔐️ Whether the program's archive may be written; every writer of an attached document asks this. */
  get writable(): boolean {
    return this.#writable;
  }

  /** ✏️ Whether the program changed its document while no write was allowed. */
  get edited(): boolean {
    return this.#edited;
  }

  /** ⏳️ The folder's content is not yet in the program, so the program's archive must not be written over it. */
  get awaiting(): boolean {
    return !this.#writable;
  }

  /** 🧺️ What was published meanwhile is kept elsewhere, so it is not written here. */
  forget(): void {
    this.#owed = false;
    this.#held = this.#requested;
    this.#last = null;
    this.#notice();
  }

  /** 🚫️ The folder's version is not known yet, the program is about to take it, or failed to. */
  suspend(): void {
    this.#writable = false;
  }

  /** ✅️ The program holds the folder's document completely. */
  resume(): Promise<void> {
    this.#writable = true;
    this.#readyNow();
    if (!this.#owed) return Promise.resolve();
    this.#owed = false;
    return this.#ask();
  }

  /** 📤️ The program published a batch; `edit` says whether it changed the document. */
  published(edit = true): Promise<void> {
    this.#edited ||= edit && !this.#writable;
    return this.#ask();
  }

  /** 🫙️ The bind's first folder read found no archive: what the program holds becomes the folder's document. */
  absent(): Promise<void> {
    this.#writable = true;
    this.#owed = false;
    return this.#ask();
  }

  /** 🔀️ A folder read-back was taken into the program; `ahead` counts the events the program holds that the archive lacks. */
  merged(ahead: number): Promise<void> {
    return ahead > 0 ? this.#ask() : Promise.resolve();
  }

  /** 📨️ A batch another transport delivered is being folded into the program: answers the fold, after the write it led to. */
  async ingested<Folded>(fold: Promise<Folded>): Promise<Folded> {
    this.#folding += 1;
    let folded = false;
    try {
      const value = await fold;
      folded = true;
      return value;
    } finally {
      this.#folding -= 1;
      this.#folded ||= folded;
      if (this.#folding === 0 && this.#folded) {
        this.#folded = false;
        await this.#save();
      }
    }
  }
}

/** 🧊️ Retains one active and one latest cold pair; superseded work cannot publish a binding. */
export class LatestDocumentReplacementV1<Value> {
  #desired: object | null = null;
  #active: object | null = null;
  #running: Promise<void> | null = null;
  #next: { identity: object; value: Value; apply(value: Value, current: () => boolean): Promise<void>; resolve(value: boolean): void; reject(error: unknown): void } | null = null;

  get pending(): boolean { return this.#active !== null || this.#next !== null; }

  replace(value: Value, apply: (value: Value, current: () => boolean) => Promise<void>): Promise<boolean> {
    const identity = {};
    this.#desired = identity;
    this.#next?.resolve(false);
    const result = new Promise<boolean>((resolve, reject) => { this.#next = { identity, value, apply, resolve, reject }; });
    this.#start();
    return result;
  }

  invalidate(): void {
    this.#desired = null;
    this.#next?.resolve(false);
    this.#next = null;
  }

  #start(): void {
    if (this.#running !== null || this.#next === null) return;
    this.#running = Promise.resolve().then(async () => {
      while (this.#next !== null) {
        const operation = this.#next;
        this.#next = null;
        this.#active = operation.identity;
        const current = () => this.#desired === operation.identity;
        try {
          await operation.apply(operation.value, current);
          this.#active = null;
          operation.resolve(current());
        } catch (error) {
          this.#active = null;
          if (current()) operation.reject(error);
          else operation.resolve(false);
        }
      }
    }).finally(() => { this.#running = null; this.#start(); });
  }
}

/** 🔀️ What one read-back merge answered: how many events of the archive the program lacked and took, and how many events the
 * program holds that the archive lacks — or that the program cannot merge it into the document it shows (another
 * document's archive, or one whose members differ). */
export type FolderReadBackMergeV1 = Readonly<{ kind: "merged"; merged: number; ahead: number }> | Readonly<{ kind: "unmergeable" }>;

/** 🏁️ How one read-back ended for the program: `held` — its events are in the program's current document; `superseded` — a
 * newer read-back or another document took its place before it was driven or took hold; `detached` — an archive was not
 * taken (its load or merge was cancelled or failed), so the folder was detached. */
export type FolderReadBackOutcomeV1 = "held" | "superseded" | "detached";

let personInputAt = -1;
if (typeof window !== "undefined") for (const type of ["keydown", "pointerdown"] as const) window.addEventListener(type, () => void (personInputAt = performance.now()), { capture: true, passive: true });

/** ✋️ Whether a person pressed a key or a pointer since `at`: without that nothing in a freshly opened document can be theirs. */
export function personInputSinceV1(at: number): boolean {
  return personInputAt > at;
}

/** 🤫️ Keeps something apart only where the person changed the document: one they never touched is simply loaded, with no recovered copy and no notice about drawing they did not do. */
export function recoverOnlyChangedV1<Archive>(changes: () => number, recover: (archive: Archive) => Promise<(() => void) | null>): (archive: Archive) => Promise<(() => void) | null> {
  return (archive) => (changes() === 0 ? Promise.resolve(() => {}) : recover(archive));
}

/** 📥️ What a folder read-back of an attached document drives: the merge of the archive into the document the program shows,
 * the replacement of the program's document by the archive (answering whether the program now holds it; `cancelled` says
 * whether a load's rejection is the person's cancel), the program's history re-read, a full refresh of every surface it
 * renders, and the detach of a folder whose archive was not taken — the folder stays remembered, so it is offered
 * again; `failure` is `null` for the person's cancel. */
export interface FolderReadBackPortsV1<Archive> {
  readonly merge: (archive: Archive) => Promise<FolderReadBackMergeV1>;
  readonly load: (archive: Archive) => Promise<boolean>;
  readonly cancelled: (error: unknown) => boolean;
  readonly detach: (failure: Readonly<{ error: unknown }> | null) => Promise<void>;
  /** 🛟️ For a program that holds the document and cannot merge what was read, first or later: keeps what it shows apart
   * before the read is loaded over it, and answers how to let input through again, or `null` when nothing could be kept. */
  readonly recover?: (archive: Archive) => Promise<(() => void) | null>;
  readonly history: () => Promise<void>;
  readonly refresh: () => Promise<void>;
}

/** 📥️ The read-backs of one folder attachment (design §22.22, live fault F4). The first archive read after the attach is a
 * LOAD: the folder's document replaces whatever the program held, standing where its archive says. From then on the program
 * shows the folder's document, so every later read-back — another writer's archive — MERGES: its events join the program's
 * log, an open history edit sees a base move, the program's viewed alternative stays, nothing the program holds is dropped
 * and its port stays bound; the history is re-read and the surfaces refresh only when the merge took something. An archive
 * the program cannot merge is loaded. Nothing of the program is ever written over an archive it did not take completely:
 * writes are suspended while an archive is merged or loaded, and when ANY archive is not taken — the person cancelled it,
 * or it failed, the first or a later one — they stay suspended for good, the folder is detached, stays remembered
 * (reconnecting loads it again) and the read-back ends `detached`; later events of that attachment drive nothing. A folder found empty at the attach makes the program's document the folder's content. After a merge the folder is written exactly when the program is ahead of it
 * ({@link FolderArchivePersistenceV1.merged}). One read-back is driven at a time and only the newest one waits: a folder
 * holds one archive, so a read-back a newer one replaced before it was driven is skipped, and the writer rule brings its
 * events back. A program that already holds the document's content when it attaches (`holdsDocument`: an imported archive)
 * MERGES from the first read-back on and is never loaded over: a first archive it cannot merge detaches the folder. So does a
 * program that was edited before the first read-back arrived ({@link FolderArchivePersistenceV1.edited}). Corpus `🧫️fixtures/🧫️folder-read-back/🔣️.json`. */
export class FolderReadBackRouteV1<Archive> {
  readonly #persistence: FolderArchivePersistenceV1;
  readonly #readBacks = new LatestDocumentReplacementV1<Archive>();
  #adopted: boolean;
  #unread: boolean;
  #detached = false;

  constructor(persistence: FolderArchivePersistenceV1, holdsDocument = false) {
    this.#persistence = persistence;
    this.#adopted = holdsDocument;
    this.#unread = holdsDocument;
  }

  /** ⏳️ Whether a read-back is being driven or waits. */
  get pending(): boolean {
    return this.#readBacks.pending;
  }

  /** 🫙️ The bind's first folder read found no archive. */
  absent(): Promise<void> {
    if (this.#detached) return Promise.resolve();
    this.#adopted = true;
    this.#unread = false;
    return this.#persistence.absent();
  }

  /** 📥️ One archive read back from the folder; answers how it ended for the program. */
  async archive(archive: Archive, current: () => boolean, ports: FolderReadBackPortsV1<Archive>): Promise<FolderReadBackOutcomeV1> {
    let outcome: FolderReadBackOutcomeV1 = "superseded";
    await this.#readBacks.replace(archive, async (candidate) => {
      outcome = await this.#drive(candidate, current, ports);
    });
    return outcome;
  }

  async #drive(archive: Archive, current: () => boolean, ports: FolderReadBackPortsV1<Archive>): Promise<FolderReadBackOutcomeV1> {
    if (this.#detached || !current()) return "superseded";
    this.#persistence.suspend();
    if (!this.#adopted && this.#persistence.edited) this.#adopted = this.#unread = true;
    let recovering: (() => void) | null = null;
    if (this.#adopted) {
      let merge: FolderReadBackMergeV1;
      try {
        merge = await ports.merge(archive);
      } catch (error) {
        if (!current()) return "superseded";
        if (!ports.recover || ports.cancelled(error)) return this.#refuse(ports, ports.cancelled(error) ? null : { error });
        console.error("[os-shell] what was read could not be merged", error);
        merge = { kind: "unmergeable" };
      }
      if (!current()) return "superseded";
      if (merge.kind === "merged") {
        this.#unread = false;
        await this.#persistence.resume();
        if (!current()) return "superseded";
        if (merge.merged > 0) await Promise.all([ports.history(), ports.refresh()]);
        if (!current()) return "superseded";
        await this.#persistence.merged(merge.ahead);
        return current() ? "held" : "superseded";
      }
      if (ports.recover) {
        recovering = await ports.recover(archive);
        if (recovering === null) return "superseded";
        if (!current()) {
          recovering();
          return "superseded";
        }
        this.#persistence.forget();
      } else if (this.#unread) return this.#refuse(ports, { error: new Error("document-backbone.archive-unmergeable") });
    }
    try {
      const answered: { taken: boolean; declined: Readonly<{ error: unknown; cancelled: boolean }> | null } = { taken: false, declined: null };
      const load = async (value: Archive): Promise<boolean> => {
        try {
          answered.taken = await ports.load(value);
        } catch (error) {
          answered.declined = { error, cancelled: ports.cancelled(error) };
        }
        return answered.taken;
      };
      let restored = false;
      try {
        restored = await restoreDocumentArchiveV1(archive, current, { load, history: ports.history, refresh: ports.refresh });
      } finally {
        if (answered.taken && current()) await this.#persistence.resume();
      }
      if (!current()) return "superseded";
      if (answered.declined !== null) {
        if (recovering === null) return this.#refuse(ports, answered.declined.cancelled ? null : { error: answered.declined.error });
        console.error("[os-shell] the stored document could not be loaded", answered.declined.error);
        return "superseded";
      }
      if (!restored) return "superseded";
      this.#adopted = true;
      this.#unread = false;
      return "held";
    } finally {
      recovering?.();
    }
  }

  async #refuse(ports: FolderReadBackPortsV1<Archive>, failure: Readonly<{ error: unknown }> | null): Promise<FolderReadBackOutcomeV1> {
    this.#detached = true;
    await ports.detach(failure);
    return "detached";
  }
}

/** 🏘️ Operations on one reusable background document admission. */
export interface BackgroundDocumentSessionPortV1<Value> {
  readonly current: (value: Value) => boolean;
  readonly create: () => Promise<Value | null>;
  readonly release: (value: Value) => Promise<void>;
  readonly visit: (value: Value) => Promise<void>;
}

/** 🧺️ Serializes work per Space and drains all owned admissions before Shell disposal. */
export class BackgroundDocumentSessionsV1<Value> {
  readonly #sessions = new Map<string, { value: Value; release: (value: Value) => Promise<void> }>();
  readonly #pending = new Map<string, Promise<void>>();
  #closed = false;
  #closing: Promise<void> | undefined;

  run(key: string, port: BackgroundDocumentSessionPortV1<Value>): Promise<void> {
    if (this.#closed) return Promise.resolve();
    return this.#append(key, async () => {
      if (this.#closed) return;
      let session = this.#sessions.get(key);
      if (session !== undefined && !port.current(session.value)) {
        this.#sessions.delete(key);
        await session.release(session.value);
        session = undefined;
      }
      if (this.#closed) return;
      if (session === undefined) {
        const value = await port.create();
        if (value === null) return;
        session = { value, release: port.release };
        if (this.#closed || !port.current(value)) { await session.release(value); return; }
        this.#sessions.set(key, session);
      }
      try { await port.visit(session.value); }
      finally {
        if (this.#closed || !port.current(session.value)) {
          this.#sessions.delete(key);
          await session.release(session.value);
        }
      }
    });
  }

  retire(key: string, matches: (value: Value) => boolean): Promise<void> {
    if (this.#closed || (!this.#sessions.has(key) && !this.#pending.has(key))) return Promise.resolve();
    return this.#append(key, async () => {
      const session = this.#sessions.get(key);
      if (session === undefined || !matches(session.value)) return;
      this.#sessions.delete(key);
      await session.release(session.value);
    });
  }

  async retain(current: (value: Value) => boolean): Promise<void> {
    const keys = new Set([...this.#sessions.keys(), ...this.#pending.keys()]);
    const results = await Promise.allSettled([...keys].map(key => this.retire(key, value => !current(value))));
    const failed = results.find((result): result is PromiseRejectedResult => result.status === "rejected");
    if (failed !== undefined) throw failed.reason;
  }

  close(): Promise<void> {
    if (this.#closing !== undefined) return this.#closing;
    this.#closed = true;
    this.#closing = (async () => {
      await Promise.allSettled(this.#pending.values());
      const sessions = [...this.#sessions.values()];
      this.#sessions.clear();
      const results = await Promise.allSettled(sessions.map(session => session.release(session.value)));
      const failed = results.find((result): result is PromiseRejectedResult => result.status === "rejected");
      if (failed !== undefined) throw failed.reason;
    })();
    return this.#closing;
  }

  #append(key: string, operation: () => Promise<void>): Promise<void> {
    const result = (this.#pending.get(key) ?? Promise.resolve()).catch(() => {}).then(operation)
      .finally(() => { if (this.#pending.get(key) === result) this.#pending.delete(key); });
    this.#pending.set(key, result);
    return result;
  }
}
