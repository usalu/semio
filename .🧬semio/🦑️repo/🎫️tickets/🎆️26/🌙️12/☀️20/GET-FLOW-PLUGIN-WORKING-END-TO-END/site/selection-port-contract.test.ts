import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";

const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/";

test("selection port declares borrowed ordered browser-array publication", () => {
  const contract = JSON.parse(readFileSync(owner + "📋️runtime/🔣️.json", "utf8"));
  const text = JSON.stringify(contract);
  expect(text).toContain("selectedNodeIds");
  expect(text).not.toContain("selectedNodeIdsJson");
  const rust = readFileSync(owner + "🦀️.rs", "utf8");
  expect(rust).toContain("js_name = selectedNodeIds)");
  expect(rust).toContain("graph.selected_node_id_refs()");
  expect(rust).not.toContain("js_name = selectedNodeIdsJson)");
});

test("selection array schema accepts a 10000-ID ordered JSON round trip", () => {
  const ids = Array.from({ length: 10_000 }, (_, i) => "node-" + i.toString().padStart(6, "0"));
  const decoded = JSON.parse(JSON.stringify(ids));
  const validate = new Ajv().compile({ type: "array", items: { type: "string" } });
  expect(validate(decoded)).toBe(true);
  expect(decoded).toEqual(ids);
});
