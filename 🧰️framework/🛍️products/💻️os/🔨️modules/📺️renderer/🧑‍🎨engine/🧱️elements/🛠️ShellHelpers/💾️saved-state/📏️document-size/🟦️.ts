/** 📏️ How full a saved document is. Its archive holds the content and the whole history, so it only grows. */
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS } from "../../../🏛️ShellHost/🎚️shell-model/🟦️.tsx";
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

export { archiveExcessV1, encodedArchiveExcessV1, encodeSavableArchiveV1, SAVED_DOCUMENT_MAXIMUM_BYTES_V1, type ArchiveExcessV1 } from "./🧮️archive.ts";
import { SAVED_DOCUMENT_MAXIMUM_BYTES_V1, type ArchiveExcessV1 } from "./🧮️archive.ts";

export const DOCUMENT_TOO_LARGE_LABELS_V1 = {
  document: { en: "It takes {size}; a document can be at most {limit}.", de: "Es belegt {size}; ein Dokument darf höchstens {limit} groß sein." },
  member: { en: "A part of it takes {size}; a part can be at most {limit}.", de: "Ein Teil davon belegt {size}; ein Teil darf höchstens {limit} groß sein." },
  kept: { en: "“{file}” was not saved; what was saved before is unchanged.", de: "„{file}“ wurde nicht gespeichert; früher Gespeichertes bleibt unverändert." },
  export: { en: "Not exported, because the file could not be opened again. Export the content in its file format (for example IFC) instead.", de: "Nicht exportiert, weil sich die Datei nicht mehr öffnen ließe. Exportieren Sie den Inhalt stattdessen in seinem Dateiformat (zum Beispiel IFC)." },
  import: { en: "“{file}” was not opened.", de: "„{file}“ wurde nicht geöffnet." },
  converted: { en: "Converted, “{file}” is too large to be saved. You can view it read-only; nothing of it is saved, the file itself stays unchanged.", de: "Umgewandelt ist „{file}“ zu groß zum Speichern. Sie können es schreibgeschützt ansehen; davon wird nichts gespeichert, die Datei selbst bleibt unverändert." },
  viewOnly: { en: "“{file}” is open read-only and is not saved.", de: "„{file}“ ist schreibgeschützt geöffnet und wird nicht gespeichert." },
  refused: { en: "This document is open read-only, because it is too large to be saved.", de: "Dieses Dokument ist schreibgeschützt geöffnet, weil es zu groß zum Speichern ist." },
  title: { en: "Too large to save", de: "Zu groß zum Speichern" },
  view: { en: "View read-only", de: "Schreibgeschützt ansehen" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const;

/** 🏷️ One part of {@link DOCUMENT_TOO_LARGE_LABELS_V1} in the shell locale. */
export function documentTooLargeLabelV1(part: keyof typeof DOCUMENT_TOO_LARGE_LABELS_V1, file: string, locale: string): string {
  return localizedLabelTextV1(DOCUMENT_TOO_LARGE_LABELS_V1[part], locale).replaceAll("{file}", file);
}

function sizeTextV1(bytes: number, locale: string, round: (value: number) => number): string {
  const mebi = bytes >= 1024 * 1024;
  const value = round((bytes * 100) / (mebi ? 1024 * 1024 : 1024)) / 100;
  return `${new Intl.NumberFormat(locale, { maximumFractionDigits: 2 }).format(value)} ${mebi ? "MiB" : "KiB"}`;
}

/** 📐️ How large the archive is, rounded up, and what the limit is, rounded down. */
export function documentTooLargeReasonV1(excess: ArchiveExcessV1, locale: string): string {
  const written = (language: "en" | "de") => {
    const numbers = locale.toLowerCase().split(/[-_]/u)[0] === language ? locale : language;
    return DOCUMENT_TOO_LARGE_LABELS_V1[excess.part][language]
      .replaceAll("{size}", sizeTextV1(excess.bytes, numbers, Math.ceil))
      .replaceAll("{limit}", sizeTextV1(excess.maximumBytes, numbers, Math.floor));
  };
  return localizedLabelTextV1({ en: written("en"), de: written("de") }, locale);
}

/** 🗣️ What did not happen, then {@link documentTooLargeReasonV1}. */
export function documentTooLargeTextV1(action: "kept" | "export" | "import" | "converted", excess: ArchiveExcessV1, file: string, locale: string): string {
  return `${documentTooLargeLabelV1(action, file, locale)} ${documentTooLargeReasonV1(excess, locale)}`;
}

/** 📣️ Shows {@link documentTooLargeTextV1} after the caller's own generic refusal, so that it is the notice that stays. */
export function tellDocumentTooLargeV1(action: "kept" | "export" | "import", excess: ArchiveExcessV1, file: string, locale: Readonly<{ current: string }>, show: Readonly<{ current: (message: string, kind: "error", code: string) => void }>): void {
  setTimeout(() => show.current(documentTooLargeTextV1(action, excess, file, locale.current), "error", "shell.document-too-large"), 0);
}

const viewOnlyInstancesV1 = new WeakMap<object, Set<number>>();

/** 👁️ Marks an instance that is shown but never saved, so the shell refuses its mutations. */
export function holdViewOnlyV1(program: object, instanceId: number): void {
  viewOnlyInstancesV1.set(program, (viewOnlyInstancesV1.get(program) ?? new Set()).add(instanceId));
}

/** 👁️ Whether {@link holdViewOnlyV1} marked the instance. */
export function isViewOnlyV1(program: object, instanceId: number): boolean {
  return viewOnlyInstancesV1.get(program)?.has(instanceId) === true;
}

const FIRST_STEP_PERCENT = 75;
const STEP_PERCENT = 5;

/** 📈️ Tells once per opened document and step of 5 % that it is getting full. */
export class DocumentFillWatchV1 {
  #told = FIRST_STEP_PERCENT - STEP_PERCENT;

  /** 📈️ The percent in use when a new step is reached, else `null`. */
  due(bytes: number, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): number | null {
    const percent = Math.floor((bytes * 100) / maximumBytes);
    const step = percent - (percent % STEP_PERCENT);
    if (step <= this.#told) return null;
    this.#told = step;
    return percent;
  }
}

export const DOCUMENT_FILLING_LABEL_V1 = {
  en: "This document is {percent} % full. Its whole history counts, so deleting frees nothing. Before it is full, export the content and go on in a new document.",
  de: "Dieses Dokument ist zu {percent} % voll. Der ganze Verlauf zählt mit, daher schafft Löschen keinen Platz. Exportieren Sie den Inhalt, bevor es voll ist, und arbeiten Sie in einem neuen Dokument weiter.",
} as const;

/** 🗣️ The warning of {@link DocumentFillWatchV1}; an unknown locale renders every language. */
export function documentFillingTextV1(percent: number, locale: string): string {
  return localizedLabelTextV1(DOCUMENT_FILLING_LABEL_V1, locale).replaceAll("{percent}", String(percent));
}

/** 📣️ Shows the warning once the notice of the edit that filled the document has been read: only one notice shows at a time, and an import tells there what it left out. */
export function tellDocumentFillingV1(percent: number, current: () => boolean, locale: Readonly<{ current: string }>, show: Readonly<{ current: (message: string, kind: "warning", code: string) => void }>): void {
  setTimeout(() => {
    if (current()) show.current(documentFillingTextV1(percent, locale.current), "warning", "shell.document-filling");
  }, SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS);
}

/** 🚦️ The status of an open document as the shell shows it: one too large to save stays unsaved, whatever the store reports next. */
export function shownSyncStatusV1(status: ArtifactSyncStatus, tooLarge = false, owing = false, stalled = false): ArtifactSyncStatus {
  if (!tooLarge && owing && stalled) return { ...status, persisted: false, writeFailure: status.writeFailure ?? { code: "write-not-confirmed" } };
  if (tooLarge) return { ...status, persisted: false, writeFailure: { code: "document-too-large" } };
  return owing ? { ...status, persisted: false, pendingMutations: Math.max(1, status.pendingMutations) } : status;
}
