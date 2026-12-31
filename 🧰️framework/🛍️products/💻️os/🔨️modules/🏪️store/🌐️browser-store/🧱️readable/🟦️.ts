/** 🧱️ What no reader takes back is not written over what it does. */
import { decodeDocumentArchiveBytes, type DocumentArchivePack } from "../../../../../../🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";
import { createHistoryEditMeasurementV1, measureHistoryEditOperationsV1 } from "./🧵️edit-bound.ts";
import { validateCompressedEditV1 } from "./🗜️deflate.ts";
import { HEAD_PREAMBLE_BYTES as HISTORY_HEAD_PREAMBLE_BYTES, HISTORY_HEADER_BYTES, REC_COMMIT as COMMIT_RECORD, REC_EDIT as TYPED_EDIT_RECORD, REC_HEAD as HISTORY_HEAD_RECORD } from "../../../📡️spr/📜️history/📇️head/🟦️.ts";

/** 📏️ The most operations one edit of a stored history may hold: `HistoryReadLimits::MAXIMUM_FIELDS` of the reader, which stays
 * the definition; a law fails when the two differ. @see ../../../../../../🔨️modules/📡️replication/⚙️codec/🎟️history-limits/🦀️.rs */
export const OPERATIONS_PER_EDIT_V1 = 65_536;

/** 📏️ The most bytes one edit's records may hold in a stored history, for a program that runs out of work reopening a
 * larger one (100,000 did for the second preview). The current program sets no limit. */
export const BYTES_PER_EDIT_V1 = Number.POSITIVE_INFINITY;

const HISTORY_MAGIC = [0x89, 0x53, 0x50, 0x52, 0x0d, 0x0a, 0x1a, 0x0a];
const HISTORY_MAJOR_VERSION = 1;
const HISTORY_DICTIONARY_RECORD = 3;
const COMPRESSED = 1, CRITICAL = 2;
const SCANNED_EDIT_RECORD = 3, SCANNED_OPERATION_RECORD = 4;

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
      if (kind === SCANNED_EDIT_RECORD) edit = bytes;
      else if (kind === SCANNED_OPERATION_RECORD) edit += bytes;
      else if (kind === COMMIT_RECORD) edit = 0;
      if (edit > limit) return true;
      at = end + 8;
    }
  }
  return false;
}

type CompressedEdit = Readonly<{flags: number; payload: Uint8Array; checksum: number}>;
type StorageMeasurements<T> = Generator<CompressedEdit, T>;

/** 📏️ Gives immediate limit feedback for supported plain edits before a write is requested. */
export function beyondStorageV1(archive: Uint8Array, bytesPerEdit: number = BYTES_PER_EDIT_V1): boolean {
  const measurements = measureArchiveV1(archive, bytesPerEdit);
  let current = measurements.next();
  while (!current.done) current = measurements.next();
  return current.value;
}

/** 💾️ Checks compressed edits before publishing a write against the caller's immutable copy. */
export function beyondStorageForWriteV1(archive: Uint8Array, signal?: AbortSignal): boolean | Promise<boolean> {
  const measurements = measureArchiveV1(archive, BYTES_PER_EDIT_V1);
  const first = measurements.next();
  if (first.done) return first.value;
  return measureCompressedV1(measurements, first, signal);
}

async function measureCompressedV1(
  measurements: StorageMeasurements<boolean>, first: IteratorYieldResult<CompressedEdit>, signal?: AbortSignal,
): Promise<boolean> {
  try {
    let current: IteratorResult<CompressedEdit, boolean> = first;
    while (!current.done) {
      const {flags, payload, checksum} = current.value;
      const measured = await validateCompressedEditV1(flags, payload, createHistoryEditMeasurementV1(OPERATIONS_PER_EDIT_V1), signal, checksum);
      if (measured === undefined || measured.exceeds) return true;
      current = measurements.next();
    }
    return current.value;
  } catch {
    signal?.throwIfAborted();
    return true;
  } finally { measurements.return(true); }
}

