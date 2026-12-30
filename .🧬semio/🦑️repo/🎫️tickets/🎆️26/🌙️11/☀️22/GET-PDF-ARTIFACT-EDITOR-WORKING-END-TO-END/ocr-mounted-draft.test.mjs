import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
import { test } from "node:test";
import { draft } from "./ocr-mounted-draft.mjs";
const fixture = JSON.parse(await readFile(new URL("./ocr-mounted-draft-cases.json", import.meta.url)));
const schema = JSON.parse(await readFile(new URL("./ocr-mounted-draft.schema.json", import.meta.url)));
const Ajv = createRequire(import.meta.url)("ajv");
const validate = new Ajv({ allErrors: true }).compile(schema);
test("neutral fixture validates with AJV", () => assert.ok(validate(fixture), JSON.stringify(validate.errors)));
const cases = fixture.cases;
for (const row of cases) test(row.name, () => {
  const job = draft(row.request);
  for (const event of row.events) {
    if (event.kind === "raster") assert.ok(job.step(event.grant) <= event.grant);
    if (event.kind === "cancel") job.cancel();
    if (event.kind === "recognized") job.recognized(event);
    if (event.kind === "apply") job.apply(event.revision);
  }
  assert.deepEqual(job.view(), row.expect);
});
test("explicit recognition language and valid work required", () => { for (const change of [{ language: "" }, { language: "fr" }, { work: 0 }]) assert.throws(() => draft({ id: "a", revision: "r1", language: "en", ui: "en", work: 1, ...change })); });
