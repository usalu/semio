/** 🛟️ What a shell without a server does when its program stops: which document was open, whether that document stops the program again and again, the last copy that worked, and the en + de copy. */

import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import type { DocumentArchivePack, OwnedDocumentMemberPackEntry } from "@semio-tech/framework/wire-contracts";
import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import { isBrowserFolderPathV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

export type RecoveryDocumentV1 = Readonly<{ key: string; path: string; documentId: string }>;
/** 💥️ One stop of the program: when, how long after the page had started, and whether the document was still on its way in. */
export type RecoveryStopV1 = Readonly<{ atMs: number; pageMs: number; opening: boolean }>;
export type RecoveryStorageV1 = Pick<Storage, "getItem" | "setItem" | "removeItem">;
/** 🗝️ Acquires browser recovery preferences when the browser permits access. */
export function recoveryStorageV1(kind: "localStorage" | "sessionStorage"): RecoveryStorageV1 | undefined {
  try { return globalThis[kind]; } catch { return undefined; }
}

/** 🧺️ The last copy of each document that was open and healthy. */
export type RecoveryCopiesV1 = Readonly<{
  read(key: string): Promise<Uint8Array | undefined>;
  write(key: string, archive: Uint8Array): Promise<void>;
}>;

const DOCUMENT_KEY = "semio.recovery.document";
const STOPS_KEY = "semio.recovery.stops";
const RESTORE_KEY = "semio.recovery.restore";

/** ⏱️ A stop this soon after the page started is the document's doing: opening it was enough. */
export const RECOVERY_EARLY_STOP_MS = 60_000;
/** 🕰️ Early stops older than this no longer count. */
export const RECOVERY_WINDOW_MS = 600_000;
/** 🌿️ How long the program has to go on after a saved state for its copy to count as one that works; copies are taken at this pace. */
export const RECOVERY_HEALTHY_MS = 20_000;

const read = <T>(storage: RecoveryStorageV1 | undefined, key: string): T | null => {
  try {
    const text = storage?.getItem(key) ?? null;
    return text === null ? null : (JSON.parse(text) as T);
  } catch {
    return null;
  }
};

export const rememberRecoveryDocumentV1 = (storage: RecoveryStorageV1, document: RecoveryDocumentV1): void => storage.setItem(DOCUMENT_KEY, JSON.stringify(document));
export const recoveryDocumentV1 = (storage: RecoveryStorageV1 | undefined): RecoveryDocumentV1 | null => read<RecoveryDocumentV1>(storage, DOCUMENT_KEY);
export const noteRecoveryStopV1 = (storage: RecoveryStorageV1, stop: RecoveryStopV1): void => storage.setItem(STOPS_KEY, JSON.stringify([...(read<RecoveryStopV1[]>(storage, STOPS_KEY) ?? []), stop].slice(-8)));
export const forgetRecoveryStopsV1 = (storage: RecoveryStorageV1): void => storage.removeItem(STOPS_KEY);
export const askRecoveryRestoreV1 = (storage: RecoveryStorageV1, key: string): void => storage.setItem(RESTORE_KEY, JSON.stringify(key));
export const recoveryRestoreV1 = (storage: RecoveryStorageV1): string | null => read<string>(storage, RESTORE_KEY);
export const settleRecoveryRestoreV1 = (storage: RecoveryStorageV1): void => storage.removeItem(RESTORE_KEY);

/** 🔁️ Whether opening the document stops the program again and again: two early stops in a row, both recent. */
export function recoveryRepeatsV1(storage: RecoveryStorageV1 | undefined, nowMs: number): boolean {
  const last = (read<RecoveryStopV1[]>(storage, STOPS_KEY) ?? []).slice(-2);
  return last.length === 2 && last.every((stop) => stop.pageMs <= RECOVERY_EARLY_STOP_MS && nowMs - stop.atMs <= RECOVERY_WINDOW_MS);
}

export const BROWSER_RECOVERY_TEXT_V1 = {
  title: { en: "The editor stopped", de: "Der Editor wurde beendet" },
  once: { en: "Everything that was reported as saved is kept in this browser. Restart to open it again.", de: "Alles, was als gespeichert gemeldet wurde, ist in diesem Browser erhalten. Starten Sie neu, um es wieder zu öffnen." },
  stoppedOpening: { en: "Opening this document stops the editor.", de: "Beim Öffnen dieses Dokuments wird der Editor beendet." },
  stoppedTwice: { en: "The editor stopped twice within a few minutes.", de: "Der Editor wurde innerhalb weniger Minuten zweimal beendet." },
  stoppedSeveral: { en: "The editor stopped several times within a few minutes.", de: "Der Editor wurde innerhalb weniger Minuten mehrmals beendet." },
  kept: { en: "Your saved document stays unchanged. You can restart, download it or start a new document.", de: "Ihr gespeichertes Dokument bleibt unverändert. Sie können neu starten, es herunterladen oder ein neues Dokument beginnen." },
  keptRestorable: { en: "Your saved document stays unchanged. Download it, start a new document, or open the last state that worked.", de: "Ihr gespeichertes Dokument bleibt unverändert. Laden Sie es herunter, beginnen Sie ein neues Dokument oder öffnen Sie den letzten funktionierenden Stand." },
  restart: { en: "Restart", de: "Neu starten" },
  restore: { en: "Open last working state", de: "Letzten funktionierenden Stand öffnen" },
  restoreFailed: { en: "Could not open the last working state. Reload to try again.", de: "Der letzte funktionierende Stand konnte nicht geöffnet werden. Laden Sie die Seite erneut, um es noch einmal zu versuchen." },
  backup: { en: "Download backup", de: "Sicherung herunterladen" },
  backupIncomplete: { en: "The backup was saved without some images.", de: "Die Sicherung wurde ohne einige Bilder gespeichert." },
  backupFailed: { en: "The backup could not be saved.", de: "Die Sicherung konnte nicht gespeichert werden." },
  backupLatest: { en: "Download the latest state ({time})", de: "Neuesten Stand herunterladen ({time})" },
  backupEarlier: { en: "The latest state cannot be read: download the one before ({time})", de: "Der neueste Stand ist nicht lesbar: den vorherigen herunterladen ({time})" },
  restoreOpened: { en: "Restore the last state that opened ({time})", de: "Letzten geöffneten Stand wiederherstellen ({time})" },
  create: { en: "New document", de: "Neues Dokument" },
} as const satisfies Readonly<Record<string, Readonly<Record<"en" | "de", string>>>>;

/** 🪧️ What the panel of a stopped program says: opening is blamed only when the last two recent stops both came while opening. */
export function recoveryStoppedTextV1(storage: RecoveryStorageV1 | undefined, nowMs: number, restorable: boolean, locale: string): string {
  const text = (key: keyof typeof BROWSER_RECOVERY_TEXT_V1) => localizedLabelTextV1(BROWSER_RECOVERY_TEXT_V1[key], locale);
  const recent = (read<RecoveryStopV1[]>(storage, STOPS_KEY) ?? []).filter((stop) => nowMs - stop.atMs <= RECOVERY_WINDOW_MS);
  if (recent.length < 2) return text("once");
  const lead = recent.slice(-2).every((stop) => stop.opening) ? "stoppedOpening" : recent.length === 2 ? "stoppedTwice" : "stoppedSeveral";
  return `${text(lead)} ${text(restorable ? "keptRestorable" : "kept")}`;
}

/** 🧭️ What opening is busy with: reading the saved records, rebuilding the model from them, or drawing it. */
export type OpeningPhaseV1 = "reading" | "rebuilding" | "drawing";

/** ⏳️ A document on its way in, with the program's own counters and when they last moved. */
export type OpeningProgressV1 = Readonly<{ kind: "loading"; documentId: string; phase: OpeningPhaseV1; completed: number; total: number; startedAtMs: number; movedAtMs: number; original: Uint8Array | null; steps: number | null; cancel?: (() => void) | undefined; cancelling?: boolean; attempt?: number }>;

/** 📖️ What the screen may show of a saved document: nothing until its load has ended whole, and the choices when it did not. */
export type DocumentOpeningV1 = OpeningProgressV1 | Readonly<{ kind: "failed"; documentId: string; original: Uint8Array }> | null;

/** ⌛️ Without any movement of the counters for this long, the person is asked. */
export const OPENING_STALL_MS = 60_000;

type Members = Pick<DocumentArchivePack, "members">;

function memberNameV1({ reference, owner }: OwnedDocumentMemberPackEntry): string {
  const { parent } = owner;
  return JSON.stringify([
    reference.artifact_id, reference.artifact_kind, reference.standard, reference.subset,
    parent.artifact_id, parent.artifact_kind, parent.standard, parent.subset, owner.slot, owner.child_id,
  ]);
}

/** 🧮️ Whether the program holds every member the saved archive names. */
export function documentLoadedWholeV1(saved: Members, held: Members | null): boolean {
  if (held === null) return false;
  const present = new Set(held.members.map(memberNameV1));
  return saved.members.every((member) => present.has(memberNameV1(member)));
}

/** 🫥️ Whether attaching a document reads it into its program, which is covered from then on: only a browser folder does, and
 * not into a program that already holds the document, for which no load ever ends the cover. */
export const openingCoversDocumentV1 = (bindings: readonly PersistenceBinding[], programHoldsDocument: boolean): boolean =>
  !programHoldsDocument && bindings.some((binding) => binding.kind === "folder" && isBrowserFolderPathV1(binding.path));

/** 🔁️ How often a load that failed without any fault of the document runs again before the person is asked. */
export const OPENING_RETRIES = 2;
/** ⏸️ How long the program may settle before a load runs again. */
export const OPENING_RETRY_PAUSE_MS = 500;

/** 🩺️ Whether the program marked the failure as its own turn's: the same load may simply run again. */
export const documentLoadRetryableV1 = (error: unknown): boolean => (error as { fault?: { retryable?: unknown } | null } | null)?.fault?.retryable === true;

/** 🔁️ Runs a load again while its failure is retryable, telling each attempt; every other failure ends it at once. */
export async function retriedDocumentLoadV1<Loaded>(load: () => Promise<Loaded>, retrying: (attempt: number) => void, pause: () => Promise<void> = () => new Promise((resolve) => setTimeout(resolve, OPENING_RETRY_PAUSE_MS))): Promise<Loaded> {
  for (let attempt = 1; ; attempt++) {
    try {
      return await load();
    } catch (error) {
      if (attempt > OPENING_RETRIES || !documentLoadRetryableV1(error)) throw error;
      retrying(attempt);
      await pause();
    }
  }
}

/** 🚪️ The state of the one saved document this page is opening; a failure stays held until the opening is explicitly released. */
export function createDocumentOpeningV1(now: () => number = Date.now) {
  let state: DocumentOpeningV1 = null;
  const listeners = new Set<() => void>();
  const publish = (next: DocumentOpeningV1): void => {
    state = next;
    for (const listener of [...listeners]) listener();
  };
  const step = (documentId: string, change: Partial<Pick<OpeningProgressV1, "phase" | "completed" | "total" | "original" | "steps" | "cancel" | "attempt">>): void => {
    if (state?.kind === "failed") return;
    const at = now();
    const before: OpeningProgressV1 = state?.documentId === documentId ? state : { kind: "loading", documentId, phase: "reading", completed: 0, total: 0, startedAtMs: at, movedAtMs: at, original: null, steps: null };
    const next = { ...before, ...change };
    const moved = next.phase !== before.phase || next.attempt !== before.attempt || next.completed !== before.completed || next.total !== before.total;
    publish(moved ? { ...next, movedAtMs: at } : next);
  };
  return {
    get: (): DocumentOpeningV1 => state,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    /** ✋️ Whether nothing may be written to this document: it is loading or it did not load whole. */
    held: (documentId: string): boolean => state !== null && state.documentId === documentId,
    /** 📖️ The document is being opened; `saved` names what is known of the saved bytes. */
    loading: (documentId: string, saved: Partial<Pick<OpeningProgressV1, "original" | "steps" | "cancel">> = {}): void => step(documentId, saved),
    /** 🔢️ The program's own counters; once all records are read it rebuilds the model from them. */
    counted: (documentId: string, completed: number, total: number): void => step(documentId, { completed, total, phase: total > 0 && completed >= total ? "rebuilding" : "reading" }),
    drawing: (documentId: string): void => step(documentId, { phase: "drawing" }),
    /** 🔁️ The load runs again; its counters start over. */
    retrying: (documentId: string, attempt: number): void => step(documentId, { attempt, phase: "reading", completed: 0, total: 0 }),
    cancel: (): void => {
      if (state?.kind !== "loading" || state.cancelling || state.cancel === undefined) return;
      const cancel = state.cancel;
      publish({ ...state, cancelling: true });
      cancel();
    },
    disarm: (documentId: string, cancel: () => void): void => {
      if (state?.kind === "loading" && state.documentId === documentId && state.cancel === cancel) publish({ ...state, cancel: undefined });
    },
    keepWaiting: (): void => {
      if (state?.kind === "loading") publish({ ...state, movedAtMs: now() });
    },
    failed: (documentId: string, original: Uint8Array): void => publish({ kind: "failed", documentId, original }),
    opened: (documentId: string): void => {
      if (state?.kind === "loading" && state.documentId === documentId) publish(null);
    },
    /** 🔓️ Drops the old opening after its replacement was successfully attached. */
    released: (documentId: string): void => {
      if (state?.documentId === documentId) publish(null);
    },
  };
}

export const documentOpeningV1 = createDocumentOpeningV1();

export const DOCUMENT_OPENING_TEXT_V1 = {
  reading: { en: "Reading your document", de: "Ihr Dokument wird gelesen" },
  records: { en: "Reading records: {done} so far", de: "Datensätze werden gelesen: bisher {done}" },
  rebuilding: { en: "Rebuilding the model", de: "Das Modell wird neu aufgebaut" },
  retrying: { en: "Trying again ({attempt} of {retries}): {phase}", de: "Neuer Versuch ({attempt} von {retries}): {phase}" },
  drawing: { en: "Drawing", de: "Wird gezeichnet" },
  seconds: { en: "{seconds} s", de: "{seconds} s" },
  steps: { en: "{steps} steps", de: "{steps} Schritte" },
  slow: { en: "This takes unusually long.", de: "Das dauert ungewöhnlich lange." },
  keep: { en: "Keep waiting", de: "Weiter warten" },
  cancel: { en: "Cancel", de: "Abbrechen" },
  cancelling: { en: "Cancelling opening…", de: "Öffnen wird abgebrochen…" },
  title: { en: "This document could not be opened completely", de: "Dieses Dokument konnte nicht vollständig geöffnet werden" },
  body: { en: "Your saved document stays unchanged in this browser. Download it, try again, or start a new document.", de: "Ihr gespeichertes Dokument bleibt unverändert in diesem Browser. Laden Sie es herunter, versuchen Sie es erneut oder beginnen Sie ein neues Dokument." },
  again: { en: "Try again", de: "Erneut versuchen" },
} as const satisfies Readonly<Record<string, Readonly<Record<"en" | "de", string>>>>;

/** 🗣️ The phase in plain words, with the record counters while they run. */
export function openingPhaseTextV1(state: OpeningProgressV1, locale: string): string {
  const part = state.phase !== "reading" ? state.phase : state.total > 0 ? "records" : "reading";
  const written = (language: "en" | "de") => {
    const phase = DOCUMENT_OPENING_TEXT_V1[part][language].replace("{done}", new Intl.NumberFormat(language).format(state.completed));
    return state.attempt ? DOCUMENT_OPENING_TEXT_V1.retrying[language].replace("{attempt}", String(state.attempt)).replace("{retries}", String(OPENING_RETRIES)).replace("{phase}", phase) : phase;
  };
  return localizedLabelTextV1({ en: written("en"), de: written("de") }, locale);
}

const STEPS_KEY = "semio.recovery.steps.";

/** 🔢️ Remembers how many steps a saved document holds, so that opening it can say so. */
export const rememberDocumentStepsV1 = (storage: RecoveryStorageV1, documentId: string, steps: number): void => storage.setItem(STEPS_KEY + documentId, String(steps));
export const documentStepsV1 = (storage: RecoveryStorageV1, documentId: string): number | null => Number(storage.getItem(STEPS_KEY + documentId)) || null;
