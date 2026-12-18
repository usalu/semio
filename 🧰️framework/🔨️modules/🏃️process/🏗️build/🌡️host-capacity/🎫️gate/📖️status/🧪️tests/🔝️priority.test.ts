import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readHostTopMarksV1, writeHostTopMarkV1 } from "../🟦️.ts";
import vectors from "./🔝️priority.json" with { type: "json" };

test("native priority updates follow the exclusive top-mark ledger", async () => {
  const root = await mkdtemp(join(tmpdir(), "repo-priority-"));
  const oracle = new Database(":memory:");
  try {
    oracle.exec("CREATE TABLE marks(target TEXT PRIMARY KEY, at INTEGER)");
    for (const row of vectors) {
      await writeHostTopMarkV1(root, row.target, row.marked, row.at);
      if (row.marked) oracle.run("INSERT OR REPLACE INTO marks VALUES (?, ?)", [row.target, row.at]);
      else oracle.run("DELETE FROM marks WHERE target = ?", [row.target]);
      const observed = readHostTopMarksV1(root, row.at).map(mark => mark.target);
      expect(observed).toEqual(oracle.query<{ target: string }, []>("SELECT target FROM marks ORDER BY at").all().map(mark => mark.target));
      expect(observed).toEqual(row.expected);
    }
  } finally {
    oracle.close();
    await rm(root, { force: true, recursive: true });
  }
});
