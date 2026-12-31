import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { test } from "bun:test";
import fixture from "./draw-pages-startup-metrics-dec30.json" with { type: "json" };
import { summarizeStartupResources } from "./draw-pages-startup-metrics-dec30.mjs";

test("startup metrics sum only same-origin resource timing and do not call unknown sizes hits", () => {
  using db = new Database(":memory:");
  db.run("CREATE TABLE timing (origin TEXT, transferred INTEGER, encoded INTEGER, decoded INTEGER)");
  const insert = db.prepare("INSERT INTO timing VALUES (?, ?, ?, ?)");
  for (const row of fixture.rows) insert.run(new URL(row.name).origin, row.transferSize, row.encodedBodySize, row.decodedBodySize);
  const reference = db.query(`SELECT count(*) AS resources,
    sum(transferred) AS transferredBytes, sum(encoded) AS encodedBodyBytes, sum(decoded) AS decodedBodyBytes,
    sum(transferred = 0 AND encoded > 0) AS zeroTransferResources FROM timing WHERE origin = ?`).get(fixture.origin);
  assert.deepEqual(reference, fixture.expected);
  assert.deepEqual(summarizeStartupResources(fixture.rows, fixture.origin), fixture.expected);
});
