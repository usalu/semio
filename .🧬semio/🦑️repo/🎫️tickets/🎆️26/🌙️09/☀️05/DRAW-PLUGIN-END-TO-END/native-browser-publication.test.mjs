import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "bun:test";
import Ajv from "ajv";

const { browserModulePublicationReportV1 } = await import(process.env.SEMIO_BROWSER_DESCRIBE_TEST_ENTRY);
const fixture = JSON.parse(readFileSync(new URL("./native-browser-publication.json", import.meta.url), "utf8"));

const schema = JSON.parse(readFileSync(process.env.SEMIO_BROWSER_ARTIFACT_TEST_SCHEMA, "utf8"));
const validate = new Ajv().compile(schema);

for (const row of fixture.cases) test(row.name, async () => {
  const events = [];
  const writes = [];
  const run = browserModulePublicationReportV1(async observe => {
    for (const [path, digest] of row.steps) {
      await observe({ path, owner: "browser-module:fixture", files: [{ path: "core.wasm", bytes: 8, sha256: digest.repeat(64) }] });
      events.push(path);
    }
    if (row.failure === "Build failed") throw Error(row.failure);
  }, row.maximum ?? 10_000, async value => {
    assert.equal(events.length, row.steps.length);
    writes.push(value);
  });

  if (row.failure) await assert.rejects(run, { message: row.failure });
  else await run;
  assert.equal(writes.length, Number(row.expected.length > 0));
  const records = writes.flatMap(text => text.trimEnd().split("\n").map(line => {
    const record = JSON.parse(line);
    assert.ok(validate(record), JSON.stringify(validate.errors));
    return record.browserArtifact;
  }));
  assert.deepEqual(records, row.expected.map(([path, digest]) => ({
    version: 1, path, owner: "browser-module:fixture", files: [{ path: "core.wasm", bytes: 8, sha256: digest.repeat(64) }],
  })));
});
