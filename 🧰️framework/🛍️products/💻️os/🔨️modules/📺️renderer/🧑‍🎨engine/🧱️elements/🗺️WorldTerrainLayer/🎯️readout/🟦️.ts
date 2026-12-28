/** 🎯️ Latitude, longitude, height and slope of the terrain under the cursor or the last tap, at most one pick per frame. */
import { terrainElevationAt, terrainSlopeAt, type TerrainMeasureGrid, type TerrainMeasurePoint } from "../📏️measure/🟦️.ts";

export type TerrainReadout = { readonly point: TerrainMeasurePoint; readonly elevation: number; readonly slope: number };

export function terrainReadoutAt(grid: TerrainMeasureGrid, point: TerrainMeasurePoint): TerrainReadout | null {
  const elevation = terrainElevationAt(grid, point);
  const slope = terrainSlopeAt(grid, point);
  return elevation === null || slope === null ? null : { point, elevation, slope };
}

export type TerrainReadoutStore = ReturnType<typeof createTerrainReadoutStore>;

export function createTerrainReadoutStore() {
  let readout: TerrainReadout | null = null;
  const listeners = new Set<() => void>();
  return {
    get: (): TerrainReadout | null => readout,
    subscribe: (listener: () => void): (() => void) => {
      listeners.add(listener);
      return () => void listeners.delete(listener);
    },
    publish: (next: TerrainReadout | null): void => {
      if (JSON.stringify(readout) === JSON.stringify(next)) return;
      readout = next;
      for (const listener of listeners) listener();
    },
  };
}

/** ⏲️ Runs the newest job once in the next frame, however many arrive before it. */
export function createTerrainFrameLatch(request: (callback: () => void) => number = (callback) => requestAnimationFrame(callback), cancel: (frame: number) => void = (frame) => cancelAnimationFrame(frame)) {
  let pending: (() => void) | null = null;
  let frame: number | null = null;
  return {
    run(job: () => void): void {
      pending = job;
      frame ??= request(() => {
        frame = null;
        const next = pending;
        pending = null;
        next?.();
      });
    },
    drop(): void {
      if (frame !== null) cancel(frame);
      frame = null;
      pending = null;
    },
  };
}

const TEXTS = {
  en: { latitude: "Latitude", longitude: "Longitude", height: "Height", slope: "Slope", label: "Terrain under the cursor" },
  de: { latitude: "Breitengrad", longitude: "Längengrad", height: "Höhe", slope: "Neigung", label: "Gelände unter dem Zeiger" },
} as const;

type Language = keyof typeof TEXTS;

/** 🗣️ The four values in words; an unknown locale reads every language, since none is the default. */
export function terrainReadoutText({ point: [longitude, latitude], elevation, slope }: TerrainReadout, locale: string): { readonly label: string; readonly values: readonly (readonly [string, string])[] } {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  const spoken: readonly Language[] = primary === "en" || primary === "de" ? [primary] : ["en", "de"];
  const each = (text: (language: Language) => string): string => [...new Set(spoken.map(text))].join(" / ");
  const number = (value: number, digits: number) => each((language) => new Intl.NumberFormat(language, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value));
  return {
    label: each((language) => TEXTS[language].label),
    values: [
      [each((language) => TEXTS[language].latitude), `${number(latitude, 5)}°`],
      [each((language) => TEXTS[language].longitude), `${number(longitude, 5)}°`],
      [each((language) => TEXTS[language].height), `${number(elevation, 1)} m`],
      [each((language) => TEXTS[language].slope), `${number(slope, 1)}°`],
    ],
  };
}
