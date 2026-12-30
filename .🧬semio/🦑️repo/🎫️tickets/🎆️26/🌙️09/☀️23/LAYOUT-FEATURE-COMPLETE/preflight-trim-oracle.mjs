import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {DOMMatrix, DOMPoint} from "@napi-rs/canvas";

const fixture = JSON.parse(await readFile(process.argv[2], "utf8"));
const [pageWidth, pageHeight] = fixture.page;
for (const {id, bounds: [x, y, width, height], rotation, outside} of fixture.frames) {
  const cx = x + width / 2;
  const cy = y + height / 2;
  const matrix = new DOMMatrix().translate(cx, cy).rotate(rotation * 180 / Math.PI).translate(-cx, -cy);
  const corners = [[x, y], [x + width, y], [x + width, y + height], [x, y + height]];
  const didCross = corners.some(([x0, y0]) => {
    const point = matrix.transformPoint(new DOMPoint(x0, y0));
    const tolerance = 1e-10;
    return point.x < -tolerance || point.y < -tolerance || point.x > pageWidth + tolerance || point.y > pageHeight + tolerance;
  });
  assert.equal(didCross, outside, id);
}
