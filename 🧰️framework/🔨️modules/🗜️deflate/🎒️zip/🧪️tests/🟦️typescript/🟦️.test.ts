/** 🎒️ The browser ZIP writer, read back by fflate. */
import { expect, test } from "bun:test";
import { crc32 as referenceCrc32 } from "node:zlib";
import { unzipSync } from "fflate";
import fixture from "../🧫️fixtures/🔣️.json";
import { crc32, writeZip, writeZipCooperatively } from "../../🟦️.ts";

test("an independent reader returns every stored member", () => {
  const entries = fixture.entries.map((entry) => ({ name: entry.name, bytes: new TextEncoder().encode(entry.text) }));
  const read = unzipSync(writeZip(entries));
  expect(Object.keys(read)).toEqual(entries.map((entry) => entry.name));
  for (const entry of entries) {
    expect(Buffer.from(read[entry.name]!)).toEqual(Buffer.from(entry.bytes));
    expect(crc32(entry.bytes)).toBe(referenceCrc32(entry.bytes));
  }
});

function largeEntries() {
  const { bytes, pattern } = fixture.cooperative;
  const member = Uint8Array.from({ length: bytes }, (_, i) => pattern[i % pattern.length]!);
  return [{ name: "section.png", bytes: member }, { name: "empty.svg", bytes: new Uint8Array() }];
}

test("bounded ZIP packaging is binary-identical and readable by an independent decoder", async () => {
  const entries = largeEntries(), signal = new AbortController().signal;
  const archive = await writeZipCooperatively(entries, { signal, yieldToHost: async () => {} }, "Drawing");
  expect(Buffer.from(archive).equals(writeZip(entries, "Drawing"))).toBe(true);
  const read = unzipSync(archive);
  for (const entry of entries) expect(Buffer.from(read[entry.name]!).equals(entry.bytes)).toBe(true);
});

test("cancellation while writing a large ZIP prevents a completed archive", async () => {
  const controller = new AbortController();
  let yields = 0;
  const archive = writeZipCooperatively(largeEntries(), { signal: controller.signal, yieldToHost: async () => {
    if (++yields === fixture.cooperative.cancelAtYield) controller.abort();
  } });
  await expect(archive).rejects.toThrow();
  expect(yields).toBe(fixture.cooperative.cancelAtYield);
});
