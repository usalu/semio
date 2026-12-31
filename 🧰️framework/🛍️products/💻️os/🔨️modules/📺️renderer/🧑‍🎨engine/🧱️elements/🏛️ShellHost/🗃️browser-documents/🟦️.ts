/** 🗃️ What a shell without a server tells about the documents it keeps in the browser: the one state of the open document and its texts in English and German. */
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { BROWSER_DATA_DIR, isBrowserFolderPathV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

export type BrowserDocumentStateV1 = "unavailable" | "fresh" | "starting" | "saving" | "saved" | "follower" | "full" | "large" | "failed" | "elsewhere" | "diverged" | "unreadable" | "unopened" | "opening";

export type BrowserAttachmentV1<Entry> =
  | { readonly kind: "none" | "ambiguous" }
  | { readonly kind: "elsewhere"; readonly key: string; readonly entry: Entry }
  | { readonly kind: "folder"; readonly key: string; readonly entry: Entry; readonly path: string };

/** 📎️ Resolve one browser folder even alongside a remote attachment. Never choose by insertion order. */
export function browserDocumentAttachmentV1<Entry extends Readonly<{ persistenceBindings: readonly Readonly<{ kind: string; path?: string }>[] }>>(attachments: readonly (readonly [string, Entry])[]): BrowserAttachmentV1<Entry> {
  let folder: BrowserAttachmentV1<Entry> | undefined;
  for (const [key, entry] of attachments) {
    for (const { kind, path } of entry.persistenceBindings) {
      if (kind !== "folder" || path === undefined || !isBrowserFolderPathV1(path)) continue;
      if (folder) return { kind: "ambiguous" };
      folder = { kind: "folder", key, entry, path };
    }
  }
  if (folder) return folder;
  if (attachments.length > 1) return { kind: "ambiguous" };
  const attached = attachments[0];
  return attached ? { kind: "elsewhere", key: attached[0], entry: attached[1] } : { kind: "none" };
}

/** 🚦️ One state from the acknowledged save, whether this tab writes the document and whether the program really holds it. */
export function browserDocumentStateV1(input: Readonly<{ available: boolean; attached: boolean; status: ArtifactSyncStatus | null; writer: boolean | null; unopened: boolean; opening: boolean }>): BrowserDocumentStateV1 {
  const { available, attached, status, writer, unopened, opening } = input;
  if (!available) return "unavailable";
  if (!attached) return "fresh";
  const code = status?.writeFailure?.code;
  if (code === "folder-unreadable") return "unreadable";
  if (unopened) return "unopened";
  if (opening) return "opening";
  if (code === "quota-exceeded") return "full";
  if (code === "document-too-large") return "large";
  if (code === "open-elsewhere") return "elsewhere";
  if (code === "external-divergence") return "diverged";
  if (code !== undefined) return "failed";
  if (status === null) return "starting";
  if (writer === false && status.pendingMutations === 0) return "follower";
  return status.persisted && status.pendingMutations === 0 ? "saved" : "saving";
}

type BrowserReopensV1 = ReadonlyMap<string, Readonly<{ request: number; state: "pending" | "missed" }>>;

/** 🗝️ A document may open in more than one live instance of the same editor. */
export function browserReopenOwnerV1(program: string, document: string): string {
  return JSON.stringify([program, document]);
}

/** 🔄️ A new attempt replaces its predecessor. Only its own completion may clear it. */
export function nextBrowserReopensV1(current: BrowserReopensV1, owner: string, request: number, attached: boolean | null): BrowserReopensV1 {
  if (attached !== null && current.get(owner)?.request !== request) return current;
  const next = new Map(current);
  if (attached) next.delete(owner);
  else next.set(owner, { request, state: attached === null ? "pending" : "missed" });
  return next;
}

/** 📪️ The state to show for a document that is not attached: a tab that only followed another one and lost the document holds an older copy, and a remembered saved document is being opened until that attempt ended without it (`missed`). */
export function browserShownStateV1(state: BrowserDocumentStateV1, reopening: "pending" | "missed" | null, followed: boolean): BrowserDocumentStateV1 {
  if (state !== "fresh") return state;
  return followed ? "diverged" : reopening === "missed" ? "unopened" : reopening === "pending" ? "opening" : state;
}

/** 🔐️ Whether this browser keeps anything for this page: a browser that blocks site data throws on the very access. */
export function browserStorageUsableV1(scope: object = globalThis): boolean {
  try {
    const { indexedDB, localStorage } = scope as { indexedDB?: unknown; localStorage?: unknown };
    return indexedDB !== undefined && localStorage !== undefined;
  } catch {
    return false;
  }
}

/** 📥️ Whether the backup must be taken from the program, because the browser does not hold what is on screen. */
export function browserBackupIsLiveV1(state: BrowserDocumentStateV1): boolean {
  return state === "saving" || state === "full" || state === "large" || state === "failed" || state === "elsewhere" || state === "diverged";
}

/** 🧮️ How many changes a document's history holds: its own edits and those made in the documents it embeds. */
export function documentChangeCountV1(history: Readonly<{ editCount: number; entries: Readonly<Record<string, Readonly<{ mutations?: readonly Readonly<{ store?: string }>[] }>>> }>): number {
  return Object.values(history.entries).reduce((count, entry) => count + (entry.mutations ?? []).filter((mutation) => mutation.store !== undefined).length, history.editCount);
}

/** ✏️ Calls `edited` once, at the first change of the document's edit log, embedded documents included, after the person touched the page: what loaded before that is the program's own start, not an edit. */
export function watchFirstDocumentEditV1(port: Readonly<{ input: Pick<EventTarget, "addEventListener" | "removeEventListener">; changeCount: () => number; subscribe: (listener: () => void) => () => void; edited: () => void }>): () => void {
  let baseline: number | null = null, done = false;
  const arm = (): void => {
    baseline ??= port.changeCount();
  };
  const unsubscribe = port.subscribe(() => {
    if (done || baseline === null || port.changeCount() === baseline) return;
    done = true;
    port.edited();
  });
  const events = ["pointerdown", "keydown", "drop"] as const;
  for (const event of events) port.input.addEventListener(event, arm, true);
  return () => {
    for (const event of events) port.input.removeEventListener(event, arm, true);
    unsubscribe();
  };
}

/** 🧭️ Where in its history a document stands: the alternative and the checkpoint it shows. */
export function documentPositionV1(history: Readonly<{ activeAlternativeId: string | undefined; currentCheckpointId: string | undefined }>): string {
  return JSON.stringify([history.activeAlternativeId ?? null, history.currentCheckpointId ?? null]);
}

/** 🧭️ Calls `moved` whenever the document shows another position. Moving is no edit, so nothing else asks for a save, and a reload
 * would open the document where it stood at its last edit. */
export function watchDocumentPositionV1(port: Readonly<{ position: () => string; subscribe: (listener: () => void) => () => void; moved: () => void }>): () => void {
  let shown = port.position();
  return port.subscribe(() => {
    const position = port.position();
    if (position === shown) return;
    shown = position;
    port.moved();
  });
}

/** 🤫️ Defers attachment while a transfer is active, then calls `ended` after the last transfer settles. */
export function whenTransfersEndV1(running: Readonly<{ current: Readonly<{ size: number }> }>, listeners: Readonly<{ current: Set<() => void> }>, ended: () => void): (() => void) | undefined {
  if (running.current.size === 0) return undefined;
  const listener = (): void => {
    if (running.current.size > 0) return;
    listeners.current.delete(listener);
    ended();
  };
  listeners.current.add(listener);
  return () => void listeners.current.delete(listener);
}

/** 🚪️ Whether leaving the page now would lose something: a change that is pending, failed or cannot be saved. `edited` says whether the person changed the document at all. */
export function browserWouldLoseV1(state: BrowserDocumentStateV1, edited: boolean): boolean {
  if (state === "saved" || state === "follower" || state === "opening") return false;
  if (state === "saving" || state === "full" || state === "large" || state === "failed" || state === "elsewhere" || state === "diverged") return true;
  return edited;
}

/** 📁️ The data folder of this shell: the configured one, else the browser's when there is no hub. A browser folder exists only
 * while the browser keeps something, so that a shell with blocked storage edits unsaved instead of failing to write. */
export function shellDataDirV1(configured: string | undefined, hubConfigured: boolean, storage: boolean): string | undefined {
  const dataDir = configured ?? (hubConfigured ? undefined : BROWSER_DATA_DIR);
  return dataDir !== undefined && !storage && isBrowserFolderPathV1(dataDir) ? undefined : dataDir;
}

/** 🏝️ Whether this shell has nowhere but the browser to keep a document: no hub, no host shell, and the browser data folder or no browser storage at all. */
export function browserOnlyShellV1(input: Readonly<{ hostMode: boolean; hubConfigured: boolean; dataDir: string | undefined; storage: boolean }>): boolean {
  if (input.hostMode || input.hubConfigured) return false;
  return input.dataDir === undefined ? !input.storage : isBrowserFolderPathV1(input.dataDir);
}

/** 📭️ Below this archive size a document holds nothing but its own start: any picture, model or sizeable work is far larger. */
export const BROWSER_DOCUMENT_EMPTY_BYTES_V1 = 4096;

/** 📚️ The saved documents worth listing: the renamed ones and those that hold something. */
export function browserListedDocumentsV1<T extends Readonly<{ name: string | null; bytes: number }>>(documents: readonly T[]): readonly T[] {
  return documents.filter((document) => document.name !== null || document.bytes >= BROWSER_DOCUMENT_EMPTY_BYTES_V1);
}

/** ⚖️ The size of a saved document in the reader's notation, to tell unnamed documents apart. */
export function browserDocumentSizeTextV1(bytes: number, locale: string): string {
  const large = bytes >= 1_000_000;
  return new Intl.NumberFormat(locale, { style: "unit", unit: large ? "megabyte" : "kilobyte", maximumFractionDigits: large ? 1 : 0 }).format(bytes / (large ? 1_000_000 : 1_000));
}

type Copy = Readonly<Record<"en" | "de", string>>;

export const BROWSER_DOCUMENT_STATE_TEXT_V1: Readonly<Record<BrowserDocumentStateV1, Copy>> = {
  unavailable: { en: "This browser window cannot save documents, for example a private window. Changes are lost when you close it. Download a backup.", de: "Dieses Browserfenster kann keine Dokumente speichern, zum Beispiel ein privates Fenster. Änderungen gehen beim Schließen verloren. Laden Sie eine Sicherung herunter." },
  fresh: { en: "Not saved yet: saving starts with your first change.", de: "Noch nicht gespeichert: Gespeichert wird ab Ihrer ersten Änderung." },
  starting: { en: "Preparing browser storage…", de: "Browserspeicher wird vorbereitet…" },
  saving: { en: "Saving in this browser…", de: "Wird in diesem Browser gespeichert…" },
  saved: { en: "Saved in this browser.", de: "In diesem Browser gespeichert." },
  follower: { en: "Also open in another tab, which saves it. This tab follows.", de: "Auch in einem anderen Tab geöffnet, der speichert. Dieser Tab folgt." },
  full: { en: "Browser storage is full. Your latest changes are not saved. Download a backup, then delete documents you no longer need.", de: "Der Browserspeicher ist voll. Ihre letzten Änderungen sind nicht gespeichert. Laden Sie eine Sicherung herunter und löschen Sie nicht mehr benötigte Dokumente." },
  large: { en: "This document is too large to save. The last saved state is kept; later changes are not. Keep this page open, export the results and go on in a new document.", de: "Dieses Dokument ist zu groß zum Speichern. Der zuletzt gespeicherte Stand bleibt erhalten, spätere Änderungen nicht. Lassen Sie diese Seite geöffnet, exportieren Sie die Ergebnisse und arbeiten Sie in einem neuen Dokument weiter." },
  failed: { en: "Saving in this browser failed. Your latest changes are not saved. Download a backup.", de: "Das Speichern in diesem Browser ist fehlgeschlagen. Ihre letzten Änderungen sind nicht gespeichert. Laden Sie eine Sicherung herunter." },
  elsewhere: { en: "Another tab saves this document. Changes made here are not saved. Close the other tab, or download a backup.", de: "Ein anderer Tab speichert dieses Dokument. Hier vorgenommene Änderungen werden nicht gespeichert. Schließen Sie den anderen Tab oder laden Sie eine Sicherung herunter." },
  diverged: { en: "The saved copy changed in another tab. Changes made here are not saved. Download a backup, then reload.", de: "Die gespeicherte Fassung wurde in einem anderen Tab geändert. Hier vorgenommene Änderungen werden nicht gespeichert. Laden Sie eine Sicherung herunter und laden Sie die Seite neu." },
  unreadable: { en: "The saved copy cannot be read, perhaps because a newer version of the program saved it. It stays unchanged; download it.", de: "Die gespeicherte Fassung kann nicht gelesen werden, vielleicht weil eine neuere Programmversion sie gespeichert hat. Sie bleibt unverändert; laden Sie sie herunter." },
  opening: { en: "Opening your saved document…", de: "Ihr gespeichertes Dokument wird geöffnet…" },
  unopened: { en: "The saved document could not be opened. It stays unchanged; download it or start a new document. What you see now is not saved.", de: "Das gespeicherte Dokument konnte nicht geöffnet werden. Es bleibt unverändert; laden Sie es herunter oder beginnen Sie ein neues Dokument. Was Sie jetzt sehen, wird nicht gespeichert." },
};

export const BROWSER_DOCUMENT_LABELS_V1 = {
  renameFailed: { en: "The document could not be renamed.", de: "Das Dokument konnte nicht umbenannt werden." },
  removeFailed: { en: "The document could not be deleted.", de: "Das Dokument konnte nicht gelöscht werden." },
  downloadFailed: { en: "The backup could not be downloaded.", de: "Die Sicherung konnte nicht heruntergeladen werden." },
  region: { en: "Documents in this browser", de: "Dokumente in diesem Browser" },
  menu: { en: "Document actions", de: "Dokumentaktionen" },
  list: { en: "Saved documents ({count})", de: "Gespeicherte Dokumente ({count})" },
  create: { en: "New document", de: "Neues Dokument" },
  backup: { en: "Download backup", de: "Sicherung herunterladen" },
  open: { en: "Open", de: "Öffnen" },
  current: { en: "open", de: "geöffnet" },
  retry: { en: "Try again", de: "Erneut versuchen" },
  reopen: { en: "Reopen last document", de: "Letztes Dokument wieder öffnen" },
  forget: { en: "Forget saved copy", de: "Gespeicherte Kopie vergessen" },
  rename: { en: "Rename", de: "Umbenennen" },
  name: { en: "Name", de: "Name" },
  keep: { en: "Save name", de: "Namen speichern" },
  cancel: { en: "Cancel", de: "Abbrechen" },
  remove: { en: "Delete", de: "Löschen" },
  confirm: { en: "Delete “{name}” from this browser? This cannot be undone.", de: "„{name}“ aus diesem Browser löschen? Das lässt sich nicht rückgängig machen." },
  unnamed: { en: "Document of {date}", de: "Dokument vom {date}" },
  held: { en: "“{name}” is open in another tab and was not deleted.", de: "„{name}“ ist in einem anderen Tab geöffnet und wurde nicht gelöscht." },
  evictable: { en: "The browser may delete saved documents when storage runs low; a private window deletes them when it closes. Keep backups of important work.", de: "Der Browser kann gespeicherte Dokumente löschen, wenn der Speicher knapp wird; ein privates Fenster löscht sie beim Schließen. Sichern Sie wichtige Arbeit zusätzlich." },
  discard: { en: "Changes that are not saved will be lost.", de: "Nicht gespeicherte Änderungen gehen verloren." },
  proceed: { en: "Continue", de: "Fortfahren" },
  unavailable: { en: "The list of saved documents cannot be read.", de: "Die Liste der gespeicherten Dokumente kann nicht gelesen werden." },
} as const satisfies Readonly<Record<string, Copy>>;

const failureListeners = new Set<() => void>();
let failedClient: string | null = null;

/** 🧯️ The open instance whose document could not be kept open, so the shell shows the failed state instead of an opening that never ends. */
export const browserDocumentFailureV1 = Object.freeze({
  report(clientInstanceId: string | null): void {
    failedClient = clientInstanceId;
    for (const listener of failureListeners) listener();
  },
  failed: (): string | null => failedClient,
  subscribe(listener: () => void): () => void {
    failureListeners.add(listener);
    return () => void failureListeners.delete(listener);
  },
});
