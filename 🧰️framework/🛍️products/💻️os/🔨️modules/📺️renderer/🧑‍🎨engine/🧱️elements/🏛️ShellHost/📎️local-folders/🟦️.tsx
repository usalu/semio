import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
// #region 🧲️Header
/** 📁️ The device's remembered folder bindings — `os.config.local-folders`, an event-sourced, persisted local-only config
 * facet kept in this shell's own storage (never shared, never in a URL) — and the accessible offer to reconnect one. When a
 * program boots holding a document this device once attached to a folder, the shell offers "Reconnect folder"; the person's
 * own action reattaches it, and the folder's archive is restored like a fresh load (`restoreDocumentArchiveV1`). Ticket
 * 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING follow-up 4.
 * @see ../../../../../../🎚️config/🧬️schema/🧬️mutations/📎️attach-local-folder/🧬️schema/🔣️.json */
// #endregion 🧲️Header

// #region 🔌️Adapters
import * as React from "../../⚛️react-port/🟦️.ts";
import { OsShellConfig, type StoragePort } from "@semio-tech/framework";
import { applyLocalFoldersConfigMutation, LOCAL_FOLDERS_CONFIG_SCHEMA, type LocalFolderBinding, type LocalFolderBindings, type LocalFoldersConfigMutation } from "@semio-tech/framework/config/mutations";
import { Button, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
// #endregion 🔌️Adapters

//#region 🔖️EventLog
/** 🫙️ No binding remembered. */
export const EMPTY_LOCAL_FOLDER_BINDINGS_V1: LocalFolderBindings = { bindings: [] };

/** 🧾️ The persisted event log of the facet: every mutation this device committed, in order. */
export type LocalFoldersEventLogV1 = { readonly version: 1; readonly events: readonly LocalFoldersConfigMutation[] };

const text = (value: unknown, maximum: number): value is string => typeof value === "string" && value.length > 0 && value.length <= maximum;

/** 🔎️ One persisted event read against the payload schemas (`📎️attach-local-folder`, `✂️detach-local-folder`); `null` when
 * it is not one. */
export function localFoldersMutationOfValueV1(value: unknown): LocalFoldersConfigMutation | null {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return null;
  const row = value as Record<string, unknown>;
  const keys = Object.keys(row).sort().join(",");
  if (row.mutation === "detachLocalFolder") return keys === "documentId,mutation" && text(row.documentId, 512) ? { mutation: "detachLocalFolder", documentId: row.documentId } : null;
  if (row.mutation !== "attachLocalFolder" || keys !== "appId,documentId,folder,mutation,pluginId" || !text(row.documentId, 512) || !text(row.pluginId, 256) || !text(row.appId, 256)) return null;
  const folder = row.folder as Record<string, unknown> | null;
  if (typeof folder !== "object" || folder === null || Object.keys(folder).sort().join(",") !== "kind,path" || folder.kind !== "path" || !text(folder.path, 4096)) return null;
  return { mutation: "attachLocalFolder", documentId: row.documentId, pluginId: row.pluginId, appId: row.appId, folder: { kind: "path", path: folder.path } };
}

/** 📖️ The facet's committed events; a log that does not read as one is empty — nothing is reattached from it. */
export function readLocalFolderEventsV1(storage: StoragePort): readonly LocalFoldersConfigMutation[] {
  const raw = new OsShellConfig(storage).getPreference(LOCAL_FOLDERS_CONFIG_SCHEMA);
  if (raw === undefined) return [];
  try {
    const value = JSON.parse(raw) as { readonly version?: unknown; readonly events?: unknown };
    if (value.version !== 1 || !Array.isArray(value.events)) return [];
    const events = value.events.map(localFoldersMutationOfValueV1);
    return events.every((event) => event !== null) ? (events as LocalFoldersConfigMutation[]) : [];
  } catch {
    return [];
  }
}

/** 🧮️ The bindings the committed events fold to. */
export function replayLocalFolderEventsV1(events: readonly LocalFoldersConfigMutation[]): LocalFolderBindings {
  return events.reduce(applyLocalFoldersConfigMutation, EMPTY_LOCAL_FOLDER_BINDINGS_V1);
}

/** 📚️ This device's remembered folder bindings. */
export function readLocalFolderBindingsV1(storage: StoragePort): LocalFolderBindings {
  return replayLocalFolderEventsV1(readLocalFolderEventsV1(storage));
}

/** ✍️ Appends one mutation to the facet's local-only log and answers the bindings it folds to. A mutation that changes
 * nothing is not recorded. */
export function commitLocalFoldersConfigMutationV1(storage: StoragePort, mutation: LocalFoldersConfigMutation): LocalFolderBindings {
  const events = readLocalFolderEventsV1(storage);
  const before = replayLocalFolderEventsV1(events);
  const after = applyLocalFoldersConfigMutation(before, mutation);
  if (after === before) return before;
  new OsShellConfig(storage).setPreference(LOCAL_FOLDERS_CONFIG_SCHEMA, JSON.stringify({ version: 1, events: [...events, mutation] } satisfies LocalFoldersEventLogV1));
  return after;
}
//#endregion 🔖️EventLog

//#region 🔖️Reconnect
/** 🪪️ The program and the document identity a booted session holds. */
export type LocalFolderIdentityV1 = Readonly<{ documentId: string; pluginId: string; appId: string }>;

/** 📎️ The binding to offer for reconnection, unless the document is attached already: the one remembered for this very
 * document in this program, else the program's most recently attached one. A program that mints a fresh document identity
 * on every boot never meets its remembered identity again, so its own folder is offered back instead and the reconnect
 * adopts the remembered identity ({@link SyncAttachTargetV1}'s `documentId`). */
export function localFolderReconnectOfferV1(bindings: LocalFolderBindings, identity: LocalFolderIdentityV1 | null, attachedDocumentIds: ReadonlySet<string>): LocalFolderBinding | null {
  if (identity === null || attachedDocumentIds.has(identity.documentId)) return null;
  const ofProgram = bindings.bindings.filter((binding) => binding.pluginId === identity.pluginId && binding.appId === identity.appId);
  const offer = ofProgram.find((binding) => binding.documentId === identity.documentId) ?? ofProgram.at(-1) ?? null;
  return offer !== null && attachedDocumentIds.has(offer.documentId) ? null : offer;
}

/** 💾️ What the shell does by itself so a reload never loses committed edits (local-first: a document is persisted local-only from its first edit, without a gesture): reattach the folder this device remembers for the program, adopting its identity, or attach the program's own folder under `<dataDir>/os/autosave`. */
export type LocalFolderAutoPersistenceV1 = Readonly<{ kind: "reconnect"; binding: LocalFolderBinding }> | Readonly<{ kind: "attach"; path: string }>;

const autosaveSegmentV1 = (value: string): string => value.replace(/[^A-Za-z0-9._-]+/gu, "_");

/** 🏡️ The program's own folder under `<dataDir>/os/autosave`. */
export function localFolderAutosavePathV1(dataDir: string, program: Readonly<{ pluginId: string; appId: string }>): string {
  return `${dataDir.replace(/[\\/]+$/u, "")}/os/autosave/${autosaveSegmentV1(program.pluginId)}-${autosaveSegmentV1(program.appId)}`;
}

/** 🪪️ The identity a read answered, only for the very program instance it was read from: a session switch replaces the
 * program before the next read, and the previous program's document is never attributed to its successor. */
export function localFolderProgramIdentityV1(read: Readonly<{ program: string; identity: LocalFolderIdentityV1 }> | null, program: string | null): LocalFolderIdentityV1 | null {
  return read !== null && read.program === program ? read.identity : null;
}

/** 🗑️ The documents whose remembered autosave folder the one just attached there supersedes: a program's own folder is
 * offered back for its newest attachment only, so an imported or replaced document is the one a reload restores. Folders the
 * person chose are kept, and superseded documents stay stored in the folder. */
export function localFolderSupersededBindingsV1(bindings: LocalFolderBindings, attached: LocalFolderBinding, dataDir: string | undefined): readonly string[] {
  if (!dataDir || attached.folder.path !== localFolderAutosavePathV1(dataDir, attached)) return [];
  return bindings.bindings.filter((binding) => binding.documentId !== attached.documentId && binding.pluginId === attached.pluginId && binding.appId === attached.appId && binding.folder.path === attached.folder.path).map((binding) => binding.documentId);
}

/** 💽️ The folder autosave decision when the browser library does not own the document. A program that holds content of its own attaches under its own identity. The last open document has priority over other remembered folders.
 * @see localFolderReconnectOfferV1 */
export function localFolderAutoPersistenceV1(dataDir: string | undefined, bindings: LocalFolderBindings, identity: LocalFolderIdentityV1 | null, attachedDocumentIds: ReadonlySet<string>, holdsDocument = false, last: Readonly<{ documentId: string; path: string }> | null = null, browserLibrary = false): LocalFolderAutoPersistenceV1 | null {
  if (browserLibrary || !dataDir || identity === null || attachedDocumentIds.has(identity.documentId)) return null;
  const ofProgram = bindings.bindings.filter((binding) => binding.pluginId === identity.pluginId && binding.appId === identity.appId);
  if (ofProgram.some((binding) => attachedDocumentIds.has(binding.documentId))) return null;
  if (last !== null && !attachedDocumentIds.has(last.documentId) && (!holdsDocument || last.documentId === identity.documentId)) return { kind: "reconnect", binding: { documentId: last.documentId, pluginId: identity.pluginId, appId: identity.appId, folder: { kind: "path", path: last.path } } };
  const offer = localFolderReconnectOfferV1(bindings, identity, attachedDocumentIds);
  if (offer !== null && (!holdsDocument || offer.documentId === identity.documentId)) return { kind: "reconnect", binding: offer };
  return { kind: "attach", path: localFolderAutosavePathV1(dataDir, identity) };
}

/** 🛟️ Whether a program boot has a saved document of this app to restore. A saved document wins over the boot example at
 * every start: an example is opened only when nothing saved is remembered. */
export function localFolderBootRestoresV1(dataDir: string | undefined, bindings: LocalFolderBindings, program: Readonly<{ pluginId: string; appId: string }>): boolean {
  return Boolean(dataDir) && bindings.bindings.some((binding) => binding.pluginId === program.pluginId && binding.appId === program.appId);
}

/** ⛔️ Why a static site must not autosave to a folder: its documents belong to the browser library, and a folder there is a store nobody lists. `null` where autosave may run. */
export function folderAutosaveRefusalV1(staticSite: boolean, browserLibrary: boolean, locale: string): string | null {
  if (!staticSite || browserLibrary) return null;
  return localizedLabelTextV1({ en: "This page was built without the document library and cannot save. Export the document to keep it.", de: "Diese Seite wurde ohne Dokumentbibliothek gebaut und kann nicht speichern. Exportiere das Dokument, um es zu behalten." }, locale);
}

/** 🚦️ Whether a program's identity may be read, which is what attaches its stored copy: not while its boot example still loads. @see ./🧪️tests/💾️autosave/autosave.test.ts */
export function localFolderIdentityReadableV1(pluginId: string, instanceId: number, exampleLoadingProgram: string | null): boolean {
  return exampleLoadingProgram !== `${pluginId}:${instanceId}`;
}

/** 🏷️ The name a person knows a folder by: its last path segment. */
export function localFolderNameV1(path: string): string {
  const segments = path.split(/[\\/]+/u).filter((segment) => segment.length > 0);
  return segments.at(-1) ?? path;
}

/** 🛎️ The accessible offer to reconnect a remembered folder: a polite status naming the folder, with "Reconnect folder"
 * (the person's own gesture reattaches it) and "Forget folder". Texts arrive localized. */
export function LocalFolderReconnectBand(props: Readonly<{ message: string; reconnect: string; forget: string; label: string; busy: boolean; onReconnect: () => void; onForget: () => void }>): React.ReactElement {
  const { message, reconnect, forget, label, busy, onReconnect, onForget } = props;
  return (
    <SharedBorderRow role="status" aria-live="polite" aria-label={label} data-semio-folder-reconnect={busy ? "reconnecting" : "offered"} className="max-w-[90vw] bg-menu text-sm">
      <SharedBorderRowCell className="px-double py-single"><span id="s-folder-reconnect-message">{message}</span></SharedBorderRowCell>
      <Button icon="folder-open" type="button" variant="outline" id="s-folder-reconnect" disabled={busy} aria-busy={busy} onClick={onReconnect}>
        {reconnect}
      </Button>
      <Button icon="trash-2" type="button" variant="outline" id="s-folder-forget" disabled={busy} onClick={onForget}>
        {forget}
      </Button>
    </SharedBorderRow>
  );
}
//#endregion 🔖️Reconnect
