/** 🧱️ What no reader takes back is not written over what it does. */

/** 📏️ The most operations one edit of a stored history may hold: `HistoryReadLimits::MAXIMUM_FIELDS` of the reader, which stays
 * the definition; a law fails when the two differ. @see ../../../../../../🔨️modules/📡️replication/⚙️codec/🎟️history-limits/🦀️.rs */
export const OPERATIONS_PER_EDIT_V1 = 65_536;

/** 📏️ The most bytes one edit's records may hold in a stored history, for a program that runs out of work reopening a
 * larger one (100,000 did for the second preview). The current program sets no limit. */
export const BYTES_PER_EDIT_V1 = Number.POSITIVE_INFINITY;

const HISTORY_MAGIC = [0x89, 0x53, 0x50, 0x52, 0x0d, 0x0a, 0x1a, 0x0a];
const HISTORY_HEADER_BYTES = 32;
const EDIT_RECORD = 3, OPERATION_RECORD = 4, COMMIT_RECORD = 12, COMPRESSED = 1;

function varint(bytes: Uint8Array, at: number): readonly [number, number] {
  let value = 0;
  for (let shift = 0; at < bytes.length && shift <= 49; shift += 7, at += 1) {
    value += (bytes[at]! & 0x7f) * 2 ** shift;
    if ((bytes[at]! & 0x80) === 0) return [value, at + 1];
  }
  return [-1, at];
}

/** 📏️ Whether a record history inside `archive` holds an edit whose own records, unpacked, exceed
 * {@link BYTES_PER_EDIT_V1}. A frame is `varint length, kind, flags, [varint unpacked length], payload, crc32, u32 frame
 * length`; an edit is its record and the operation records that follow it. */
function holdsOversizedEditV1(archive: Uint8Array, limit: number): boolean {
  const view = new DataView(archive.buffer, archive.byteOffset, archive.byteLength);
  for (let start = archive.indexOf(HISTORY_MAGIC[0]!); start >= 0; start = archive.indexOf(HISTORY_MAGIC[0]!, start + 1)) {
    if (!HISTORY_MAGIC.every((byte, offset) => archive[start + offset] === byte)) continue;
    let edit = 0;
    for (let at = start + HISTORY_HEADER_BYTES; at < archive.length; ) {
      const [length, body] = varint(archive, at), end = body + length;
      if (length < 2 || end + 8 > archive.length || view.getUint32(end + 4, true) !== end + 8 - at) break;
      const kind = archive[body]!, stored = end - body - 2;
      const bytes = archive[body + 1]! & COMPRESSED ? Math.max(varint(archive, body + 2)[0], stored) : stored;
      if (kind === EDIT_RECORD) edit = bytes;
      else if (kind === OPERATION_RECORD) edit += bytes;
      else if (kind === COMMIT_RECORD) edit = 0;
      if (edit > limit) return true;
      at = end + 8;
    }
  }
  return false;
}

/** 📏️ Whether an archive holds an edit that no reader takes back: one of its operations has an ordinal at or beyond the
 * reader's bound of operations per edit (the operation identities stand literally in the archive, `edit-<id>#<ordinal>`),
 * or its records are larger than {@link BYTES_PER_EDIT_V1}. */
export function beyondStorageV1(archive: Uint8Array, bytesPerEdit: number = BYTES_PER_EDIT_V1): boolean {
  const lastStart = archive.length - 22;
  for (let next = archive.indexOf(0x65); next >= 0 && next < lastStart;) {
    const end = Math.min(next + 256, lastStart);
    for (let start = next; start < end; start++) {
      if (archive[start] !== 0x65 || archive[start + 1] !== 0x64 || archive[start + 2] !== 0x69 ||
          archive[start + 3] !== 0x74 || archive[start + 4] !== 0x2d || archive[start + 21] !== 0x23) continue;
      let valid = true;
      for (let at = start + 5; at < start + 21; at++) {
        const byte = archive[at]!;
        if (!(byte >= 0x30 && byte <= 0x39 || byte >= 0x61 && byte <= 0x66)) {
          valid = false;
          break;
        }
      }
      if (!valid) continue;
      let ordinal = 0;
      for (let at = start + 22; at < archive.length; at++) {
        const byte = archive[at]!;
        if (byte < 0x30 || byte > 0x39) break;
        ordinal = ordinal * 10 + byte - 0x30;
        if (ordinal >= OPERATIONS_PER_EDIT_V1) return true;
      }
    }
    next = archive.indexOf(0x65, end);
  }
  return holdsOversizedEditV1(archive, bytesPerEdit);
}

/** 📣️ The channel on which the store worker says which document's unsaved changes it did not replay. */
export const UNREPLAYED_CHANNEL_V1 = "semio-unreplayed-outbox";

/** 📮️ Whether an outbox holds an edit no stored version could ever contain. Later changes build on it, so such an outbox is
 * replayed not at all: the last saved version opens. */
export function beyondReplayV1(records: readonly Readonly<{ id?: string; payload?: unknown }>[], bytesPerEdit: number = BYTES_PER_EDIT_V1): boolean {
  const edits = new Map<string, number>();
  return records.some((record) => {
    const [, edit, ordinal] = /^(edit-[0-9a-f]{16})(?:#(\d+))?$/.exec(record.id ?? "") ?? [];
    if (edit === undefined) return false;
    const bytes = (edits.get(edit) ?? 0) + heldBytes(record.payload);
    edits.set(edit, bytes);
    return Number(ordinal ?? 0) >= OPERATIONS_PER_EDIT_V1 || bytes > bytesPerEdit;
  });
}

const heldBytes = (value: unknown): number =>
  ArrayBuffer.isView(value) || value instanceof ArrayBuffer ? value.byteLength
  : typeof value === "string" ? value.length
  : Array.isArray(value) && value.every((entry) => typeof entry === "number") ? value.length
  : typeof value === "object" && value !== null ? Object.values(value).reduce<number>((sum, entry) => sum + heldBytes(entry), 0)
  : 0;
