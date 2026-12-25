/** 📏️ The DOM panel of the measure utility: point readout, values in words and the elevation profile with its table. Mount it outside the 3D canvas, beside the layer's host. */
import { useEffect, useId, useMemo, useState, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import {
  parseTerrainDegrees,
  parseTerrainMeasureGrid,
  terrainElevationAt,
  terrainMeasurement,
  terrainProfileElevation,
  type TerrainMeasurement,
  type TerrainMeasurePoint,
  type TerrainMeasureStore,
} from "../🟦️.ts";

type Language = "en" | "de";

const TEXTS = {
  en: {
    panel: "Terrain measurement",
    first: "Click the terrain to set point A, or enter coordinates.",
    second: "Click to set point B.",
    third: "Click to start a new measurement. Escape clears.",
    streamed: "Measuring needs a terrain with an elevation grid. Create or import a grid.",
    pointer: "Pointer",
    point: (name: string, latitude: string, longitude: string, elevation: string) => `Point ${name}: latitude ${latitude}, longitude ${longitude}, elevation ${elevation}`,
    unknown: "unknown",
    distance: "Distance",
    difference: "Height difference",
    slope: "Mean slope",
    steepest: "Steepest section",
    minimum: "Lowest point",
    maximum: "Highest point",
    ascent: "Total ascent",
    descent: "Total descent",
    uncovered: "Without elevation data",
    profile: "Elevation profile",
    summary: (distance: string, from: string, to: string, minimum: string, maximum: string) => `Over ${distance}, from ${from} at A to ${to} at B, lowest point ${minimum}, highest point ${maximum}.`,
    table: "Profile as a table",
    along: "Distance from A",
    elevation: "Elevation",
    latitude: (name: string) => `Latitude ${name}`,
    longitude: (name: string) => `Longitude ${name}`,
    measure: "Measure",
    invalid: "Enter latitude and longitude in degrees for both points.",
    clear: "Clear",
    coordinates: "Enter coordinates",
  },
  de: {
    panel: "Geländemessung",
    first: "Auf das Gelände klicken, um Punkt A zu setzen, oder Koordinaten eingeben.",
    second: "Klicken, um Punkt B zu setzen.",
    third: "Klicken beginnt eine neue Messung. Esc löscht.",
    streamed: "Zum Messen wird ein Gelände mit Höhenraster benötigt. Ein Raster erstellen oder importieren.",
    pointer: "Zeiger",
    point: (name: string, latitude: string, longitude: string, elevation: string) => `Punkt ${name}: Breitengrad ${latitude}, Längengrad ${longitude}, Höhe ${elevation}`,
    unknown: "unbekannt",
    distance: "Entfernung",
    difference: "Höhenunterschied",
    slope: "Mittlere Neigung",
    steepest: "Steilster Abschnitt",
    minimum: "Tiefster Punkt",
    maximum: "Höchster Punkt",
    ascent: "Gesamtanstieg",
    descent: "Gesamtabstieg",
    uncovered: "Ohne Höhendaten",
    profile: "Höhenprofil",
    summary: (distance: string, from: string, to: string, minimum: string, maximum: string) => `Auf ${distance} von ${from} bei A nach ${to} bei B, tiefster Punkt ${minimum}, höchster Punkt ${maximum}.`,
    table: "Profil als Tabelle",
    along: "Entfernung ab A",
    elevation: "Höhe",
    latitude: (name: string) => `Breitengrad ${name}`,
    longitude: (name: string) => `Längengrad ${name}`,
    measure: "Messen",
    invalid: "Breitengrad und Längengrad beider Punkte in Grad eingeben.",
    clear: "Löschen",
    coordinates: "Koordinaten eingeben",
  },
} as const;

const BUTTON = "underline focus-visible:outline focus-visible:outline-2 pointer-coarse:min-h-11 pointer-coarse:min-w-11";
const TABLE_STEPS = 10;
const WIDTH = 256;
const HEIGHT = 96;

function languages(locale: string): readonly Language[] {
  const primary = locale.toLowerCase().split(/[-_]/u)[0];
  return primary === "en" || primary === "de" ? [primary] : ["en", "de"];
}

/** 🗣️ Words and numbers of `locale`; an unknown locale reads every language, since none is the default. */
export function terrainMeasureWords(locale: string) {
  const spoken = languages(locale);
  const each = (text: (language: Language) => string): string => [...new Set(spoken.map(text))].join(" / ");
  const number = (value: number, digits: number) => each((language) => new Intl.NumberFormat(language, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value));
  const metres = (value: number | null) => value === null ? each((language) => TEXTS[language].unknown) : `${number(value, 1)} m`;
  return {
    each,
    text: (key: { [K in keyof typeof TEXTS.en]: (typeof TEXTS.en)[K] extends string ? K : never }[keyof typeof TEXTS.en]) => each((language) => TEXTS[language][key]),
    number,
    metres,
    point: (name: string, [longitude, latitude]: TerrainMeasurePoint, elevation: number | null) => each((language) => TEXTS[language].point(name, number(latitude, 5), number(longitude, 5), metres(elevation))),
    rows: (result: TerrainMeasurement): readonly (readonly [string, string])[] => {
      const degrees = (value: number | null) => value === null ? each((language) => TEXTS[language].unknown) : `${number(value, 1)}°`;
      const label = (key: "distance" | "difference" | "slope" | "steepest" | "minimum" | "maximum" | "ascent" | "descent" | "uncovered") => each((language) => TEXTS[language][key]);
      return [
        [label("distance"), metres(result.distance)],
        [label("difference"), metres(result.difference)],
        [label("slope"), result.slopePercent === null ? degrees(null) : `${degrees(result.slopeDegrees)} (${number(result.slopePercent, 1)} %)`],
        [label("steepest"), degrees(result.steepestDegrees)],
        [label("minimum"), metres(result.minimum)],
        [label("maximum"), metres(result.maximum)],
        [label("ascent"), metres(result.ascent)],
        [label("descent"), metres(result.descent)],
        ...(result.uncovered > 0.05 ? [[label("uncovered"), metres(result.uncovered)] as const] : []),
      ];
    },
    summary: (result: TerrainMeasurement) => each((language) => TEXTS[language].summary(metres(result.distance), metres(result.from), metres(result.to), metres(result.minimum), metres(result.maximum))),
  };
}

function Profile({ result, words }: { readonly result: TerrainMeasurement; readonly words: ReturnType<typeof terrainMeasureWords> }) {
  const id = useId();
  const [cursor, setCursor] = useState<number | null>(null);
  const low = result.minimum ?? 0;
  const span = Math.max((result.maximum ?? 0) - low, 1);
  const x = (distance: number) => result.distance > 0 ? distance / result.distance * WIDTH : 0;
  const y = (elevation: number) => HEIGHT - 4 - (elevation - low) / span * (HEIGHT - 8);
  const path = result.profile.map(([a, from, b, to], index) => `${index && Math.abs(result.profile[index - 1]![2] - a) < 1e-6 ? "L" : "M"}${x(a)} ${y(from)}L${x(b)} ${y(to)}`).join("");
  const hovered = cursor === null ? null : terrainProfileElevation(result.profile, cursor);
  const scrub = (event: { readonly currentTarget: Element; readonly clientX: number }) => {
    const box = event.currentTarget.getBoundingClientRect();
    if (box.width > 0) setCursor(Math.min(Math.max((event.clientX - box.left) / box.width, 0), 1) * result.distance);
  };
  const samples = Array.from({ length: TABLE_STEPS + 1 }, (_, step) => result.distance * step / TABLE_STEPS);
  return (
    <figure className="m-0 shrink-0">
      <figcaption className="font-medium">{words.text("profile")}</figcaption>
      <span>{words.metres(result.maximum)}</span>
      <svg
        role="img"
        aria-labelledby={`${id}-title ${id}-summary`}
        viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
        preserveAspectRatio="none"
        className="block h-24 shrink-0 w-full touch-pan-y border-b border-l border-border"
        onPointerDown={scrub}
        onPointerMove={scrub}
        onPointerLeave={(event) => { if (event.pointerType !== "touch") setCursor(null); }}
      >
        <title id={`${id}-title`}>{words.text("profile")}</title>
        <desc id={`${id}-summary`}>{words.summary(result)}</desc>
        <path d={path} fill="none" stroke="currentColor" strokeWidth="2" vectorEffect="non-scaling-stroke" />
        {cursor === null ? null : <line x1={x(cursor)} x2={x(cursor)} y1="0" y2={HEIGHT} stroke="currentColor" strokeOpacity="0.5" vectorEffect="non-scaling-stroke" />}
      </svg>
      <div className="flex justify-between gap-2">
        <span>{words.metres(result.minimum)}</span>
        <span aria-hidden="true">{cursor === null ? words.metres(result.distance) : `${words.metres(cursor)}: ${words.metres(hovered)}`}</span>
      </div>
      <details>
        <summary className="pointer-coarse:py-3">{words.text("table")}</summary>
        <table className="w-full">
          <thead><tr><th scope="col" className="text-left">{words.text("along")}</th><th scope="col" className="text-right">{words.text("elevation")}</th></tr></thead>
          <tbody>
            {samples.map((distance, step) => <tr key={step}><td>{words.metres(distance)}</td><td className="text-right">{words.metres(terrainProfileElevation(result.profile, distance))}</td></tr>)}
          </tbody>
        </table>
      </details>
    </figure>
  );
}

const FIELDS = [["A", "latitude", 90], ["A", "longitude", 180], ["B", "latitude", 90], ["B", "longitude", 180]] as const;

function Coordinates({ store, words }: { readonly store: TerrainMeasureStore; readonly words: ReturnType<typeof terrainMeasureWords> }) {
  const [values, setValues] = useState<readonly string[]>(["", "", "", ""]);
  const [invalid, setInvalid] = useState(false);
  return (
    <form
      className="grid grid-cols-2 gap-1"
      onSubmit={(event) => {
        event.preventDefault();
        const [latitudeA, longitudeA, latitudeB, longitudeB] = FIELDS.map(([, , limit], index) => parseTerrainDegrees(values[index]!, limit));
        if (latitudeA == null || longitudeA == null || latitudeB == null || longitudeB == null) return setInvalid(true);
        setInvalid(false);
        store.set([longitudeA, latitudeA], [longitudeB, latitudeB]);
      }}
    >
      {FIELDS.map(([name, axis], index) => (
        <label key={`${name}-${axis}`} className="flex min-w-0 flex-col">
          {words.each((language) => TEXTS[language][axis](name))}
          <input type="text" inputMode="decimal" className="w-full min-w-0 border border-border bg-background px-1 pointer-coarse:min-h-11" value={values[index]} aria-invalid={invalid || undefined} onChange={(event) => setValues(values.map((value, at) => at === index ? event.target.value : value))} />
        </label>
      ))}
      <button type="submit" className={`col-span-2 text-left ${BUTTON}`}>{words.text("measure")}</button>
      <p role="alert" className="col-span-2 m-0">{invalid ? words.text("invalid") : ""}</p>
    </form>
  );
}

export function WorldTerrainMeasurePanel({ terrainJson, store, locale }: { readonly terrainJson: string | undefined; readonly store: TerrainMeasureStore; readonly locale: string }) {
  const { from, to, pointer } = useSyncExternalStore(store.subscribe, store.get, store.get);
  const grid = useMemo(() => parseTerrainMeasureGrid(terrainJson), [terrainJson]);
  const words = useMemo(() => terrainMeasureWords(locale), [locale]);
  const result = useMemo(() => grid && from && to ? terrainMeasurement(grid, from, to) : null, [grid, from, to]);

  useEffect(() => {
    const keyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || !store.get().from) return;
      event.preventDefault();
      store.clear();
    };
    window.addEventListener("keydown", keyDown);
    return () => {
      window.removeEventListener("keydown", keyDown);
      store.clear();
    };
  }, [store]);

  return (
    <section
      data-slot="terrain-measure"
      aria-label={words.text("panel")}
      className="pointer-events-auto absolute top-[calc(var(--window-chrome-top-end,0px)+0.25rem)] right-2 z-40 flex max-h-[calc(100%-var(--window-chrome-top-end,0px)-18rem)] min-h-24 w-72 max-w-[calc(100%-1rem)] flex-col gap-1 overflow-auto bg-background/90 px-2 py-1 text-xs text-foreground"
      onPointerDown={(event) => event.stopPropagation()}
      onPointerMove={(event) => event.stopPropagation()}
      onPointerUp={(event) => event.stopPropagation()}
      onWheel={(event) => event.stopPropagation()}
      onContextMenu={(event) => event.stopPropagation()}
    >
      {!grid ? <p className="m-0">{words.text("streamed")}</p> : <>
        <p className="m-0">{words.text(to ? "third" : from ? "second" : "first")}</p>
        {result ? <>
          <dl className="m-0 grid grid-cols-[auto_1fr] gap-x-2">
            {words.rows(result).map(([label, value]) => <div key={label} className="contents"><dt>{label}</dt><dd className="m-0 text-right">{value}</dd></div>)}
          </dl>
          {result.profile.length ? <Profile result={result} words={words} /> : null}
        </> : null}
        <div aria-live="polite">
          {from ? <p className="m-0">{words.point("A", from, terrainElevationAt(grid, from))}</p> : null}
          {to ? <p className="m-0">{words.point("B", to, terrainElevationAt(grid, to))}</p> : null}
        </div>
        {pointer ? <p className="m-0" data-slot="terrain-measure-pointer">{words.point(words.text("pointer"), pointer, terrainElevationAt(grid, pointer))}</p> : null}
        {from ? <button type="button" className={`self-start ${BUTTON}`} onClick={store.clear}>{words.text("clear")}</button> : null}
        <details className="shrink-0">
          <summary className="pointer-coarse:py-3">{words.text("coordinates")}</summary>
          <Coordinates store={store} words={words} />
        </details>
      </>}
    </section>
  );
}
