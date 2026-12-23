/** 🎨️ Browser view of the terrain display catalog defined in [`🔣️.json`](./🔣️.json). */
import catalog from "./🔣️.json";

export type TerrainDisplayMode = "elevation" | "slope" | "aspect" | "hillshade";
export type TerrainDisplayLocale = "en" | "de";
export type TerrainColourRamp = {
  readonly id: string;
  readonly label: Readonly<Record<TerrainDisplayLocale, string>>;
  readonly stops: readonly (readonly [number, string])[];
  readonly compass: readonly string[];
  readonly flat: string;
};
export type TerrainRgb = readonly [number, number, number];

export const TERRAIN_SLOPE_MAXIMUM_DEGREES: number = catalog.slopeMaximumDegrees;
export type TerrainSun = { readonly azimuthDegrees: number; readonly altitudeDegrees: number };
export const TERRAIN_SUN: TerrainSun = catalog.sun;

/** ☀️ The sun a scene payload asks for; a missing or out-of-range angle keeps the catalogue one. */
export function terrainSun(azimuthDegrees: unknown, altitudeDegrees: unknown): TerrainSun {
  const angle = (value: unknown, maximum: number, fallback: number): number =>
    typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= maximum ? value : fallback;
  return { azimuthDegrees: angle(azimuthDegrees, 360, TERRAIN_SUN.azimuthDegrees), altitudeDegrees: angle(altitudeDegrees, 90, TERRAIN_SUN.altitudeDegrees) };
}

/** 🌄️ Illumination of one east, north, up unit normal, identical to the native terrain kernel. */
export function terrainHillshade([east, north, up]: readonly [number, number, number], sun: TerrainSun = TERRAIN_SUN): number {
  const azimuth = (sun.azimuthDegrees * Math.PI) / 180;
  const altitude = (sun.altitudeDegrees * Math.PI) / 180;
  const light = east * Math.cos(altitude) * Math.sin(azimuth) + north * Math.cos(altitude) * Math.cos(azimuth) + up * Math.sin(altitude);
  return Math.min(1, Math.max(0, light));
}

export function terrainDisplayMode(value: unknown): TerrainDisplayMode {
  return catalog.modes.find((mode) => mode.id === value)?.id as TerrainDisplayMode | undefined ?? "elevation";
}

export function terrainDisplayModeLabel(mode: TerrainDisplayMode, locale: TerrainDisplayLocale): string {
  return catalog.modes.find((entry) => entry.id === mode)!.label[locale];
}

export function terrainColourRamp(value: unknown): TerrainColourRamp {
  const ramps = catalog.ramps as unknown as readonly TerrainColourRamp[];
  return ramps.find((ramp) => ramp.id === value) ?? ramps[0]!;
}

function channels(hex: string): TerrainRgb {
  return [1, 3, 5].map((start) => Number.parseInt(hex.slice(start, start + 2), 16)) as unknown as TerrainRgb;
}

function mix(from: string, to: string, amount: number): TerrainRgb {
  const end = channels(to);
  return channels(from).map((start, index) => Math.round(start + (end[index]! - start) * amount)) as unknown as TerrainRgb;
}

/** 🖍️ Colour of one ramp coordinate, identical to the native terrain renderer. */
export function terrainColour(mode: TerrainDisplayMode, ramp: TerrainColourRamp, u: number, v: number): TerrainRgb {
  const value = Math.min(1, Math.max(0, v));
  if (mode === "hillshade") {
    const gray = Math.round(value * 255);
    return [gray, gray, gray];
  }
  if (mode === "aspect") {
    const east = 2 * u - 1;
    const north = 2 * v - 1;
    if (Math.hypot(east, north) < catalog.aspectFlatRadius) return channels(ramp.flat);
    const quarter = ((Math.atan2(east, north) + 2 * Math.PI) % (2 * Math.PI)) / (2 * Math.PI) * 4;
    const index = Math.floor(quarter) % 4;
    return mix(ramp.compass[index]!, ramp.compass[(index + 1) % 4]!, quarter - Math.floor(quarter));
  }
  const upper = Math.max(1, ramp.stops.findIndex(([at]) => at >= value));
  const [start, from] = ramp.stops[upper - 1]!;
  const [end, to] = ramp.stops[upper]!;
  return mix(from, to, Math.min(1, Math.max(0, (value - start) / (end - start))));
}

export function terrainRgbCss([red, green, blue]: TerrainRgb): string {
  return `rgb(${red}, ${green}, ${blue})`;
}
