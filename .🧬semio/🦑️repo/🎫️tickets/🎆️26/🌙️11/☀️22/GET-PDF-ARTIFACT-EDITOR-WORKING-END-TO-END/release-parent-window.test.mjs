import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { DatabaseSync } from "node:sqlite";
import { fileURLToPath } from "node:url";
import { test } from "node:test";

const { choices, selection } = JSON.parse(readFileSync(new URL("./release-parent-window.cases.json", import.meta.url)));
const supervisor = fileURLToPath(new URL("./wait-release-memory.cjs", import.meta.url));
test("lean parent window refuses known undersized grants and invalid bounds", () => {
  const oracle = new DatabaseSync(":memory:");
  oracle.exec("CREATE TABLE grants (amount INTEGER PRIMARY KEY)");
  for (const grant of choices) oracle.prepare("INSERT INTO grants VALUES (?)").run(grant);
  const maximum = oracle.prepare("SELECT max(amount) AS grant FROM grants WHERE amount>=? AND amount<=? AND amount<=?");
  for (const row of selection) {
    const env = { ...process.env, PDF_RELEASE_PARENT_MIN: String(row.minimum), PDF_RELEASE_PARENT_CAP: String(row.maximum) };
    const result = spawnSync(process.execPath, [supervisor,"probe-release","probe-site","--plan-poc-lean",String(row.reachable)], { encoding: "utf8", env });
    if (row.error) assert.notEqual(result.status, 0, JSON.stringify(row));
    else {
      assert.equal(result.status, 0, result.stderr);
      assert.equal(JSON.parse(result.stdout).carriedMiB, row.selected, JSON.stringify(row));
      assert.equal(maximum.get(row.minimum, row.maximum, row.reachable).grant, row.selected);
    }
  }
  oracle.close();
});
