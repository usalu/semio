import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join, resolve } from "node:path";
import cases from "./sealed-reader-custody-cases-dec13.json" with { type: "json" };

const base = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed");
const { sealedPolicyV1, sealedEntryOfV1 } = await import(join(base, "🟦️.ts"));
const { leaseStagedSealedV1, liveStageLeasesV1 } = await import(join(base, "📤️promotion/🟦️.ts"));
const { readPartitionPinV1, withPartitionRootsV1, withPartitionStoreV1 } = await import(join(base, "🔀️partition/📌️retention/🟦️.ts"));
const publishedAt = Date.now(), reader = 2147483647;
const pointer = (entry: string, digest: string) => ({
  version: 1, entry, digest, loader: "a".repeat(64), bytes: 1, files: 1, promotedAtMs: publishedAt, previous: [],
});
const group = { version: 1, door: pointer("door.ts", "b".repeat(64)), kernels: [pointer("kernel.ts", "c".repeat(64))] };

for (const row of cases) {
  test(row.name, () => {
    const temp = mkdtempSync(join(import.meta.dir, "🗑️generated", "sealed-custody-"));
    const kill = process.kill;
    try {
      const entry = sealedEntryOfV1(temp, group.door.entry);
      mkdirSync(entry.directory, { recursive: true });
      leaseStagedSealedV1(entry, group.door.digest, group.door.loader, null, publishedAt, reader);
      withPartitionStoreV1(temp, sealedPolicyV1, (db: { run(sql: string, ...args: unknown[]): unknown }) => {
        for (const token of ["single-reader", "collection-reader"])
          db.run("INSERT INTO pins(token,pid,value) VALUES(?,?,?)", token, reader, JSON.stringify(group));
      });
      process.kill = (pid, signal) => {
        if (pid !== reader || signal !== 0) return kill(pid, signal);
        if (row.code) throw Object.assign(Error(row.code), { code: row.code });
        return true;
      };
      expect(Boolean(readPartitionPinV1(temp, "single-reader"))).toBe(row.hold);
      expect(withPartitionRootsV1(temp, sealedPolicyV1, (roots: { digest: string }[]) => roots.some(root => root.digest === group.door.digest))).toBe(row.hold);
      expect(liveStageLeasesV1(entry.directory, publishedAt).digests.has(group.door.digest)).toBe(row.hold);
    } finally {
      process.kill = kill;
      rmSync(temp, { recursive: true, force: true });
    }
  });
}

test("SQLite independently applies the explicit absence rule", () => {
  using db = new Database(":memory:");
  const hold = db.query<{ hold: number }, [string | null]>("SELECT CASE WHEN ?1 = 'ESRCH' THEN 0 ELSE 1 END AS hold");
  for (const row of cases) expect(hold.get(row.code)?.hold).toBe(Number(row.hold));
});
