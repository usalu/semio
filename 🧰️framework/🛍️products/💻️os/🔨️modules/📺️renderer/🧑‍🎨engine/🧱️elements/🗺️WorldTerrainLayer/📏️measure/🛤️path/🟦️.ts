/** 🛤️ Lengths, heights and the profile along a measured line of several points, and area and volumes when it is closed to an outline. Schema: {@link ../🧬️schema/🔣️.json}. */
import { terrainMeasurement, type TerrainMeasureGrid, type TerrainMeasurePoint, type TerrainProfileSegment } from "../🟦️.ts";
import { terrainRingAreaSquareMetres, terrainRingCrossesItself, terrainSurfaceIntegral } from "../📐️surface/🟦️.ts";

export type TerrainPathLeg = {
  readonly distance: number;
  readonly ground: number;
  readonly straight: number;
  readonly difference: number | null;
};

export type TerrainPathArea = {
  readonly crossing: boolean;
  readonly plan: number;
  readonly surface: number;
  readonly uncovered: number;
  readonly reference: number | null;
  readonly cut: number;
  readonly fill: number;
};

export type TerrainPath = {
  readonly legs: readonly TerrainPathLeg[];
  readonly distance: number;
  readonly ground: number;
  readonly straight: number;
  readonly from: number | null;
  readonly to: number | null;
  readonly difference: number | null;
  readonly slopeDegrees: number | null;
  readonly slopePercent: number | null;
  readonly steepestDegrees: number | null;
  readonly minimum: number | null;
  readonly maximum: number | null;
  readonly ascent: number;
  readonly descent: number;
  readonly uncovered: number;
  readonly profile: readonly TerrainProfileSegment[];
  readonly area: TerrainPathArea | null;
};

const extreme = (values: readonly (number | null)[], pick: (...numbers: number[]) => number): number | null => {
  const numbers = values.filter((value): value is number => value !== null);
  return numbers.length ? pick(...numbers) : null;
};

/** 📐️ Measures the line through `points`; `closed` returns to the first point from three on and measures the enclosed surface against `reference`, the mean height of the outline when `null`. */
export function terrainPath(grid: TerrainMeasureGrid, points: readonly TerrainMeasurePoint[], closed = false, reference: number | null = null): TerrainPath {
  const ringed = closed && points.length > 2;
  const stops = ringed ? [...points, points[0]!] : points;
  const measured = stops.slice(1).map((to, index) => terrainMeasurement(grid, stops[index]!, to));
  const profile: TerrainProfileSegment[] = [];
  let distance = 0;
  const legs = measured.map((leg): TerrainPathLeg => {
    for (const [a, low, b, high] of leg.profile) profile.push([distance + a, low, distance + b, high]);
    distance += leg.distance;
    return {
      distance: leg.distance,
      ground: leg.profile.reduce((sum, [a, low, b, high]) => sum + Math.hypot(b - a, high - low), 0),
      straight: Math.hypot(leg.distance, leg.difference ?? 0),
      difference: leg.difference,
    };
  });
  const total = (value: (leg: TerrainPathLeg) => number) => legs.reduce((sum, leg) => sum + value(leg), 0);
  const from = measured[0]?.from ?? null;
  const to = measured.at(-1)?.to ?? null;
  const difference = from === null || to === null ? null : to - from;
  const slope = difference === null || distance === 0 ? null : difference / distance;
  const covered = profile.reduce((sum, [a, , b]) => sum + b - a, 0);
  const mean = covered > 0 ? profile.reduce((sum, [a, low, b, high]) => sum + (b - a) * (low + high) / 2, 0) / covered : null;
  let area: TerrainPathArea | null = null;
  if (ringed) {
    const crossing = terrainRingCrossesItself(points);
    const datum = reference ?? mean;
    const whole = crossing ? 0 : terrainRingAreaSquareMetres(points);
    const integral = crossing ? null : terrainSurfaceIntegral(grid, points, datum ?? 0);
    const uncovered = integral ? Math.max(whole - integral.plan, 0) : 0;
    area = {
      crossing,
      plan: whole,
      surface: integral?.surface ?? 0,
      uncovered: uncovered > whole * 1e-4 ? uncovered : 0,
      reference: datum,
      cut: datum === null ? 0 : integral?.above.volume ?? 0,
      fill: datum === null ? 0 : integral?.below.volume ?? 0,
    };
  }
  return {
    legs,
    distance,
    ground: total((leg) => leg.ground),
    straight: total((leg) => leg.straight),
    from,
    to,
    difference,
    slopeDegrees: slope === null ? null : Math.atan(slope) * 180 / Math.PI,
    slopePercent: slope === null ? null : slope * 100,
    steepestDegrees: extreme(measured.map((leg) => leg.steepestDegrees), Math.max),
    minimum: extreme(measured.map((leg) => leg.minimum), Math.min),
    maximum: extreme(measured.map((leg) => leg.maximum), Math.max),
    ascent: measured.reduce((sum, leg) => sum + leg.ascent, 0),
    descent: measured.reduce((sum, leg) => sum + leg.descent, 0),
    uncovered: measured.reduce((sum, leg) => sum + leg.uncovered, 0),
    profile,
    area,
  };
}

/** 🔤️ A, B … Z, AA, AB … */
export function terrainPointName(index: number): string {
  return `${index >= 26 ? terrainPointName(Math.floor(index / 26) - 1) : ""}${String.fromCharCode(65 + (index % 26))}`;
}
