/** 🫧️ The blob frames of one document socket: the TypeScript twin of the Rust `📡️wire/🫧️blob`. Addresses are 64 lower case
 * hex characters here and 32 raw bytes on the wire. */
import type { WireBlobEncoding, WireBlobReply, WireBlobRequest } from "../../../../🔖️sync-protocol/🟦️.ts";
import { readBytes, readStr, readVarintU64, writeBytes, writeStr, writeVarintU64 } from "../../🟦️.ts";

/** 🧯️ Most addresses one presence query may name. */
export const BLOB_QUERY_MAXIMUM = 1024;
/** 🧯️ Most addresses one fetch may name. */
export const BLOB_GET_MAXIMUM = 64;
/** 🧱️ Largest stored form of one blob. */
export const BLOB_BYTES_MAXIMUM = 65_536;
/** 🚫️ The refusal of a `Commands` batch that names a blob the hub does not hold: upload and send again, never withdraw. */
export const BLOB_MISSING_REFUSAL_CODE = "sync.blob-missing";

const writeAddress = (out: number[], hash: string): void => {
  if (!/^[0-9a-f]{64}$/.test(hash)) throw new Error("wire blob address: expected 64 hex characters");
  for (let at = 0; at < 64; at += 2) out.push(Number.parseInt(hash.slice(at, at + 2), 16));
};
function readAddress(bytes: Uint8Array, pos: [number]): string {
  const slice = bytes.subarray(pos[0], pos[0] + 32);
  if (slice.length !== 32) throw new Error("wire blob address: truncated");
  pos[0] += 32;
  return Array.from(slice, (byte) => byte.toString(16).padStart(2, "0")).join("");
}
const writeAddresses = (out: number[], hashes: readonly string[]): void => {
  writeVarintU64(out, hashes.length);
  for (const hash of hashes) writeAddress(out, hash);
};
function readAddresses(bytes: Uint8Array, pos: [number], maximum: number): string[] {
  const count = readVarintU64(bytes, pos);
  if (count > maximum) throw new Error(`wire blob hashes: ${count} addresses exceed ${maximum}`);
  return Array.from({ length: count }, () => readAddress(bytes, pos));
}
const writeBlob = (out: number[], hash: string, encoding: WireBlobEncoding, stored: Uint8Array): void => {
  writeAddress(out, hash);
  out.push(encoding === "raw" ? 0 : 1);
  writeBytes(out, stored);
};
function readBlob(bytes: Uint8Array, pos: [number]): { hash: string; encoding: WireBlobEncoding; bytes: Uint8Array } {
  const hash = readAddress(bytes, pos), tag = bytes[pos[0]++];
  if (tag !== 0 && tag !== 1) throw new Error(`wire blob encoding: unknown encoding ${tag}`);
  const stored = Uint8Array.from(readBytes(bytes, pos));
  if (stored.length > BLOB_BYTES_MAXIMUM) throw new Error("wire blob bytes: blob exceeds one tile");
  return { hash, encoding: tag === 0 ? "raw" : "deflate", bytes: stored };
}

/** 📤️ The fields of one blob request: `tag u8 | fields`. */
export function writeBlobRequest(out: number[], request: WireBlobRequest): void {
  if ("Query" in request) {
    out.push(0);
    writeVarintU64(out, request.Query.request);
    writeAddresses(out, request.Query.hashes);
  } else if ("Put" in request) {
    out.push(1);
    writeBlob(out, request.Put.hash, request.Put.encoding, request.Put.bytes);
  } else {
    out.push(2);
    writeAddresses(out, request.Get.hashes);
  }
}

/** 📥️ Inverse of {@link writeBlobRequest}. */
export function readBlobRequest(bytes: Uint8Array, pos: [number]): WireBlobRequest {
  const tag = bytes[pos[0]++];
  if (tag === 0) return { Query: { request: readVarintU64(bytes, pos), hashes: readAddresses(bytes, pos, BLOB_QUERY_MAXIMUM) } };
  if (tag === 1) return { Put: readBlob(bytes, pos) };
  if (tag === 2) return { Get: { hashes: readAddresses(bytes, pos, BLOB_GET_MAXIMUM) } };
  throw new Error(`wire blob request tag: unknown tag ${tag}`);
}

/** 📤️ The fields of one blob reply: `tag u8 | fields`. */
export function writeBlobReply(out: number[], reply: WireBlobReply): void {
  if ("Missing" in reply) {
    out.push(0);
    writeVarintU64(out, reply.Missing.request);
    writeAddresses(out, reply.Missing.hashes);
  } else if ("Ack" in reply) {
    out.push(1);
    writeAddress(out, reply.Ack.hash);
  } else if ("Refused" in reply) {
    out.push(2);
    writeAddress(out, reply.Refused.hash);
    writeStr(out, reply.Refused.code);
  } else if ("Data" in reply) {
    out.push(3);
    writeBlob(out, reply.Data.hash, reply.Data.encoding, reply.Data.bytes);
  } else {
    out.push(4);
    writeAddress(out, reply.Absent.hash);
  }
}

/** 📥️ Inverse of {@link writeBlobReply}. */
export function readBlobReply(bytes: Uint8Array, pos: [number]): WireBlobReply {
  const tag = bytes[pos[0]++];
  if (tag === 0) return { Missing: { request: readVarintU64(bytes, pos), hashes: readAddresses(bytes, pos, BLOB_QUERY_MAXIMUM) } };
  if (tag === 1) return { Ack: { hash: readAddress(bytes, pos) } };
  if (tag === 2) return { Refused: { hash: readAddress(bytes, pos), code: readStr(bytes, pos) } };
  if (tag === 3) return { Data: readBlob(bytes, pos) };
  if (tag === 4) return { Absent: { hash: readAddress(bytes, pos) } };
  throw new Error(`wire blob reply tag: unknown tag ${tag}`);
}
