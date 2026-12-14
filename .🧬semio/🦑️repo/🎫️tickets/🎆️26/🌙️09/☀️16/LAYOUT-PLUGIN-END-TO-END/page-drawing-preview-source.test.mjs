import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const Ajv = createRequire(import.meta.url)("ajv");
const base = "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const rows = JSON.parse(readFileSync(base + "🕹️layout-play-app/page-drawing-preview.json", "utf8"));
for (const row of rows) {
  const invalid = row.canvas.some(value => value <= 0) || row.page.some(value => value <= 0);
  const x = value => value * row.page[0] / row.canvas[0];
  const y = value => value * row.page[1] / row.canvas[1];
  const first = invalid ? null : row.utility === "shapeLine" ? [x(row.start[0]), y(row.start[1])] : row.utility === "shapeRect" ? [x(Math.min(row.start[0], row.end[0])), y(Math.min(row.start[1], row.end[1]))] : [x((row.start[0] + row.end[0]) / 2), y(Math.min(row.start[1], row.end[1]))];
  const validate = new Ajv({ strict: false }).compile({ properties: { first: { const: first } } });
  assert.ok(validate(row), "independent preview geometry fixture");
}
for (const [file, terms] of [
  ["🕹️layout-play-app/🦀️.rs", ["page_drawing_preview::preview_requested", "child_shape_preview", "admit_page_drawing_preview"]],
  ["⚙️engine/🖼️render-work/🦀️.rs", ["needs_page_drawing_preview", "page_drawing_preview_source", "gesture_overlay"]],
  ["⚙️engine/🎬️scene/🧵️drawing/📖️source/🦀️.rs", ["preview_render_read", "borrow_ready_operation"]],
]) {
  const source = readFileSync(base + file, "utf8");
  for (const term of terms) assert.ok(source.includes(term), file + " missing " + term);
}
console.log("preview source edges present and Ajv geometry fixture accepted");
