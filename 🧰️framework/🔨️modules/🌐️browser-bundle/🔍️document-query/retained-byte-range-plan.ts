import { parseByteFileUrl } from "../../📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

export const RETAINED_BYTE_RANGE_ENCODING = "retained-byte-range-v1";
const decimal = /^(0|[1-9][0-9]{0,19})$/;

/** 📋 Admits a compact retained range whose bounds fit the exact content reference. */
export function decodeRetainedByteRangePlan(data: string): Readonly<{ revision: string; url: string; from: number; to: number }> {
  const invalid = () => Error("retained-byte-range.invalid-plan");
  if (data.length > 1024) throw invalid();
  let value: unknown;
  try { value = JSON.parse(data); }
  catch { throw invalid(); }
  if (value === null || typeof value !== "object" || Object.keys(value).sort().join() !== "length,offset,revision,url,version") throw invalid();
  const { version, revision, url, offset, length } = value as Record<string, unknown>;
  if (version !== 1 || typeof revision !== "string" || !/^[a-f0-9]{64}$/.test(revision) ||
      typeof url !== "string" || typeof offset !== "string" || typeof length !== "string" ||
      !decimal.test(offset) || !decimal.test(length) || length === "0") throw invalid();
  const file = parseByteFileUrl(url);
  const from = BigInt(offset), to = from + BigInt(length);
  if (!file || to > BigInt(file.byteSize)) throw invalid();
  return { revision, url, from: Number(from), to: Number(to) };
}
