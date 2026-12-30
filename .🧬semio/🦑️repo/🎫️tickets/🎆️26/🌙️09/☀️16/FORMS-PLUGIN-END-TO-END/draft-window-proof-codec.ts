/** 🧾️ Bounded proof-list codec for the capture side of the window pack protocol. */
import { readVarintU64, writeBytes, writeVarintU64 } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🟦️.ts";

export type WindowInputGeneration = Readonly<{ key: string; generation: string }>;

const MAX_GENERATIONS = 4096;
const MAX_PROOF_BYTES = 64 * 1024;
const MAX_KEY_BYTES = 512;
const MAX_TOKEN_BYTES = 128;
const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

const validLength = (length: number, maximum: number): boolean => length > 0 && length <= maximum;

const readProofString = (bytes: Uint8Array, pos: [number], maximum: number): string => {
  const length = readVarintU64(bytes, pos);
  if (!validLength(length, maximum) || pos[0] + length > bytes.length) throw Error("Window input proof has an invalid string");
  const value = decoder.decode(bytes.subarray(pos[0], pos[0] + length));
  pos[0] += length;
  return value;
};

/** 🖋️ Writes the exact field generation list yielded by a captured native window. */
export function writeWindowInputGenerations(out: number[], generations: readonly WindowInputGeneration[]): void {
  if (generations.length > MAX_GENERATIONS) throw Error("Window input proof count exceeds its bound");
  const proof: number[] = [];
  const keys = new Set<string>();
  writeVarintU64(proof, generations.length);
  for (const { key, generation } of generations) {
    const field = encoder.encode(key), token = encoder.encode(generation);
    if (!validLength(field.length, MAX_KEY_BYTES) || !validLength(token.length, MAX_TOKEN_BYTES) ||
        decoder.decode(field) !== key || decoder.decode(token) !== generation || keys.has(key)) {
      throw Error("Invalid window input proof");
    }
    keys.add(key);
    writeBytes(proof, field);
    writeBytes(proof, token);
    if (proof.length > MAX_PROOF_BYTES) throw Error("Window input proof bytes exceed their bound");
  }
  for (const byte of proof) out.push(byte);
}

/** 📥️ Reads capture evidence and rejects malformed, repeated or oversized proof entries. */
export function readWindowInputGenerations(bytes: Uint8Array, pos: [number]): WindowInputGeneration[] {
  const start = pos[0], count = readVarintU64(bytes, pos);
  if (count > MAX_GENERATIONS) throw Error("Window input proof count exceeds its bound");
  const keys = new Set<string>();
  return Array.from({ length: count }, () => {
    const key = readProofString(bytes, pos, MAX_KEY_BYTES);
    const generation = readProofString(bytes, pos, MAX_TOKEN_BYTES);
    if (keys.has(key) || pos[0] - start > MAX_PROOF_BYTES) throw Error("Invalid window input proof");
    keys.add(key);
    return { key, generation };
  });
}
