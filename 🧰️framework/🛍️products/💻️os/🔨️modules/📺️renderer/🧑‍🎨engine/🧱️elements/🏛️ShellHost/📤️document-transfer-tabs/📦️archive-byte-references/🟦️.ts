import type { AppDefinition } from "@semio-tech/framework";
import { appDeclaresByteFilesV1 as archiveDeclaresByteFilesV1 } from "../../../🛠️ShellHelpers/🗂️byte-file-import/📜️declaration.ts";
import { BYTE_FILE_URL_SCHEME, ENVELOPE_REFERENCES_MAXIMUM_BYTES, isByteReference, parseByteFileUrl, parseStoredReferenceLine, storedReferenceLine, type ByteReference } from "../../../../../../../../../🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";
import type { DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import schema from "./📜️member-references-v2.schema.json" with { type: "json" };
import { decodeCurrentByteReferencesV1 } from "../../../../../../../../../🔨️modules/🌐️browser-bundle/🔍️document-query/current-byte-files.ts";

type Control = Readonly<{ signal: AbortSignal; progress?: (completed: number, total: number | null) => void }>;
type ArchiveApp = Pick<AppDefinition, "id" | "commands"> & Partial<Pick<AppDefinition, "modes">>;
type ArchiveHandle = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readDecodedState">;

export { archiveDeclaresByteFilesV1 };

const MAXIMUM_REFERENCES = schema.definitions.references.maxItems;

/** 🧾️ Decodes the bounded byte-reference receipt returned by the owning document query. */
export function decodeArchiveByteFileReferencesV1(value: unknown): ByteReference[] {
  const invalid = () => new Error("archive-byte-files.invalid-receipt");
  if (!value || typeof value !== "object" || Object.keys(value).length !== 2 || !("version" in value) || value.version !== 1 || !("references" in value) || !Array.isArray(value.references) || value.references.length > MAXIMUM_REFERENCES) throw invalid();
  const roots = new Set<string>();
  return value.references.map((reference: unknown) => {
    const file = typeof reference === "string" ? parseByteFileUrl(BYTE_FILE_URL_SCHEME + reference) : null;
    if (file === null || roots.has(file.root)) throw invalid();
    roots.add(file.root);
    return file;
  });
}

type MemberReceipt = { ordinal: number; reference: unknown; owner: unknown; references: unknown };

function exactFields(value: unknown, fields: readonly string[]): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === fields.length && fields.every(field => Object.hasOwn(value, field));
}

function sameArtifact(value: unknown, expected: DocumentArchivePack["members"][number]["reference"]): boolean {
  return exactFields(value, ["artifact_id", "artifact_kind", "standard", "subset"]) && value.artifact_id === expected.artifact_id && value.artifact_kind === expected.artifact_kind && value.standard === expected.standard && value.subset === expected.subset;
}

function sameOwner(value: unknown, expected: DocumentArchivePack["members"][number]["owner"]): boolean {
  return exactFields(value, ["parent", "slot", "child_id"]) && sameArtifact(value.parent, expected.parent) && value.slot === expected.slot && value.child_id === expected.child_id;
}

