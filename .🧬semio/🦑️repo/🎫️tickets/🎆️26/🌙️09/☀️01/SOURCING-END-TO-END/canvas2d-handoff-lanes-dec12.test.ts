import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("verified Canvas2d handoff covers exactly the neutral scene lanes", () => {
  const ui = "🧰️framework/🔨️modules/🖱️ui";
  const fixture = JSON.parse(readFileSync(`${ui}/🎬️scene/🧪️tests/🧫️fixtures/🚚️canvas2d-scene-lanes/🔣️.json`, "utf8"));
  const schema = { type: "object", required: ["lanes"], properties: { lanes: { type: "array", minItems: 1, items: { type: "object", required: ["lane", "field", "bodyKey", "optional"], properties: { lane: { type: "string" }, field: { type: "string" }, bodyKey: { type: "string" }, optional: { type: "boolean" } } } } } };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const expected = db.query("SELECT upper(substr(value->>'lane',1,1)) || substr(value->>'lane',2) AS name FROM json_each(?1,'$.lanes') ORDER BY name").all(JSON.stringify(fixture)).map((row: any) => row.name);
    const source = readFileSync(`${ui}/🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs`, "utf8");
    const handoff = source.split("pub fn handoff_verified_canvas2d_lane_digest")[1]?.split("pub fn handoff_verified_world3d_lane_digest")[0];
    expect(handoff).toBeDefined();
    const actual = [...handoff!.matchAll(/Canvas2dSceneLane::([A-Za-z0-9_]+)\s*=>/gu)].map(match => match[1]).sort();
    expect(actual).toEqual(expected);
  } finally { db.close(); }
});
