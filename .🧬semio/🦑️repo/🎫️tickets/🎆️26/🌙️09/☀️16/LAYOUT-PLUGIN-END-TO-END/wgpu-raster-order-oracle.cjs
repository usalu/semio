const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { createCanvas, loadImage } = require("@napi-rs/canvas");
const fixture = JSON.parse(readFileSync("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️canvas2d-raster-order/🔣️.json", "utf8"));
(async () => {
  const image = await loadImage(fixture.layers[1].dataUrl);
  const paint = (layers) => {
    const ctx = createCanvas(20, 20).getContext("2d");
    ctx.translate(10, 10);
    for (const layer of layers) {
      if (layer.kind === "image") ctx.drawImage(image, layer.x, layer.y, layer.width, layer.height);
      else {
        ctx.beginPath();
        for (const segment of layer.segments) {
          if (segment.kind === "move") ctx.moveTo(...segment.to);
          else if (segment.kind === "line") ctx.lineTo(...segment.to);
          else if (segment.kind === "close") ctx.closePath();
        }
        ctx.fillStyle = "rgba(" + layer.fill.color.slice(0, 3).map(v => v * 255).join(",") + "," + layer.fill.color[3] + ")";
        ctx.fill();
      }
    }
    return [...ctx.getImageData(5, 10, 1, 1).data, ...ctx.getImageData(15, 10, 1, 1).data];
  };
  assert.deepEqual(fixture.layers.map(layer => layer.id), fixture.expectedOrder);
  const correct = paint(fixture.layers);
  assert.notDeepEqual(correct, paint([fixture.layers[1], fixture.layers[0], fixture.layers[2]]));
  assert.deepEqual(correct, [0, 0, 255, 255, 0, 255, 0, 255]);
  console.log("Independent canvas oracle:", correct);
})().catch(error => { console.error(error); process.exitCode = 1; });
