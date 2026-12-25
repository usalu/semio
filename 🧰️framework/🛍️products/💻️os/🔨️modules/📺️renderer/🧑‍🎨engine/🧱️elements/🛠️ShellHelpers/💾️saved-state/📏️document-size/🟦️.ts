/** 📏️ How full a saved document is. Its archive holds the content and the whole history, so it only grows. */
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework/actor/page";
import { SHARD_COMMAND_MAXIMUM_PAGES } from "@semio-tech/framework/actor/shard-client/wire";
import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES, decodeDocumentArchiveBytes, encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import { SHELL_TRANSIENT_NOTICE_AUTO_DISMISS_MS } from "../../../🏛️ShellHost/🎚️shell-model/🟦️.tsx";
import { localizedLabelTextV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";

const COMMAND_HEADER_BYTES = 32;
/** 📐️ The largest archive a document is saved with: a larger one could not be opened again, because opening hands it to the program in one command. */
export const SAVED_DOCUMENT_MAXIMUM_BYTES_V1 = Math.min(DOCUMENT_ARCHIVE_MAXIMUM_BYTES, SHARD_COMMAND_MAXIMUM_PAGES * ACTOR_BYTE_PAGE_BYTES - COMMAND_HEADER_BYTES);

/** 🧩️ The largest member document a program loads again (the store's member envelope bound). */
export const SAVED_MEMBER_MAXIMUM_BYTES_V1 = 1_048_576;

/** 🚫️ Why an archive would not open again: the whole `document` or one `member` of it is above its limit. */
export type ArchiveExcessV1 = Readonly<{ part: "document" | "member"; bytes: number; maximumBytes: number }>;

function measureArchiveV1(archive: DocumentArchivePack, maximumBytes: number): Readonly<{ excess: ArchiveExcessV1; bytes: null }> | Readonly<{ excess: null; bytes: Uint8Array }> {
  const content = archive.members.reduce((sum, member) => sum + member.envelope_pack.length, archive.parent_pack.length + archive.parent_spr.length);
  if (content > maximumBytes) return { excess: { part: "document", bytes: content, maximumBytes }, bytes: null };
  const member = archive.members.reduce((largest, entry) => Math.max(largest, entry.envelope_pack.length), 0);
  if (member > SAVED_MEMBER_MAXIMUM_BYTES_V1) return { excess: { part: "member", bytes: member, maximumBytes: SAVED_MEMBER_MAXIMUM_BYTES_V1 }, bytes: null };
  const bytes = encodeDocumentArchiveBytes(archive);
  return bytes.length > maximumBytes ? { excess: { part: "document", bytes: bytes.length, maximumBytes }, bytes: null } : { excess: null, bytes };
}

/** ⚖️ The one check of every way a document is kept or handed out; `null` when it opens again. */
export function archiveExcessV1(archive: DocumentArchivePack, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): ArchiveExcessV1 | null {
  return measureArchiveV1(archive, maximumBytes).excess;
}

/** ⚖️ {@link archiveExcessV1} of encoded bytes; bytes that are no archive are only measured. */
export function encodedArchiveExcessV1(bytes: Uint8Array, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): ArchiveExcessV1 | null {
  if (bytes.length > maximumBytes) return { part: "document", bytes: bytes.length, maximumBytes };
  let archive: DocumentArchivePack;
  try {
    archive = decodeDocumentArchiveBytes(bytes);
  } catch {
    return null;
  }
  return archiveExcessV1(archive, maximumBytes);
}

/** 🗃️ The bytes to save, or `null` when the document would not open again. */
export function encodeSavableArchiveV1(archive: DocumentArchivePack, maximumBytes = SAVED_DOCUMENT_MAXIMUM_BYTES_V1): Uint8Array | null {
  return measureArchiveV1(archive, maximumBytes).bytes;
}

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
export function shownSyncStatusV1(status: ArtifactSyncStatus, tooLarge = false): ArtifactSyncStatus {
  return tooLarge ? { ...status, persisted: false, writeFailure: { code: "document-too-large" } } : status;
}
