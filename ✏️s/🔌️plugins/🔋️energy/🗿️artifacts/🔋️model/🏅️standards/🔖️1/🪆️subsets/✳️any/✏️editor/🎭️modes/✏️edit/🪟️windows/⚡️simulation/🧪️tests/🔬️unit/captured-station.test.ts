import { test, expect } from "bun:test";
import Ajv from "ajv";
import schema from "./captured-station.schema.json";
import station from "./captured-station.json";

test("the neutral captured station has fixed revision and monthly extents", () => {
  const validate = new Ajv().compile(schema);
  expect(validate(station)).toBe(true);
  expect(validate({ ...station, revision: station.revision.slice(1) })).toBe(false);
  expect(validate({ ...station, summary: { ...station.summary, monthly_mean_dry_bulb_c: [] } })).toBe(false);
});
