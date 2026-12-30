// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/ShellHost/local-catalog/component.ts
/** 🗂️ The shell's host-owned local document catalog — `os.config.local-catalog`, persisted local-only in the device's
 * data folder (`${S_DATA_DIR}/os`) — and the guest route to it. A guest runs without a filesystem (every wasm32 shell), so a
 * document it wants kept on this device (a studio persisted into a folder, bound to a file, or imported) reaches the host as
 * `replayShellCommand os.local-catalog.admit` with the document's own pack/spr pair: the host writes the document into its
 * folder lane through the store worker (the sync card's `open` + `localDocumentArchive` path), then records the admission as
 * an `admitLocalDocument` mutation of the catalog facet — write first, record second, so a failed or abandoned write never
 * lists a document that is not on disk (a write counts only once the lane reads the same archive back).
 * `os.local-catalog.retire` unlists one (its events stay on disk). The landing app is handed every kept document it has not
 * seen yet as `applyLocalCatalogDocument {documentId, pack, spr}` (a retained, idempotent catalog job), so a studio kept
 * before a reload is listed and opens again. Pure helpers and en + de copy only; the shell wires them.
 * Ticket 26/09/23/END-TO-END-OS-HUB-COLLABORATION-MCP (SH2, route B).
 * @see ../../../../../../🎚️config/🧬️schema/🧬️mutations/📥️admit-local-document/🟦️.ts */
// #endregion 🧲️Header

