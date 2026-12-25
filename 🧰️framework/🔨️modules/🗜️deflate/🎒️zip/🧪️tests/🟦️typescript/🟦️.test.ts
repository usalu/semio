/** 🎒️ The browser ZIP writer, read back by fflate. */
import { expect, test } from "bun:test";
import { crc32 as referenceCrc32 } from "node:zlib";
import { unzipSync } from "fflate";
import fixture from "../🧫️fixtures/🔣️.json";
import { crc32, writeZip } from "../../🟦️.ts";

test("an independent reader returns every stored member", () => {
  const entries = fixture.entries.map((entry) => ({ name: entry.name, bytes: new TextEncoder().encode(entry.text) }));
  const read = unzipSync(writeZip(entries));
  expect(Object.keys(read)).toEqual(entries.map((entry) => entry.name));
  for (const entry of entries) {
    expect(Buffer.from(read[entry.name]!)).toEqual(Buffer.from(entry.bytes));
    expect(crc32(entry.bytes)).toBe(referenceCrc32(entry.bytes));
  }
});
