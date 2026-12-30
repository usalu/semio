/** 🚑️ Restarting a program instance whose guest can take no further turn, and giving up when it keeps dying.
 * The shell keeps the session, its layout and its view; the documents come back from their own journals.
 * The input that killed the guest is never repeated.
 * @see ./🪝️hook/🟦️.tsx
 * @see ./🧪️tests/🟦️.test.ts */

import { documentBackboneAtomicDigestV1, parseDocumentBackboneTransportMessage } from "@semio-tech/framework/backbone";
import { localizedTextsV1 } from "../📣️replay-refusal/🟦️.ts";

export const GUEST_CRASH_WINDOW_MS_V1 = 30_000;
export const GUEST_CRASH_LIMIT_V1 = 2;

/** 🗂️ One document the dead instance showed: the key that stays its own across instances, whether the journal lacked its last edits, and the last archive the host holds of it. */
export type GuestRecoveryDocumentV1 = Readonly<{ key: string; unsaved: boolean; archive?: Uint8Array | undefined }>;

/** 🔌️ What the owner of a session lends to its restart. */
export interface GuestRecoveryPortV1<D extends GuestRecoveryDocumentV1> {
  readonly documents: (instanceId: number) => readonly D[];
  readonly close: (document: D) => void;
  readonly create: () => Promise<number>;
  readonly destroy: (instanceId: number) => Promise<void>;
  /** 🪪️ Shows the new instance in place of `previous`; `reopens` says that a document will be opened in it, so nothing else may fill or save it meanwhile. */
  readonly adopt: (previous: number, instanceId: number, reopens: boolean) => void;
  readonly reopen: (document: D, instanceId: number) => Promise<boolean>;
  readonly ready: (instanceId: number) => void;
}

export type GuestRecoveryStatusV1 = Readonly<{ key: string; phase: "restarting" | "restarted" | "stopped"; unsaved: boolean; archive?: Uint8Array | undefined }>;

type GuestSubjectV1<D extends GuestRecoveryDocumentV1> = { port: GuestRecoveryPortV1<D>; instanceId: number; documents: readonly D[]; crashes: number[]; attempt: number; recovering: boolean };

/** 🔁️ One crash history per program of the shell: it restarts after a crash and stops after {@link GUEST_CRASH_LIMIT_V1} crashes within {@link GUEST_CRASH_WINDOW_MS_V1}. */
export class GuestRecoveryV1<D extends GuestRecoveryDocumentV1> {
  private readonly subjects = new Map<string, GuestSubjectV1<D>>();

  private readonly publish: (status: GuestRecoveryStatusV1) => void;
  private readonly now: () => number;

  constructor(publish: (status: GuestRecoveryStatusV1) => void, now: () => number = () => Date.now()) {
    this.publish = publish;
    this.now = now;
  }

  lost(key: string, instanceId: number, port: GuestRecoveryPortV1<D>): Promise<void> {
    const subject = this.subjects.get(key) ?? { port, instanceId, documents: [], crashes: [], attempt: 0, recovering: false };
    this.subjects.set(key, subject);
    const recovering = subject.recovering;
    Object.assign(subject, { port, instanceId, recovering: true });
    this.closeDocuments(subject, port, instanceId, recovering);
    return this.crashed(key, subject);
  }

  private closeDocuments(subject: GuestSubjectV1<D>, port: GuestRecoveryPortV1<D>, instanceId: number, keepPending: boolean): void {
    const previous = new Map(subject.documents.map(document => [document.key, document]));
    const retained = keepPending ? new Map(previous) : new Map<string, D>();
    const live = port.documents(instanceId);
    for (const document of live) {
      const earlier = previous.get(document.key);
      retained.set(document.key, {
        ...document,
        archive: document.archive ?? earlier?.archive,
        unsaved: document.unsaved || (keepPending && earlier?.unsaved === true),
      });
    }
    subject.documents = [...retained.values()];
    for (const document of live) port.close(document);
  }

  retry(key: string): Promise<void> {
    const subject = this.subjects.get(key);
    if (!subject) return Promise.resolve();
    subject.crashes = [];
    return this.restart(key, subject);
  }

  /** 🗂️ The documents of a program that waits for another try. */
  documents(key: string): readonly D[] {
    return this.subjects.get(key)?.documents ?? [];
  }

  private crashed(key: string, subject: GuestSubjectV1<D>): Promise<void> {
    const at = this.now();
    subject.crashes = [...subject.crashes.filter((crash) => at - crash < GUEST_CRASH_WINDOW_MS_V1), at];
    if (subject.crashes.length < GUEST_CRASH_LIMIT_V1) return this.restart(key, subject);
    subject.attempt += 1;
    this.announce(key, subject, "stopped");
    return Promise.resolve();
  }

