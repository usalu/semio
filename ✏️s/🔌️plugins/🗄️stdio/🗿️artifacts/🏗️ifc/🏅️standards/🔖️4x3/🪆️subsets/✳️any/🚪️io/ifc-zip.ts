import { crc32, zipEnding, zipRecordFromMetadata } from "../../../../../../../../../../🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { captureIfcIoControlScope, ifcCheckpoint, type IfcIoControl } from "./control.ts";

const localHeader = 0x04034b50;
const centralHeader = 0x02014b50;
const footerHeader = 0x06054b50;
const descriptorHeader = 0x08074b50;
const footerLength = 22;
const maxFieldBytes = 65535;
const maxInflatedBytes = 256 * 1024 * 1024;
const fileType = "application/x-ifc";
const utf8NameFlag = 1 << 11;
const unicodePathExtra = 0x7075;
const utf8Decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
const cp437HighBytes =
  "ÇüéâäàåçêëèïîìÄÅ" +
  "ÉæÆôöòûùÿÖÜ¢£¥₧ƒ" +
  "áíóúñÑªº¿⌐¬½¼¡«»" +
  "░▒▓│┤╡╢╖╕╣║╗╝╜╛┐" +
  "└┴┬├─┼╞╟╚╔╩╦╠═╬╧" +
  "╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀" +
  "αßΓπΣσµτΦΘΩδ∞φε∩" +
  "≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u00a0";

export const ifcZipEnglish = {
  "filename_invalid": "filename is invalid",
  "filename_bom": "filename starts with U+FEFF",
  "record_boundary": "record boundary is invalid",
  "extra_incomplete": "has an incomplete extra field",
  "extra_unsupported": "requires unsupported ZIP64 or extra data",
  "unicode_ambiguous": "has an ambiguous or incomplete Unicode path",
  "root_required": "must contain a root .ifc file",
  "footer_ambiguous": "has ambiguous directory footers",
  "single_model": "must contain one model on one disk",
  "directory_boundary": "directory boundary is invalid",
  "root_member": "must have one regular root member",
  "regular_file": "does not contain a regular file",
  "compression_flags": "uses unsupported compression or flags",
  "member_directory": "member directory is invalid",
  "size_limit": "exceeds the model size limit",
  "headers_mismatch": "local and directory headers disagree",
  "member_overlap": "member overlaps the directory",
  "names_mismatch": "names in local and directory headers disagree",
  "unicode_mismatch": "Unicode paths in local and directory headers disagree",
  "metadata_mismatch": "local sizes or checksum disagree",
  "descriptor_invalid": "streamed member descriptor is invalid",
  "descriptor_mismatch": "streamed member descriptor disagrees",
  "unexpected_trailer": "has unexpected bytes before its directory",
  "declared_size": "model exceeds its declared size",
  "payload_mismatch": "model size or checksum changed",
  "output_name": "requires a root .ifc filename",
  "source_size": "source byte length changed",
  "unexpected": "could not process archive"
} as const;
export type IfcZipReason = keyof typeof ifcZipEnglish;
export class IfcZipError extends Error {
  constructor(readonly reason: IfcZipReason) { super("IFCZIP " + ifcZipEnglish[reason]); }
}

function reject(reason: IfcZipReason): never {
  throw new IfcZipError(reason);
}

function decodeMemberName(bytes: Uint8Array, flags: number): string {
  if (flags & utf8NameFlag) {
    let name: string;
    try { name = utf8Decoder.decode(bytes); }
    catch { return reject("filename_invalid"); }
    if (name.startsWith("\uFEFF")) reject("filename_bom");
    return name;
  }
  let name = "";
  for (const byte of bytes) name += byte < 128 ? String.fromCharCode(byte) : cp437HighBytes[byte - 128]!;
  return name;
}

