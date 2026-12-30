import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { crc32c, HISTORY_HEADER_BYTES, REC_DOC } from '../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/📇️head/🟦️.ts';

/** 📇️ Checks the portable canonical extent and distinct saved identities for the large-copy journey. */
export function largePortableExtentV1(bytes) {
  if (bytes.length < 16 || new TextDecoder().decode(bytes.subarray(0, 8)) !== "SEMIOAP1") throw Error("not a portable archive");
  const size = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getBigUint64(8);
  if (size <= 8388608n || size > BigInt(bytes.length - 16)) throw Error("canonical archive does not exceed 8 MiB or is truncated");
  return Number(size);
}
export function copiedDocumentIdsV1(before, after, sourceId) {
  const previous = new Set(before.filter(Boolean)), current = new Set(after.filter(Boolean));
  const original = sourceId ?? (previous.size === 1 ? [...previous][0] : undefined);
  const added = [...current].filter(id => !previous.has(id));
  if (!previous.has(original) || current.size !== previous.size + 1 || added.length !== 1 || ![...previous].every(id => current.has(id))) {
    throw Error("the original saved identity and the independent new copy were not both retained");
  }
  return { original, copy: added[0] };
}

const text = new TextDecoder("utf-8", { fatal: true });
const browserMagic = "semio-document\n";
const historyMagic = "895350520d0a1a0a";
const remodelSchema = "remodeling.scene";
const maxArchiveBytes = 134_283_264;
const named = value => typeof value === "string" && value.length > 0 && Buffer.byteLength(value) <= 256;

export function completeNativeCopyRootsV1(roots) {
  return roots?.schema === remodelSchema && named(roots.original) && named(roots.copy) &&
    roots.retained === roots.original && roots.copy !== roots.original;
}

function canonicalBytes(input) {
  const file = Buffer.from(input.buffer, input.byteOffset, input.byteLength);
  if (file.subarray(0, 8).toString("ascii") === "SEMIOAP1") {
    if (file.length < 16) throw Error("Truncated portable archive");
    const length = file.readBigUInt64BE(8);
    if (length === 0n || length > BigInt(maxArchiveBytes) || length > BigInt(file.length - 16)) throw Error("Invalid portable archive extent");
    return file.subarray(16, 16 + Number(length));
  }
  if (file.subarray(0, browserMagic.length).toString("ascii") === browserMagic) {
    const start = browserMagic.length;
    const end = file.indexOf(10, start);
    if (end < start || end > start + 7) throw Error("Invalid browser archive header extent");
    const decimal = file.subarray(start, end).toString("ascii");
    if (!/^[1-9]\d{0,6}$/u.test(decimal)) throw Error("Invalid browser archive header length");
    const offset = end + 1 + Number(decimal);
    if (offset > file.length) throw Error("Truncated browser archive header");
    const header = JSON.parse(text.decode(file.subarray(end + 1, offset)));
    const remaining = file.length - offset;
    if (header?.format !== 1 || header.schema !== remodelSchema || !Number.isSafeInteger(header.archive) ||
      header.archive < 1 || header.archive > Math.min(maxArchiveBytes, remaining) || !Array.isArray(header.blobs)) throw Error("Invalid browser archive header");
    let consumed = header.archive;
    for (const blob of header.blobs) {
      if (!Number.isSafeInteger(blob?.bytes) || blob.bytes < 0 || blob.bytes > remaining - consumed) throw Error("Invalid browser archive blob extent");
      consumed += blob.bytes;
    }
    if (consumed !== remaining) throw Error("Invalid browser archive extent");
    return file.subarray(offset, offset + header.archive);
  }
  if (file.length === 0 || file.length > maxArchiveBytes) throw Error("Invalid canonical archive extent");
  return file;
}

function scalar(cursor) {
  let total = 0;
  for (let scale = 1; cursor.at < cursor.bytes.length && scale <= 128 ** 7; scale *= 128) {
    const byte = cursor.bytes[cursor.at++];
    total += (byte & 127) * scale;
    if (!Number.isSafeInteger(total)) break;
    if (byte < 128) return total;
  }
  throw Error("Invalid SPR length");
}

function take(cursor, count) {
  if (count > cursor.bytes.length - cursor.at) throw Error("Truncated SPR field");
  const part = cursor.bytes.subarray(cursor.at, cursor.at + count);
  cursor.at += count;
  return part;
}

const field = cursor => text.decode(take(cursor, scalar(cursor)));
const dictionaryValue = (cursor, dictionary) => {
  const value = dictionary[scalar(cursor)];
  if (value === undefined) throw Error("Invalid SPR dictionary index");
  return value;
};

function identifier(cursor, dictionary) {
  const kind = take(cursor, 1)[0];
  if (kind === 0) return field(cursor);
  if (kind === 1) return dictionaryValue(cursor, dictionary);
  if (kind === 2) {
    const prefix = dictionaryValue(cursor, dictionary);
    const hex = take(cursor, 16).toString("hex");
    return `${prefix}-${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
  }
  throw Error("Invalid SPR document identifier");
}

/** 📇️ Reads the Remodel root from a downloaded archive and verifies its SPR framing. */
export function nativeArchiveIdentityV1(input) {
  const { parent_spr: raw } = decodeDocumentArchiveBytes(canonicalBytes(input));
  const bytes = Buffer.from(raw.buffer, raw.byteOffset, raw.byteLength);
  if (bytes.length < HISTORY_HEADER_BYTES || bytes.subarray(0, 8).toString("hex") !== historyMagic ||
    bytes.readUInt32LE(20) !== crc32c(bytes.subarray(0, 20))) throw Error("Invalid SPR header");
  const source = { bytes, at: HISTORY_HEADER_BYTES }, dictionary = [];
  let found;
  while (source.at < bytes.length) {
    const start = source.at;
    const body = take(source, scalar(source));
    const trailer = take(source, 8);
    if (body.length < 2 || trailer.readUInt32LE(0) !== crc32c(body) ||
      trailer.readUInt32LE(4) !== source.at - start) throw Error("Invalid SPR frame");
    const kind = body[0], flags = body[1];
    if (kind !== REC_DOC && (kind !== 3 || found !== undefined)) continue;
    if ((flags & 1) !== 0 || body[2] !== 1) throw Error("Unsupported SPR identity record");
    const cursor = { bytes: body, at: 3 };
    if (kind === REC_DOC) {
      if (found !== undefined) throw Error("Repeated SPR document record");
      const id = identifier(cursor, dictionary), schema = identifier(cursor, dictionary);
      if (!named(id) || schema !== remodelSchema || cursor.at !== body.length) throw Error("Invalid Remodel root");
      found = { id, schema };
      continue;
    }
    const base = scalar(cursor), count = scalar(cursor);
    if (base !== dictionary.length || count > 100_000 - base || count > body.length - cursor.at) throw Error("Invalid SPR dictionary extent");
    for (let i = 0; i < count; i++) dictionary.push(field(cursor));
    if (cursor.at !== body.length) throw Error("Trailing SPR dictionary payload");
  }
  if (found === undefined) throw Error("Missing SPR document record");
  return found;
}
