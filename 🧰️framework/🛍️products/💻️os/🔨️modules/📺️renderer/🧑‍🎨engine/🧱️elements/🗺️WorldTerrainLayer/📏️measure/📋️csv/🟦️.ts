/** 📋️ A measurement as comma separated text with decimal points: points with their legs, totals and the profile. */
import { terrainElevationAt, type TerrainMeasureGrid, type TerrainMeasurePoint } from "../🟦️.ts";
import { terrainPointName, type TerrainPath } from "../🛤️path/🟦️.ts";

export type TerrainCsvWords = {
  readonly points: readonly [point: string, latitude: string, longitude: string, elevation: string, ground: string, straight: string];
  readonly totals: readonly [quantity: string, value: string, unit: string];
  readonly profile: readonly [along: string, elevation: string];
  readonly quantity: (key: "distance" | "ground" | "straight" | "ascent" | "descent" | "minimum" | "maximum" | "plan" | "surface" | "reference" | "cut" | "fill") => string;
};

const cell = (value: string | number | null): string => {
  if (value === null) return "";
  if (typeof value === "number") return String(Math.round(value * 1_000) / 1_000);
  return /[",\r\n]/u.test(value) ? `"${value.replaceAll('"', '""')}"` : value;
};

const line = (cells: readonly (string | number | null)[]): string => cells.map(cell).join(",");

export function terrainMeasureCsv(grid: TerrainMeasureGrid, points: readonly TerrainMeasurePoint[], path: TerrainPath, words: TerrainCsvWords): string {
  const rows = points.map(([longitude, latitude], index) => {
    const leg = index === 0 ? undefined : path.legs[index - 1];
    return line([terrainPointName(index), latitude.toFixed(6), longitude.toFixed(6), terrainElevationAt(grid, points[index]!), leg?.ground ?? null, leg?.straight ?? null]);
  });
  const total = (key: Parameters<TerrainCsvWords["quantity"]>[0], value: number | null, unit: "m" | "m²" | "m³") => line([words.quantity(key), value, unit]);
  const area = path.area && !path.area.crossing ? path.area : null;
  const closing = area ? path.legs.at(-1)! : null;
  return [
    line(words.points),
    ...rows,
    ...(closing ? [line([terrainPointName(0), points[0]![1].toFixed(6), points[0]![0].toFixed(6), terrainElevationAt(grid, points[0]!), closing.ground, closing.straight])] : []),
    "",
    line(words.totals),
    total("distance", path.distance, "m"),
    total("ground", path.ground, "m"),
    total("straight", path.straight, "m"),
    total("minimum", path.minimum, "m"),
    total("maximum", path.maximum, "m"),
    total("ascent", path.ascent, "m"),
    total("descent", path.descent, "m"),
    ...(area ? [total("plan", area.plan, "m²"), total("surface", area.surface, "m²"), total("reference", area.reference, "m"), total("cut", area.cut, "m³"), total("fill", area.fill, "m³")] : []),
    "",
    line(words.profile),
    ...path.profile.flatMap(([a, low, b, high], index) => [...(index && Math.abs(path.profile[index - 1]![2] - a) < 1e-6 ? [] : [line([a, low])]), line([b, high])]),
    "",
  ].join("\r\n");
}
