import { parseByteFileUrl } from "../../📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

export const CURRENT_BYTE_RANGE_MAXIMUM_BYTES = 65_536;

const maximumU64 = (1n << 64n) - 1n;
const toU64 = (value: unknown): bigint | null => {
  const word = typeof value === "number" && Number.isSafeInteger(value) ? BigInt(value) : value;
  return typeof word === "bigint" && word >= 0n && word <= maximumU64 ? word : null;
};

export type CurrentByteRange = Readonly<{
  req: bigint;
  operation: bigint;
  generation: bigint;
  revision: string;
  url: string;
  from: number;
  to: number;
}>;

/** 📐 Decodes one WIT effect payload before any request is admitted to document storage. */
export function decodeCurrentByteRange(value: unknown): CurrentByteRange | null {
  if (value === null || typeof value !== "object" ||
      Object.keys(value).sort().join() !== "generation,length,offset,operation,req,revision,url") return null;
  const row = value as Record<string, unknown>;
  const { revision, url, length } = row;
  const req = toU64(row.req), operation = toU64(row.operation), generation = toU64(row.generation), offset = toU64(row.offset);
  if (req === null || operation === null || generation === null || offset === null ||
      typeof length !== "number" || !Number.isInteger(length) || length < 1 ||
      length > CURRENT_BYTE_RANGE_MAXIMUM_BYTES || typeof url !== "string") return null;
  if (!(revision instanceof Uint8Array || Array.isArray(revision)) || revision.length !== 32) return null;
  const bytes = Array.from(revision as ArrayLike<unknown>);
  if (!bytes.every((byte): byte is number => typeof byte === "number" && Number.isInteger(byte) && byte >= 0 && byte <= 255)) return null;
  const file = parseByteFileUrl(url);
  if (!file || offset + BigInt(length) > BigInt(file.byteSize)) return null;
  const from = Number(offset);
  return { req, operation, generation, revision: bytes.map(byte => byte.toString(16).padStart(2, "0")).join(""), url, from, to: from + length };
}