function* measureArchiveV1(archive: Uint8Array, bytesPerEdit: number): StorageMeasurements<boolean> {
  let document: DocumentArchivePack | undefined;
  if (archive[0] === 1) {
    try { document = decodeDocumentArchiveBytes(archive); } catch {}
  }
  if (!(document?.parent_spr instanceof Uint8Array)) return beyondHistoryBytesV1(archive, bytesPerEdit);
  const parent = yield* boundedHistoryV1(document.parent_spr, bytesPerEdit);
  if (parent ?? beyondHistoryBytesV1(document.parent_spr, bytesPerEdit)) return true;
  for (const {envelope_pack} of document.members) {
    if (envelope_pack instanceof Uint8Array && (yield* beyondMemberHistoryV1(envelope_pack, bytesPerEdit))) return true;
  }
  return false;
}

/** 📦️ A document member contains a length-prefixed snapshot Pack followed by its borrowed SPR History. */
function* beyondMemberHistoryV1(member: Uint8Array, bytesPerEdit: number): StorageMeasurements<boolean> {
  const [packLength, packStart] = varint(member, 0);
  const historyStart = packStart + packLength;
  const measured = packLength > 0 && historyStart < member.length
    ? yield* boundedHistoryV1(member.subarray(historyStart), bytesPerEdit)
    : undefined;
  return measured ?? beyondHistoryBytesV1(member, bytesPerEdit);
}

/** 🔤️ Recognizes one complete native string dictionary delta without reading its text bytes. */
function dictionarySizeAfterV1(payload: Uint8Array, previousSize: number): number | undefined {
  if (payload[0] !== 1) return undefined;
  const [base, countStart] = varint(payload, 1);
  const [count, textStart] = varint(payload, countStart);
  if (base !== previousSize || count < 0 || count > payload.length - textStart) return undefined;
  let at = textStart;
  for (let entry = 0; entry < count; entry++) {
    const [length, start] = varint(payload, at);
    if (length < 0 || length > 1024 * 1024 || length > payload.length - start) return undefined;
    at = start + length;
  }
  return at === payload.length ? base + count : undefined;
}

function* boundedHistoryV1(history: Uint8Array, bytesPerEdit: number): StorageMeasurements<boolean | undefined> {
  if (history.length < HISTORY_HEADER_BYTES || !HISTORY_MAGIC.every((byte, offset) => history[offset] === byte)) return undefined;
  const reader = new DataView(history.buffer, history.byteOffset, history.byteLength);
  if (reader.getUint16(8, true) !== HISTORY_MAJOR_VERSION) return undefined;
  let committed = false;
  let exceeds = false;
  let dictionarySize = 0;
  for (let at = HISTORY_HEADER_BYTES; at < history.length; ) {
    const [length, body] = varint(history, at), end = body + length;
    if (length < 2 || end + 8 > history.length || reader.getUint32(end + 4, true) !== end + 8 - at) return undefined;
    const kind = history[body]!, flags = history[body + 1]!;
    const payload = history.subarray(body + 2, end);
    if (kind === TYPED_EDIT_RECORD) {
      const compressed = (flags & COMPRESSED) !== 0;
      const measured = compressed ? undefined : measureHistoryEditOperationsV1(payload, OPERATIONS_PER_EDIT_V1);
      const unpackedBytes = compressed ? Math.max(varint(payload, 0)[0], payload.length) : payload.length;
      exceeds ||= unpackedBytes > bytesPerEdit || measured?.exceeds === true;
      if (!exceeds && compressed && ((flags >> 2) & 7) === 1) yield {flags, payload, checksum: reader.getUint32(end, true)};
      else if (!exceeds && measured === undefined) exceeds = hasOversizedOrdinalV1(payload);
    } else if (kind === HISTORY_DICTIONARY_RECORD && flags === CRITICAL) {
      const next = dictionarySizeAfterV1(payload, dictionarySize);
      if (next === undefined) exceeds ||= hasOversizedOrdinalV1(payload);
      else dictionarySize = next;
    } else if (kind !== HISTORY_HEAD_RECORD || flags !== 0 || payload[0] !== 1 || payload.length < HISTORY_HEAD_PREAMBLE_BYTES) {
      exceeds ||= hasOversizedOrdinalV1(payload);
    }
    committed = kind === COMMIT_RECORD;
    at = end + 8;
  }
  return committed ? exceeds : undefined;
}

function beyondHistoryBytesV1(archive: Uint8Array, bytesPerEdit: number): boolean {
  return hasOversizedOrdinalV1(archive) || holdsOversizedEditV1(archive, bytesPerEdit);
}

function hasOversizedOrdinalV1(archive: Uint8Array): boolean {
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
  return false;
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
