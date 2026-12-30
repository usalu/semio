import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import sharp from "sharp";
import { placementRaster } from "./pages-placement.mjs";

async function raster(x, y, color) {
  const width = 16, height = 16;
  const pixels = Buffer.alloc(width * height * 4);
  for (let row = y; row < y + 5; row += 1) {
    for (let column = x; column < x + 5; column += 1) pixels.set(color, (row * width + column) * 4);
  }
  return placementRaster(await sharp(pixels, { raw: { width, height, channels: 4 } }).png().toBuffer());
}

test("the placement monitor measures the fixture silhouette independently of canvas background", async () => {
  const [origin, moved, neutral] = await Promise.all([
    raster(1, 2, [200, 30, 180, 255]),
    raster(5, 6, [200, 30, 180, 255]),
    raster(1, 2, [200, 190, 160, 255]),
  ]);
  assert.equal(origin.count, 25);
  assert.equal(moved.count, 25);
  assert.notEqual(origin.digest, moved.digest);
  assert.equal(neutral.count, 0);
});

test("the placement journey uses the active Details representation rows", () => {
  const product = new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/", import.meta.url);
  const source = file => readFileSync(new URL(file, product), "utf8");
  const app = source("✏️editor/🧩️sourcing-app/🦀️.rs");
  const fields = source("✏️editor/🎭️modes/✏️edit/🪟️windows/🔎️details/🎛️fields/🦀️.rs");
  const labels = source("✏️editor/🗣️terminology/🦀️.rs");
  const journey = readFileSync(new URL("./pages-placement.mjs", import.meta.url), "utf8");
  assert.match(app, /details::BODY_KEY => render_details\(/u);
  assert.match(app, /details_fields::render\(row,/u);
  assert.match(fields, /format!\("\{action_name\} · \{name\}"\)/u);
  assert.match(fields, /ui::button\(ui_label\(&activate_label\)\?\)\.disabled\(active\)/u);
  assert.match(fields, /nodes\.extend\(placement_controls::render\(kind, locale\)\?\)/u);
  for (const key of ["active_representation", "show_representation", "representation_section"]) {
    const translations = labels.match(new RegExp(key + ': native_en "([^"]+)", native_de "([^"]+)"', "u"));
    assert.ok(translations, key);
    assert.ok(journey.includes(JSON.stringify(translations[1])), translations[1]);
    assert.ok(journey.includes(JSON.stringify(translations[2])), translations[2]);
  }
});
