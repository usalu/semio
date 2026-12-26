/** 🗃️ What a shell without a server tells about the documents it keeps in the browser: the one state of the open document and its en + de copy. */
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { isBrowserFolderPathV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

export type BrowserDocumentStateV1 = "unavailable" | "fresh" | "starting" | "saving" | "saved" | "follower" | "full" | "large" | "failed" | "elsewhere" | "diverged" | "unreadable" | "unopened" | "opening";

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
  if (writer === false) return "follower";
  return status.persisted && status.pendingMutations === 0 ? "saved" : "saving";
}

/** 📪️ The state to show for a document that is not attached: a tab that only followed another one and lost the document holds an older copy, and a saved document that is remembered could not be opened. */
export function browserShownStateV1(state: BrowserDocumentStateV1, remembered: boolean, followed: boolean): BrowserDocumentStateV1 {
  if (state !== "fresh") return state;
  return followed ? "diverged" : remembered ? "unopened" : state;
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

/** 🤫️ Calls `ended` once no file transfer is running any more. A document is attached only then: attaching under a running
 * import changes the document beneath it, and the program refuses the files that are still to come. */
export function whenTransfersEndV1(running: Readonly<{ current: Readonly<{ size: number }> }>, listeners: Readonly<{ current: Set<() => void> }>, ended: () => void): () => void {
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

/** 🏝️ Whether this shell has nowhere but the browser to keep a document: no hub, no host shell, and the browser data folder or no browser storage at all. */
export function browserOnlyShellV1(input: Readonly<{ hostMode: boolean; hubConfigured: boolean; dataDir: string | undefined; storage: boolean }>): boolean {
  if (input.hostMode || input.hubConfigured) return false;
  return input.dataDir === undefined ? !input.storage : isBrowserFolderPathV1(input.dataDir);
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
  region: { en: "Documents in this browser", de: "Dokumente in diesem Browser" },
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
