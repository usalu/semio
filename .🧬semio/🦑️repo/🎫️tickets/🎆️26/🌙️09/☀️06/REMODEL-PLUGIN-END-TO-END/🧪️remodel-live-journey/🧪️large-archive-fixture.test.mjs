/** 🧰️ Checks the portable test backup preserves the exact captured document. */
import { sha256 } from "@noble/hashes/sha2.js";
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { makeLargeArchiveBackupV1 } from "./📜️large-archive-fixture.mjs";
import fixture from "./🧫️large-archive.json" with { type: "json" };

test("the portable backup contains the entire independently fingerprinted capture", async () => {
  const { buffer } = await makeLargeArchiveBackupV1();
  expect(buffer.subarray(0, 8).toString("utf8")).toBe("SEMIOAP1");
  expect(buffer.readBigUInt64BE(8)).toBe(BigInt(fixture.bytes));
  expect(buffer.length).toBe(fixture.bytes + 16);
  expect(Buffer.from(sha256(buffer.subarray(16))).toString("hex")).toBe(fixture.sha256);
  const historical = await readFile(join(import.meta.dir, "..", "🗑️generated", fixture.path));
  expect(historical.equals(buffer.subarray(16))).toBe(true);
});
