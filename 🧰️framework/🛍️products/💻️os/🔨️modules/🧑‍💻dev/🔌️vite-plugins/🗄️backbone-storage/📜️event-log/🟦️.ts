/** 📜️ The folder event log `.semio/events.semio` (`SEMIOEL1`), the one canonical on-disk store of folder documents shared with the native actor (`FolderEventLogStorage`). Records are `magic | length u64 | checksum u64 | payload`; an archive put carries kind 4, the document id as key and the schema as metadata. */
import { closeSync, fsyncSync, ftruncateSync, fstatSync, mkdirSync, openSync, readSync, writeSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";

const MAGIC = new TextEncoder().encode("SEMIOEL1");
const ARCHIVE_PUT_EVENT = 4;
const CHUNK = 64 * 1024;
const HEADER = 24;

/** 📍️ The canonical event log path inside a document folder. */
export function eventLogPath(folder: string): string {
  return join(folder, ".semio", "events.semio");
}

/** 🔢️ Streaming FNV-1a 64 over two 32-bit halves, so a record of any size is hashed in bounded chunks without per-byte `BigInt`. */
class Fnv64 {
  private hi = 0xcbf29ce4;
  private lo = 0x84222325;
  update(bytes: Uint8Array): this {
    let { hi, lo } = this;
    for (let index = 0; index < bytes.length; index += 1) {
      lo = (lo ^ bytes[index]!) >>> 0;
      const product = lo * 0x1b3;
      hi = (Math.imul(hi, 0x1b3) + Math.floor(product / 4294967296) + ((lo << 8) >>> 0)) >>> 0;
      lo = product >>> 0;
    }
    this.hi = hi;
    this.lo = lo;
    return this;
  }
  value(): bigint {
    return (BigInt(this.hi) << 32n) | BigInt(this.lo);
  }
}

export function eventLogChecksum(payload: Uint8Array): bigint {
  return new Fnv64().update(payload).value();
}

const readExact = (descriptor: number, target: Uint8Array, position: number): boolean => {
  let filled = 0;
  while (filled < target.length) {
    const count = readSync(descriptor, target, filled, target.length - filled, position + filled);
    if (count === 0) return false;
    filled += count;
  }
  return true;
};

type Record = { readonly start: number; readonly length: number };
type Scan = { readonly records: readonly Record[]; readonly validLength: number };
type Latest = Readonly<{ start: number; dataAt: number; dataLength: number }>;
type Index = { ino: number; validLength: number; tailStart: number; tail: Uint8Array | null; latest: Map<string, Latest> };

const indexes = new Map<string, Index>();

/** 🩹️ Walks complete records from `from` through bounded reads; an incomplete or unverifiable final record is excluded (`validLength` ends before it), corruption elsewhere throws. */
function scan(descriptor: number, from = 0): Scan {
  const size = fstatSync(descriptor).size;
  const header = new Uint8Array(HEADER);
  const view = new DataView(header.buffer);
  const chunk = new Uint8Array(CHUNK);
  const records: Record[] = [];
  let cursor = from;
  while (cursor < size) {
    const remaining = size - cursor;
    const magicBytes = Math.min(remaining, MAGIC.length);
    const prefix = header.subarray(0, magicBytes);
    if (!readExact(descriptor, prefix, cursor)) break;
    for (let index = 0; index < magicBytes; index += 1) if (header[index] !== MAGIC[index]) throw new Error("folder event log: invalid magic");
    if (remaining < HEADER) break;
    if (!readExact(descriptor, header, cursor)) break;
    const length = view.getBigUint64(8, true);
    if (length > 16n * 1024n * 1024n * 1024n) throw new Error("folder event log: record exceeds the boundary");
    if (BigInt(remaining - HEADER) < length) break;
    const bytes = Number(length);
    const expected = view.getBigUint64(16, true);
    const hash = new Fnv64();
    for (let done = 0; done < bytes; done += CHUNK) {
      const part = chunk.subarray(0, Math.min(CHUNK, bytes - done));
      if (!readExact(descriptor, part, cursor + HEADER + done)) throw new Error("folder event log: short read");
      hash.update(part);
    }
    const final = cursor + HEADER + bytes === size;
    if (hash.value() !== expected) {
      if (final) break;
      throw new Error("folder event log: checksum mismatch");
    }
    records.push({ start: cursor, length: bytes });
    cursor += HEADER + bytes;
  }
  return { records, validLength: cursor };
}

const decoder = new TextDecoder("utf-8", { fatal: true });

const sameBytes = (left: Uint8Array, right: Uint8Array): boolean => left.length === right.length && left.every((byte, at) => byte === right[at]);

const readTail = (descriptor: number, start: number): Uint8Array | null => {
  const tail = new Uint8Array(HEADER);
  return readExact(descriptor, tail, start) ? tail : null;
};

const tailHolds = (descriptor: number, index: Index): boolean => {
  if (index.tail === null) return true;
  const tail = readTail(descriptor, index.tailStart);
  return tail !== null && sameBytes(tail, index.tail);
};

/** 🧭️ The log's per-document newest-archive index, extended only over the bytes appended since the previous call (the log is append-only, so every earlier record was already verified); a replaced, shortened or rewritten log is indexed again from its start. */
function advance(path: string, descriptor: number): Index {
  const stat = fstatSync(descriptor);
  const held = indexes.get(path);
  const index = held !== undefined && held.ino === stat.ino && stat.size >= held.validLength && tailHolds(descriptor, held) ? held : undefined;
  const fresh = index ?? { ino: stat.ino, validLength: 0, tailStart: 0, tail: null, latest: new Map<string, Latest>() };
  const { records, validLength } = scan(descriptor, fresh.validLength);
  for (const { start, length } of records) {
    const base = start + HEADER;
    const head = new Uint8Array(13);
    if (length < head.length || !readExact(descriptor, head, base)) throw new Error("folder event log: truncated event");
    if (head[0] !== ARCHIVE_PUT_EVENT && head[0] !== 1) continue;
    const number = (at: number, size: 4 | 8): number => {
      if (at < 0 || at + size > length) throw new Error("folder event log: truncated field");
      const bytes = new Uint8Array(size);
      if (!readExact(descriptor, bytes, base + at)) throw new Error("folder event log: short read");
      const view = new DataView(bytes.buffer);
      const value = size === 4 ? BigInt(view.getUint32(0, true)) : view.getBigUint64(0, true);
      if (value > BigInt(length)) throw new Error("folder event log: invalid field length");
      return Number(value);
    };
    const keyLength = new DataView(head.buffer).getUint32(9, true);
    const metadataAt = 13 + keyLength;
    const metadataLength = number(metadataAt, 4);
    const dataLengthAt = metadataAt + 4 + metadataLength;
    const dataLength = number(dataLengthAt, 8);
    const dataAt = dataLengthAt + 8;
    const secondaryLengthAt = dataAt + dataLength;
    const secondaryLength = number(secondaryLengthAt, 8);
    if (secondaryLengthAt + 8 + secondaryLength !== length) throw new Error("folder event log: trailing bytes");
    const key = new Uint8Array(keyLength);
    if (!readExact(descriptor, key, base + 13)) throw new Error("folder event log: short key");
    const id = decoder.decode(key);
    const metadataDecoder = new TextDecoder("utf-8", { fatal: true });
    const metadata = new Uint8Array(Math.min(CHUNK, metadataLength));
    for (let done = 0; done < metadataLength; done += metadata.length) {
      const part = metadata.subarray(0, Math.min(metadata.length, metadataLength - done));
      if (!readExact(descriptor, part, base + metadataAt + 4 + done)) throw new Error("folder event log: short metadata");
      metadataDecoder.decode(part, { stream: true });
    }
    metadataDecoder.decode();
    if (head[0] === ARCHIVE_PUT_EVENT) fresh.latest.set(id, { start, dataAt, dataLength });
    else fresh.latest.delete(id);
  }
  const last = records.at(-1);
  if (last !== undefined) Object.assign(fresh, { tailStart: last.start, tail: readTail(descriptor, last.start) });
  fresh.validLength = validLength;
  indexes.set(path, fresh);
  return fresh;
}

/** 📖️ The newest archive of `documentId` in the log, or `null` when the log or the document is absent; only that archive's bytes are held and only the bytes appended since the last call are scanned. */
export function readLatestArchive(path: string, documentId: string): Uint8Array | null {
  if (!existsSync(path)) return null;
  const descriptor = openSync(path, "r");
  try {
    const entry = advance(path, descriptor).latest.get(documentId);
    if (entry === undefined) return null;
    const archive = new Uint8Array(entry.dataLength);
    if (!readExact(descriptor, archive, entry.start + HEADER + entry.dataAt)) throw new Error("folder event log: short read");
    return archive;
  } finally {
    closeSync(descriptor);
  }
}

/** ✍️ Appends one archive put after truncating an interrupted final record: header and key are written first, the archive is hashed and written from the caller's buffer, then the file and directory entry are flushed. */
export function appendArchive(path: string, documentId: string, schema: string, archive: Uint8Array): void {
  const encoder = new TextEncoder();
  const key = encoder.encode(documentId);
  const metadata = encoder.encode(schema);
  const prefix = new Uint8Array(9 + 4 + key.length + 4 + metadata.length + 8);
  const prefixView = new DataView(prefix.buffer);
  prefix[0] = ARCHIVE_PUT_EVENT;
  prefixView.setBigUint64(1, BigInt(Date.now()), true);
  let cursor = 9;
  for (const text of [key, metadata]) {
    prefixView.setUint32(cursor, text.length, true);
    prefix.set(text, cursor + 4);
    cursor += 4 + text.length;
  }
  prefixView.setBigUint64(cursor, BigInt(archive.length), true);
  const secondary = new Uint8Array(8);
  const payloadLength = prefix.length + archive.length + secondary.length;
  const header = new Uint8Array(HEADER);
  header.set(MAGIC, 0);
  const headerView = new DataView(header.buffer);
  headerView.setBigUint64(8, BigInt(payloadLength), true);
  headerView.setBigUint64(16, new Fnv64().update(prefix).update(archive).update(secondary).value(), true);
  const created = !existsSync(path);
  mkdirSync(dirname(path), { recursive: true });
  const descriptor = openSync(path, "a+");
  try {
    const index = advance(path, descriptor);
    const { validLength } = index;
    if (fstatSync(descriptor).size !== validLength) ftruncateSync(descriptor, validLength);
    let position = validLength;
    for (const part of [header, prefix, archive, secondary]) {
      for (let done = 0; done < part.length; ) {
        const written = writeSync(descriptor, part, done, Math.min(CHUNK * 16, part.length - done), position + done);
        if (written === 0) throw new Error("folder event log: short write");
        done += written;
      }
      position += part.length;
    }
    fsyncSync(descriptor);
    if (fstatSync(descriptor).size === position) {
      index.latest.set(documentId, { start: validLength, dataAt: prefix.length, dataLength: archive.length });
      Object.assign(index, { validLength: position, tailStart: validLength, tail: header });
    } else indexes.delete(path);
  } finally {
    closeSync(descriptor);
  }
  if (created && process.platform !== "win32") {
    const directory = openSync(dirname(path), "r");
    try {
      fsyncSync(directory);
    } finally {
      closeSync(directory);
    }
  }
}
