/** 🧪️ Checks generated backup receipt custody against independent SHA-256. */
import { test, expect } from "bun:test";
import { sha256 } from "@noble/hashes/sha2.js";
import { mkdtemp, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { makeLargeArchiveBackupV1 } from "./📜️large-archive-fixture.mjs";

const digest = value => Buffer.from(sha256(value)).toString("hex");
test("the generated portable backup must match both its receipt and canonical extent", async () => {
  const folder = await mkdtemp(join(import.meta.dir, "..", "🗑️generated", "large-test-"));
  const previous = process.env.SEMIO_REMODEL_LARGE_RECEIPT;
  try {
    const bytes = Buffer.alloc(16 + 8388609, 7);
    bytes.write("SEMIOAP1");
    bytes.writeBigUInt64BE(8388609n, 8);
    const proof = { sha256: digest(bytes), canonicalSha256: digest(bytes.subarray(16)), canonicalBytes: 8388609,
      portableBytes: bytes.length, before: { photos: 36, results: ["250000 vertices, 498002 triangles"] } };
    const receipt = join(folder, "report.json");
    await writeFile(join(folder, "large-composite.semio-archive"), bytes);
    await writeFile(receipt, JSON.stringify({ steps: [{ id: "shell-large-archive-prepare", status: "passed", details: proof }] }));
    process.env.SEMIO_REMODEL_LARGE_RECEIPT = receipt;
    const actual = await makeLargeArchiveBackupV1();
    expect(actual.buffer.equals(bytes)).toBe(true);
    expect(actual.receipt.sha256).toBe(proof.canonicalSha256);
    bytes[16] ^= 1;
    await writeFile(join(folder, "large-composite.semio-archive"), bytes);
    await expect(makeLargeArchiveBackupV1()).rejects.toThrow("differs from its preparation receipt");
    proof.canonicalBytes = 8388608;
    await writeFile(receipt, JSON.stringify({ steps: [{ id: "shell-large-archive-prepare", status: "passed", details: proof }] }));
    await expect(makeLargeArchiveBackupV1()).rejects.toThrow("no valid preparation receipt");
  } finally {
    if (previous === undefined) delete process.env.SEMIO_REMODEL_LARGE_RECEIPT;
    else process.env.SEMIO_REMODEL_LARGE_RECEIPT = previous;
    await rm(folder, { recursive: true, force: true });
  }
});
