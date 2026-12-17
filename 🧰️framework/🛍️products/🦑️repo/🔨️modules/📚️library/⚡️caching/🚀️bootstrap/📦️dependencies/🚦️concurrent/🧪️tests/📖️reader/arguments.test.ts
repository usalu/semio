import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import cases from "./arguments.json" with { type: "json" };

test("the concurrent reader writes only an explicitly owned readiness marker", () => {
  using db = new Database(":memory:");
  const oracle = db.query("select case when json_array_length(?1)=5 and json_extract(?1,'$[3]')='stop' and cast(json_extract(?1,'$[4]') as integer)>0 then 'ready' else null end marker");
  for (const row of cases) {
    const directory = mkdtempSync(join(tmpdir(), "concurrent-reader-"));
    try {
      const stop = join(directory, "stop");
      writeFileSync(stop, "stop");
      const args = row.arguments.map(value => value === "lease" ? directory : value === "stop" ? stop : value);
      const child = spawnSync(process.execPath, [fileURLToPath(new URL("./🟦️.ts", import.meta.url)), ...args], { cwd: directory, timeout: 5000, encoding: "utf8" });
      expect(child.error, row.id).toBeUndefined();
      expect(child.status, row.id).toBe(row.status);
      const files = readdirSync(directory).sort();
      const marker = files.includes("stop.ready") ? readFileSync(stop + ".ready", "utf8") : null;
      expect(marker, row.id).toBe(row.marker);
      expect(marker, row.id).toBe((oracle.get(JSON.stringify(row.arguments)) as { marker: string | null }).marker);
      expect(files, row.id).toEqual(row.marker ? ["stop", "stop.ready"] : ["stop"]);
    } finally {
      rmSync(directory, { recursive: true, force: true });
    }
  }
});
