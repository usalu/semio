type Point = { x: number; y: number };

/** 📏️ Recover gumball world size from the renderer's projected 0.85-unit X handle. */
export function calibrateGumball(project: (distance: number) => Point, centre: Point, tip: Point, estimate: number): number {
  const measured = Math.hypot(tip.x - centre.x, tip.y - centre.y);
  let low = 0, high = estimate * 2;
  for (let step = 0; step < 20; step++) {
    const middle = (low + high) / 2;
    const point = project(middle * 0.85);
    if (Math.hypot(point.x - centre.x, point.y - centre.y) < measured) low = middle; else high = middle;
  }
  return (low + high) / 2;
}
