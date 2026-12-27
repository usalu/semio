const tolerance = 1e-6;
const point = value => Array.isArray(value) && value.length === 3 && value.every(Number.isFinite);

/** 📐️ Reads the unique ground-plane Box footprint from the viewport preview lane. */
export function boxFootprint(items) {
  const boxes = items.filter(item => item.kind === "box-preview" && item.role === "preview");
  if (boxes.length !== 1) return null;
  const { cornerA: origin, cornerB: corner } = boxes[0];
  if (!point(origin) || !point(corner)) return null;
  const extent = [Math.abs(corner[0] - origin[0]), Math.abs(corner[1] - origin[1])];
  if (extent.some(distance => !Number.isFinite(distance) || distance <= tolerance)) return null;
  return { origin, corner, extent };
}

/** 📏️ Reads the finite nonzero height of the one volumetric Box preview. */
export function boxHeight(items) {
  const footprint = boxFootprint(items);
  if (!footprint) return null;
  const { height } = items.find(item => item.kind === "box-preview" && item.role === "preview");
  return Number.isFinite(height) && height > tolerance ? height : null;
}

/** 📍️ Checks that the free corner moved in XY while the picked origin stayed fixed. */
export function boxFootprintMoved(before, after) {
  return before !== null && after !== null
    && before.origin.every((coordinate, axis) => Math.abs(after.origin[axis] - coordinate) <= tolerance)
    && Math.hypot(after.corner[0] - before.corner[0], after.corner[1] - before.corner[1]) > tolerance;
}
