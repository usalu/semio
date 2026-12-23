/** 🧮️ Oracle of the lane chunks: an independent port cuts the same payloads and counts what one edit resends at 2,000 nodes and 4,000 wires. */
import { describe, expect, it } from "vitest";
import laws from "./🧫️fixtures/🔣️.json";

const encoder = new TextEncoder();
const MASK = (1n << 64n) - 1n;
const hash = (bytes: Uint8Array) => bytes.reduce((value, byte) => ((value ^ BigInt(byte)) * 0x100000001b3n) & MASK, 0xcbf29ce484222325n);
const powerOfTwo = (value: number) => 2 ** Math.ceil(Math.log2(value));

function chunks(payload: string, capacity: number): [string, string][] {
  const bytes = encoder.encode(payload);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const average = BigInt(Math.max(1, Math.min(powerOfTwo(Math.max(Math.floor(bytes.length / 16), 2048)), Math.floor(capacity / 4))));
  const cuts: number[] = [];
  let start = 0;
  let record = 0;
  for (let end = 1; end <= bytes.length; end += 1) {
    const endsRecord = bytes[end - 1] === 125 || bytes[end - 1] === 93;
    while (end - start > capacity) {
      let cut = record > start ? record : start + capacity;
      while ((bytes[cut]! & 0xc0) === 0x80) cut -= 1;
      cuts.push(cut);
      start = cut;
    }
    if (!endsRecord) continue;
    const pick = ((hash(bytes.subarray(Math.max(0, end - 32), end)) * 0x9e3779b97f4a7c15n) & MASK) >> 32n;
    if (pick * average < BigInt(end - record) << 32n) {
      cuts.push(end);
      start = end;
    }
    record = end;
  }
  if (start < bytes.length || cuts.length === 0) cuts.push(bytes.length);
  const seen = new Map<bigint, number>();
  let from = 0;
  return cuts.map((to) => {
    const slice = bytes.subarray(from, to);
    from = to;
    const key = hash(slice);
    const repeat = seen.get(key) ?? 0;
    seen.set(key, repeat + 1);
    return [`k${key.toString(16).padStart(16, "0")}${repeat ? `.${repeat}` : ""}`, decoder.decode(slice)];
  });
}

const nodes = (changed: number | null) => JSON.stringify(Array.from({ length: laws.nodes }, (_, at) => ({ id: `n${at}`, label: `Node ${at}`, value: at === changed ? laws.edit.value : 0 })));
const wires = () => JSON.stringify(Array.from({ length: laws.wires }, (_, at) => ({ id: `e${at}`, source: `n${at % laws.nodes}`, target: `n${(at * 7 + 1) % laws.nodes}` })));
const resent = (before: [string, string][], after: [string, string][]) => {
  const held = new Set(before.map(([key]) => key));
  const fresh = after.filter(([key]) => !held.has(key));
  return { chunks: fresh.length, bytes: fresh.reduce((sum, [, text]) => sum + encoder.encode(text).length, 0) };
};

describe("lane chunks", () => {
  it.each(laws.cases)("$name", (row) => {
    const found = chunks(row.payload, row.capacity);
    expect(found.map(([, text]) => text).join("")).toBe(row.payload);
    expect(found.map(([key]) => key)).toStrictEqual(row.keys);
  });

  it("resends only the chunks one edit touched at 2,000 nodes and 4,000 wires", () => {
    const before = chunks(nodes(null), laws.capacity);
    const after = chunks(nodes(laws.edit.node), laws.capacity);
    expect(after.map(([, text]) => text).join("")).toBe(nodes(laws.edit.node));
    expect({ total: encoder.encode(nodes(null)).length, chunks: before.length, resent: resent(before, after) }).toStrictEqual(laws.expect.nodes);
    expect(resent(before, after).chunks).toBeLessThanOrEqual(2);
    const unchanged = chunks(wires(), laws.capacity);
    expect(resent(unchanged, chunks(wires(), laws.capacity))).toStrictEqual({ chunks: 0, bytes: 0 });
  });
});
