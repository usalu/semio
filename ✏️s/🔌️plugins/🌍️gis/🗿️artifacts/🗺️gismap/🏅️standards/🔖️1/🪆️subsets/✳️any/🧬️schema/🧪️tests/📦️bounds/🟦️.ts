/** 📦️ The TypeScript bounds inference answers the neutral fixture like the Rust one; d3-geo confirms the point-set cases and Ajv the range rules. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import Ajv from "ajv";
import { geoBounds } from "d3-geo";
import { binary64 } from "@semio-tech/framework/value/ieee754";
import { gisMapBounds } from "../../💡️inferences/📦bounds/🟦️.ts";
import { parseGisMapBounds } from "../../💡️inferences/🟦️.ts";
import inferenceSchema from "../../💡️inferences/🔣️.json" with { type: "json" };
import type { GisMapFeature, GisMapValue } from "../../📍️feature/🟦️.ts";
import fixture from "../../../🧪️tests/🧫️fixtures/📦️bounds/🔣️.json" with { type: "json" };

function intrinsic(value: unknown): GisMapValue {
  if (typeof value === "number") return { kind: "float", value: binary64(value) };
  if (Array.isArray(value)) return { kind: "array", items: value.map(intrinsic) };
  return { kind: "object", members: Object.entries(value as Record<string, unknown>).map(([name, entry]) => ({ name, value: intrinsic(entry) })) };
}

const features = (rows: readonly { id: string; data: unknown }[] | undefined): GisMapFeature[] => (rows ?? []).map(({ id, data }) => ({ id, data: intrinsic(data) }));
const validate = new Ajv({ strict: false }).compile({ $ref: "#/$defs/GisMapBounds", $defs: inferenceSchema.$defs });

test("bounds inference matches the neutral fixture", () => {
  for (const { name, snapshot, expected, oracle } of fixture.cases) {
    const rows = snapshot as Partial<Record<"positions" | "routes" | "regions", { id: string; data: unknown }[]>>;
    const actual = gisMapBounds({ positions: features(rows.positions), routes: features(rows.routes), regions: features(rows.regions) });
    assert.deepEqual(actual, expected, name);
    if (actual) {
      assert.equal(validate(actual), true, name);
      assert.deepEqual(parseGisMapBounds(actual), actual, name);
    }
    if (actual && oracle) {
      const [[west, south], [east, north]] = geoBounds({ type: "MultiPoint", coordinates: oracle as [number, number][] });
      for (const [mine, theirs] of [[actual.lonMin, west], [actual.lonMax, east], [actual.latMin, south], [actual.latMax, north]]) assert.ok(Math.abs(mine! - theirs!) < 1e-9, `${name}: ${mine} != ${theirs}`);
    }
  }
});

test("bounds outside the world are refused by schema and parser", () => {
  for (const key of ["lonMin", "lonMax", "latMin", "latMax"] as const)
    for (const value of [key.startsWith("lon") ? 180.5 : 90.5, key.startsWith("lon") ? -180.5 : -90.5]) {
      const bounds = { lonMin: 0, lonMax: 0, latMin: 0, latMax: 0, [key]: value };
      assert.equal(validate(bounds), false);
      assert.throws(() => parseGisMapBounds(bounds));
    }
});
