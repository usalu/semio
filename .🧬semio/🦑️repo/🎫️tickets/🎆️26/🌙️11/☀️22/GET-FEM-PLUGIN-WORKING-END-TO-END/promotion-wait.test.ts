import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { leaseGroupPointerV1, liveStageLeasesV1, rebuildSealedReceiptV1, resolveSealedImplementationV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
import { readSealedReceiptV1, sealedEntryOfV1, sealedHashV1, sealedPolicyV1, writeSealedFileV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";

test("a follower reports the promotion wait bound in both languages", async () => {
  const root = join(import.meta.dir, "🗑️generated", "promotion-wait");
  const entry = sealedEntryOfV1(root, "tool.ts");
  mkdirSync(entry.directory, { recursive: true });
  const holder = new Database(entry.lock);
  holder.exec("BEGIN EXCLUSIVE");
  const lines: string[] = [];
  let time = 0;
  try {
    await expect(resolveSealedImplementationV1(root, entry, {
      capture: async () => { throw Error("the follower must wait for the lock"); },
      environment: {},
      policy: { ...sealedPolicyV1, lock: { ...sealedPolicyV1.lock, followerMaximumMilliseconds: 2000, busyTimeoutMilliseconds: 0 } },
      now: () => time,
      sleep: async () => { time += 3000; },
      write: line => lines.push(line),
    })).rejects.toMatchObject({ code: "SEMIO_IMPLEMENTATION_NONE" });
    expect(lines.join("\n")).toContain("of at most 2 s");
    expect(lines.join("\n")).toContain("von höchstens 2 s");
  } finally {
    holder.close();
  }
});

test("verified promotion retains its input group and reconstructs its receipt with stale stamps", () => {
  const root = join(import.meta.dir, "🗑️generated", "promotion-group");
  const path = "tool.ts";
  const entry = sealedEntryOfV1(root, path);
  const sha256 = sealedHashV1("export {};");
  const snapshot = JSON.stringify({ files: [{ path, sha256 }] });
  const loader = "test loader";
  const now = Date.now();
  const pointer = { version: 1 as const, entry: path, digest: sealedHashV1(snapshot), loader: sealedHashV1(loader), bytes: Buffer.byteLength(snapshot), files: 1, promotedAtMs: now, previous: [] };
  const snapshotPath = entry.snapshot(pointer.digest);
  const receiptPath = entry.receipt(pointer.digest);
  rmSync(snapshotPath, { force: true });
  rmSync(receiptPath, { force: true });
  expect(rebuildSealedReceiptV1(entry, pointer, now)).toBe(false);
  writeSealedFileV1(snapshotPath, snapshot);
  writeSealedFileV1(entry.loader(pointer.loader), loader);
  const release = leaseGroupPointerV1(entry, pointer, now);
  try {
    expect(liveStageLeasesV1(entry.directory, now).digests.has(pointer.digest)).toBe(true);
    expect(rebuildSealedReceiptV1(entry, pointer, now)).toBe(true);
    expect(readSealedReceiptV1(entry, pointer.digest)?.tree?.files).toEqual([[path, sha256, "stale"]]);
    expect(rebuildSealedReceiptV1(entry, pointer, now)).toBe(false);
  } finally {
    release();
  }
  expect(liveStageLeasesV1(entry.directory, now).digests.has(pointer.digest)).toBe(false);
});
