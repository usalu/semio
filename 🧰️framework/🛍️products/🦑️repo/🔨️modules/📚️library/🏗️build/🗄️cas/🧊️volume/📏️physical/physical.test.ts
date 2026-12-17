import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./physical.json" with { type: "json" };
import schema from "./physical.schema.json" with { type: "json" };
import { casVolumePhysicalBytesV1 } from "./🟦️.ts";

test("physical image bytes preserve the retained stat-block estimate", () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  const query = db.query("SELECT ? * 512 AS bytes");
  for (const row of fixture.cases) {
    expect((query.get(row.blocks) as { bytes: number }).bytes).toBe(row.bytes);
    expect(casVolumePhysicalBytesV1("image", () => row.blocks)).toBe(row.bytes);
  }
  expect(casVolumePhysicalBytesV1("image", () => { throw new Error("unavailable"); })).toBe(0);
  db.close();
});
