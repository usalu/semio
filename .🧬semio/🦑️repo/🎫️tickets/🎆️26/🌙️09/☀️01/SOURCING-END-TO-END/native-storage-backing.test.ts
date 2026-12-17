import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { nativeStorageBackendForOpenV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import cases from "./native-storage-backing-vectors.json" with { type: "json" };

test("existing finite backings use the declared host backend and reject conflicts", () => {
  using db = new Database(":memory:");
  const oracle = db.query<{ backend: string | null }, [number, number, string, string | null]>(`select case when ?1 and ?2 then null when ?2 and (?3 <> 'darwin' or ?4 = 'directory-partition') then null when ?2 then 'mounted-image' else 'directory-partition' end as backend`);
  for (const row of cases) {
    const directory = mkdtempSync(join(import.meta.dir, "🗑️generated/storage-dispatch-"));
    try {
      if (row.fixedDir) writeFileSync(join(directory, "fixed.dir"), "");
      if (row.fixedDmg) writeFileSync(join(directory, "fixed.dmg"), "");
      expect(oracle.get(Number(row.fixedDir), Number(row.fixedDmg), row.platform, row.explicit)?.backend).toBe(row.expected);
      const select = () => nativeStorageBackendForOpenV1(directory, { platform: row.platform, ...(row.explicit === null ? {} : { backend: row.explicit }) }).id;
      if (row.expected === null) expect(select).toThrow();
      else expect(select()).toBe(row.expected);
    } finally { rmSync(directory, { recursive: true, force: true }); }
  }
});
