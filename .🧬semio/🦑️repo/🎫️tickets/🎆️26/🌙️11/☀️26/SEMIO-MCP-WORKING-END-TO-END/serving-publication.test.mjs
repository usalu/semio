import assert from "node:assert/strict";
import { test } from "node:test";
import { Database } from "bun:sqlite";
import { readServingPublication } from "./serving-publication.mjs";

test("SDK observation admits only a closed serving publication receipt", () => {
  const digest = "f".repeat(64);
  const valid = { version: 1, digest, bytes: 42 };
  const vectors = [valid, { ...valid, bytes: 0 }, { ...valid, digest: "F".repeat(64) },
    { ...valid, bytes: 2 ** 53 }, { ...valid, extra: true }, { ...valid, version: 2 }];
  const sql = new Database(":memory:");
  try {
    const accept = sql.query(`
      SELECT json_extract(?1,'$.version')=1 AND json_type(?1,'$.version')='integer'
        AND json_type(?1,'$.bytes')='integer' AND json_extract(?1,'$.bytes') BETWEEN 1 AND 9007199254740991
        AND json_type(?1,'$.digest')='text' AND length(json_extract(?1,'$.digest'))=64
        AND json_extract(?1,'$.digest') NOT GLOB '*[^0-9a-f]*'
        AND (SELECT COUNT(*) FROM json_each(?1))=3 AS accepted
    `);
    for (const receipt of vectors) {
      const body = JSON.stringify(receipt);
      const line = `[semio-os-mcp] serving-publication ${body}`;
      assert.deepEqual(readServingPublication(line), accept.get(body).accepted ? receipt : undefined);
    }
    assert.equal(readServingPublication('nested [semio-os-mcp] serving-publication ' + JSON.stringify(valid)), undefined);
    assert.equal(readServingPublication(`[semio-os-mcp] serving-publication {"version":1,"digest":"${digest}","bytes":42,"bytes":42}`), undefined);
    assert.equal(readServingPublication("[semio-os-mcp] serving-publication " + " ".repeat(512)), undefined);
  } finally {
    sql.close();
  }
});
