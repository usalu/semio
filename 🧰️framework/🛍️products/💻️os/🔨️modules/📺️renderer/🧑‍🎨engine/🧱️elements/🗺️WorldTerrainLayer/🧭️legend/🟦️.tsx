/** 🧭️ The DOM legend of the terrain colouring: every swatch carries its value in words and numbers. Mount it outside the 3D canvas, beside the layer's host. */
import { SharedBorderRow } from "@semio-tech/ui-react";
import { useMemo, useState, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import {
  TERRAIN_SLOPE_MAXIMUM_DEGREES,
  terrainColour,
  terrainColourRamp,
  terrainDisplayMode,
  terrainDisplayModeLabel,
  terrainRgbCss,
  terrainSun,
  type TerrainSun,
  type TerrainDisplayLocale,
  type TerrainDisplayMode,
} from "../../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🎨️display/🟦️.ts";

const TEXTS = {
  en: {
    legend: "Terrain legend",
    lowest: "lowest point",
    highest: "highest point",
    slopes: ["flat", "gentle", "moderate", "steep", "very steep", "vertical"],
    directions: ["faces north", "faces east", "faces south", "faces west"],
    level: "flat, no direction",
    shades: ["in shadow", "half lit", "fully lit"],
    sun: (azimuth: string, altitude: string) => `Sun azimuth ${azimuth}°, sun altitude ${altitude}°`,
  },
  de: {
    legend: "Geländelegende",
    lowest: "tiefster Punkt",
    highest: "höchster Punkt",
    slopes: ["eben", "sanft", "mäßig", "steil", "sehr steil", "senkrecht"],
    directions: ["nach Norden geneigt", "nach Osten geneigt", "nach Süden geneigt", "nach Westen geneigt"],
    level: "eben, ohne Richtung",
    shades: ["im Schatten", "halb beleuchtet", "voll beleuchtet"],
    sun: (azimuth: string, altitude: string) => `Sonnenazimut ${azimuth}°, Sonnenhöhe ${altitude}°`,
  },
} as const;

export type TerrainLegendEntry = { readonly colour: string; readonly text: string };
export type TerrainLegendModel = { readonly title: string; readonly note?: string; readonly entries: readonly TerrainLegendEntry[] };

function languages(locale: string): readonly TerrainDisplayLocale[] {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  return primary === "en" || primary === "de" ? [primary] : ["en", "de"];
}

function legendIn(mode: TerrainDisplayMode, rampId: string, range: readonly [number, number] | undefined, sun: TerrainSun, language: TerrainDisplayLocale): TerrainLegendModel {
  const texts = TEXTS[language];
  const ramp = terrainColourRamp(rampId);
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: 1 });
  const entry = (u: number, v: number, text: string): TerrainLegendEntry => ({ colour: terrainRgbCss(terrainColour(mode, ramp, u, v)), text });
  const title = `${terrainDisplayModeLabel(mode, language)}${mode === "hillshade" ? "" : ` · ${ramp.label[language]}`}`;
  if (mode === "slope") {
    return { title, entries: [0, 15, 30, 45, 60, 90].map((degrees, index) => entry(0.5, degrees / TERRAIN_SLOPE_MAXIMUM_DEGREES, `${number.format(degrees)}° ${texts.slopes[index]}`)) };
  }
  if (mode === "aspect") {
    const compass = [[0.5, 1], [1, 0.5], [0.5, 0], [0, 0.5]] as const;
    return { title, entries: [...compass.map(([u, v], index) => entry(u, v, `${number.format(index * 90)}° ${texts.directions[index]}`)), entry(0.5, 0.5, texts.level)] };
  }
  if (mode === "hillshade") {
    return { title, note: texts.sun(number.format(sun.azimuthDegrees), number.format(sun.altitudeDegrees)), entries: [0, 0.5, 1].map((shade, index) => entry(0.5, shade, `${number.format(shade * 100)} % ${texts.shades[index]}`)) };
  }
  if (!range) return { title, entries: [] };
  const [low, high] = range;
  const steps = high > low ? [0, 0.25, 0.5, 0.75, 1] : [0];
  return { title, entries: steps.map((step) => entry(0.5, step, `${number.format(low + (high - low) * step)} m${step === 0 ? ` ${texts.lowest}` : step === 1 ? ` ${texts.highest}` : ""}`)) };
}

/** 🗣️ The legend of a scene payload in `locale`; an unknown locale reads every language, since none is the default. */
export function terrainLegend(terrainJson: string | undefined, locale: string): TerrainLegendModel | null {
  if (!terrainJson) return null;
  let scene: { readonly displayMode?: unknown; readonly colorRamp?: unknown; readonly elevationRange?: unknown; readonly sunAzimuthDegrees?: unknown; readonly sunAltitudeDegrees?: unknown };
  try {
    scene = JSON.parse(terrainJson);
  } catch {
    return null;
  }
  const range = Array.isArray(scene.elevationRange) && scene.elevationRange.length === 2 && scene.elevationRange.every(Number.isFinite) ? (scene.elevationRange as unknown as readonly [number, number]) : undefined;
  const mode = terrainDisplayMode(scene.displayMode);
  const models = languages(locale).map((language) => legendIn(mode, String(scene.colorRamp), range, terrainSun(scene.sunAzimuthDegrees, scene.sunAltitudeDegrees), language));
  const joined = (values: readonly (string | undefined)[]): string => values.join(" / ");
  return {
    title: joined(models.map((model) => model.title)),
    note: models[0]!.note && joined(models.map((model) => model.note)),
    entries: models[0]!.entries.map(({ colour }, index) => ({ colour, text: joined(models.map((model) => model.entries[index]!.text)) })),
  };
}

export function WorldTerrainLegend({ terrainJson, locale, children }: { readonly terrainJson: string | undefined; readonly locale: string; readonly children?: ReactNode }) {
  const legend = useMemo(() => terrainLegend(terrainJson, locale), [terrainJson, locale]);
  const [open] = useState(() => typeof window === "undefined" || (window.innerWidth >= 640 && window.innerHeight >= 600));
  const entries = legend?.entries.length ? legend.entries : null;
  if (!entries && !children) return null;
  const name = languages(locale).map((language) => TEXTS[language].legend).join(" / ");
  return (
    <figure data-shared-border-cell="" data-slot="terrain-legend" aria-label={name} className="pointer-events-auto m-0 w-full min-w-0 shrink-0 text-xs">
      <details open={open}>
        <summary className="min-h-6 cursor-pointer px-single py-1 font-medium pointer-coarse:min-h-11 pointer-coarse:py-3">{entries ? legend!.title : name}</summary>
        {entries ? <SharedBorderRow as="ul" orientation="vertical" edges={["top"]} className="m-0 list-none p-0">
          {[...entries].reverse().map((entry) => (
            <li key={entry.text} data-shared-border-cell="" className="flex min-w-0 items-stretch">
              <span aria-hidden="true" className="w-5 shrink-0" style={{ backgroundColor: entry.colour }} />
              <span className="min-w-0 px-single py-1">{entry.text}</span>
            </li>
          ))}
        </SharedBorderRow> : null}
        {entries && legend!.note ? <p className="m-0 px-single py-1">{legend!.note}</p> : null}
        {children}
      </details>
    </figure>
  );
}
