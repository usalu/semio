/** 📦️ The shared persisted document archive and its wire framing. */
import { readStr, readVarintU64, writeBytes, writeStr, writeVarintU64 } from "../../📡️replication/🚪️io/💾️binary/🟦️.ts";
import { EDIT_MAXIMUM_BYTES } from "../../📡️replication/🆔️ids/🟦️.ts";
import archiveMemberMaximumBytes from "../../../🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🧬️schema/📏️member-bytes.json" with { type: "json" };

export type DocumentArchiveArtifactRef = { readonly artifact_id: string; readonly artifact_kind: string; readonly standard: string; readonly subset: string };
export type DocumentArchiveOwnerRef = { readonly parent: DocumentArchiveArtifactRef; readonly slot: string; readonly child_id: string };
export type OwnedDocumentMemberPackEntry = { readonly ordinal: number; readonly reference: DocumentArchiveArtifactRef; readonly owner: DocumentArchiveOwnerRef; readonly envelope_pack: ArchiveBytes };
/** 🧱️ Archive field bytes: always a `Uint8Array` when decoded, either form when authored. */
export type ArchiveBytes = Uint8Array | readonly number[];
export type DocumentArchivePack = { readonly parent_pack: ArchiveBytes; readonly parent_spr: ArchiveBytes; readonly members: readonly OwnedDocumentMemberPackEntry[] };

export const DOCUMENT_ARCHIVE_MAXIMUM_BYTES = EDIT_MAXIMUM_BYTES + 64 * 1024 * 1024;
export const DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS = 1_024;
export const DOCUMENT_ARCHIVE_MEMBER_MAXIMUM_BYTES = archiveMemberMaximumBytes;
export function writeDocumentArchive(out: number[], archive: DocumentArchivePack): void {
  if (archive.members.length > DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS) throw new Error("document archive exceeds its fixed 1024-member authority");
  writeBytes(out, archive.parent_pack);
  writeBytes(out, archive.parent_spr);
  writeVarintU64(out, archive.members.length);
  for (const entry of archive.members) {
    writeVarintU64(out, entry.ordinal);
    writeStr(out, entry.reference.artifact_id);
    writeStr(out, entry.reference.artifact_kind);
    writeStr(out, entry.reference.standard);
    writeStr(out, entry.reference.subset);
    writeStr(out, entry.owner.parent.artifact_id);
    writeStr(out, entry.owner.parent.artifact_kind);
    writeStr(out, entry.owner.parent.standard);
    writeStr(out, entry.owner.parent.subset);
    writeStr(out, entry.owner.slot);
    writeStr(out, entry.owner.child_id);
    writeBytes(out, entry.envelope_pack);
  }
}
const readView = (bytes: Uint8Array, pos: [number]): Uint8Array => {
  const length = readVarintU64(bytes, pos);
  const view = bytes.subarray(pos[0], pos[0] + length);
  if (view.length !== length) throw new Error("wire bytes: truncated");
  pos[0] += length;
  return view;
};
export function readDocumentArchive(bytes: Uint8Array, pos: [number]): DocumentArchivePack {
  const parent_pack = readView(bytes, pos);
  const parent_spr = readView(bytes, pos);
  const count = readVarintU64(bytes, pos);
  if (count > DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS) throw new Error("document archive exceeds its fixed 1024-member authority");
  const members = Array.from({ length: count }, () => {
    const ordinal = readVarintU64(bytes, pos);
    const reference = { artifact_id: readStr(bytes, pos), artifact_kind: readStr(bytes, pos), standard: readStr(bytes, pos), subset: readStr(bytes, pos) };
    const parent = { artifact_id: readStr(bytes, pos), artifact_kind: readStr(bytes, pos), standard: readStr(bytes, pos), subset: readStr(bytes, pos) };
    const owner = { parent, slot: readStr(bytes, pos), child_id: readStr(bytes, pos) };
    return { ordinal, reference, owner, envelope_pack: readView(bytes, pos) };
  });
  return { parent_pack, parent_spr, members };
}

const ARCHIVE_TEXT = new TextEncoder();
const varintLength = (value: number): number => {
  let length = 1;
  for (let remaining = Math.floor(value / 128); remaining > 0; remaining = Math.floor(remaining / 128)) length += 1;
  return length;
};
const ownedPackText = (entry: OwnedDocumentMemberPackEntry): readonly (Uint8Array | ArchiveBytes)[] => [
  ARCHIVE_TEXT.encode(entry.reference.artifact_id), ARCHIVE_TEXT.encode(entry.reference.artifact_kind), ARCHIVE_TEXT.encode(entry.reference.standard), ARCHIVE_TEXT.encode(entry.reference.subset),
  ARCHIVE_TEXT.encode(entry.owner.parent.artifact_id), ARCHIVE_TEXT.encode(entry.owner.parent.artifact_kind), ARCHIVE_TEXT.encode(entry.owner.parent.standard), ARCHIVE_TEXT.encode(entry.owner.parent.subset),
  ARCHIVE_TEXT.encode(entry.owner.slot), ARCHIVE_TEXT.encode(entry.owner.child_id), entry.envelope_pack,
];

