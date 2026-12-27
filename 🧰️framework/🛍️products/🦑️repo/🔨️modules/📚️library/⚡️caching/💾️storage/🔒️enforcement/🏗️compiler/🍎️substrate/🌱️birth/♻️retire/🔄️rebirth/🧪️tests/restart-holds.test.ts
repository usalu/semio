import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import fixture from "./restart-holds.json" with { type: "json" };
import schema from "./restart-holds.schema.json" with { type: "json" };
import { heldCompilerRestartLanesV1, requireNoCompilerRestartHoldsV1 } from "../restart-holds.ts";

test("funded child retirement respects every unexpired restart promise", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  for (const row of fixture.cases) {
    const actual = heldCompilerRestartLanesV1("/fixture", fixture.now, { ids: () => row.lanes.map(lane => lane.id), held: (_root, id, now) => row.lanes.some(lane => lane.id === id && lane.until > now) });
    const oracle = db.query("select json_extract(value,'$.id') id from json_each(?) where json_extract(value,'$.until') > ? order by key").all(JSON.stringify(row.lanes), fixture.now) as { id: string }[];
    expect(actual, row.name).toEqual(row.blocked);
    expect(actual, row.name).toEqual(oracle.map(lane => lane.id));
  }
});

test("the actual lane metadata denies retirement while held", () => {
  const base = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!base) throw Error("Ticket scratch directory required");
  const root = mkdtempSync(join(base, "hold-"));
  try {
    const lane = join(root, "u", "l", "p123");
    mkdirSync(lane, { recursive: true });
    writeFileSync(join(lane, "lane.json"), JSON.stringify({ version: 1, id: "p123", createdMs: 1, holdUntilMs: Date.now() + 60_000 }));
    expect(() => requireNoCompilerRestartHoldsV1(root)).toThrow("p123");
    writeFileSync(join(lane, "lane.json"), JSON.stringify({ version: 1, id: "p123", createdMs: 1, holdUntilMs: 1 }));
    expect(() => requireNoCompilerRestartHoldsV1(root)).not.toThrow();
    writeFileSync(join(lane, "lane.json"), "not json");
    expect(() => requireNoCompilerRestartHoldsV1(root)).toThrow("Readable compiler lane restart promise required");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
