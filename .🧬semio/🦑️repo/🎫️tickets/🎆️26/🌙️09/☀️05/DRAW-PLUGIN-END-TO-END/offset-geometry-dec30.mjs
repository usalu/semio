import assert from "node:assert/strict";

/** 📏️ Compares independently rasterized exports of one neutral square across an offset workflow. */
export function offsetGeometryV1({original,preview,cancelled,applied,undone},spec) {
  const baseline = original.bounds, tolerance = spec.pixelTolerance;
  assert(baseline.width >= spec.minimumSide && baseline.height >= spec.minimumSide, "source too small for geometry comparison");
  for (const [phase, result] of Object.entries({preview,cancelled,undone})) {
    assert.deepEqual(result.bounds, baseline, `${phase} changed document geometry`);
    assert.equal(result.coloredPixels, original.coloredPixels, `${phase} changed document pixels`);
  }
  const ratio = (spec.sourceSide + 2 * spec.distance) / spec.sourceSide;
  for (const axis of ["width","height"]) assert(Math.abs(applied.bounds[axis] - baseline[axis] * ratio) <= tolerance, `offset ${axis} differs`);
  for (const [start,size] of [["left","width"],["top","height"]]) {
    const center = bounds => bounds[start] + bounds[size] / 2;
    assert(Math.abs(center(applied.bounds) - center(baseline)) <= tolerance, "offset center moved");
  }
  assert(applied.coloredPixels > original.coloredPixels, "offset added no visible area");
  return {ratio, original:baseline, applied:applied.bounds};
}