function prepareDocumentArchiveEncoding(archive: DocumentArchivePack) {
  if (archive.members.length > DOCUMENT_ARCHIVE_MAXIMUM_MEMBERS) throw new Error("document archive exceeds its fixed 1024-member authority");
  const fields = archive.members.map(ownedPackText);
  let length = 1 + varintLength(archive.parent_pack.length) + archive.parent_pack.length + varintLength(archive.parent_spr.length) + archive.parent_spr.length + varintLength(archive.members.length);
  archive.members.forEach((entry, index) => {
    length += varintLength(entry.ordinal);
    for (const field of fields[index]!) length += varintLength(field.length) + field.length;
  });
  return { fields, length };
}

/** 📐️ The exact persisted archive length, including variable-length headers and UTF-8 metadata. It only measures: a length
 * above {@link DOCUMENT_ARCHIVE_MAXIMUM_BYTES} is answered, and only encoding refuses it. */
export function documentArchiveEncodedLength(archive: DocumentArchivePack): number {
  return prepareDocumentArchiveEncoding(archive).length;
}

/** ⚖️ Compares the exact canonical archive bytes without materializing either archive. */
export function equalDocumentArchives(left: DocumentArchivePack, right: DocumentArchivePack): boolean {
  const a = prepareDocumentArchiveEncoding(left), b = prepareDocumentArchiveEncoding(right);
  if (a.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES || b.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("document archive exceeds its fixed byte authority");
  const bytesEqual = (x: ArchiveBytes, y: ArchiveBytes) => {
    if (x.length !== y.length) return false;
    for (let index = 0; index < x.length; index++) if ((x[index]! & 255) !== (y[index]! & 255)) return false;
    return true;
  };
  const varintEqual = (x: number, y: number) => {
    for (;;) {
      const a = x & 127, b = y & 127;
      x = Math.floor(x / 128); y = Math.floor(y / 128);
      if (a !== b || (x === 0) !== (y === 0)) return false;
      if (x === 0) return true;
    }
  };
  if (a.length !== b.length || !bytesEqual(left.parent_pack, right.parent_pack) || !bytesEqual(left.parent_spr, right.parent_spr) || left.members.length !== right.members.length) return false;
  return left.members.every((entry, index) => varintEqual(entry.ordinal, right.members[index]!.ordinal) && a.fields[index]!.every((field, at) => bytesEqual(field, b.fields[index]![at]!)));
}

function encodeWithPrefix(archive: DocumentArchivePack, prefix: Uint8Array, bounded: boolean): Uint8Array {
  const { fields, length } = prepareDocumentArchiveEncoding(archive);
  if (bounded && length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("document archive exceeds its fixed byte authority");
  const out = new Uint8Array(length - 1 + prefix.length);
  out.set(prefix);
  let at = prefix.length;
  const varint = (value: number) => {
    let remaining = value;
    for (;;) {
      const byte = remaining & 0x7f;
      remaining = Math.floor(remaining / 128);
      if (remaining === 0) { out[at++] = byte; return; }
      out[at++] = byte | 0x80;
    }
  };
  const bytes = (field: ArchiveBytes) => { varint(field.length); out.set(field, at); at += field.length; };
  bytes(archive.parent_pack);
  bytes(archive.parent_spr);
  varint(archive.members.length);
  archive.members.forEach((entry, index) => {
    varint(entry.ordinal);
    for (const field of fields[index]!) bytes(field);
  });
  return out;
}

/** 📤️ Writes a channel archive body after a bounded caller-owned prefix. */
export function encodeDocumentArchiveWithPrefix(archive: DocumentArchivePack, prefix: Uint8Array): Uint8Array { return encodeWithPrefix(archive, prefix, false); }

/** 🗃️ Canonical persisted recursive-document archive bytes. */
export function encodeDocumentArchiveBytes(archive: DocumentArchivePack): Uint8Array { return encodeWithPrefix(archive, Uint8Array.of(1), true); }

/** 🗃️ Decodes one exact persisted recursive-document archive and rejects trailing ownership; every field is a zero-copy view of `bytes`. */
export function decodeDocumentArchiveBytes(bytes: Uint8Array): DocumentArchivePack {
  if (bytes.length === 0 || bytes.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("document archive exceeds its fixed byte authority");
  if (bytes[0] !== 1) throw new Error("document archive: unsupported or missing version");
  const pos: [number] = [1];
  const archive = readDocumentArchive(bytes, pos);
  if (pos[0] !== bytes.length) throw new Error("document archive: trailing bytes");
  return archive;
}
