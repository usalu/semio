import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, rmSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "./timing-metadata.schema.json";
import fixture from "./timing-metadata.fixture.json";
import {newTimingMetadata, type TimingMetadataInput} from "./timing-metadata.ts";
import {report} from "./lib.ts";

test("fresh report metadata follows the independent schema", () => {
  const validate = new Ajv({strictNumbers: true}).compile(schema);
  const ids = new Set<string>();
  for (const row of fixture.cases) {
    const input = {...fixture.base, ...row.changes} as TimingMetadataInput;
    let result: ReturnType<typeof newTimingMetadata> | undefined;
    try { result = newTimingMetadata(input); } catch {}
    expect(result !== undefined).toBe(row.valid);
    if (result) {
      expect(validate(result)).toBe(true);
      expect(ids.has(result.runId)).toBe(false);
      ids.add(result.runId);
      expect(Number.isFinite(Date.parse(result.startedAt))).toBe(true);
    }
  }
  expect(validate({...newTimingMetadata(fixture.base as TimingMetadataInput), hostName: "private"})).toBe(false);
  expect(() => newTimingMetadata({...fixture.base as TimingMetadataInput, deviceMemoryGiB: Infinity})).toThrow();
});

test("the incremental report preserves the same execution context", async () => {
  const generated = join(import.meta.dirname, "..", "🗑️generated");
  mkdirSync(generated, {recursive: true});
  const out = mkdtempSync(join(generated, "timing-"));
  const metadata = newTimingMetadata(fixture.base as TimingMetadataInput);
  const measurements = [{name: "cold boot", value: 100, unit: "ms"}];
  try {
    report(out, "http://localhost/", [], measurements, [], metadata);
    const first = await Bun.file(join(out, "report.json")).json();
    expect(new Ajv().validate(schema, first.execution)).toBe(true);
    expect(first.measures).toEqual(measurements);
    report(out, "http://localhost/", [], measurements, [], metadata);
    const later = await Bun.file(join(out, "report.json")).json();
    expect(later.execution).toEqual(first.execution);
  } finally { rmSync(out, {recursive: true, force: true}); }
});