  private async restart(key: string, subject: GuestSubjectV1<D>): Promise<void> {
    const { port, instanceId: previous, documents } = subject;
    const attempt = (subject.attempt += 1);
    const superseded = (): boolean => subject.attempt !== attempt;
    this.announce(key, subject, "restarting");
    let instanceId: number | undefined;
    try {
      instanceId = await port.create();
      if (superseded()) return await port.destroy(instanceId);
      port.adopt(previous, instanceId, documents.length > 0);
      subject.instanceId = instanceId;
      for (const document of documents) {
        const reopened = await port.reopen(document, instanceId);
        if (superseded()) return;
        if (!reopened) throw new Error("guest-recovery.document-not-reopened");
      }
      port.ready(instanceId);
      subject.recovering = false;
      this.announce(key, subject, "restarted");
    } catch (error) {
      if (superseded()) return;
      console.error(`[os-shell] ${key} could not be restarted`, error);
      if (instanceId !== undefined) {
        try {
          try { this.closeDocuments(subject, port, instanceId, true); }
          finally { await port.destroy(instanceId); }
        } catch (retirementError) {
          console.error(`[os-shell] ${key} could not retire its failed replacement`, retirementError);
        }
        if (superseded()) return;
      }
      await this.crashed(key, subject);
    }
  }

  private announce(key: string, subject: GuestSubjectV1<D>, phase: GuestRecoveryStatusV1["phase"]): void {
    this.publish({ key, phase, unsaved: subject.documents.some((document) => document.unsaved), archive: subject.documents.find((document) => document.archive)?.archive });
  }
}

const GUEST_RECOVERY_TEXT_V1 = {
  en: {
    restarting: "The editor stopped working and is being restarted.",
    restarted: "The editor was restarted. Your last action was not repeated.",
    unsaved: "The last change may be missing.",
    stopped: "The editor keeps stopping and was not restarted again.",
    unwritable: "Changes cannot be saved. Editing is paused until they can.",
    retry: "Try again",
    saveCopy: "Save a copy",
    downloadStored: "Download the stored file",
    preparingStored: "Preparing the stored file…",
    reload: "Reload",
    checkingSavedEdits: "Checking saved edits",
    layoutRestored: "The editor was restarted, but its windows were gone. The default layout was restored.",
  },
  de: {
    restarting: "Der Editor ist abgestürzt und wird neu gestartet.",
    restarted: "Der Editor wurde neu gestartet. Die letzte Aktion wurde nicht wiederholt.",
    unsaved: "Die letzte Änderung fehlt möglicherweise.",
    stopped: "Der Editor stürzt wiederholt ab und wurde nicht erneut gestartet.",
    unwritable: "Änderungen können nicht gespeichert werden. Die Bearbeitung ruht, bis das wieder geht.",
    retry: "Erneut versuchen",
    saveCopy: "Kopie speichern",
    downloadStored: "Gespeicherte Datei herunterladen",
    preparingStored: "Gespeicherte Datei wird vorbereitet…",
    reload: "Neu laden",
    checkingSavedEdits: "Gespeicherte Änderungen werden geprüft",
    layoutRestored: "Der Editor wurde neu gestartet, aber seine Fenster fehlten. Die Standardanordnung wurde wiederhergestellt.",
  },
} as const;

/** 🌐️ The words of the recovery notice in the person's language. */
export function guestRecoveryTextV1(locale: string): Readonly<Record<keyof (typeof GUEST_RECOVERY_TEXT_V1)["en"], string>> {
  return localizedTextsV1<keyof (typeof GUEST_RECOVERY_TEXT_V1)["en"]>(GUEST_RECOVERY_TEXT_V1, locale);
}

/** 🚧️ The write failures under which further edits would only be lost. */
export const GUEST_UNWRITABLE_FAILURES_V1: readonly string[] = ["folder-write-failed", "folder-unreadable", "edit-not-stored"];

/** 🪟️ How long after a restart the shell has to show a window before the default layout is restored. */
export const GUEST_WINDOWS_CHECK_MS_V1 = 1_000;

export type GuestEditGuardV1 = "restarting" | "stopped" | "unwritable";

/** 🛡️ Why the person may not edit now: a program that stopped or is not yet bound to its documents again, or a document that cannot be written. */
export function guestEditGuardV1(phases: readonly GuestRecoveryStatusV1["phase"][], writeFailures: readonly (string | undefined)[]): GuestEditGuardV1 | null {
  if (phases.includes("stopped")) return "stopped";
  if (phases.includes("restarting")) return "restarting";
  return writeFailures.some((failure) => failure !== undefined && GUEST_UNWRITABLE_FAILURES_V1.includes(failure)) ? "unwritable" : null;
}

/** 🪪️ Reads identities from ordinary local mutation batches; unknown shapes remain unconfirmed. */
export function guestUnwrittenMutationIdsV1(message: Uint8Array): readonly string[] | null {
  try { const parsed = parseDocumentBackboneTransportMessage(message); return parsed.kind === "batch" ? parsed.envelopes.map(envelope => envelope.mutation_id) : null; } catch { return null; }
}

type InspectReplayFramesV1 = (edits: readonly Uint8Array[]) => Promise<readonly number[]>;