/** 🧾️ Accepts only a complete owner-qualified receipt from the admitted archive instance. */
export function decodeArchiveMemberByteReferencesV2(value: unknown, archive: DocumentArchivePack) {
  const invalid = () => new Error("archive-byte-files.invalid-member-receipt");
  if (!exactFields(value, ["version", "references", "members"]) || value.version !== 2 || !Array.isArray(value.members) || value.members.length !== archive.members.length) throw invalid();
  if (!Array.isArray(value.references) || value.references.length > MAXIMUM_REFERENCES) throw invalid();
  let count = value.references.length;
  const references = decodeArchiveByteFileReferencesV1({ version: 1, references: value.references });
  const roots = new Map(references.map(reference => [reference.root, reference]));
  for (let index = 0; index < archive.members.length; index++) {
    const expected = archive.members[index]!;
    const member = value.members[index] as MemberReceipt;
    if (!exactFields(member, ["ordinal", "reference", "owner", "references"]) || member.ordinal !== expected.ordinal || !sameArtifact(member.reference, expected.reference) || !sameOwner(member.owner, expected.owner)) throw invalid();
    if (!Array.isArray(member.references) || (count += member.references.length) > MAXIMUM_REFERENCES) throw invalid();
    for (const reference of decodeArchiveByteFileReferencesV1({ version: 1, references: member.references })) {
      const previous = roots.get(reference.root);
      if (previous && previous.byteSize !== reference.byteSize) throw invalid();
      roots.set(reference.root, reference);
      if (roots.size > MAXIMUM_REFERENCES) throw invalid();
    }
  }
  return [...roots.values()].sort((a, b) => a.root < b.root ? -1 : a.root > b.root ? 1 : 0);
}

/** 🔎️ Reads byte-file references from an already admitted exact archive instance. */
export async function readArchiveByteReferencesV1(handle: Pick<ArchiveHandle, "readDecodedState">, instance: number, archive: DocumentArchivePack, signal: AbortSignal) {
  signal.throwIfAborted();
  const value = await handle.readDecodedState(instance, { part: archive.members.length ? "archive-byte-references-v2" : "archive-byte-references-v1" });
  signal.throwIfAborted();
  return archive.members.length ? decodeArchiveMemberByteReferencesV2(value, archive) : decodeArchiveByteFileReferencesV1(value);
}

/** 📌️ The byte files the current content of a running instance names, its history left aside. */
export async function readCurrentByteReferencesV1(handle: Pick<ArchiveHandle, "readDecodedState">, instance: number, signal: AbortSignal) {
  signal.throwIfAborted();
  const value = await handle.readDecodedState(instance, { part: "current-byte-references-v1" });
  signal.throwIfAborted();
  return [...decodeCurrentByteReferencesV1(value).roots.values()];
}

/** 🗂️ Every byte file known for a running document: what a write would name, as references. */
export async function knownByteReferencesV1(handle: Pick<ArchiveHandle, "readDecodedState">, app: ArchiveApp, instance: number, archive: DocumentArchivePack, signal: AbortSignal): Promise<readonly ByteReference[]> {
  const found = new Map<string, ByteReference>();
  for (const line of await archiveByteFileLinesV1(handle, app, instance, archive, signal)) for (const reference of parseStoredReferenceLine(line) ?? []) if (isByteReference(reference)) found.set(reference.root, reference);
  return [...found.values()].sort((a, b) => (a.root < b.root ? -1 : 1));
}

const REFERENCES_PER_LINE = Math.floor((ENVELOPE_REFERENCES_MAXIMUM_BYTES + 1) / 87);

/** 📜️ Byte files as canonical reference lines, none longer than one may be. */
export function byteReferenceLinesV1(references: Parameters<typeof storedReferenceLine>[0]): readonly string[] {
  return Array.from({ length: Math.ceil(references.length / REFERENCES_PER_LINE) }, (_, at) => storedReferenceLine(references.slice(at * REFERENCES_PER_LINE, (at + 1) * REFERENCES_PER_LINE))!);
}

const everListedLines = new WeakMap<object, Map<number, Set<string>>>();
const unlistedTold = new WeakMap<object, Set<number>>();
const unlistedListeners = new Set<(sentence: Readonly<{ en: string; de: string }>) => void>();
const UNLISTED_FILES_V1 = { en: "The list of this document's files cannot be read from its history. The document is saved with the files known so far and those of the shown state.", de: "Die Dateiliste dieses Dokuments lässt sich nicht aus seinem Verlauf lesen. Das Dokument wird mit den bisher bekannten Dateien und denen des gezeigten Stands gespeichert." } as const;

/** 👂️ Hears, once for each running instance, that its files could not be listed from the history. */
export function onByteFilesUnlistedV1(listener: (sentence: Readonly<{ en: string; de: string }>) => void): () => void {
  unlistedListeners.add(listener);
  return () => void unlistedListeners.delete(listener);
}

