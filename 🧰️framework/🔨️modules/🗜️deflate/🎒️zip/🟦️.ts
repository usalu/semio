/** 🎒️ Browser-side ZIP records with UTF-8 names, deterministic timestamps and no Node import. Rust twin: `./🦀️.rs`.
 *
 * @see https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT — ZIP file format
 */

const TABLE = Uint32Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});

/** 🔢️ The CRC-32 (IEEE 802.3) of bytes, continuing from `seed`. */
export function crc32(bytes: Uint8Array, seed = 0): number {
  let c = ~seed >>> 0;
  for (let i = 0; i < bytes.length; i++) c = TABLE[(c ^ bytes[i]!) & 0xff]! ^ (c >>> 8);
  return ~c >>> 0;
}

const encoder = new TextEncoder();
const DOS_DATE = ((2026 - 1980) << 9) | (1 << 5) | 1;

/** 📦️ One file of an archive. */
export type ZipEntry = { readonly name: string; readonly bytes: Uint8Array };

/** 🧾️ ZIP32 metadata for a member whose payload is owned by the caller. */
export type ZipEntryMetadata = {
  readonly name: string;
  readonly method: 0 | 8;
  readonly crc: number;
  readonly payloadSize: number;
  readonly originalSize: number;
};

/** 🧱️ Build the local and central entry records around a known member payload. */
export const zipRecordFromMetadata = (entry: ZipEntryMetadata, offset: number, dosDate = DOS_DATE): { readonly local: Uint8Array; readonly directory: Uint8Array } => {
  const name = encoder.encode(entry.name);
  const local = new Uint8Array(30 + name.length);
  const l = new DataView(local.buffer);
  l.setUint32(0, 0x04034b50, true);
  l.setUint16(4, 20, true);
  l.setUint16(6, 0x0800, true);
  l.setUint16(8, entry.method, true);
  l.setUint16(12, dosDate, true);
  l.setUint32(14, entry.crc, true);
  l.setUint32(18, entry.payloadSize, true);
  l.setUint32(22, entry.originalSize, true);
  l.setUint16(26, name.length, true);
  local.set(name, 30);
  const directory = new Uint8Array(46 + name.length);
  const d = new DataView(directory.buffer);
  d.setUint32(0, 0x02014b50, true);
  d.setUint16(4, 20, true);
  d.setUint16(6, 20, true);
  d.setUint16(8, 0x0800, true);
  d.setUint16(10, entry.method, true);
  d.setUint16(14, dosDate, true);
  d.setUint32(16, entry.crc, true);
  d.setUint32(20, entry.payloadSize, true);
  d.setUint32(24, entry.originalSize, true);
  d.setUint16(28, name.length, true);
  d.setUint32(42, offset, true);
  directory.set(name, 46);
  return { local, directory };
};

/** 🗃️ Wrap a stored member without modifying its bytes. */
export const zipRecord = (entry: ZipEntry, offset: number) => zipRecordFromMetadata({
  name: entry.name, method: 0, crc: crc32(entry.bytes), payloadSize: entry.bytes.length, originalSize: entry.bytes.length,
}, offset);

/** 🏁️ The end-of-directory record. */
export const zipEnding = (count: number, size: number, offset: number, comment: string): Uint8Array => {
  const text = encoder.encode(comment);
  const end = new Uint8Array(22 + text.length);
  const view = new DataView(end.buffer);
  view.setUint32(0, 0x06054b50, true);
  view.setUint16(8, count, true);
  view.setUint16(10, count, true);
  view.setUint32(12, size, true);
  view.setUint32(16, offset, true);
  view.setUint16(20, text.length, true);
  end.set(text, 22);
  return end;
};

const ZIP_COPY_BYTES = 256 << 10;
const MAX_ZIP_SIZE = 0xffff_ffff;

