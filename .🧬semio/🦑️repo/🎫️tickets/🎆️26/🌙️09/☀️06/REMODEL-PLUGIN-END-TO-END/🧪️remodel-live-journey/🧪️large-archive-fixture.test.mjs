/** 🧰️ Checks the portable envelope law with a neutral, deterministic byte vector. */
import { sha256 } from "@noble/hashes/sha2.js";
import { expect, test } from "bun:test";
import { stagePortableArchiveBlobV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📦️portable/🌐️browser/🟦️.ts";
import { BYTE_CONTENT_TREE } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/🌳️closure/🧱️bytes/🟦️.ts";
import { makeLargeArchiveBackupV1 } from "./📜️large-archive-fixture.mjs";

test("the portable envelope preserves a known canonical vector", async () => {
  const canonical = Uint8Array.from([0, 1, 2, 255]);
  const blob = await stagePortableArchiveBlobV1(canonical, [], BYTE_CONTENT_TREE, async () => undefined, { signal: AbortSignal.timeout(10000) });
  const bytes = Buffer.from(await blob.arrayBuffer());
  expect(bytes.subarray(0, 8).toString("ascii")).toBe("SEMIOAP1");
  expect(bytes.readBigUInt64BE(8)).toBe(4n);
  expect(bytes.subarray(16)).toEqual(Buffer.from(canonical));
  expect(Buffer.from(sha256(bytes.subarray(16))).toString("hex")).toBe("3d1f57c984978ef98a18378c8166c1cb8ede02c03eeb6aee7e2f121dfeee3e56");
});

test("the large journey refuses a missing preparation receipt", async () => {
  const previous = process.env.SEMIO_REMODEL_LARGE_RECEIPT;
  try { delete process.env.SEMIO_REMODEL_LARGE_RECEIPT; await expect(makeLargeArchiveBackupV1()).rejects.toThrow("completed public preparation report"); }
  finally { if (previous !== undefined) process.env.SEMIO_REMODEL_LARGE_RECEIPT = previous; }
});
