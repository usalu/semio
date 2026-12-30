/** 🧮️ Compares an authored polygon with its expected translated copy. */
export type Point3 = [number, number, number];

/** 📍️ Translates one finite point by the authored command offset. */
export function translated(point: Point3, offset: readonly number[]): Point3 {
  return [point[0] + offset[0]!, point[1] + offset[1]!, point[2] + offset[2]!];
}

/** 🧭️ Tests every ordered vertex, including length and finite coordinate checks. */
export function translatedPolygon(before: Point3[], after: Point3[], offset: readonly number[], tolerance: number): boolean {
  return before.length >= 3 && before.length === after.length && Number.isFinite(tolerance) && tolerance >= 0 && offset.length === 3 && offset.every(Number.isFinite) && before.every((point, index) => {
    const actual = after[index];
    return point.length === 3 && point.every(Number.isFinite) && actual?.length === 3 && actual.every(Number.isFinite) && Math.hypot(...translated(point, offset).map((value, axis) => value - actual[axis]!)) <= tolerance;
  });
}
