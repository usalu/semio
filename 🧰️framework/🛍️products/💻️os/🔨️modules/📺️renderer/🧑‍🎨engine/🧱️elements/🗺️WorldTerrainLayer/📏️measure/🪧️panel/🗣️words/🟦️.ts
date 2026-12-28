/** 🗣️ English and German words and numbers of the measure panel; an unknown locale reads both, since none is the default. */
import type { TerrainMeasurePoint } from "../../🟦️.ts";
import type { TerrainCsvWords } from "../../📋️csv/🟦️.ts";
import { terrainPointName, type TerrainPath } from "../../🛤️path/🟦️.ts";

export type TerrainLanguage = "en" | "de";

const TEXTS = {
  en: {
    panel: "Terrain measurement",
    first: "Click the terrain to set point A, or enter coordinates.",
    second: "Click to set point B.",
    more: "Click to add a point. Enter or a double click finishes.",
    done: "Click to start a new measurement. Escape clears.",
    streamed: "Measuring needs a terrain with an elevation grid. Create or import a grid.",
    pointer: "Pointer",
    point: (name: string, latitude: string, longitude: string, elevation: string) => `Point ${name}: latitude ${latitude}, longitude ${longitude}, elevation ${elevation}`,
    unknown: "unknown",
    distance: "Distance",
    ground: "Length along the ground",
    straight: "Straight length",
    difference: "Height difference",
    slope: "Mean slope",
    steepest: "Steepest section",
    minimum: "Lowest point",
    maximum: "Highest point",
    ascent: "Total ascent",
    descent: "Total descent",
    uncovered: "Without elevation data",
    plan: "Area in plan",
    surface: "Surface area",
    reference: "Reference height",
    cut: "Cut volume (above)",
    fill: "Fill volume (below)",
    areaUncovered: "Area without elevation data",
    profile: "Elevation profile",
    summary: (distance: string, from: string, to: string, last: string, minimum: string, maximum: string) => `Over ${distance}, from ${from} at A to ${to} at ${last}, lowest point ${minimum}, highest point ${maximum}.`,
    table: "Profile as a table",
    along: "Distance from A",
    elevation: "Elevation",
    latitude: "Latitude",
    longitude: "Longitude",
    add: "Add point",
    invalid: "Enter latitude and longitude in degrees.",
    clear: "Clear",
    undo: "Undo last point",
    finish: "Finish",
    closed: "Closed outline (area and volume)",
    mean: "Empty: mean height of the outline",
    referenceInput: "Reference height in metres",
    invalidReference: "Enter a height in metres.",
    crossing: "The outline crosses itself, so it has no area. Undo or clear points.",
    full: "No more points can be added.",
    segments: "Segments",
    segment: "Segment",
    points: "All points",
    coordinates: "Enter coordinates",
    copy: "Copy as CSV",
    copied: "Values copied.",
    copyFailed: "The values could not be copied. Allow clipboard access and try again.",
    point_: "Point",
    quantity: "Quantity",
    value: "Value",
    unit: "Unit",
  },
  de: {
    panel: "Geländemessung",
    first: "Auf das Gelände klicken, um Punkt A zu setzen, oder Koordinaten eingeben.",
    second: "Klicken, um Punkt B zu setzen.",
    more: "Klicken fügt einen Punkt hinzu. Eingabetaste oder Doppelklick schließt ab.",
    done: "Klicken beginnt eine neue Messung. Esc löscht.",
    streamed: "Zum Messen wird ein Gelände mit Höhenraster benötigt. Ein Raster erstellen oder importieren.",
    pointer: "Zeiger",
    point: (name: string, latitude: string, longitude: string, elevation: string) => `Punkt ${name}: Breitengrad ${latitude}, Längengrad ${longitude}, Höhe ${elevation}`,
    unknown: "unbekannt",
    distance: "Entfernung",
    ground: "Länge über Grund",
    straight: "Geradlinige Länge",
    difference: "Höhenunterschied",
    slope: "Mittlere Neigung",
    steepest: "Steilster Abschnitt",
    minimum: "Tiefster Punkt",
    maximum: "Höchster Punkt",
    ascent: "Gesamtanstieg",
    descent: "Gesamtabstieg",
    uncovered: "Ohne Höhendaten",
    plan: "Grundfläche",
    surface: "Oberfläche",
    reference: "Bezugshöhe",
    cut: "Abtrag (darüber)",
    fill: "Auftrag (darunter)",
    areaUncovered: "Fläche ohne Höhendaten",
    profile: "Höhenprofil",
    summary: (distance: string, from: string, to: string, last: string, minimum: string, maximum: string) => `Auf ${distance} von ${from} bei A nach ${to} bei ${last}, tiefster Punkt ${minimum}, höchster Punkt ${maximum}.`,
    table: "Profil als Tabelle",
    along: "Entfernung ab A",
    elevation: "Höhe",
    latitude: "Breitengrad",
    longitude: "Längengrad",
    add: "Punkt hinzufügen",
    invalid: "Breitengrad und Längengrad in Grad eingeben.",
    clear: "Löschen",
    undo: "Letzten Punkt entfernen",
    finish: "Abschließen",
    closed: "Geschlossener Umriss (Fläche und Volumen)",
    mean: "Leer: mittlere Höhe des Umrisses",
    referenceInput: "Bezugshöhe in Metern",
    invalidReference: "Eine Höhe in Metern eingeben.",
    crossing: "Der Umriss kreuzt sich selbst und hat daher keine Fläche. Punkte entfernen oder löschen.",
    full: "Es können keine weiteren Punkte hinzugefügt werden.",
    segments: "Abschnitte",
    segment: "Abschnitt",
    points: "Alle Punkte",
    coordinates: "Koordinaten eingeben",
    copy: "Als CSV kopieren",
    copied: "Werte kopiert.",
    copyFailed: "Die Werte konnten nicht kopiert werden. Zugriff auf die Zwischenablage erlauben und erneut versuchen.",
    point_: "Punkt",
    quantity: "Größe",
    value: "Wert",
    unit: "Einheit",
  },
} as const;

