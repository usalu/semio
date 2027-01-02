export { matchesGeneratedMediaImportV1 } from "./📄️natural-file-format.ts";
import { portableCatalogBindingNotice } from "../🎒️portable-catalog/binding-notice.ts";
/** 🧾️ Document transfer notices, open-with grouping, check-in and sync status, and the tutorial UI bridge.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | ShellHelpers}, which re-exports every public name below so import specifiers stay unchanged.
 */

// #region 🔌️Adapters
import { PORTABLE_DOCUMENT_FILE_V1 } from "../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🏷️file/🟦️.ts";
import { deriveSavedStateV1, saveFailureTextV1 } from "../💾️saved-state/🟦️.ts";
import { isOpenSecretRefusalV1 } from "../🎞️media-import/🟦️.ts";
import { byteExtentTextV1 } from "../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import {
  type ActionDefinition,
  type AppDefinition,
  type AppRef,
  type AppRole,
  type AppRouter,
  type HistoryTimeTravel,
  type ArtifactDialect,
  type CommandDefinition,
  type PluginAppLabelsOverlay,
  type TutorialUiChange,
  type TutorialUiSnapshot,
  NATURAL_FILE_PORT_ID,
  OPEN_ARTIFACT_FILE_ACTION_ID,
  SAVE_ARTIFACT_FILE_ACTION_ID
} from "@semio-tech/framework";
// #endregion 🔌️Adapters
import { type ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { type Anchor, ANCHORS } from "@semio-tech/ui-react";
import { useEffect } from "../../⚛️react-port/🟦️.ts";
import type { DomainSelection, InteractionState } from "@semio-tech/framework-interaction";
import type { ShellDialogV1 } from "../../🏛️ShellHost/🗨️dialog-origin/🟦️.ts";
import { type ActiveSession } from "../../🐚️Shell/📦️program-sessions/🟦️.ts";
import { type ShellState } from "../../🐚️Shell/🗃️state-shapes/🟦️.ts";
import { type ShellAction } from "../../🐚️Shell/🎛️shell-actions/🟦️.ts";
import { type FrozenLabel, frozenLabelText } from "../🏷️labels/🟦️.tsx";
import { applyFrameworkLayoutSeed, captureCurrentFrameworkLayout } from "../🛣️route-and-chrome/🟦️.tsx";

//#region ShellHelpers
//#region 👁️✏️SurfaceRoleLabels
//#region 📤️DocumentTransfer
/** 🗃️ File extension of the document archive the framework's Export Document writes and Import Document reads
 * (`EXPORT_ARTIFACT_DOCUMENT_ACTION_ID`/`IMPORT_ARTIFACT_DOCUMENT_ACTION_ID`, shell-intercepted in `🏛️ShellHost`): the
 * program's root envelope, its op log and every owned member (`DocumentArchivePack`, `encodeDocumentArchiveBytes`). */
export const DOCUMENT_ARCHIVE_FILE_EXTENSION = PORTABLE_DOCUMENT_FILE_V1.extension;

/** 🗃️ Media type of an exported document archive. */
export const DOCUMENT_ARCHIVE_MEDIA_TYPE = PORTABLE_DOCUMENT_FILE_V1.mime;

/** 🏷️ `<kind>-<UTC stamp>.semio-archive`, the kind being the app id's artifact segment (`s.puzzle.puzzle2d@1/*#editor` →
 * `puzzle2d`). */
export function documentArchiveFileNameV1(appId: string, at: Date): string {
  const kind = /^s\.[^.]+\.([^@]+)@/u.exec(appId)?.[1] ?? (appId.replace(/[^A-Za-z0-9]+/gu, "-").replace(/^-+|-+$/gu, "") || "document");
  return `${kind}-${at.toISOString().replace(/[-:]/gu, "").replace(/\.\d{3}Z$/u, "Z")}${DOCUMENT_ARCHIVE_FILE_EXTENSION}`;
}

/** 📄️ `<kind>-<UTC stamp><extension>` for one declared natural representation. */
export function naturalFileNameV1(appId: string, extension: string, at: Date): string {
  const kind = /^s\.[^.]+\.([^@]+)@/u.exec(appId)?.[1] ?? (appId.replace(/[^A-Za-z0-9]+/gu, "-").replace(/^-+|-+$/gu, "") || "document");
  return `${kind}-${at.toISOString().replace(/[-:]/gu, "").replace(/\.\d{3}Z$/u, "Z")}${extension}`;
}

/** 🔁️ Whether the editor's natural format belongs to another artifact kind, so that opening converts the file and saving may hold less than the document. */
export function naturalFileConvertsV1(app: AppDefinition, format: NaturalFileFormatV1): boolean {
  return app.dialect !== undefined && format.formatKind.split("@")[0] !== app.dialect.artifactKind;
}

/** 🏷️ The file name a saved natural file carries: the original name of the file the document was opened from, its extension aligned to the declared representation (case-insensitive match keeps the original spelling) — for a converting editor a new name, `<stem>-semio<extension>`, so the original is never the default target — or the timestamped `naturalFileNameV1` for a document that never came from a file. */
export function naturalFileSaveNameV1(originalName: string | undefined, appId: string, extension: string, at: Date, converts = false): string {
  const base = (originalName ?? "").split(/[/\\]/u).at(-1)?.replace(/[\u0000-\u001f<>:"|?*]/gu, "").trim() ?? "";
  if (base === "" || base === "." || base === "..") return naturalFileNameV1(appId, extension, at);
  if (!converts && base.toLowerCase().endsWith(extension.toLowerCase()) && base.length > extension.length) return base;
  const stem = base.replace(/\.[^.]*$/u, "");
  return stem === "" ? naturalFileNameV1(appId, extension, at) : `${stem}${converts && !stem.endsWith("-semio") ? "-semio" : ""}${extension}`;
}

/** 💾️ Why the Save command row is unavailable, or `undefined` when it is available: a time-travel session of the program Save acts on holds the document. Same text as the `file-save-history-active` notice `saveNaturalFile` raises. */
export function saveCommandUnavailableReasonV1(commandId: string, timeTravelActive: boolean, locale: string): string | undefined {
  return commandId === SAVE_ARTIFACT_FILE_ACTION_ID && timeTravelActive ? documentTransferNoticeTextV1("file-save-history-active", "", locale) : undefined;
}

/** ⌨️ What Mod+S and Mod+O ask of the shell: an app with a file format saves or opens its file; without one Mod+S is answered that everything is saved already, so the browser never offers to save the page. */
export function fileKeyV1(event: Readonly<{ key: string; ctrlKey: boolean; metaKey: boolean; shiftKey: boolean; altKey: boolean }>, savesFiles: boolean): "save" | "saved" | "open" | null {
  if (event.ctrlKey === event.metaKey || event.shiftKey || event.altKey) return null;
  const key = event.key.toLowerCase();
  if (key === "s") return savesFiles ? "save" : "saved";
  return key === "o" && savesFiles ? "open" : null;
}

/** 🗝️ Answers Mod+S and Mod+O for the shell's key handler: true when the key was one of them, so nothing else acts on it. A held key is answered once. */
export function answerFileKeyV1(event: Parameters<typeof fileKeyV1>[0] & Readonly<{ repeat: boolean; preventDefault(): void }>, savesFiles: boolean, ports: Readonly<{ save(): unknown; open(): unknown; saidSaved(): void }>): boolean {
  const asked = fileKeyV1(event, savesFiles);
  if (asked === null) return false;
  event.preventDefault();
  if (!event.repeat) ({ save: ports.save, open: ports.open, saved: ports.saidSaved })[asked]();
  return true;
}

/** 💾️ The sentence Mod+S gets where there is no file to save. */
export const EVERYTHING_SAVED_LABEL_V1 = { en: "Everything is saved already.", de: "Alles ist bereits gespeichert." } as const;

/** 📄️ Exact natural representation mounted by one editor definition. */
export type NaturalFileFormatV1 = Readonly<{ formatKind: string; extension: string; mediaType: string; binary: boolean }>;

/** 🗃️ The further file extensions an editor's Open File declares beside its natural format's own, in lower case: the hidden argument `openExtensions`, comma separated. Empty for an editor without one. */
export function naturalFileOpenExtensionsV1(app: AppDefinition): readonly string[] {
  const verbs: readonly Readonly<{ id: string; args?: ActionDefinition["args"] }>[] = [...(app.actions ?? []), ...app.windowKinds.flatMap((kind) => kind.actions ?? []), ...(app.commands ?? []), ...(app.modes ?? []).flatMap((mode) => mode.commands ?? [])];
  const declared = verbs.filter((candidate) => candidate.id === OPEN_ARTIFACT_FILE_ACTION_ID).flatMap((candidate) => candidate.args ?? []).find((argument) => argument.id === "openExtensions")?.default;
  return typeof declared === "string" ? declared.split(",").map((extension) => extension.trim().toLowerCase()).filter((extension) => /^\.[a-z0-9]+$/u.test(extension)) : [];
}

/** 📄️ Reads a native codec only from the paired Open/Save declaration — an action of the app or a window kind, or an app or mode command, whichever the program declares — and matching App I/O lists. A window that opens files of its own, such as a weather file, repeats the action without a format and is passed over. */
export function naturalFileFormatV1(app: AppDefinition): NaturalFileFormatV1 | null {
  const verbs: readonly Readonly<{ id: string; args?: ActionDefinition["args"] }>[] = [...(app.actions ?? []), ...app.windowKinds.flatMap((kind) => kind.actions ?? []), ...(app.commands ?? []), ...(app.modes ?? []).flatMap((mode) => mode.commands ?? [])];
  const declaring = (actionId: string) => verbs.find((candidate) => candidate.id === actionId && candidate.args?.some((argument) => argument.id === "formatKind"));
  const [save, open] = [declaring(SAVE_ARTIFACT_FILE_ACTION_ID), declaring(OPEN_ARTIFACT_FILE_ACTION_ID)];
  if (save === undefined || open === undefined) return null;
  const read = (action: Readonly<{ args?: ActionDefinition["args"] }>): NaturalFileFormatV1 | null => {
    const defaults = new Map((action.args ?? []).map((argument) => [argument.id, argument.default]));
    const formatKind = defaults.get("formatKind");
    const extension = defaults.get("extension");
    const mediaType = defaults.get("mediaType");
    const binary = defaults.get("binary");
    return typeof formatKind === "string" && typeof extension === "string" && /^\.[A-Za-z0-9]+$/u.test(extension) && typeof mediaType === "string" && typeof binary === "boolean"
      ? { formatKind, extension, mediaType, binary }
      : null;
  };
  const saveFormat = read(save);
  const openFormat = read(open);
  if (
    saveFormat === null ||
    openFormat === null ||
    saveFormat.formatKind !== openFormat.formatKind ||
    saveFormat.extension !== openFormat.extension ||
    saveFormat.mediaType !== openFormat.mediaType ||
    saveFormat.binary !== openFormat.binary
  )
    return null;
  if (!app.io.exportFormats.includes(saveFormat.formatKind) || !app.io.importFormats.includes(saveFormat.formatKind)) return null;
  return saveFormat;
}

/** 📄️ Checks the native producer's typed descriptor before bytes are offered as a natural file. */
export function naturalMediaDescriptorMatchesV1(value: unknown, format: NaturalFileFormatV1): boolean {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const descriptor = value as Readonly<Record<string, unknown>>;
  const wire = descriptor.wire;
  if (typeof wire !== "object" || wire === null || Array.isArray(wire)) return false;
  const encoded = wire as Readonly<Record<string, unknown>>;
  return descriptor.portId === NATURAL_FILE_PORT_ID && descriptor.kindId === format.formatKind && encoded.kind === "binary" && encoded.format_kind === format.formatKind;
}

/** 📂️ Imports bytes into a newly created owner and retires that owner on every failed or cancelled path. */
export async function openNaturalFileOwnerV1(input: Readonly<{
  signal: AbortSignal;
  create: () => Promise<number>;
  importBytes: (instanceId: number, signal: AbortSignal) => Promise<void>;
  retire: (instanceId: number) => Promise<void>;
}>): Promise<number> {
  if (input.signal.aborted) throw input.signal.reason ?? new DOMException("The operation was aborted", "AbortError");
  const instanceId = await input.create();
  try {
    if (input.signal.aborted) throw input.signal.reason ?? new DOMException("The operation was aborted", "AbortError");
    await input.importBytes(instanceId, input.signal);
    if (input.signal.aborted) throw input.signal.reason ?? new DOMException("The operation was aborted", "AbortError");
    return instanceId;
  } catch (error) {
    try {
      await input.retire(instanceId);
    } catch (retirement) {
      const primary = error instanceof Error ? error.message : String(error);
      throw new AggregateError([error, retirement], "natural-file.import-and-retirement-failed: " + primary, { cause: error });
    }
    throw error;
  }
}

/** 🔑️ One secret request: `attempt` 0 is the first ask, every later attempt follows a refused secret. */
export type OpenSecretRequestV1 = Readonly<{ name: string; attempt: number; signal: AbortSignal }>;

/** 🔑️ Opens a natural file, asking for its secret whenever the importer refuses it: a fresh owner per attempt, `null` from `requestSecret` cancels the whole task, any other failure is untouched. */
export async function openNaturalFileWithSecretV1(input: Readonly<{
  name: string;
  signal: AbortSignal;
  create: () => Promise<number>;
  importBytes: (instanceId: number, secret: string | null, signal: AbortSignal) => Promise<void>;
  retire: (instanceId: number) => Promise<void>;
  requestSecret: (request: OpenSecretRequestV1) => Promise<string | null>;
  cancel: () => void;
}>): Promise<number> {
  let secret: string | null = null;
  for (let attempt = 0; ; attempt += 1) {
    try {
      return await openNaturalFileOwnerV1({ signal: input.signal, create: input.create, importBytes: (instanceId, signal) => input.importBytes(instanceId, secret, signal), retire: input.retire });
    } catch (error) {
      if (input.signal.aborted || error instanceof AggregateError || !isOpenSecretRefusalV1(error)) throw error;
      const given = await input.requestSecret({ name: input.name, attempt, signal: input.signal });
      if (given === null || input.signal.aborted) {
        input.cancel();
        throw input.signal.reason ?? new DOMException("The operation was aborted", "AbortError");
      }
      secret = given;
    }
  }
}

/** 🔑️ Secret prompt text per part, authored beside the code like {@link DOCUMENT_TRANSFER_NOTICE_LABELS_V1}; `{file}` is the file name. */
export const OPEN_SECRET_PROMPT_LABELS_V1 = {
  title: { en: "Password required", de: "Passwort erforderlich" },
  body: { en: "“{file}” is protected. Enter its password to open it.", de: "„{file}“ ist geschützt. Gib das Passwort ein, um die Datei zu öffnen." },
  field: { en: "Password", de: "Passwort" },
  wrong: { en: "The password is incorrect. Try again.", de: "Das Passwort ist falsch. Bitte erneut versuchen." },
  submit: { en: "Open", de: "Öffnen" },
  cancel: { en: "Cancel", de: "Abbrechen" },
} as const satisfies Readonly<Record<string, { readonly en: string; readonly de: string }>>;

/** 🔑️ One secret prompt part in the shell locale. */
export function openSecretPromptTextV1(part: keyof typeof OPEN_SECRET_PROMPT_LABELS_V1, file: string, locale: string): string {
  return localizedLabelTextV1(OPEN_SECRET_PROMPT_LABELS_V1[part], locale).replaceAll("{file}", () => file);
}

/** 📦️ The bytes of a `readAs: "dataUrl"` pick (`data:<type>;base64,<payload>`). */
export function bytesOfDataUrlV1(dataUrl: string): Uint8Array {
  const comma = dataUrl.indexOf(",");
  if (!dataUrl.startsWith("data:") || comma < 0 || !dataUrl.slice(0, comma).endsWith(";base64")) throw new Error("document-transfer.data-url-invalid");
  return Uint8Array.from(atob(dataUrl.slice(comma + 1)), (character) => character.charCodeAt(0));
}

/** 🧷️ What a transfer notice says beyond the file name: the guest's own words, or the limit the file exceeds. */
export type DocumentTransferDetailV1 = Readonly<{ detail?: string; maximumBytes?: number; retry?: () => void; available?: () => boolean }>;

/** 🗣️ Every outcome of an export or import a person is told about. */
export type DocumentTransferNoticeV1 =
  | "exported"
  | "artifact-kept"
  | "export-failed"
  | "export-size-limit"
  | "export-stalled"
  | "export-cancelled"
  | "file-saved"
  | "file-saved-converted"
  | "file-save-failed"
  | "file-save-cancelled"
  | "file-save-history-active"
  | "file-opened"
  | "file-opened-converted"
  | "file-open-failed"
  | "new-document-failed"
  | "new-document-unloaded"
  | "document-saved"
  | "document-save-failed"
  | "document-rename-failed"
  | "documents-unavailable"
  | "no-document"
  | "import-unreadable"
  | "import-failed"
  | "import-svg-unsupported"
  | "import-busy"
  | "import-unchanged"
  | "import-unconfirmed"
  | "importing"
  | "export-beyond-reader"
  | "file-chooser-blocked"
  | "import-cancelled"
  | "import-size-limit"
  | "import-original-size-limit"
  | "import-catalog-bindings"
  | "import-empty-file"
  | "import-file-changed"
  | "import-media-failed"
  | "import-command-limit"
  | "stroke-lost"
  | "stroke-interrupted"
  | "shape-interrupted"
  | "move-interrupted"
  | "paste-command-limit"
  | "import-storage-full"
  | "import-original-not-kept"
  | "import-files-too-large"
  | "import-read-only"
  | "import-interrupted"
  | "action-file-failed"
  | "imported"
  | "load-cancelled"
  | "load-failed"
  | "folder-detached"
  | "transfer-busy"
  | "open-cancelled";

/** 🗣️ Notice text per outcome, authored beside the code like `📣️replay-refusal`; `{file}` is the file name. */
export const DOCUMENT_TRANSFER_NOTICE_LABELS_V1: Readonly<Record<DocumentTransferNoticeV1, { readonly en: string; readonly de: string }>> = {
  "artifact-kept": { en: "Kept “{file}” in the local catalog.", de: "„{file}“ im lokalen Katalog gespeichert." },
  exported: { en: "Exported “{file}”.", de: "„{file}“ exportiert." },
  "export-cancelled": { en: "Export of “{file}” cancelled.", de: "Export von „{file}“ abgebrochen." },
  "export-size-limit": {
    en: "“{file}” exceeds the {limit} ZIP export limit.",
    de: "„{file}“ überschreitet die ZIP-Exportgrenze von {limit}.",
  },
  "export-failed": { en: "“{file}” could not be exported.", de: "„{file}“ konnte nicht exportiert werden." },
  "export-stalled": { en: "The export of “{file}” stopped making progress and was abandoned.", de: "Der Export von „{file}“ kam nicht mehr voran und wurde abgebrochen." },
  "file-saved": { en: "Saved “{file}”.", de: "„{file}“ gespeichert." },
  "file-saved-converted": { en: "Saved a new file “{file}”. This format holds less than the document; the document archive keeps everything.", de: "Neue Datei „{file}“ gespeichert. Dieses Format fasst weniger als das Dokument; das Dokumentarchiv enthält alles." },
  "file-save-failed": { en: "The file could not be saved.", de: "Die Datei konnte nicht gespeichert werden." },
  "file-save-cancelled": { en: "Saving “{file}” was cancelled.", de: "Das Speichern von „{file}“ wurde abgebrochen." },
  "file-save-history-active": { en: "Finish the history edit before saving the file.", de: "Schließe die Verlaufsbearbeitung ab, bevor du die Datei speicherst." },
  "file-opened": { en: "Opened “{file}”.", de: "„{file}“ geöffnet." },
  "file-opened-converted": { en: "Converted and opened “{file}”. Anything that could not be imported is listed in the document’s issues.", de: "„{file}“ umgewandelt und geöffnet. Was nicht übernommen werden konnte, steht in den Problemen des Dokuments." },
  "document-saved": { en: "“{file}” is kept on this device and saves every change.", de: "„{file}“ liegt auf diesem Gerät und speichert jede Änderung." },
  "document-save-failed": { en: "“{file}” could not be saved on this device.", de: "„{file}“ konnte nicht auf diesem Gerät gespeichert werden." },
  "document-rename-failed": { en: "“{file}” could not be renamed.", de: "„{file}“ konnte nicht umbenannt werden." },
  "documents-unavailable": { en: "This installation has no folder to keep documents in; nothing was changed.", de: "Diese Installation hat keinen Ordner für Dokumente; nichts wurde geändert." },
  "new-document-failed": { en: "A new document could not be created; the current document is unchanged.", de: "Ein neues Dokument konnte nicht angelegt werden; das aktuelle Dokument ist unverändert." },
  "new-document-unloaded": { en: "The new document could not be loaded; an empty, unsaved document is open.", de: "Das neue Dokument konnte nicht geladen werden; ein leeres, nicht gespeichertes Dokument ist geöffnet." },
  "file-open-failed": { en: "“{file}” could not be opened; the current document is unchanged.", de: "„{file}“ konnte nicht geöffnet werden; das aktuelle Dokument ist unverändert." },
  "no-document": { en: "Focus a document window first — the Home has no document to export or import into.", de: "Bitte zuerst ein Dokumentfenster wählen — die Startseite hat kein Dokument zum Exportieren oder Importieren." },
  "import-unreadable": { en: "“{file}” is not a document archive.", de: "„{file}“ ist kein Dokumentarchiv." },
  importing: { en: "Importing “{file}”…", de: "„{file}“ wird importiert…" },
  "import-unchanged": { en: "“{file}” was read, but the document already holds its content. Nothing changed.", de: "„{file}“ wurde gelesen, aber das Dokument enthält den Inhalt bereits. Es hat sich nichts geändert." },
  "import-failed": { en: "“{file}” could not be opened as a document.", de: "„{file}“ konnte nicht als Dokument geöffnet werden." },
  "import-svg-unsupported": { en: "“{file}” uses SVG features this import cannot safely render. Use simple shapes without external resources.", de: "„{file}“ verwendet SVG-Funktionen, die dieser Import nicht sicher darstellen kann. Verwende einfache Formen ohne externe Ressourcen." },
  "import-busy": { en: "Another file is opening. Try opening “{file}” again when it finishes.", de: "Eine andere Datei wird geöffnet. Versuche danach erneut, „{file}“ zu öffnen." },
  "import-unconfirmed": { en: "“{file}” has not finished importing. Check the document before importing it again.", de: "„{file}“ ist noch nicht fertig importiert. Prüfe das Dokument, bevor du die Datei erneut importierst." },
  "export-beyond-reader": { en: "The editor could not reopen “{file}”. The export was stopped.", de: "Der Editor konnte „{file}“ nicht wieder öffnen. Der Export wurde abgebrochen." },
  "file-chooser-blocked": { en: "The browser did not open the file chooser. Select “Try again” to pick a file.", de: "Der Browser hat die Dateiauswahl nicht geöffnet. Wähle „Erneut versuchen“, um eine Datei auszuwählen." },
  "import-empty-file": { en: "“{file}” is empty. Choose a file that contains data.", de: "„{file}“ ist leer. Wähle eine Datei mit Inhalt." },
  "import-file-changed": { en: "“{file}” changed while it was being read. Select the file again.", de: "„{file}“ wurde beim Lesen verändert. Wähle die Datei erneut aus." },
  "import-media-failed": { en: "“{file}” could not be imported. Check that the file uses a supported format.", de: "„{file}“ konnte nicht importiert werden. Prüfe, ob die Datei ein unterstütztes Format verwendet." },
  "import-size-limit": { en: "“{file}” exceeds the {limit} limit for this import.", de: "„{file}“ überschreitet die Grenze von {limit} für diesen Import." },
  "import-catalog-bindings": portableCatalogBindingNotice,
  "import-original-size-limit": { en: "“{file}” was not imported. The original-file limit for this import is {limit} bytes. Choose a smaller original file.", de: "„{file}“ wurde nicht importiert. Die Grenze für Originaldateien bei diesem Import beträgt {limit} Byte. Wähle eine kleinere Originaldatei." },
  "stroke-interrupted": { en: "The stroke ended early.", de: "Der Strich endete früher." },
  "shape-interrupted": { en: "The shape was not drawn.", de: "Die Form wurde nicht gezeichnet." },
  "move-interrupted": { en: "Move cancelled.", de: "Verschieben abgebrochen." },
  "stroke-lost": { en: "The last stroke could not be drawn.", de: "Der letzte Strich konnte nicht gezeichnet werden." },
  "import-command-limit": { en: "“{file}” is too large for this preview (limit about 48 KB). Nothing was imported.", de: "„{file}“ ist für diese Vorschau zu groß (Grenze etwa 48 KB). Nichts wurde importiert." },
  "paste-command-limit": { en: "The pasted content is too large for this preview (limit about 48 KB). Nothing was pasted.", de: "Der eingefügte Inhalt ist für diese Vorschau zu groß (Grenze etwa 48 KB). Nichts wurde eingefügt." },
  "import-original-not-kept": { en: "“{file}” was placed as a preview. This browser could not keep the full picture because its storage is full or refused.", de: "„{file}“ wurde als Vorschau eingefügt. Dieser Browser konnte das volle Bild nicht behalten, weil sein Speicher voll ist oder verweigert wurde." },
  "import-storage-full": { en: "This browser has not enough storage left to keep “{file}”.", de: "Dieser Browser hat nicht genug Speicherplatz, um „{file}“ zu behalten." },
  "import-files-too-large": { en: "Not imported, larger than {limit} per file: {file}", de: "Nicht importiert, größer als {limit} je Datei: {file}" },
  "import-cancelled": { en: "Import of “{file}” cancelled.", de: "Import von „{file}“ abgebrochen." },
  "import-read-only": { en: "You can only view this document, so “{file}” was not imported.", de: "Dieses Dokument darf nur angesehen werden, daher wurde „{file}“ nicht importiert." },
  "import-interrupted": { en: "The connection to the shared document broke off while “{file}” was being imported. Check the document before importing it again.", de: "Die Verbindung zum gemeinsamen Dokument brach ab, während „{file}“ importiert wurde. Bitte vor einem erneuten Import das Dokument prüfen." },
  "action-file-failed": { en: "“{file}” was not imported.", de: "„{file}“ wurde nicht importiert." },
  imported: { en: "Opened “{file}” as a new document.", de: "„{file}“ als neues Dokument geöffnet." },
  "load-cancelled": { en: "Loading “{file}” was cancelled; the previous document is unchanged.", de: "Laden von „{file}“ abgebrochen; das bisherige Dokument ist unverändert." },
  "load-failed": { en: "“{file}” could not be loaded; the previous document is unchanged.", de: "„{file}“ konnte nicht geladen werden; das bisherige Dokument ist unverändert." },
  "open-cancelled": { en: "Opening “{file}” was cancelled; nothing was opened.", de: "Das Öffnen von „{file}“ wurde abgebrochen; es wurde nichts geöffnet." },
  "transfer-busy": { en: "Another file is still being opened — wait for it or cancel it in Tasks.", de: "Eine andere Datei wird noch geöffnet — bitte warten oder in den Aufgaben abbrechen." },
  "folder-detached": {
    en: "The folder was detached because its document was not loaded; nothing is saved to it. Reconnect the folder to load its document.",
    de: "Der Ordner wurde getrennt, weil sein Dokument nicht geladen wurde; es wird nichts darin gespeichert. Verbinde den Ordner erneut, um sein Dokument zu laden.",
  },
};

/** 🔁️ The action a failed or cancelled transfer offers beside its notice. */
export const DOCUMENT_TRANSFER_RETRY_LABEL_V1 = { en: "Try again", de: "Erneut versuchen" } as const;

/** 🩹️ Which notice explains a failed export: an export that stopped making progress says so. */
export function documentExportFailureNoticeV1(error: unknown): DocumentTransferNoticeV1 {
  return error instanceof Error && error.message === "media-export.deadline" ? "export-stalled" : "export-failed";
}

/** 🚦️ Claims the single document-transfer slot; `false` when one is already in flight (the claim is released by the caller's `finally`). */
export function beginDocumentTransferV1(flight: { current: boolean }): boolean {
  if (flight.current) return false;
  flight.current = true;
  return true;
}

/** ⏹️ Recognizes the caller’s abort reason or the guest’s explicit AbortError. */
export function documentLoadCancelledV1(error: unknown, signal?: AbortSignal): boolean {
  return (signal?.aborted === true && Object.is(error, signal.reason)) || (error instanceof DOMException && error.name === "AbortError");
}

/** 🛑️ What ends a running import. */
export const IMPORT_CANCEL_LABEL_V1 = { en: "Cancel", de: "Abbrechen" } as const;

/** 🗣️ The localized notice for one outcome; an unknown locale renders every language. */
export function documentTransferNoticeTextV1(notice: DocumentTransferNoticeV1, file: string, locale: string, maximumBytes?: number): string {
  const label = DOCUMENT_TRANSFER_NOTICE_LABELS_V1[notice];
  const limit = (language: "en" | "de") => notice === "import-original-size-limit" ? new Intl.NumberFormat(language).format(maximumBytes!) : byteExtentTextV1(maximumBytes!, language);
  const filled = maximumBytes === undefined ? label : { en: label.en.replaceAll("{limit}", limit("en")), de: label.de.replaceAll("{limit}", limit("de")) };
  return localizedLabelTextV1(filled, locale).replaceAll("{file}", () => file);
}

/** ⌛️ Names indeterminate file processing after the transfer hands off its bytes. */
export function documentTransferProgressTextV1(completed: number, total: number | null, locale: string): string {
  return total === null && completed === 0
    ? localizedLabelTextV1({ en: "Processing file", de: "Datei wird verarbeitet" }, locale)
    : `${completed}/${total ?? "?"}`;
}

/** 🩺️ The notice's code, shared by the notice, the console line and every probe. */
export function documentTransferNoticeCodeV1(notice: DocumentTransferNoticeV1): string {
  return `shell.documentTransfer.${notice}`;
}
//#endregion 📤️DocumentTransfer

/** 👁️✏️ `true` for a `mutation`-kind action/command — the one predicate every viewer-chrome hiding
 * rule in this lease (context menu, command palette, dispatch guard) shares, so "what counts as an
 * editing verb" has exactly one definition. */
export function isMutationKindDefinition(definition: Pick<ActionDefinition, "kind"> | Pick<CommandDefinition, "kind">): boolean {
  return definition.kind === "mutation";
}

/** 👁️✏️ Filters `Mutation`-kind entries out of an action/command list for a `"viewer"` role — a no-op
 * for `"editor"` (and for `undefined`, since an app with no resolved session has no role to gate on
 * yet). Shared by the shell context menu and the command palette so both hide the exact same set. */
export function filterDefinitionsForRole<T extends Pick<ActionDefinition, "kind"> | Pick<CommandDefinition, "kind">>(definitions: readonly T[], role: AppRole | undefined): readonly T[] {
  if (role !== "viewer") return definitions;
  return definitions.filter((definition) => !isMutationKindDefinition(definition));
}

/** 👁️✏️ One `AppRouter` entry resolved for display in the "Open with…" surfaces (Document panel,
 * context menu, command palette) — plugin-labelled, flagged as the current session's own app and/or
 * the pinned default so the picker can render both without a second lookup. */
export type OpenWithEntry = {
  readonly app: AppRef;
  readonly pluginLabel: string;
  readonly current: boolean;
  readonly isDefault: boolean;
};

/** 👁️✏️ Groups one dialect's `AppRouter` entries by role for the "Open with…" surfaces — owner-plugin
 * first within each role group (the router's own build-time ordering, contract freeze §3), annotated
 * with `current`/`isDefault` against the live session and pinned prefs. `pluginLabel` falls back to
 * the raw `pluginId` when the plugin's own manifest label isn't available (e.g. not loaded yet). */
export function groupOpenWithEntries(
  router: AppRouter,
  dialect: ArtifactDialect,
  currentApp: AppRef | undefined,
  pinnedApp: (role: AppRole) => AppRef | undefined,
  pluginLabelById: ReadonlyMap<string, string>,
): Readonly<Record<AppRole, readonly OpenWithEntry[]>> {
  const forRole = (role: AppRole): readonly OpenWithEntry[] => {
    const pinned = pinnedApp(role);
    return router.entriesFor(dialect, role).map((app) => ({
      app,
      pluginLabel: pluginLabelById.get(app.pluginId) ?? app.pluginId,
      current: currentApp?.pluginId === app.pluginId && currentApp?.appId === app.appId,
      isDefault: pinned?.pluginId === app.pluginId && pinned?.appId === app.appId,
    }));
  };
  return { viewer: forRole("viewer"), editor: forRole("editor") };
}
//#endregion 👁️✏️SurfaceRoleLabels

//#region 🔖️CheckInAndSyncStatus
/** 📌️ ticket `26/08/16/HUB-SPACES-LIVE-PRESENCE-AND-COLLABORATIVE-STUDIOS` §C5 — auto check-in
 * policy constants: an open editor session with uncommitted edits checkpoints once it has been idle
 * (no new edit) for this long, or immediately once this many uncommitted edits have piled up (never
 * waiting for an idle period once the threshold is crossed). */
export const AUTO_CHECKIN_IDLE_MS = 20_000;
export const AUTO_CHECKIN_EDIT_THRESHOLD = 200;

/** 📌️ A tiny, framework-free debounce scheduler for the auto check-in policy: call {@link notify}
 * every time the uncommitted-edit count changes for the currently open editor session; it fires
 * `onCheckpoint` at most once per idle period — immediately once `threshold` is reached (never
 * waiting out the idle period once crossed), otherwise `idleMs` after the LAST `notify` call, and
 * never again until `notify(0)` (a landed checkpoint) clears the `pending` latch — the "never a
 * storm" guard: a `notify` that arrives while a checkpoint is already pending is a no-op. Deliberately
 * framework-free (`setTimeout`/`clearTimeout` only, no React) so it is unit-testable with vitest's
 * fake timers without mounting a component tree — `ShellHost`'s own effect is a thin wrapper around
 * one instance per open editor session, `cancel`ed on unmount/session-switch. */
export class AutoCheckinScheduler {
  private timer: ReturnType<typeof setTimeout> | null = null;
  private pending = false;

  private readonly onCheckpoint: () => void;
  private readonly idleMs: number;
  private readonly threshold: number;

  constructor(onCheckpoint: () => void, idleMs: number = AUTO_CHECKIN_IDLE_MS, threshold: number = AUTO_CHECKIN_EDIT_THRESHOLD) {
    this.onCheckpoint = onCheckpoint;
    this.idleMs = idleMs;
    this.threshold = threshold;
  }

  notify(uncommittedEditCount: number): void {
    if (uncommittedEditCount === 0) {
      this.cancel();
      this.pending = false;
      return;
    }
    if (this.pending) return;
    if (uncommittedEditCount >= this.threshold) {
      this.cancel();
      this.pending = true;
      this.onCheckpoint();
      return;
    }
    this.cancel();
    this.arm();
  }

  /** ⏳️ The checkpoint just asked for cannot be dispatched now — its document is loading, its port is not bound, its
   * history is under edit: the latch is released and the idle period starts again, so the check-in is asked for again
   * instead of being lost or told to a person who pressed nothing (live finding O4). */
  defer(): void {
    this.cancel();
    this.pending = false;
    this.arm();
  }

  private arm(): void {
    this.timer = setTimeout(() => {
      this.timer = null;
      this.pending = true;
      this.onCheckpoint();
    }, this.idleMs);
  }

  cancel(): void {
    if (this.timer != null) {
      clearTimeout(this.timer);
      this.timer = null;
    }
  }
}

/** ⏳️ Whether an AUTOMATIC check-in waits (live finding O4): an automatic action never surfaces a refusal, so it is not
 * dispatched into a document that cannot take a checkpoint now — one that is loading (the guest would answer
 * `document.loading`), or one that is attached while its port is not bound (what it published would reach no folder and
 * no hub). Corpus `🧫️fixtures/🧫️automatic-checkin/🔣️.json`. */
export function automaticCheckinWaitsV1(document: Readonly<{ loading: boolean; attached: boolean; bound: boolean }>): boolean {
  return document.loading || (document.attached && !document.bound);
}

/** 📌️ The checkpoint message a `framework.checkin` `submit` carries: its trimmed `message`, else `"check-in"`. */
export function checkinSubmitMessageV1(args: unknown): string {
  const message = typeof args === "object" && args !== null && typeof (args as { readonly message?: unknown }).message === "string" ? (args as { readonly message: string }).message.trim() : "";
  return message === "" ? "check-in" : message;
}

/** 🛂️ What a checkpoint request does while the focused program's history may be under edit (e2e R2-6): outside a
 * session it dispatches `commitCheckpoint`; inside one the guest freezes the history (`timeTravel.frozen`), so an
 * automatic check-in (`"auto"`: idle, edit count, close) waits for the next one after the session and an explicit one is
 * told why — no `commitCheckpoint` reaches the guest from either. */
export function checkpointGateV1(timeTravel: HistoryTimeTravel | null, message: string): "dispatch" | "wait" | "frozen" {
  if (timeTravel === null) return "dispatch";
  return message === "auto" ? "wait" : "frozen";
}

/** 🔩️ The identity a checkpoint-on-close is keyed on: one program's one document, `null` when no editor holds one. A
 * view-state rewrite (every finalize, the New-alternative submit) mints a new session object of the SAME program, which
 * keeps this key and so closes nothing (e2e R2-6). */
export function checkpointOnCloseKeyV1(editor: boolean, program: { readonly pluginId: string; readonly instanceId: number } | null, documentId: string | null): string | null {
  return editor && program !== null && documentId !== null && documentId !== "" ? `${program.pluginId}#${program.instanceId}@${documentId}` : null;
}

/** 🛬️ Runs `onClose` — the closure of the render that opened `key` — when `key` changes or the shell unmounts: the
 * document that is being left checkpoints, never the one that replaced it. */
export function useCheckpointOnCloseV1(key: string | null, onClose: () => void): void {
  useEffect(() => (key === null ? undefined : onClose), [key]);
}

/** ⚓️ The document a sync attach addresses: a target's own document (a hub document, or the one a remembered folder
 * reconnects), else the program's own document identity — the
 * id its store stamps on every envelope it publishes (`ReadDocumentIdentity`), so the actor admits the program's edits as
 * that document's instead of refusing each batch `local.backbone-scope-mismatch` (e2e R2-4). `null`: the program holds no
 * document, and there is nothing to attach. */
export function syncAttachDocumentIdV1(target: { readonly kind: "folder" | "file" | "remote"; readonly documentId?: string | null }, identity: { readonly parent_document_id: string | null } | null): string | null {
  const own = target.documentId ?? null;
  const documentId = own ?? identity?.parent_document_id ?? null;
  return documentId === "" ? null : documentId;
}

/** 📌️ The hub Check In's own status vocabulary: a running phase with its progress, and one sentence
 * per terminal outcome and refusal. Mirrors `DocumentCheckInPhaseV1`/`DocumentCheckInRefusalV1`. */
const CHECKIN_STATUS_LABELS = {
  running: { en: "Checking in…", de: "Wird eingecheckt…" },
  ready: { en: "Checked in", de: "Eingecheckt" },
  cancelled: { en: "Check-in cancelled", de: "Einchecken abgebrochen" },
  "unknown-head": { en: "Check-in refused: the hub does not know this version", de: "Einchecken abgelehnt: Der Hub kennt diesen Stand nicht" },
  "stale-head": { en: "Already checked in: a newer check-in exists", de: "Bereits eingecheckt: Es gibt einen neueren Check-in" },
  "active-checkpoint-changed": { en: "Check-in collided with another check-in; try again", de: "Einchecken kollidierte mit einem anderen Check-in; bitte erneut versuchen" },
  "ledger-not-replayable": { en: "Check-in refused: an approval in this range is checked in on its own", de: "Einchecken abgelehnt: Eine Freigabe in diesem Bereich wird separat eingecheckt" },
  "codec-refused": { en: "Check-in refused: the document could not be rebuilt", de: "Einchecken abgelehnt: Das Dokument konnte nicht wiederhergestellt werden" },
  "authority-changed": { en: "Check-in stopped: you can no longer edit this document", de: "Einchecken gestoppt: Sie dürfen dieses Dokument nicht mehr bearbeiten" },
  unavailable: { en: "Check-in unavailable; try again", de: "Einchecken nicht verfügbar; bitte erneut versuchen" },
} as const satisfies Readonly<Record<string, FrozenLabel>>;

/** 📌️ One sentence for a hub Check In status; a running one carries its `completed/total` units. */
export function checkinStatusText(status: Readonly<{ phase: string; progress: Readonly<{ completedUnits: number; totalUnits: number }>; refusal?: string }>, locale: string): string {
  if (status.phase === "ready") return frozenLabelText(CHECKIN_STATUS_LABELS.ready, locale);
  if (status.phase === "cancelled") return frozenLabelText(CHECKIN_STATUS_LABELS.cancelled, locale);
  if (status.phase === "failed") return frozenLabelText(CHECKIN_STATUS_LABELS[(status.refusal ?? "unavailable") as keyof typeof CHECKIN_STATUS_LABELS] ?? CHECKIN_STATUS_LABELS.unavailable, locale);
  return `${frozenLabelText(CHECKIN_STATUS_LABELS.running, locale)} ${status.progress.completedUnits}/${status.progress.totalUnits}`;
}

const CHECKIN_ABORT_LABEL: FrozenLabel = { en: "Cancel check-in", de: "Einchecken abbrechen" };
/** 🛑️ The running Check In's own cancel control. */
export function checkinAbortText(locale: string): string {
  return frozenLabelText(CHECKIN_ABORT_LABEL, locale);
}

/** 👁️✏️ ticket §C5 item 5 — "viewers never checkpoint": the one predicate gating BOTH the
 * `#s-checkin` affordance's presence and the auto check-in timer's arming, mirroring
 * `isMutationKindDefinition`'s "one definition of what counts as an editing verb" precedent —
 * checkpoint is exactly such a verb. `VcsArtifactApp`'s own host-side guard already rejects a
 * viewer's `CommitCheckpoint` dispatch regardless; this is the client-side mirror that keeps the
 * affordance from ever reaching the wire in the first place. */
export function canCheckIn(role: AppRole | undefined): boolean {
  return role === "editor";
}

/** 🚦️ ticket §C5 — the sync status pill's three-way vocabulary, derived from `ArtifactSyncStatus`. A
 * non-live remote takes priority over a pending-mutation count (the user needs to know the
 * connection itself is degraded before anything about local pending edits); `null` (no status event
 * observed yet, e.g. before the document's first `open`) reads as `remote: "detached"`. */
export type SyncPillState = { readonly kind: "persisted" } | { readonly kind: "unsaved"; readonly failure: Readonly<{ code: string }> | null } | { readonly kind: "pending"; readonly count: number } | { readonly kind: "remote"; readonly remote: "connected" | "connecting" | "backoff" | "detached" };

export function computeSyncPillState(status: ArtifactSyncStatus | null): SyncPillState {
  const saved = deriveSavedStateV1(status);
  if (saved.kind === "unsaved" && saved.failure !== null) return { kind: "unsaved", failure: saved.failure };
  if (!status || status.remote.kind !== "live") {
    return { kind: "remote", remote: !status ? "detached" : status.remote.kind === "live" ? "connected" : status.remote.kind };
  }
  if (status.pendingMutations > 0) return { kind: "pending", count: status.pendingMutations };
  return saved.kind === "saved" ? { kind: "persisted" } : { kind: "unsaved", failure: null };
}

const SYNC_STATUS_PERSISTED_LABEL: FrozenLabel = { en: "Persisted", de: "Gespeichert" };
const SYNC_STATUS_UNSAVED_LABEL: FrozenLabel = { en: "Unsaved", de: "Nicht gespeichert" };
const SYNC_STATUS_PENDING_LABEL: FrozenLabel = { en: "Pending", de: "Ausstehend" };
const SYNC_STATUS_REMOTE_LABEL: FrozenLabel = { en: "Remote", de: "Remote" };
const SYNC_STATUS_NOT_CONNECTED_LABEL: FrozenLabel = { en: "Not connected", de: "Nicht verbunden" };
const SYNC_STATUS_NO_HUB_LABEL: FrozenLabel = { en: "File or folder", de: "Datei oder Ordner" };
const SYNC_STATUS_REMOTE_STATE_LABEL: Readonly<Record<"connected" | "connecting" | "backoff", FrozenLabel>> = {
  connected: { en: "connected", de: "verbunden" },
  connecting: { en: "connecting", de: "verbindet" },
  backoff: { en: "backoff", de: "erneuter Versuch" },
};

/** 🚦️ Localized pill text for `#s-sync-status` — matches contract §C5's own vocabulary (`persisted |
 * pending(n) | remote(connected|connecting|backoff|detached)`) closely enough that a state can be
 * read back off the rendered string in either locale, not just English. A page without a hub (`hub: false`) has nothing
 * remote to speak of, so a detached document is named by what it can still be attached to. */
export function syncPillText(state: SyncPillState, locale: string, hub = true): string {
  if (state.kind === "persisted") return frozenLabelText(SYNC_STATUS_PERSISTED_LABEL, locale);
  if (state.kind === "unsaved") return state.failure === null ? frozenLabelText(SYNC_STATUS_UNSAVED_LABEL, locale) : `${frozenLabelText(SYNC_STATUS_UNSAVED_LABEL, locale)}: ${saveFailureTextV1(state.failure, locale)}`;
  if (state.kind === "pending") return `${frozenLabelText(SYNC_STATUS_PENDING_LABEL, locale)} (${state.count})`;
  if (state.remote === "detached") return frozenLabelText(hub ? SYNC_STATUS_NOT_CONNECTED_LABEL : SYNC_STATUS_NO_HUB_LABEL, locale);
  return `${frozenLabelText(SYNC_STATUS_REMOTE_LABEL, locale)}: ${frozenLabelText(SYNC_STATUS_REMOTE_STATE_LABEL[state.remote], locale)}`;
}
//#endregion 🔖️CheckInAndSyncStatus

//#region 🎥️TutorialUiBridge
/** 🕹️ Copies the exact typed selection projection without retaining mutable manifest arrays or invoking special object keys. */
function captureInteractionSelection(interaction: InteractionState): TutorialUiSnapshot["interactionSelection"] {
  const selection: Record<string, { granularity: string; ids: string[]; anchorId?: string }> = {};
  for (const [domainId, current] of Object.entries(interaction.selection)) {
    const captured = { granularity: current.granularity, ids: [...current.ids], ...(current.anchorId === undefined ? {} : { anchorId: current.anchorId }) };
    Object.defineProperty(selection, domainId, { value: captured, enumerable: true, writable: true, configurable: true });
  }
  return selection;
}

/** 🛡️ Converts the generated optional-value map into the total runtime selection projection. */
function tutorialInteractionSelection(selection: TutorialUiSnapshot["interactionSelection"]): InteractionState["selection"] {
  const result: Record<string, DomainSelection> = {};
  for (const [domainId, current] of Object.entries(selection)) {
    if (!current) continue;
    const captured = { granularity: current.granularity, ids: [...current.ids], ...(current.anchorId === undefined ? {} : { anchorId: current.anchorId }) };
    Object.defineProperty(result, domainId, { value: captured, enumerable: true, writable: true, configurable: true });
  }
  return result;
}

/** 🎥️ Captures the shell's current `ShellState`, its local interaction (`LocalInteractionStoreV1`) and the active session as a renderer-neutral `TutorialUiSnapshot` — the recorder's periodic full-snapshot keyframes and the `TutorialBar`'s "record" path both call this. See the Rust doc comment on `TutorialUiSnapshot` for why this is deliberately NOT a serialization of `ShellState` itself. */
export function captureTutorialUiSnapshot(state: ShellState, interaction: InteractionState, session: ActiveSession | null): TutorialUiSnapshot {
  const activeUtilityByWindowId: Record<string, string> = {};
  for (const [windowId, utilityId] of Object.entries(state.actionPane.activeUtilityByWindowId)) {
    if (utilityId) activeUtilityByWindowId[windowId] = utilityId;
  }
  const activePanelTabByGroup: Record<string, string> = {};
  for (const anchor of ANCHORS) {
    const panelState = state.layout.panels[anchor];
    const tabId = panelState.path[panelState.path.length - 1];
    if (panelState.visible && tabId) activePanelTabByGroup[anchor] = tabId;
  }
  return {
    activeModeId: session?.viewState.activeModeId,
    focusedWindowId: state.layout.activeWindowId ?? undefined,
    activeUtilityByWindowId,
    activeToolId: state.actionPane.activeToolId ?? undefined,
    layout: captureCurrentFrameworkLayout(state.layout.shellLayout),
    activePanelTabByGroup,
    panelJson: session?.viewState.panelJson,
    interactionSelection: captureInteractionSelection(interaction),
    openDialogId: state.overlays.dialogs.at(-1)?.dialogId,
    expandedTreeIds: Object.entries(state.layout.treeOpenStates).filter(([, open]) => open).map(([id]) => id),
    commandPanelOpen: state.overlays.searchOpen,
  };
}

/** 🎥️ Context every `applyTutorialUiSnapshotToShell`/`applyTutorialUiChangeToShell` call needs beyond `dispatch` itself — resolved once per render by the caller (the director/seek/deviation-converge paths all share it). */
export type TutorialUiBridgeContext = {
  readonly session: ActiveSession | null;
  readonly restoreDialog: (dialogId: string, seedArgs?: Readonly<Record<string, unknown>>) => ShellDialogV1 | null;
  readonly appLabelsOverlay: PluginAppLabelsOverlay;
  readonly terminology: string;
  readonly locale: string;
  readonly interactionSelection: () => InteractionState["selection"];
  readonly publishInteractionSelection: (selection: InteractionState["selection"]) => void;
};

/** 🎥️ Applies a full `TutorialUiSnapshot` (a `TutorialUiSample::Snapshot`, or the composed target of a seek/deviation-converge) onto the live `ShellState` — snaps every field instantly (camera is the only interpolated track, applied separately by the director). Dispatches the atomic `APPLY_TUTORIAL_UI_SNAPSHOT` for shell-owned fields, including typed interaction selection, plus one `SET_SESSION` for `ActiveSession.viewState`'s `activeModeId`/`panelJson`. */
export function applyTutorialUiSnapshotToShell(dispatch: (action: ShellAction) => void, snapshot: TutorialUiSnapshot, ctx: TutorialUiBridgeContext): void {
  const windowKinds = ctx.session?.app.windowKinds.map((kind) => ({ id: kind.id, label: kind.label })) ?? [];
  const seed = applyFrameworkLayoutSeed(snapshot.layout, windowKinds, ctx.appLabelsOverlay, ctx.terminology, ctx.locale);
  const panelPatches: Partial<Record<Anchor, { readonly visible: boolean; readonly path: readonly string[] }>> = {};
  for (const anchor of ANCHORS) {
    const tabId = snapshot.activePanelTabByGroup[anchor];
    panelPatches[anchor] = tabId ? { visible: true, path: [tabId] } : { visible: false, path: [] };
  }
  const treeOpenStates: Record<string, boolean> = {};
  for (const id of snapshot.expandedTreeIds) treeOpenStates[id] = true;
  const activeUtilityByWindowId: Record<string, string | null> = {};
  for (const [windowId, utilityId] of Object.entries(snapshot.activeUtilityByWindowId)) {
    if (utilityId !== undefined) activeUtilityByWindowId[windowId] = utilityId;
  }
  dispatch({
    type: "APPLY_TUTORIAL_UI_SNAPSHOT",
    snapshot: {
      activeWindowId: snapshot.focusedWindowId ?? null,
      shellLayout: seed.modeLayout,
      extraWindowInstances: seed.extraInstances,
      panelPatches,
      treeOpenStates,
      activeUtilityByWindowId,
      activeToolId: snapshot.activeToolId ?? null,
      dialog: snapshot.openDialogId === undefined ? null : ctx.restoreDialog(snapshot.openDialogId),
      commandPanelOpen: snapshot.commandPanelOpen,
    },
  });
  ctx.publishInteractionSelection(tutorialInteractionSelection(snapshot.interactionSelection));
  if (ctx.session) {
    dispatch({
      type: "SET_SESSION",
      value: (current) =>
        current
          ? {
              ...current,
              viewState: {
                ...current.viewState,
                activeModeId: snapshot.activeModeId ?? current.viewState.activeModeId,
                panelJson: snapshot.panelJson ?? current.viewState.panelJson,
              },
            }
          : current,
    });
  }
}

/** 🎥️ Applies one sparse `TutorialUiChange` (a `TutorialUiSample::Delta` entry, replayed by the director's per-tick `tutorialSlice`) onto the live `ShellState` by dispatching the SAME existing, targeted `ShellAction`s the real UI's own interactions use — never a bespoke tutorial-only mutation channel. */
export function applyTutorialUiChangeToShell(dispatch: (action: ShellAction) => void, change: TutorialUiChange, ctx: TutorialUiBridgeContext): void {
  switch (change.kind) {
    case "activeMode":
      if (!ctx.session) return;
      dispatch({ type: "SET_SESSION", value: (current) => (current ? { ...current, viewState: { ...current.viewState, activeModeId: change.id } } : current) });
      return;
    case "focusedWindow":
      dispatch({ type: "SET_ACTIVE_WINDOW_ID", value: change.id ?? null });
      return;
    case "activeUtility":
      dispatch({ type: "SET_ACTIVE_UTILITY", windowId: change.windowId, utilityId: change.utilityId ?? null });
      return;
    case "activeTool":
      dispatch({ type: "SET_ACTIVE_TOOL", toolId: change.id ?? null });
      return;
    case "layout": {
      const windowKinds = ctx.session?.app.windowKinds.map((kind) => ({ id: kind.id, label: kind.label })) ?? [];
      const seed = applyFrameworkLayoutSeed(change.layout, windowKinds, ctx.appLabelsOverlay, ctx.terminology, ctx.locale);
      dispatch({ type: "SET_SHELL_LAYOUT", value: seed.modeLayout });
      dispatch({ type: "SET_EXTRA_WINDOW_INSTANCES", value: seed.extraInstances });
      return;
    }
    case "panelTab": {
      const anchor = change.group as Anchor;
      if (!(ANCHORS as readonly string[]).includes(anchor)) return;
      dispatch({ type: "SET_PANEL_VISIBLE", anchor, value: change.tabId != null });
      dispatch({ type: "SET_PANEL_PATH", anchor, value: change.tabId ? [change.tabId] : [] });
      return;
    }
    case "panelState":
      if (!ctx.session) return;
      dispatch({ type: "SET_SESSION", value: (current) => (current ? { ...current, viewState: { ...current.viewState, panelJson: change.panelJson } } : current) });
      return;
    case "selection": {
      const selection = { ...ctx.interactionSelection() };
      if (change.ids.length === 0) delete selection[change.domainId];
      else Object.defineProperty(selection, change.domainId, { value: { granularity: change.granularity, ids: [...change.ids] }, enumerable: true, writable: true, configurable: true });
      ctx.publishInteractionSelection(selection);
      return;
    }
    case "dialog":
      dispatch({ type: "RESTORE_TUTORIAL_DIALOG", value: change.id ? ctx.restoreDialog(change.id, change.args as Record<string, unknown> | undefined) : null });
      return;
    case "treeExpansion":
      dispatch({ type: "SET_TREE_OPEN_STATE", id: change.id, open: change.expanded });
      return;
    case "commandPanel":
      dispatch({ type: "SET_SEARCH_OPEN", value: change.open });
      return;
    default:
      return;
  }
}
//#endregion 🎥️TutorialUiBridge
//#endregion ShellHelpers
