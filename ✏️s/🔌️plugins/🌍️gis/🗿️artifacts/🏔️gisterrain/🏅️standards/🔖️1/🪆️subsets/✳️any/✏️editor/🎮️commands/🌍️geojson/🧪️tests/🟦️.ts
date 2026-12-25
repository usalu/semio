import { expect, test } from "bun:test";
import Ajv from "ajv";
import limits from "./🧫️fixtures/📏️limits.json";

const validate = new Ajv().compile({
  type: "object", required: ["type", "features"],
  properties: {
    type: { const: "FeatureCollection" },
    features: { type: "array", items: { type: "object", required: ["type", "geometry", "properties"], properties: {
      type: { const: "Feature" },
      properties: { type: "object" },
      geometry: { type: "object", required: ["type", "coordinates"], properties: { type: { const: "Point" }, coordinates: { type: "array", minItems: 2, maxItems: 3, items: { type: "number" } } } },
    } } },
  },
});

test("an independent validator and UTF-8 encoder place every file case on its side of the shared limits", () => {
  for (const { name, features, noteWidth, accepted } of limits.files) {
    const collection = { type: "FeatureCollection", features: Array.from({ length: features }, (_, index) => ({ type: "Feature", id: `point-${index}`, properties: { note: "s".repeat(noteWidth) }, geometry: { type: "Point", coordinates: [5.57, 50.62] } })) };
    expect(validate(collection), name).toBe(true);
    const size = (value: unknown) => new TextEncoder().encode(JSON.stringify(value)).length;
    expect(size(collection) <= limits.maximumBytes && collection.features.every((feature) => size(feature.properties) <= limits.recordBytes), name).toBe(accepted);
  }
});