function validMemberName(name: string): boolean {
  return !name.startsWith("\uFEFF") && name.length <= 255 && /\.ifc$/i.test(name) && !/[\\/<>:"|?*\u0000-\u001f]/u.test(name);
}

/** 📦 Preserve a valid source member name and use the sanitized download name otherwise. */
export function ifcZipMemberName(source: string, fallback: string): string {
  return validMemberName(source) ? source : fallback;
}

async function view(source: Blob, start: number, size: number, control: IfcIoControl): Promise<DataView> {
  if (start < 0 || size < 0 || start + size > source.size) reject("record_boundary");
  control.signal?.throwIfAborted();
  const bytes = await source.slice(start, start + size).arrayBuffer();
  control.signal?.throwIfAborted();
  return new DataView(bytes);
}

function field(data: DataView, start: number, size: number): Uint8Array {
  return new Uint8Array(data.buffer, data.byteOffset + start, size);
}

function readExtra(data: DataView, start: number, size: number, nameBytes: Uint8Array, flags: number): string | undefined {
  let unicodePath: string | undefined;
  let hasUnicodePath = false;
  const end = start + size;
  for (let cursor = start; cursor < end;) {
    const content = cursor + 4;
    if (content > end) reject("extra_incomplete");
    const id = data.getUint16(cursor, true), length = data.getUint16(cursor + 2, true);
    if (id === 1 || content + length > end) reject("extra_unsupported");
    if (id === unicodePathExtra && !(flags & utf8NameFlag)) {
      if (hasUnicodePath || length < 5) reject("unicode_ambiguous");
      hasUnicodePath = true;
      if (data.getUint8(content) === 1 && data.getUint32(content + 1, true) === crc32(nameBytes) && length > 5) {
        unicodePath = decodeMemberName(field(data, content + 5, length - 5), utf8NameFlag);
        if (!validMemberName(unicodePath)) reject("root_required");
      }
    }
    cursor = content + length;
  }
  return unicodePath;
}

async function directory(source: Blob, control: IfcIoControl) {
  const start = Math.max(0, source.size - footerLength - maxFieldBytes);
  const tail = await view(source, start, source.size - start, control);
  let end = -1;
  for (let at = tail.byteLength - footerLength; at >= 0; at--) {
    if (tail.getUint32(at, true) !== footerHeader || at + footerLength + tail.getUint16(at + 20, true) !== tail.byteLength) continue;
    if (end !== -1) reject("footer_ambiguous");
    end = at;
  }
  if (end < 0 || tail.getUint16(end + 4, true) !== 0 || tail.getUint16(end + 6, true) !== 0 ||
      tail.getUint16(end + 8, true) !== 1 || tail.getUint16(end + 10, true) !== 1) reject("single_model");
  const offset = tail.getUint32(end + 16, true), length = tail.getUint32(end + 12, true);
  if (offset < 30 || length < 46 || length > 46 + 3 * maxFieldBytes || offset + length !== start + end) reject("directory_boundary");
  return { offset, data: await view(source, offset, length, control) };
}

async function archiveMember(source: Blob, control: IfcIoControl) {
  const { offset, data } = await directory(source, control);
  if (data.getUint32(0, true) !== centralHeader || data.getUint16(34, true) !== 0 ||
      data.getUint32(42, true) !== 0) reject("root_member");
  const creator = data.getUint16(4, true) >>> 8;
  const attributes = data.getUint32(38, true), unixType = attributes >>> 16 & 0xf000;
  if (attributes & 0x10 || (creator === 3 && unixType !== 0 && unixType !== 0x8000)) reject("regular_file");
  const version = data.getUint16(6, true), flags = data.getUint16(8, true), method = data.getUint16(10, true);
  const crc = data.getUint32(16, true), stored = data.getUint32(20, true), size = data.getUint32(24, true);
  const nameLength = data.getUint16(28, true), extraLength = data.getUint16(30, true), commentLength = data.getUint16(32, true);
  if (version > 20 || flags & ~(utf8NameFlag | 0x000e) || method !== 0 && method !== 8 || method === 0 && (stored !== size || (flags & 6) !== 0)) reject("compression_flags");
  if (!nameLength || 46 + nameLength + extraLength + commentLength !== data.byteLength) reject("member_directory");
  if (!stored || !size) reject("member_directory");
  if (size > maxInflatedBytes || stored > maxInflatedBytes * 2) reject("size_limit");
  const nameBytes = field(data, 46, nameLength);
  const fallbackName = decodeMemberName(nameBytes, flags);
  if (!validMemberName(fallbackName)) reject("root_required");
  const directoryUnicodePath = readExtra(data, 46 + nameLength, extraLength, nameBytes, flags);

  const local = await view(source, 0, 30, control);
  const localNames = local.getUint16(26, true), localExtras = local.getUint16(28, true);
  if (local.getUint32(0, true) !== localHeader || local.getUint16(4, true) !== version || local.getUint16(6, true) !== flags ||
      local.getUint16(8, true) !== method || localNames !== nameLength) reject("headers_mismatch");
  const start = 30 + localNames + localExtras;
  if (start + stored > offset) reject("member_overlap");
  const localData = await view(source, 30, localNames + localExtras, control);
  if (field(localData, 0, localNames).some((byte, index) => byte !== nameBytes[index])) reject("names_mismatch");
  const localUnicodePath = readExtra(localData, localNames, localExtras, nameBytes, flags);
  if (localUnicodePath && directoryUnicodePath && localUnicodePath !== directoryUnicodePath) reject("unicode_mismatch");
  const name = directoryUnicodePath ?? localUnicodePath ?? fallbackName;

  const expected = [crc, stored, size], streamed = (flags & 8) !== 0;
  if (expected.some((value, index) => {
    const actual = local.getUint32(14 + index * 4, true);
    return actual !== value && (!streamed || actual !== 0);
  })) reject("metadata_mismatch");
  const trailerLength = offset - start - stored;
  if (streamed) {
    if (trailerLength !== 12 && trailerLength !== 16) reject("descriptor_invalid");
    const trailer = await view(source, start + stored, trailerLength, control);
    const base = trailerLength === 16 ? 4 : 0;
    if ((base && trailer.getUint32(0, true) !== descriptorHeader) ||
        expected.some((value, index) => trailer.getUint32(base + index * 4, true) !== value)) reject("descriptor_mismatch");
  } else if (trailerLength !== 0) reject("unexpected_trailer");

  return { name, method, size, crc, payload: source.slice(start, start + stored, fileType) };
}

/** 📦 Validate and decode a single-file IFCZIP without extracting any filesystem paths. */
export async function openIfcZip(source: Blob, original: IfcIoControl = {}, maximumModelBytes = maxInflatedBytes): Promise<{ source: Blob; name: string }> {
  const scope = captureIfcIoControlScope(original);
  const control = scope.control;
  return scope.run(async () => {
    control.signal?.throwIfAborted();
    await ifcCheckpoint(control, "ifczip-directory", 0, source.size);
    const entry = await archiveMember(source, control);
    if (!Number.isSafeInteger(maximumModelBytes) || entry.size > maximumModelBytes) reject("size_limit");
    const stream = entry.method === 0 ? entry.payload.stream() : entry.payload.stream().pipeThrough(new DecompressionStream("deflate-raw"));
    const reader = stream.getReader();
    const parts: BlobPart[] = [];
    let bytes = 0, crc = 0, reported = 0;
    const abort = () => { void reader.cancel(control.signal?.reason).catch(() => undefined); };
    control.signal?.addEventListener("abort", abort, { once: true });
    try {
      control.signal?.throwIfAborted();
      for (;;) {
        const part = await reader.read();
        control.signal?.throwIfAborted();
        if (part.done) break;
        if (bytes + part.value.byteLength > entry.size) reject("declared_size");
        for (let at = 0; at < part.value.byteLength; at += 65536) {
          const chunk = part.value.subarray(at, at + 65536);
          crc = crc32(chunk, crc);
          bytes += chunk.byteLength;
          if (entry.method !== 0) parts.push(new Uint8Array(chunk));
          if (bytes - reported >= 262144) {
            reported = bytes;
            await ifcCheckpoint(control, "ifczip-model", bytes, entry.size);
          }
        }
      }
      if (bytes !== entry.size || crc !== entry.crc) reject("payload_mismatch");
      await ifcCheckpoint(control, "ifczip-model", bytes, entry.size);
      return { source: entry.method === 0 ? entry.payload : new Blob(parts, { type: fileType }), name: entry.name };
    } finally {
      control.signal?.removeEventListener("abort", abort);
      await reader.cancel().catch(() => undefined);
      reader.releaseLock();
    }
  });
}

/** 🚪️ Admit raw STEP or a named/signed IFCZIP through the same file-open route. */
export async function unwrapIfcFile(source: Blob, name: string, control: IfcIoControl): Promise<{ source: Blob; name: string }> {
  let magic: number;
  try { magic = source.size >= 4 ? (await view(source, 0, 4, control)).getUint32(0, true) : 0; }
  catch (failure) {
    control.signal?.throwIfAborted();
    if (/\.(?:ifczip|zip)$/i.test(name)) throw new IfcZipError("unexpected");
    throw failure;
  }
  if (!/\.(?:ifczip|zip)$/i.test(name) && magic !== localHeader && magic !== footerHeader) return { source, name };
  try { return await openIfcZip(source, control); }
  catch (failure) {
    control.signal?.throwIfAborted();
    if (failure instanceof IfcZipError) throw failure;
    throw new IfcZipError("unexpected");
  }
}

function rawCompressor(): CompressionStream | undefined {
  try { return new CompressionStream("deflate-raw"); } catch { return undefined; }
}

/** 🗜️ Package exactly one STEP source in a deterministic, cancellable ZIP32 container. */
export async function writeIfcZip(source: Blob, name: string, original: IfcIoControl = {}): Promise<Blob> {
  if (!validMemberName(name)) reject("output_name");
  if (!source.size || source.size > maxInflatedBytes) reject("size_limit");
  const scope = captureIfcIoControlScope(original);
  const control = scope.control;
  return scope.run(async () => {
    await ifcCheckpoint(control, "ifczip-write", 0, source.size);
    const compressor = rawCompressor();
    const options = { signal: control.signal };
    let crc = 0, bytes = 0, reported = 0;
    const checksum = new TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>({
      async transform(chunk, output) {
        for (let at = 0; at < chunk.byteLength; at += 65536) {
          control.signal?.throwIfAborted();
          const slice = chunk.subarray(at, at + 65536);
          crc = crc32(slice, crc);
          bytes += slice.byteLength;
          if (bytes - reported >= 262144) {
            reported = bytes;
            await ifcCheckpoint(control, "ifczip-write", bytes, source.size);
          }
          output.enqueue(slice);
        }
      },
    });
    const checked = source.stream().pipeThrough(checksum, options);
    const stream = compressor ? checked.pipeThrough(compressor, options) : checked;
    const reader = stream.getReader(), chunks: BlobPart[] = [];
    let compressedSize = 0;
    const abort = () => { void reader.cancel(control.signal?.reason).catch(() => undefined); };
    control.signal?.addEventListener("abort", abort, { once: true });
    try {
      for (;;) {
        control.signal?.throwIfAborted();
        const part = await reader.read();
        if (part.done) break;
        if (compressor) {
          compressedSize += part.value.byteLength;
          if (compressedSize < source.size) chunks.push(part.value);
        }
      }
      await ifcCheckpoint(control, "ifczip-write", source.size, source.size);
      if (bytes !== source.size) reject("source_size");
      const deflated = !!compressor && compressedSize < source.size;
      const payload = deflated ? new Blob(chunks) : source;
      const { local, directory } = zipRecordFromMetadata({
        name, method: deflated ? 8 : 0, crc, payloadSize: payload.size, originalSize: source.size,
      }, 0);
      const end = zipEnding(1, directory.length, local.length + payload.size, "");
      return new Blob([new Uint8Array(local), payload, new Uint8Array(directory), new Uint8Array(end)], { type: "application/zip" });
    } finally {
      control.signal?.removeEventListener("abort", abort);
      await reader.cancel().catch(() => undefined);
      reader.releaseLock();
    }
  }).catch(failure => {
    control.signal?.throwIfAborted();
    if (failure instanceof IfcZipError) throw failure;
    throw new IfcZipError("unexpected");
  });
}
