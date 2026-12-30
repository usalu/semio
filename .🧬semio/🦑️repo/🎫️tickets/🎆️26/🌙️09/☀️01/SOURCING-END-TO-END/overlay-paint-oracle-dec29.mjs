import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";

const { cases } = JSON.parse(readFileSync(process.argv[2], "utf8"));
const db = new DatabaseSync(":memory:");
const stale = db.prepare("SELECT (?1 IS NOT NULL AND ?1 IS NOT ?2) OR (?3 IS NOT NULL AND ?3 IS NOT ?4) AS stale");
for (const { name, before, after, stale: expected } of cases) {
  test(name, () => assert.equal(Boolean(stale.get(before.document, after.document, before.config, after.config).stale), expected));
}
