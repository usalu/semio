import type { AppDefinition } from "@semio-tech/framework";
import type { DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import type { PluginWasmHandle } from "../../../🔌️PluginRuntime/🟦️.tsx";
import { decodeArchiveByteFileReferencesV1 } from "../🫧️byte-files/🟦️.ts";

type Control = Readonly<{ signal: AbortSignal; progress?: (completed: number, total: number | null) => void }>;
type ArchiveApp = Pick<AppDefinition, "id" | "commands">;
type ArchiveHandle = Pick<PluginWasmHandle, "createApp" | "destroyApp" | "loadAppDocumentArchive" | "readDecodedState">;

/** 🧾️ Detects the app declaration for external byte files. */
export function archiveDeclaresByteFilesV1(app: ArchiveApp): boolean {
  return (app.commands ?? []).some(command => (command.args ?? []).some(arg => arg.id === "fileReferenceAbove"));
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
  if (!Array.isArray(value.references) || value.references.length > 1024) throw invalid();
  let count = value.references.length;
  const references = decodeArchiveByteFileReferencesV1({ version: 1, references: value.references });
  const roots = new Map(references.map(reference => [reference.root, reference]));
  for (let index = 0; index < archive.members.length; index++) {
    const expected = archive.members[index]!;
    const member = value.members[index] as MemberReceipt;
    if (!exactFields(member, ["ordinal", "reference", "owner", "references"]) || member.ordinal !== expected.ordinal || !sameArtifact(member.reference, expected.reference) || !sameOwner(member.owner, expected.owner)) throw invalid();
    if (!Array.isArray(member.references) || (count += member.references.length) > 1024) throw invalid();
    for (const reference of decodeArchiveByteFileReferencesV1({ version: 1, references: member.references })) {
      const previous = roots.get(reference.root);
      if (previous && previous.byteSize !== reference.byteSize) throw invalid();
      roots.set(reference.root, reference);
      if (roots.size > 1024) throw invalid();
    }
  }
  return [...roots.values()].sort((a, b) => a.root < b.root ? -1 : a.root > b.root ? 1 : 0);
}

/** 🔎️ Reads byte-file references from an already admitted exact archive instance. */
export async function readArchiveByteReferencesV1(handle: ArchiveHandle, instance: number, archive: DocumentArchivePack, signal: AbortSignal) {
  signal.throwIfAborted();
  const value = await handle.readDecodedState(instance, { part: archive.members.length ? "archive-byte-references-v2" : "archive-byte-references-v1" });
  signal.throwIfAborted();
  return archive.members.length ? decodeArchiveMemberByteReferencesV2(value, archive) : decodeArchiveByteFileReferencesV1(value);
}

/** 🪪️ The app's reader refused a disposable read-back of a proposed portable archive. */
export class PortableArchiveReadbackErrorV1 extends Error {
  constructor(cause: unknown) {
    super("document-archive.read-back-failed", { cause });
  }
}

async function inspectArchiveV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control, byteFiles: boolean) {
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
    return byteFiles ? await readArchiveByteReferencesV1(handle, instance, archive, control.signal) : [];
  } finally {
    await handle.destroyApp(instance);
  }
}

/** 🧺️ Resolves byte-file references when a kept archive is already being backed up. */
export async function inspectArchiveByteReferencesV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control) {
  control.signal.throwIfAborted();
  return archiveDeclaresByteFilesV1(app) ? inspectArchiveV1(handle, app, archive, control, true) : [];
}

/** 📤️ Confirms that the exact exported archive can reopen and gathers its file references in the same disposable app. */
export function inspectPortableArchiveV1(handle: ArchiveHandle, app: ArchiveApp, archive: DocumentArchivePack, control: Control) {
  return inspectArchiveV1(handle, app, archive, control, archiveDeclaresByteFilesV1(app));
}
