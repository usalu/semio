/** 📐️ The geometry JSON Schema and the Rust mutation check accept the same payloads: this side validates the shared fixture with Ajv. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import Ajv from "ajv";
import featureSchema from "../../📍️feature/🔣️.json" with { type: "json" };
import fixture from "../../../🧪️tests/🧫️fixtures/📐️geometry-validation/🔣️.json" with { type: "json" };

const DEFINITIONS: Record<string, string> = { positions: "GisMapPositionGeometry", routes: "GisMapRouteGeometry", regions: "GisMapRegionGeometry" };

test("geometry schema agrees with the neutral fixture", () => {
  const ajv = new Ajv({ strict: false });
  for (const { name, collection, data, valid } of fixture.cases) {
    const validate = ajv.compile({ $ref: `#/$defs/${DEFINITIONS[collection]}`, $defs: featureSchema.$defs });
    assert.equal(validate(data), valid, name);
  }
});
