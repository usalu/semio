const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { createCanvas } = require("@napi-rs/canvas");
const fixture = JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-original-viewport/🔣️.json", "utf8"));
for (const row of fixture.cases) {
  const { x, y, width, height, rotation = 0, transform } = row.rect;
  if (transform || [x,y,width,height].some(value => value === undefined)) continue;
  const canvas = createCanvas(fixture.viewport.width, fixture.viewport.height), ctx = canvas.getContext("2d");
  const zoom = row.camera.zoom || 1;
  ctx.translate(canvas.width / 2 - row.camera.x * zoom, canvas.height / 2 - row.camera.y * zoom);
  ctx.scale(zoom, zoom);
  ctx.translate(x + width / 2, y + height / 2);
  ctx.rotate(rotation);
  ctx.fillRect(-width / 2, -height / 2, width, height);
  const pixels = ctx.getImageData(0,0,canvas.width,canvas.height).data;
  const painted = pixels.some((value, index) => index % 4 === 3 && value !== 0);
  if (painted) assert.equal(row.wanted, true, row.name + " must not cull a painted pixel");
  if (!row.wanted) assert.equal(painted, false, row.name + " must be outside");
}
console.log("independent canvas viewport oracle passed");