/** 🧵️ The reference lines of the byte files a running document uses now, for a write of its archive to name; the store keeps every file it was ever told of, so those of earlier states
 * stay. A write never waits for this list and never fails for want of it: where the history cannot be read, which lasts for the document, the last list that could be read goes along
 * with the files of the shown state. */
export async function archiveByteFileLinesV1(handle: Pick<ArchiveHandle, "readDecodedState">, app: ArchiveApp, instance: number, archive: DocumentArchivePack, signal: AbortSignal): Promise<readonly string[]> {
  if (!archiveDeclaresByteFilesV1(app)) return [];
  const byInstance = everListedLines.get(handle) ?? new Map<number, Set<string>>();
  everListedLines.set(handle, byInstance);
  const known = byInstance.get(instance) ?? new Set<string>();
  byInstance.set(instance, known);
  try {
    const lines = byteReferenceLinesV1(archive.members.length ? await readArchiveByteReferencesV1(handle, instance, archive, signal) : await readCurrentByteReferencesV1(handle, instance, signal));
    for (const line of lines) known.add(line);
    return lines;
  } catch (error) {
    signal.throwIfAborted();
    console.warn("[os-shell] the byte files could not be listed, the known ones go along", error);
    try {
      for (const line of byteReferenceLinesV1(await readCurrentByteReferencesV1(handle, instance, signal))) known.add(line);
    } catch (unread) {
      signal.throwIfAborted();
      console.warn("[os-shell] the shown state's byte files could not be listed either, the known ones stand", unread);
    }
    const lines = [...known];
    if (!unlistedTold.has(handle)) unlistedTold.set(handle, new Set());
    if (!unlistedTold.get(handle)!.has(instance)) {
      unlistedTold.get(handle)!.add(instance);
      for (const listener of unlistedListeners) listener(UNLISTED_FILES_V1);
    }
    return lines;
  }
}

/** 🪪️ The app's reader refused a disposable read-back of a proposed portable archive. */
export class PortableArchiveReadbackErrorV1 extends Error {
  constructor(cause: unknown) {
    super("document-archive.read-back-failed", { cause });
  }
}

async function inspectArchiveV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control, byteFiles: boolean, shownStateWillDo = false) {
  control.signal.throwIfAborted();
  if (!handle.loadAppDocumentArchive) throw new PortableArchiveReadbackErrorV1("archive reader unavailable");
  const instance = await handle.createApp(app.id);
  try {
    control.signal.throwIfAborted();
    try {
      await handle.loadAppDocumentArchive(instance, archive, control.signal, status => control.progress?.(status.completed, status.total > 0 ? status.total : null));
    } catch (cause) {
      control.signal.throwIfAborted();
      throw new PortableArchiveReadbackErrorV1(cause);
    }
    control.signal.throwIfAborted();
    if (!byteFiles) return [];
    try {
      return await readArchiveByteReferencesV1(handle, instance, archive, control.signal);
    } catch (error) {
      control.signal.throwIfAborted();
      if (!shownStateWillDo) throw error;
      console.warn("[os-shell] the history's byte files could not be listed, those of the shown state are taken", error);
      return await readCurrentByteReferencesV1(handle, instance, control.signal);
    }
  } finally {
    await handle.destroyApp(instance);
  }
}

/** 🧺️ Resolves byte-file references when a kept archive is already being backed up. */
export async function inspectArchiveByteReferencesV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control) {
  control.signal.throwIfAborted();
  return archiveDeclaresByteFilesV1(app) ? inspectArchiveV1(handle, app, archive, control, true, true) : [];
}

/** 📤️ Confirms that the exact exported archive can reopen and gathers its file references in the same disposable app. */
export function inspectPortableArchiveV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control) {
  return inspectArchiveV1(handle, app, archive, control, archiveDeclaresByteFilesV1(app));
}
