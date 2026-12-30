import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
const root = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
test("viewport fixture and Rust handler preserve missing versus explicit camera", () => {
  const fixture = JSON.parse(readFileSync(root + "🧪️tests/🔬️window-ownership/viewport-action.json", "utf8"));
  const validate = new Ajv().compile({ type: "object", required: ["viewport"], properties: { viewport: { type: "object", required: ["x", "y", "zoom"], properties: { x: { type: "number" }, y: { type: "number" }, zoom: { type: "number", exclusiveMinimum: 0 } } } } });
  for (const row of fixture.cases) expect(Boolean(validate(row.args))).toBe(row.allowed);
  const source = readFileSync(root + "🦀️.rs", "utf8");
  const handler = source.slice(source.indexOf('            "nodeGraphViewport" => {'), source.indexOf('            "setAdjacencyKind" =>'));
  expect(handler).toContain('args.get("viewport")');
  expect(handler).toContain('ok_or_else(|| Fault::from("nodeGraphViewport needs its viewport"))');
  expect(handler).toContain('<semio_os_kernel::Viewport2d as semio_framework_value::FromValue>::from_value(value)');
  expect(handler).not.toContain("unwrap_or_default");
  expect(handler.indexOf("ok_or_else")).toBeLessThan(handler.indexOf("from_value"));
  const graph = readFileSync(root + "🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs", "utf8");
  expect(graph).toContain("viewport: cfg.viewport.clone()");
  expect(graph).toContain("fn graph_scene_distinguishes_unset_view_from_saved_origin()");
});