export type TerrainMeasureText = { [K in keyof typeof TEXTS.en]: (typeof TEXTS.en)[K] extends string ? K : never }[keyof typeof TEXTS.en];

export function terrainLanguages(locale: string): readonly TerrainLanguage[] {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  return primary === "en" || primary === "de" ? [primary] : ["en", "de"];
}

export function terrainMeasureWords(locale: string) {
  const spoken = terrainLanguages(locale);
  const each = (text: (language: TerrainLanguage) => string): string => [...new Set(spoken.map(text))].join(" / ");
  const number = (value: number, digits: number) => each((language) => new Intl.NumberFormat(language, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value));
  const text = (key: TerrainMeasureText) => each((language) => TEXTS[language][key]);
  const unit = (value: number | null, symbol: string) => value === null ? text("unknown") : `${number(value, 1)} ${symbol}`;
  const metres = (value: number | null) => unit(value, "m");
  const csv: TerrainCsvWords = {
    points: [text("point_"), text("latitude"), text("longitude"), `${text("elevation")} (m)`, `${text("ground")} (m)`, `${text("straight")} (m)`],
    totals: [text("quantity"), text("value"), text("unit")],
    profile: [`${text("along")} (m)`, `${text("elevation")} (m)`],
    quantity: text,
  };
  return {
    each,
    text,
    number,
    metres,
    csv,
    point: (name: string, [longitude, latitude]: TerrainMeasurePoint, elevation: number | null) => each((language) => TEXTS[language].point(name, number(latitude, 5), number(longitude, 5), metres(elevation))),
    rows: (path: TerrainPath): readonly (readonly [string, string])[] => {
      const degrees = (value: number | null) => value === null ? text("unknown") : `${number(value, 1)}°`;
      const area = path.area && !path.area.crossing ? path.area : null;
      return [
        [text("distance"), metres(path.distance)],
        [text("ground"), metres(path.ground)],
        [text("straight"), metres(path.straight)],
        ...(path.area ? [] : [
          [text("difference"), metres(path.difference)] as const,
          [text("slope"), path.slopePercent === null ? degrees(null) : `${degrees(path.slopeDegrees)} (${number(path.slopePercent, 1)} %)`] as const,
        ]),
        [text("steepest"), degrees(path.steepestDegrees)],
        [text("minimum"), metres(path.minimum)],
        [text("maximum"), metres(path.maximum)],
        [text("ascent"), metres(path.ascent)],
        [text("descent"), metres(path.descent)],
        ...(path.uncovered > 0.05 ? [[text("uncovered"), metres(path.uncovered)] as const] : []),
        ...(area ? [
          [text("plan"), unit(area.plan, "m²")] as const,
          [text("surface"), unit(area.surface, "m²")] as const,
          [text("reference"), metres(area.reference)] as const,
          [text("cut"), unit(area.cut, "m³")] as const,
          [text("fill"), unit(area.fill, "m³")] as const,
          ...(area.uncovered > 0 ? [[text("areaUncovered"), unit(area.uncovered, "m²")] as const] : []),
        ] : []),
      ];
    },
    summary: (path: TerrainPath) => each((language) => TEXTS[language].summary(metres(path.distance), metres(path.from), metres(path.to), terrainPointName(path.area ? 0 : path.legs.length), metres(path.minimum), metres(path.maximum))),
  };
}

export type TerrainMeasureWords = ReturnType<typeof terrainMeasureWords>;