import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { decodePackValue } from "@semio-tech/framework/packs";
import { decodeDocumentArchiveBytes, encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { type PersistenceBinding } from "@semio-tech/framework/backbone";
import { isBrowserFolderPathV1 } from "../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import type { MutationEnvelope } from "@semio-tech/framework/replication";

import {
  admitLocalDocument,
  LOCAL_CATALOG_CONFIG_SCHEMA,
  localCatalogMutationDiffPair,
  type LocalCatalog,
  type LocalCatalogConfigMutation,
  type LocalDocument,
  type LocalDocumentStorage
} from "@semio-tech/framework/config/mutations";
import { applyLocalCatalogDiff, decodeLocalCatalogDiff, decodeLocalCatalogValue } from "@semio-tech/framework/config/mutations";

//#region 🔖️Contract
/** 🧭️ The lane's two guest commands and the landing app's re-hydration action. */
export const LOCAL_CATALOG_ACTIONS_V1 = { admit: "os.local-catalog.admit", retire: "os.local-catalog.retire", rehydrate: "applyLocalCatalogDocument" } as const;

/** 🗂️ The catalog before its persisted archive arrives (or on a device without a data folder). */
export const EMPTY_LOCAL_CATALOG_V1: LocalCatalog = { documents: [] };

/** 📏️ Upper bound of one identifier, schema id or name the lane admits. */
export const LOCAL_CATALOG_TEXT_MAXIMUM_BYTES_V1 = 256;

/** 📏️ Upper bound of one target path. */
export const LOCAL_CATALOG_TARGET_MAXIMUM_BYTES_V1 = 4096;

/** 📏️ Upper bound of the base64 pack + spr text one admission carries (the archive's own byte authority is checked again
 * when it is encoded). */
export const LOCAL_CATALOG_DOCUMENT_MAXIMUM_BASE64_BYTES_V1 = 24 * 1024 * 1024;

/** ⏱️ How long the host waits for a folder write to read back identically before it reports the write as failed. */
export const LOCAL_CATALOG_WRITE_DEADLINE_MS_V1 = 30_000;

/** ⏱️ How long the host waits for a kept document's lane to answer a read before it skips the document. */
export const LOCAL_CATALOG_READ_DEADLINE_MS_V1 = 10_000;

/** 🚫️ Every way the lane refuses a guest command, one reason per thing the user can act on. */
export type LocalCatalogRefusalV1 = "no-data-folder" | "invalid-request" | "document-unknown" | "write-failed" | "cancelled";

/** 📥️ A validated admission: the catalog entry, the document archive to write and the folder binding it goes to. */
export type LocalCatalogAdmissionV1 = Readonly<{ document: LocalDocument; archive: Uint8Array; references?: readonly string[]; binding: Extract<PersistenceBinding, { kind: "folder" }> }>;
//#endregion 🔖️Contract

//#region 🔖️Admission
const utf8 = new TextEncoder();

function boundedText(value: unknown, maximumBytes: number, allowEmpty = false): string | null {
  if (typeof value !== "string" || (!allowEmpty && value.length === 0) || utf8.encode(value).byteLength > maximumBytes || /[\u0000-\u001f\u007f]/u.test(value) || value.trim() !== value) return null;
  return value;
}

function decodeBase64(value: unknown): Uint8Array | null {
  if (typeof value !== "string" || value.length > LOCAL_CATALOG_DOCUMENT_MAXIMUM_BASE64_BYTES_V1 || !/^[A-Za-z0-9+/]*={0,2}$/u.test(value) || value.length % 4 !== 0) return null;
  try {
    return Uint8Array.from(atob(value), (character) => character.charCodeAt(0));
  } catch {
    return null;
  }
}

function parentFolder(path: string): string {
  const cut = path.replace(/\/+$/u, "").lastIndexOf("/");
  return cut <= 0 ? "/" : path.slice(0, cut);
}

/** ⏱️ How often, and for how long at most, a kept-file open polls a retiring program before it gives up with `natural-file.program-retiring`. */
export const KEPT_OPEN_RETIREMENT_POLL_MS_V1 = 25;
export const KEPT_OPEN_RETIREMENT_DEADLINE_MS_V1 = 15_000;

/** 🧭️ How a kept-file open treats the document's live session: `load` when none is mounted, `focus` when its program is live, `await-retirement` while its program is sealed by a retirement in flight. Re-focusing a sealed instance showed no windows and let the retirement then remove the re-focused tab, so the open waits for the retirement to settle and then reloads from the folder. */
export function keptOpenRouteV1(existing: Readonly<{ sealed: boolean }> | undefined): "load" | "focus" | "await-retirement" {
  return existing === undefined ? "load" : existing.sealed ? "await-retirement" : "focus";
}

/** 📁️ Where a catalog entry's events live: its own folder, or the folder of its file (the document id names it inside that
 * folder's event log, exactly as the sync card binds a file). */
export function localCatalogBindingV1(document: LocalDocument): Extract<PersistenceBinding, { kind: "folder" }> {
  return { kind: "folder", dataClass: "persistedLocalOnly", path: document.storage === "file" ? parentFolder(document.target) : document.target };
}

/** 📍️ Lists a verified browser autosave at the folder already holding its archive. */
export function retiredBrowserAutosaveCatalogEntryV1(documents: readonly LocalDocument[], candidate: Omit<LocalDocument, "storage">, bindings: readonly PersistenceBinding[]): LocalDocument | null {
  const folder = bindings.find(binding => binding.kind === "folder" && binding.dataClass === "persistedLocalOnly");
  if (folder?.kind !== "folder" || folder.path !== candidate.target || !isBrowserFolderPathV1(folder.path) || documents.some(document => document.documentId === candidate.documentId)) return null;
  return { ...candidate, storage: "folder" };
}

/** 🔎️ Validates one `os.local-catalog.admit` request against the lane's bounds and resolves its target: an empty folder
 * target means the device's own `${dataDir}/os/local-documents/<id>`, which needs a data folder. */
export function localCatalogAdmissionV1(args: Readonly<Record<string, unknown>> | undefined, dataDir: string | undefined, nowMs: number): LocalCatalogAdmissionV1 | { readonly refusal: LocalCatalogRefusalV1 } {
  const documentId = boundedText(args?.documentId, LOCAL_CATALOG_TEXT_MAXIMUM_BYTES_V1);
  const schema = boundedText(args?.schema, LOCAL_CATALOG_TEXT_MAXIMUM_BYTES_V1);
  const name = boundedText(args?.name, LOCAL_CATALOG_TEXT_MAXIMUM_BYTES_V1, true);
  const storage: LocalDocumentStorage | null = args?.storage === "folder" || args?.storage === "file" ? args.storage : null;
  const requested = boundedText(args?.target ?? "", LOCAL_CATALOG_TARGET_MAXIMUM_BYTES_V1, true);
  const pack = decodeBase64(args?.pack);
  const spr = decodeBase64(args?.spr);
  if (documentId === null || schema === null || name === null || storage === null || requested === null || pack === null || spr === null || pack.byteLength === 0 || documentId.includes("/")) return { refusal: "invalid-request" };
  if (storage === "file" && !requested.startsWith("/")) return { refusal: "invalid-request" };
  if (storage === "folder" && requested !== "" && !requested.startsWith("/")) return { refusal: "invalid-request" };
  const folderRoot = dataDir?.replace(/\/+$/u, "");
  if (requested === "" && !folderRoot) return { refusal: "no-data-folder" };
  const target = requested === "" ? `${folderRoot}/os/local-documents/${documentId}` : requested;
  let archive: Uint8Array;
  try {
    archive = encodeDocumentArchiveBytes({ parent_pack: pack, parent_spr: spr, members: [] });
  } catch {
    return { refusal: "invalid-request" };
  }
  const document: LocalDocument = { documentId, schema, name, storage, target, admittedAtMs: Math.max(0, Math.floor(nowMs)) };
  return { document, archive, binding: localCatalogBindingV1(document) };
}

/** 🔎️ The document id of an `os.local-catalog.retire` request, or `null`. */
export function localCatalogDocumentIdV1(args: Readonly<Record<string, unknown>> | undefined): string | null {
  return boundedText(args?.documentId, LOCAL_CATALOG_TEXT_MAXIMUM_BYTES_V1);
}
//#endregion 🔖️Admission

//#region 🔖️Facet
/** 🧾️ One `MutationEnvelope` of the catalog facet: `diff.payload` is the sparse catalog diff the mutation names and
 * `inverse.inverseDiff` the sum of its concrete inverse mutations' diffs (`🎚️config/🧬️schema/🧬️mutations/🟦️.ts`). The store worker folds
 * the diff through the twin of the central applier and persists the result; no record of the catalog travels. */
export function localCatalogMutationEnvelopeV1(actor: string, mutation: LocalCatalogConfigMutation, base: LocalCatalog): MutationEnvelope {
  const { diff, inverse } = localCatalogMutationDiffPair(mutation, base);
  return {
    id: `local-catalog-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`,
    actor,
    document: LOCAL_CATALOG_CONFIG_SCHEMA,
    schemaVersion: LOCAL_CATALOG_CONFIG_SCHEMA,
    payloadHash: "",
    diff: { schemaId: LOCAL_CATALOG_CONFIG_SCHEMA, payload: diff },
    inverse: { targetOperation: mutation.mutation, inverseDiff: { schemaId: LOCAL_CATALOG_CONFIG_SCHEMA, payload: inverse }, baseVersion: 0, undoPolicy: "exactBaseOnly" },
  };
}

/** 🧮️ The catalog the envelopes' diffs fold to from `base`, in order, through the twin of the central applier; an envelope whose
 * payload is not a catalog diff is skipped. This is the shell's projection of another tab's mutations, and its optimistic
 * projection of its own until the store's archive replaces it. */
export function foldLocalCatalogEnvelopesV1(base: LocalCatalog, envelopes: readonly Pick<MutationEnvelope, "diff">[]): LocalCatalog {
  let catalog = base;
  for (const envelope of envelopes) {
    const diff = decodeLocalCatalogDiff(envelope.diff.payload);
    if (diff !== undefined) catalog = applyLocalCatalogDiff(catalog, diff);
  }
  return catalog;
}

/** 🗃️ The catalog a persisted archive holds, or `undefined` when the archive is not one. */
export function decodeLocalCatalogArchiveV1(archive: Uint8Array): LocalCatalog | undefined {
  try {
    return decodeLocalCatalogValue(decodePackValue(decodeDocumentArchiveBytes(archive).parent_pack as Uint8Array));
  } catch {
    return undefined;
  }
}

/** 📥️ The admission mutation for a validated request. */
export function localCatalogAdmitMutationV1(admission: LocalCatalogAdmissionV1): LocalCatalogConfigMutation {
  return admitLocalDocument(admission.document);
}

/** 🟰️ Whether two archives are byte for byte the same — the write verification's read-back test. */
export function sameLocalDocumentArchiveV1(left: Uint8Array, right: Uint8Array): boolean {
  return left.byteLength === right.byteLength && left.every((byte, index) => byte === right[index]);
}

function encodeBase64(bytes: Uint8Array | readonly number[]): string {
  let text = "";
  for (let index = 0; index < bytes.length; index += 0x8000) text += String.fromCharCode(...bytes.slice(index, index + 0x8000));
  return btoa(text);
}

/** 🗃️ The landing app's `applyLocalCatalogDocument` arguments for one kept document: its id and its archive's own pack/spr
 * pair (base64), or `null` when the bytes are not a document archive. */
export function localCatalogRehydrationArgumentsV1(kept: Readonly<{ document: LocalDocument; archive: Uint8Array }>): { readonly documentId: string; readonly pack: string; readonly spr: string } | null {
  try {
    const archive = decodeDocumentArchiveBytes(kept.archive);
    return { documentId: kept.document.documentId, pack: encodeBase64(archive.parent_pack), spr: encodeBase64(archive.parent_spr) };
  } catch {
    return null;
  }
}
//#endregion 🔖️Facet

//#region 🔖️Copy
type Copy = { readonly en: string; readonly de: string };

/** 🗣️ What the lane tells the user, en + de; `{name}` is the document's own name. */
export const LOCAL_CATALOG_NOTICES_V1: Readonly<Record<"keeping" | "kept" | "retired" | LocalCatalogRefusalV1, Copy>> = {
  keeping: { en: "Keeping “{name}” on this device…", de: "„{name}“ wird auf diesem Gerät gespeichert…" },
  kept: { en: "“{name}” is kept on this device.", de: "„{name}“ ist auf diesem Gerät gespeichert." },
  retired: { en: "“{name}” is no longer listed on this device; its files stay where they are.", de: "„{name}“ wird auf diesem Gerät nicht mehr aufgeführt; seine Dateien bleiben erhalten." },
  "no-data-folder": { en: "This shell has no data folder, so it cannot keep documents on this device.", de: "Diese Shell hat keinen Datenordner und kann daher keine Dokumente auf diesem Gerät speichern." },
  "invalid-request": { en: "That request to keep a document was incomplete and was not run.", de: "Diese Anfrage zum Speichern eines Dokuments war unvollständig und wurde nicht ausgeführt." },
  "document-unknown": { en: "That document is not kept on this device.", de: "Dieses Dokument ist auf diesem Gerät nicht gespeichert." },
  "write-failed": { en: "“{name}” could not be written to this device.", de: "„{name}“ konnte nicht auf diesem Gerät gespeichert werden." },
  cancelled: { en: "Keeping “{name}” on this device was cancelled; nothing was written.", de: "Das Speichern von „{name}“ auf diesem Gerät wurde abgebrochen; nichts wurde geschrieben." },
};

/** 🗣️ One notice in the shell's locale. */
export function localCatalogNoticeTextV1(key: keyof typeof LOCAL_CATALOG_NOTICES_V1, locale: string, name = ""): string {
  return localizedLabelTextV1(LOCAL_CATALOG_NOTICES_V1[key], locale).replaceAll("{name}", name);
}

/** 🩺️ The fault code a notice carries, so a probe, a law and the console line name the same outcome. */
export function localCatalogNoticeCodeV1(key: keyof typeof LOCAL_CATALOG_NOTICES_V1): string {
  return `shell.localCatalog.${key}`;
}
//#endregion 🔖️Copy
