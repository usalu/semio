import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import sharp from "sharp";

const { rectangles, width, height, grants } = JSON.parse(await readFile(new URL("./png-credit-batch-cases.json", import.meta.url)));
const samples = 4;
const edgeCredits = 4;

function windingAt(edges, px, py) {
  let winding = 0;
  for (const [a, b] of edges) {
    if ((a[1] <= py && b[1] > py) || (a[1] > py && b[1] <= py)) {
      const t = (py - a[1]) / (b[1] - a[1]);
      if (a[0] * (1 - t) + b[0] * t > px) winding += b[1] > a[1] ? 1 : -1;
    }
  }
  return winding;
}

function run(edges, x, y, grant, batch) {
  let row = 0, edge = 0, credit = 0, hits = 0, total = 0;
  let winding = Array(samples).fill(0);
  const trace = [];
  while (row < samples) {
    let visited = 0;
    while (visited < grant && row < samples) {
      const step = Math.min(batch ? edgeCredits - credit : 1, grant - visited);
      visited += step;
      credit += step;
      if (credit < edgeCredits) continue;
      credit = 0;
      if (edge < edges.length) {
        const segment = edges[edge++];
        const py = y + (row + 0.5) / samples;
        for (let sx = 0; sx < samples; sx++) winding[sx] += windingAt([segment], x + (sx + 0.5) / samples, py);
      } else {
        hits += winding.filter(value => value !== 0).length;
        winding = Array(samples).fill(0);
        edge = 0;
        row++;
      }
    }
    total += visited;
    trace.push([visited, row, edge, credit, hits, ...winding]);
  }
  return { hits, total, trace };
}

/** 🖼️ Uses librsvg to rasterize the sample grid with the same half-open edge convention. */
async function raster(rectangle) {
  const [[x0, y0], [x1, y1]] = rectangle;
  const subWidth = width * samples, subHeight = height * samples;
  const edgeBias = 1 / 16;
  const source = `<svg xmlns="http://www.w3.org/2000/svg" width="${subWidth}" height="${subHeight}"><rect shape-rendering="crispEdges" x="${x0 * samples - edgeBias}" y="${y0 * samples - edgeBias}" width="${(x1 - x0) * samples}" height="${(y1 - y0) * samples}"/></svg>`;
  const { data, info } = await sharp(Buffer.from(source)).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(info.channels, 4);
  return (x, y) => {
    let hits = 0;
    for (let sy = 0; sy < samples; sy++) {
      for (let sx = 0; sx < samples; sx++) {
        const alpha = data[((y * samples + sy) * subWidth + x * samples + sx) * info.channels + 3];
        assert.ok(alpha === 0 || alpha === 255, "binary subpixel raster");
        hits += Number(alpha === 255);
      }
    }
    return hits;
  };
}

let count = 0;
for (const rectangle of rectangles) {
  const [[x0, y0], [x1, y1]] = rectangle;
  const points = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
  const edges = points.map((point, index) => [point, points[(index + 1) % points.length]]);
  const coverage = await raster(rectangle);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const expected = coverage(x, y);
      for (const grant of grants) {
        const batched = run(edges, x, y, grant, true);
        assert.deepEqual(batched, run(edges, x, y, grant, false));
        assert.equal(batched.hits, expected, JSON.stringify({ rectangle, x, y }));
        assert.equal(batched.total, 80);
        count++;
      }
    }
  }
}
console.log(count + " full-pixel grant cases match librsvg coverage and single-credit traces");