function validCoveredFramesV1(indices: readonly number[], length: number): boolean {
  let previous = -1;
  for (const index of indices) {
    if (!Number.isInteger(index) || index <= previous || index >= length) return false;
    previous = index;
  }
  return true;
}

/** ✍️ Retains sent edits until every exact mutation identity is confirmed in a durable archive. */
export class GuestUnwrittenEditsV1 {
  private edits: { readonly message: Uint8Array; remaining: Set<string> | null; readonly group: string | null }[] = [];
  sent(message: Uint8Array, ids: readonly string[] | null = null): void {
    let group: string | null = null;
    if (ids === null) try { group = documentBackboneAtomicDigestV1(message); } catch {}
    this.edits.push({ message: message.slice(), remaining: ids?.length ? new Set(ids) : null, group });
  }
  bindGroup(digest: string, ids: readonly string[]): void {
    if (!ids.length) return;
    for (const edit of this.edits) if (edit.group === digest && edit.remaining === null) edit.remaining = new Set(ids);
  }
  written(ids: readonly string[]): void {
    for (const edit of this.edits) if (edit.remaining !== null) for (const id of ids) edit.remaining.delete(id);
    this.edits = this.edits.filter(edit => edit.remaining === null || edit.remaining.size > 0);
  }
  /** 🧾️ Lists only verified mutation identities still held by the local sender. */
  async covered(inspect: InspectReplayFramesV1, current: () => boolean): Promise<readonly string[]> {
    const snapshot = this.edits.slice();
    if (snapshot.length === 0 || !current()) return [];
    const covered = await inspect(snapshot.map(edit => edit.message));
    if (covered.length === 0 || !current() || !validCoveredFramesV1(covered, snapshot.length)) return [];
    const held = new Set(this.edits), ids = new Set<string>();
    for (const index of covered) {
      const edit = snapshot[index]!;
      if (held.has(edit) && edit.remaining !== null) for (const id of edit.remaining) ids.add(id);
    }
    return [...ids];
  }

  messages(): readonly Uint8Array[] { return this.edits.map(edit => edit.message); }
}

/** 🔁️ A dead instance's unwritten edits stay with their document binding until a durable archive confirms the exact replay frames it holds. */
export class GuestEditReplaysV1 {
  private readonly replays = new Map<string, { readonly edits: readonly Uint8Array[]; delivered: boolean }>();

  keep(runtimeKey: string, edits: readonly Uint8Array[]): void {
    if (edits.length) this.replays.set(runtimeKey, { edits, delivered: false });
  }

  edits(runtimeKey: string): readonly Uint8Array[] {
    return this.replays.get(runtimeKey)?.edits ?? [];
  }

  deliver(runtimeKey: string, receive: (edit: Uint8Array) => void): void {
    const replay = this.replays.get(runtimeKey);
    if (!replay || replay.delivered) return;
    replay.delivered = true;
    for (const edit of replay.edits) receive(edit);
  }

  async confirm(runtimeKey: string, inspect: InspectReplayFramesV1, current: () => boolean): Promise<void> {
    const replay = this.replays.get(runtimeKey);
    if (!replay?.delivered || !current()) return;
    const covered = await inspect(replay.edits);
    if (covered.length === 0 || !current() || this.replays.get(runtimeKey) !== replay) return;
    if (!validCoveredFramesV1(covered, replay.edits.length)) return;
    const confirmed = new Set(covered);
    const remaining = replay.edits.filter((_, index) => !confirmed.has(index));
    if (remaining.length === 0) this.replays.delete(runtimeKey);
    else this.replays.set(runtimeKey, { edits: remaining, delivered: true });
  }
}

export const guestEditReplaysV1 = new GuestEditReplaysV1();

/** 🪟️ Whether a refresh under the session key `key` starts from the program's default layout: a session not yet seeded does, the successor of a dead instance keeps what the author arranged. */
export function guestLayoutReseedsV1(seeded: string | null, carried: string | null, key: string): boolean {
  return seeded !== key && carried !== key;
}

/** 🪦️ Which instance stands for one that was lost, per owner of instance ids: what still names the old one (a notice's "Try again") resolves it here. */
export class GuestSuccessorsV1 {
  private readonly links = new WeakMap<object, Map<number, number | null>>();

  lost(owner: object, instanceId: number): void {
    this.link(owner, instanceId, null);
  }

  adopted(owner: object, previous: number, instanceId: number): void {
    this.link(owner, previous, instanceId);
  }

  /** 🔎️ The instance that now stands for `instanceId`; `null` while it is lost and nothing took its place. */
  current(owner: object, instanceId: number): number | null {
    const successor = this.links.get(owner)?.get(instanceId);
    return successor === undefined ? instanceId : successor === null ? null : this.current(owner, successor);
  }

  private link(owner: object, instanceId: number, successor: number | null): void {
    this.links.set(owner, (this.links.get(owner) ?? new Map<number, number | null>()).set(instanceId, successor));
  }
}

export const guestSuccessorsV1 = new GuestSuccessorsV1();
