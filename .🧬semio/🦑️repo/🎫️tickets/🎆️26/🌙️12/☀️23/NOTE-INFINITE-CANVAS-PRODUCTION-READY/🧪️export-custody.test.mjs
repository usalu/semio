import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";
import Ajv from "ajv";
const read = name => JSON.parse(readFileSync(new URL(name, import.meta.url), "utf8"));
const fixture = read("./🔣️export-custody.json");
test("export custody traces satisfy the shared schema and settlement rules", () => {
  const validate = new Ajv().compile(read("./🧬️export-custody.schema.json"));
  assert.ok(validate(fixture), JSON.stringify(validate.errors));
  for (const row of fixture.cases) {
    const has = event => row.events.includes(event);
    const before = (a, b) => row.events.indexOf(a) >= 0 && row.events.indexOf(a) < row.events.indexOf(b);
    assert.equal(row.events[0], "admit");
    assert.equal(row.events.at(-1), "task-retired");
    assert.ok(before(has("teardown") ? "instance-close-paid" : "source-close-paid", "task-retired"));
    assert.equal(has("sink-close"), row.download);
    assert.equal(has("notice"), row.notice);
    if (row.notice) assert.ok(before("sink-close", "notice"));
    if (has("cancel") || has("teardown")) { assert.ok(has("sink-abort")); assert.equal(row.download, false); assert.equal(row.notice, false); }
    if (has("source-close-refused")) assert.ok(before("source-close-refused", "source-close-paid"));
  }
});