function* storedZipSteps(entries: readonly ZipEntry[], comment: string): Generator<void, Uint8Array> {
  if (entries.length > 0xffff) throw new RangeError("ZIP32 member count exceeded");
  const members: { bytes: Uint8Array; length: number; local: Uint8Array; directory: Uint8Array }[] = [];
  let offset = 0, directorySize = 0;
  for (const { name, bytes } of entries) {
    const length = bytes.length;
    const { local, directory } = zipRecordFromMetadata({ name, method: 0, crc: 0, payloadSize: length, originalSize: length }, offset);
    if (local.length - 30 > 0xffff) throw new RangeError("ZIP32 member name is too long");
    offset += local.length + length;
    directorySize += directory.length;
    if (offset + directorySize > MAX_ZIP_SIZE) throw new RangeError("ZIP32 archive size exceeded");
    members.push({ bytes, length, local, directory });
    yield;
  }
  const ending = zipEnding(members.length, directorySize, offset, comment);
  if (ending.length - 22 > 0xffff) throw new RangeError("ZIP32 comment is too long");
  const size = offset + directorySize + ending.length;
  if (size > MAX_ZIP_SIZE) throw new RangeError("ZIP32 archive size exceeded");
  const output = new Uint8Array(size);
  const view = new DataView(output.buffer);
  let at = 0, directoryAt = offset;
  for (const { bytes, length, local, directory } of members) {
    const headerAt = at;
    output.set(local, at);
    at += local.length;
    let checksum = 0;
    for (let from = 0; from < length; from += ZIP_COPY_BYTES) {
      const count = Math.min(ZIP_COPY_BYTES, length - from);
      const chunk = bytes.subarray(from, from + count);
      if (chunk.length !== count) throw new RangeError("ZIP member length changed while writing");
      output.set(chunk, at);
      checksum = crc32(output.subarray(at, at + count), checksum);
      at += count;
      yield;
    }
    view.setUint32(headerAt + 14, checksum, true);
    output.set(directory, directoryAt);
    view.setUint32(directoryAt + 16, checksum, true);
    directoryAt += directory.length;
    yield;
  }
  output.set(ending, directoryAt);
  return output;
}

/** 🗜️ Packs entries into a ZIP archive with stored members. */
export function writeZip(entries: readonly ZipEntry[], comment = ""): Uint8Array {
  const steps = storedZipSteps(entries, comment);
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
}

/** ⏳️ Packs stored ZIP members in bounded steps and withholds an aborted archive. */
export async function writeZipCooperatively(entries: readonly ZipEntry[], control: {
  readonly signal: AbortSignal;
  readonly yieldToHost: () => Promise<void>;
}, comment = ""): Promise<Uint8Array> {
  control.signal.throwIfAborted();
  await control.yieldToHost();
  const steps = storedZipSteps(entries, comment);
  let started = performance.now(), events = 0;
  for (;;) {
    control.signal.throwIfAborted();
    const step = steps.next();
    if (step.done) return step.value;
    if (++events === 16 || performance.now() - started >= 4) {
      await control.yieldToHost();
      events = 0;
      started = performance.now();
    }
  }
}

const zipText = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

type StoredZipMember = Readonly<{ name: string; start: number; length: number; crc: number }>;
type ByteRange = Readonly<{ from: number; to: number }>;
type ByteRead = (from: number, to: number) => Promise<Uint8Array>;
const unpack = (bytes: Uint8Array) => {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  return { u16: (at: number) => view.getUint16(at, true), u32: (at: number) => view.getUint32(at, true) };
};
const invalidStoredZip = () => new Error("stored-zip.invalid");

