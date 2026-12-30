import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
const base = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🌲️hexagonal-cut-concrete-forest-left";

test("forest catalogue uses the authored mesh and managed birth", () => {
  const legacy = readFileSync(base + "/🖼️assets/🗣️.dsl.semio", "utf8");
  const mesh = JSON.parse(readFileSync(base + "/🖼️assets/🧊️.mesh.json", "utf8"));
  const source = readFileSync(base + "/🦀️.rs", "utf8");
  expect(legacy.includes("mesh-state=")).toBe(false);
  expect([mesh.vertices.length, mesh.faces.length]).toEqual([71, 57]);
  expect(source.includes("concrete_forest_left_owned_document()") && source.includes("ExampleSource::deferred")).toBe(true);
});
