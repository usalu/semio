import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import fixture from "./pages-portable-roster-dec28.json" with { type: "json" };
import { readReleaseInventory } from "./stage-pages.mjs";

test("release inventory admits only one exact spelling and kind for each portable path", async () => {
  const parent = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(parent, { recursive: true });
  const dir = await mkdtemp(join(parent, "roster-"));
  const db = new DatabaseSync(":memory:");
  db.exec("CREATE TABLE inventory (key TEXT, spelling TEXT, file INTEGER)");
  const insert = db.prepare("INSERT INTO inventory VALUES (?, ?, ?)");
  const conflict = db.prepare("SELECT COUNT(*) AS count FROM (SELECT key FROM inventory GROUP BY key HAVING COUNT(DISTINCT spelling) > 1 OR SUM(file) > 1 OR (SUM(file) = 1 AND COUNT(*) > 1))");
  try {
    for (const { name, files, refuse } of fixture) {
      db.exec("DELETE FROM inventory");
      for (const file of files) {
        const parts = file.split("/");
        for (let depth = 1; depth <= parts.length; depth++) {
          const spelling = parts.slice(0, depth).join("/");
          insert.run(spelling.normalize("NFC").toLowerCase(), spelling, Number(depth === parts.length));
        }
      }
      assert.equal(conflict.get().count > 0, refuse, name);
      await writeFile(join(dir, ".semio-artifact.json"), JSON.stringify({
        version: 1, owner: "os-dev:sourcing:react", files: ["index.html", "404.html", ".nojekyll", ...files],
      }));
      if (refuse) await assert.rejects(readReleaseInventory(dir), /Duplicate or conflicting release path/u, name);
      else assert.deepEqual((await readReleaseInventory(dir)).rows.slice(3).map(row => row.path), files, name);
    }
  } finally { db.close(); await rm(dir, { recursive: true, force: true }); }
});