function* storedZipDirectory(bytes: number, maximumEntries: number): Generator<ByteRange, StoredZipMember[], Uint8Array> {
  const last = bytes - 22;
  if (!Number.isSafeInteger(bytes) || last < 0 || bytes > 0xffffffff) throw invalidStoredZip();
  const admitsEnd = (ending: ReturnType<typeof unpack>, at: number, offset: number) => {
    if (ending.u32(at) !== 0x06054b50 || ending.u16(at + 20) !== bytes - offset - 22 ||
        ending.u16(at + 4) !== 0 || ending.u16(at + 6) !== 0) return false;
    const count = ending.u16(at + 10);
    return count <= maximumEntries && ending.u16(at + 8) === count &&
      ending.u32(at + 16) + ending.u32(at + 12) === offset;
  };
  let ending = unpack(yield { from: last, to: bytes });
  let end = last, at = 0;
  if (!admitsEnd(ending, 0, last)) {
    const first = Math.max(0, last - 65_535);
    ending = unpack(yield { from: first, to: bytes });
    at = last - first;
    while (at >= 0 && !admitsEnd(ending, at, first + at)) at--;
    if (at < 0) throw invalidStoredZip();
    end = first + at;
  }
  const count = ending.u16(at + 10);
  let directory = ending.u32(at + 16);
  const boundary = directory;

  const entries: StoredZipMember[] = [];
  const names = new Set<string>();
  let local = 0;
  for (let index = 0; index < count; index++) {
    if (directory + 46 > end || local + 30 > boundary) throw invalidStoredZip();
    const entry = unpack(yield { from: directory, to: directory + 46 });
    const flags = entry.u16(8), crc = entry.u32(16), length = entry.u32(20), nameBytes = entry.u16(28);
    const nextDirectory = directory + 46 + nameBytes + entry.u16(30) + entry.u16(32);
    if (entry.u32(0) !== 0x02014b50 || (flags & ~0x808) !== 0 || !nameBytes || nextDirectory > end ||
        entry.u16(10) !== 0 || length !== entry.u32(24) || entry.u16(34) !== 0 || entry.u32(42) !== local) throw invalidStoredZip();

    const header = unpack(yield { from: local, to: local + 30 });
    if (header.u32(0) !== 0x04034b50 || header.u16(6) !== flags || header.u16(8) !== 0 || header.u16(26) !== nameBytes) throw invalidStoredZip();
    const start = local + 30 + nameBytes + header.u16(28);
    const finish = start + length;
    if (finish > boundary) throw invalidStoredZip();
    const name = zipText.decode(yield { from: directory + 46, to: directory + 46 + nameBytes });
    const localName = zipText.decode(yield { from: local + 30, to: local + 30 + nameBytes });
    if (names.has(name) || name !== localName) throw invalidStoredZip();

    const headerMatches = header.u32(14) === crc && header.u32(18) === length && header.u32(22) === length;
    let nextLocal = finish;
    if ((flags & 8) !== 0) {
      if ((!headerMatches && (header.u32(14) !== 0 || header.u32(18) !== 0 || header.u32(22) !== 0)) || finish + 12 > boundary) throw invalidStoredZip();
      const lastDescriptor = Math.min(finish + 16, boundary);
      const descriptor = unpack(yield { from: finish, to: lastDescriptor });
      const matches = (at: number) => descriptor.u32(at) === crc && descriptor.u32(at + 4) === length && descriptor.u32(at + 8) === length;
      if (lastDescriptor - finish === 16 && descriptor.u32(0) === 0x08074b50 && matches(4)) nextLocal += 16;
      else if (matches(0)) nextLocal += 12;
      else throw invalidStoredZip();
    } else if (!headerMatches) throw invalidStoredZip();

    names.add(name);
    entries.push({ name, start, length, crc });
    local = nextLocal;
    directory = nextDirectory;
  }
  if (local !== boundary || directory !== end) throw invalidStoredZip();
  return entries;
}

/** 📂️ Reads contiguous ZIP32 stored members as views after validating both headers, extents and CRC. */
export function readStoredZip(bytes: Uint8Array, maximumEntries: number): ZipEntry[] {
  const directory = storedZipDirectory(bytes.length, maximumEntries);
  let step = directory.next();
  while (!step.done) step = directory.next(bytes.subarray(step.value.from, step.value.to));
  return step.value.map(({ name, start, length, crc }) => {
    const payload = bytes.subarray(start, start + length);
    if (crc32(payload) !== crc) throw invalidStoredZip();
    return { name, bytes: payload };
  });
}

/** 🪟️ Verifies stored ZIP32 members in bounded reads and returns their original ranges. */
export async function readStoredZipRanges(
  bytes: number, maximumEntries: number, read: ByteRead,
  control: {
    signal: AbortSignal;
    progress?: (bytes: number) => void;
    inspect?: (member: StoredZipMember, index: number, directory: readonly StoredZipMember[]) => {
      append: (part: Uint8Array) => void;
      verified: () => void;
    };
  },
): Promise<StoredZipMember[]> {
  const range = async (from: number, to: number) => {
    control.signal.throwIfAborted();
    const result = await read(from, to);
    control.signal.throwIfAborted();
    if (result.length !== to - from) throw invalidStoredZip();
    return result;
  };
  const directory = storedZipDirectory(bytes, maximumEntries);
  let step = directory.next();
  while (!step.done) step = directory.next(await range(step.value.from, step.value.to));

  let verified = 0;
  for (const [index, member] of step.value.entries()) {
    const { start, length, crc } = member;
    control.signal.throwIfAborted();
    const inspect = control.inspect?.(member, index, step.value);
    let checksum = 0;
    for (let from = start; from < start + length; from += 65_536) {
      const part = await range(from, Math.min(from + 65_536, start + length));
      checksum = crc32(part, checksum);
      inspect?.append(part);
      verified += part.length;
      control.progress?.(verified);
    }
    if (checksum !== crc) throw invalidStoredZip();
    control.signal.throwIfAborted();
    inspect?.verified();
  }
  control.signal.throwIfAborted();
  return step.value;
}
