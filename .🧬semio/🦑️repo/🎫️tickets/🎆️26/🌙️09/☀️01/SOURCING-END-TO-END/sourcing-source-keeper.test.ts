import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { keeperJsonV1, keeperCandidateV1 } from "./sourcing-source-keeper-admission.ts";

test("malformed foreign readiness cannot mask the exact live owner", async () => {
  const fixture = JSON.parse(await readFile(join(import.meta.dir, "sourcing-source-keeper-fixture.json"), "utf8"));
  const schema = JSON.parse(await readFile(join(import.meta.dir, "sourcing-source-keeper-fixture.schema.json"), "utf8"));
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const oracle = new Ajv().compile({type:"array", contains:{type:"object", required:["pid", "started"], properties:{pid:{const:fixture.owner.pid}, started:{const:fixture.owner.started}}}});
  expect(oracle(fixture.ancestry[202])).toBe(true);
  expect(oracle(fixture.ancestry[303])).toBe(false);
  const dir = await mkdtemp(join(import.meta.dir, "🗑️generated", "keeper-test-"));
  try {
    const matches = [];
    for (const row of fixture.records) {
      const path = join(dir, row.name); await writeFile(path, row.raw);
      const ready = await keeperJsonV1(path);
      const actual = keeperCandidateV1(ready, fixture.owner.pid, fixture.owner.started, pid => fixture.ancestry[pid] ?? []);
      expect(actual).toBe(row.expected);
      if (actual) matches.push(row.name);
    }
    expect(matches).toEqual(["genuine"]);
  } finally { await rm(dir, {recursive:true, force:true}); }
});
