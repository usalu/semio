import assert from "node:assert/strict";
import { test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { noticeLine, readNotices, withNotices, type Notice } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };

test("notice outputs keep the schema and read the same as SQLite json_tree", () => {
  const validate = new Ajv({ strict: false }).addSchema(schema).getSchema(`${schema.$id}#/$defs/Output`);
  assert(validate);
  const db = new Database(":memory:");
  const query = db.query("SELECT b.fullkey AS path, n.value AS notice FROM json_tree(?) b JOIN json_each(b.value) n WHERE b.type = 'object' AND json_extract(b.value, '$.\"$schema\"') = 'notices' AND n.key <> '$schema'");
  try {
    for (const row of fixture.cases) {
      assert(validate(row.output), row.id);
      const found = readNotices(row.output);
      assert.deepEqual(found, row.expected, row.id);
      const reference = (query.all(JSON.stringify(row.output)) as { path: string; notice: string }[]).map((entry) => ({ item: [...entry.path.matchAll(/\."?(\d+)"?/g)].map((match) => Number(match[1])), notice: JSON.parse(entry.notice) as Notice }));
      reference.sort((left, right) => left.item.join("/").localeCompare(right.item.join("/"), undefined, { numeric: true }));
      assert.deepEqual(found, reference, row.id);
      for (const locale of ["en", "de"] as const) assert.equal(noticeLine(found, locale) ?? null, row.line[locale], row.id);
    }
  } finally { db.close(); }
});

test("added notices follow the ones an output already has", () => {
  for (const row of fixture.appends) {
    const before = withNotices({}, row.before as unknown as Notice[]);
    const after = withNotices(before, row.add as unknown as Notice[]);
    assert.deepEqual(after["$notices"] ?? null, row.after, row.id);
    if (!row.add.length) assert.equal(after, before, row.id);
  }
});
