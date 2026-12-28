/** 🌊️ The window's water level: the chosen height, what it floods, and its English and German words. */
import { terrainGridRange, terrainSurfaceIntegral } from "../📏️measure/📐️surface/🟦️.ts";
import type { TerrainMeasureGrid } from "../📏️measure/🟦️.ts";

export type TerrainWater = { readonly level: number | null };

export const TERRAIN_NO_WATER: TerrainWater = { level: null };

export function isTerrainWater(view: unknown): view is TerrainWater {
  const level = (view as Partial<TerrainWater> | null)?.level;
  return typeof view === "object" && view !== null && (level === null || (typeof level === "number" && Number.isFinite(level)));
}

export type TerrainFlood = { readonly area: number; readonly volume: number };

/** 💧️ Plan area below the level and the volume of water over it, wherever it lies: connectivity to an edge is not asked. */
export function terrainFlood(grid: TerrainMeasureGrid, level: number): TerrainFlood {
  return terrainSurfaceIntegral(grid, null, level).below;
}

/** 🎚️ The levels a slider offers: from the lowest sample to the highest, and the quarter way up as the first. */
export function terrainWaterRange(grid: TerrainMeasureGrid): { readonly minimum: number; readonly maximum: number; readonly initial: number } | null {
  const range = terrainGridRange(grid);
  if (!range) return null;
  const [minimum, maximum] = [Math.floor(range[0]), Math.ceil(range[1])];
  return { minimum, maximum: Math.max(maximum, minimum + 1), initial: Math.round(range[0] + (range[1] - range[0]) / 4) };
}

const TEXTS = {
  en: { water: "Water level", level: "Height of the water level in metres", area: "Flooded area", volume: "Water volume" },
  de: { water: "Wasserstand", level: "Höhe des Wasserstands in Metern", area: "Überflutete Fläche", volume: "Wasservolumen" },
} as const;

type Language = keyof typeof TEXTS;

export function terrainWaterWords(locale: string) {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  const spoken: readonly Language[] = primary === "en" || primary === "de" ? [primary] : ["en", "de"];
  const each = (text: (language: Language) => string): string => [...new Set(spoken.map(text))].join(" / ");
  const amount = (value: number, unit: string) => `${each((language) => new Intl.NumberFormat(language, { maximumFractionDigits: 0 }).format(Math.round(value) + 0))} ${unit}`;
  return {
    text: (key: keyof typeof TEXTS.en) => each((language) => TEXTS[language][key]),
    area: (value: number) => amount(value, "m²"),
    volume: (value: number) => amount(value, "m³"),
  };
}
