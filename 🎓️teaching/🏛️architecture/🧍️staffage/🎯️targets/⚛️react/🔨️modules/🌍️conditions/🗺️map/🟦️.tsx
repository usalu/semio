/** 🗺️ The world map of the season panel: equirectangular land with graticule and tropics, the reader's place to click, drag and move with the arrow keys, and on a plant's page its verdict at every place with its native regions outlined.
 *
 * The map opens large: wheel, pinch and plus/minus zoom to a continent, a drag pans, Escape closes, and zoomed in the verdict cells are refined.
 * The verdict is computed cell by cell in slices of a few milliseconds, cancelled when the plant or the weather changes. Every verdict has its own pattern besides its colour, and a legend in words.
 *
 * @see ../../../../../🗂️catalog/🗺️world/🔣️.json — land and ground elevation
 */
import { useEffect, useId, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactElement } from "react";
import { createPortal } from "react-dom";
import type { LonLat, WorldDocument } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import type { Habitat } from "../../../../../🧬️schema/🌱️habitat/🟦️.ts";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Button, SharedBorderRow, SharedBorderRowCell } from "../../🪟️chrome/🟦️.tsx";
import { placeAt, type Place, type Weather } from "../🟦️.ts";
import type { Engine } from "../🪝️season/🟦️.ts";

const worlds = import.meta.glob<WorldDocument>("../../../../../🗂️catalog/🗺️world/🔣️.json", { import: "default" });

/** 🎨️ The verdicts with the pattern and colour each is drawn in. */
export const VERDICT_MARKS = {
  native: { colour: "#00A69D", pattern: "solid" },
  thrives: { colour: "#00A69D", pattern: "dots" },
  marginal: { colour: "#FA9500", pattern: "diagonal" },
  "sheltered-only": { colour: "#FA9500", pattern: "cross" },
  unsuitable: { colour: "#FF344F", pattern: "bars" },
} as const;

type VerdictName = keyof typeof VERDICT_MARKS;

/** 📐️ The side of a verdict cell in degrees: of the whole world, and refined once zoomed to at least `zoom`. */
export const CELLS = { wholeDeg: 6, fineDeg: 2, zoom: 3 } as const;

/** 🔭️ The window of the map: its centre in degrees and how often it is enlarged. */
export type MapView = { readonly longitude: number; readonly latitude: number; readonly zoom: number };

/** 🌐️ The whole world. */
export const WORLD_VIEW: MapView = { longitude: 0, latitude: 0, zoom: 1 };

const MAX_ZOOM = 24;
const DRAG_PX = 4;

/** 🔭️ A view inside the world. */
export function clampView({ longitude, latitude, zoom }: MapView): MapView {
  const z = Math.min(MAX_ZOOM, Math.max(1, zoom));
  const within = (value: number, half: number): number => Math.min(half, Math.max(-half, value));
  return { zoom: z, longitude: within(longitude, 180 - 180 / z), latitude: within(latitude, 90 - 90 / z) };
}

/** 🖱️ The degrees under a point of an element that shows a view whole (`meet`), `x` and `y` from its top left corner. */
export function degreesAt(view: MapView, box: { readonly width: number; readonly height: number }, x: number, y: number): { readonly longitude: number; readonly latitude: number } {
  const scale = Math.min(box.width / (360 / view.zoom), box.height / (180 / view.zoom));
  return { longitude: view.longitude + (x - box.width / 2) / scale, latitude: view.latitude - (y - box.height / 2) / scale };
}

/** 🔍️ A view enlarged by a factor, the degrees under a point staying under it. */
export function zoomView(view: MapView, factor: number, at: { readonly longitude: number; readonly latitude: number } = view): MapView {
  const zoom = Math.min(MAX_ZOOM, Math.max(1, view.zoom * factor));
  const keep = view.zoom / zoom;
  return clampView({ zoom, longitude: at.longitude + (view.longitude - at.longitude) * keep, latitude: at.latitude + (view.latitude - at.latitude) * keep });
}

const SLICE_MS = 8;

const ringPath = (ring: readonly LonLat[]): string => `M${ring.map(([longitude, latitude]) => `${longitude} ${-latitude}`).join("L")}Z`;

/** ⛰️ The ground elevation of the world grid at a place, 0 over water. */
export function elevationAt(world: WorldDocument, longitude: number, latitude: number): number {
  const { cellDeg, rows } = world.elevation;
  const row = rows[Math.min(rows.length - 1, Math.max(0, Math.floor((90 - latitude) / cellDeg)))];
  return Math.max(0, row?.[Math.min((row?.length ?? 1) - 1, Math.max(0, Math.floor((longitude + 180) / cellDeg)))] ?? 0);
}

/** 🗺️ The world, loaded once a map is shown. */
export function useWorld(): WorldDocument | null {
  const [world, setWorld] = useState<WorldDocument | null>(null);
  useEffect(() => {
    let live = true;
    void Object.values(worlds)[0]?.().then((loaded) => live && setWorld(loaded));
    return () => {
      live = false;
    };
  }, []);
  return world;
}

type Cell = { readonly x: number; readonly y: number; readonly verdict: VerdictName };
type Cells = { readonly cellDeg: number; readonly cells: readonly Cell[]; readonly done: number; readonly total: number };
type Bounds = readonly [west: number, south: number, east: number, north: number];

const boundsOf = ({ longitude, latitude, zoom }: MapView): Bounds => {
  const tile = 30 / Math.max(1, Math.floor(zoom / 3));
  const down = (value: number): number => Math.floor(value / tile) * tile;
  const up = (value: number): number => Math.ceil(value / tile) * tile;
  return [Math.max(-180, down(longitude - 180 / zoom)), Math.max(-90, down(latitude - 90 / zoom)), Math.min(180, up(longitude + 180 / zoom)), Math.min(90, up(latitude + 90 / zoom))];
};

function useVerdictCells(world: WorldDocument | null, engine: Engine | null, habitat: Habitat | undefined, weather: Weather, view: MapView): Cells {
  const cellDeg = view.zoom >= CELLS.zoom ? CELLS.fineDeg : CELLS.wholeDeg;
  const [state, setState] = useState<Cells>({ cellDeg, cells: [], done: 0, total: 0 });
  const weatherKey = JSON.stringify(weather);
  const bounds = boundsOf(view);
  useEffect(() => {
    if (world === null || engine === null || habitat === undefined || engine.stations().length === 0) {
      setState({ cellDeg, cells: [], done: 0, total: 0 });
      return;
    }
    const [west, south, east, north] = bounds;
    const sites: { x: number; y: number; longitude: number; latitude: number }[] = [];
    for (let y = Math.floor((90 - north) / cellDeg); y < Math.ceil((90 - south) / cellDeg); y++)
      for (let x = Math.floor((west + 180) / cellDeg); x < Math.ceil((east + 180) / cellDeg); x++) {
        const longitude = -180 + (x + 0.5) * cellDeg;
        const latitude = 90 - (y + 0.5) * cellDeg;
        const grid = world.elevation;
        if (grid.rows[Math.floor((90 - latitude) / grid.cellDeg)]?.[Math.floor((longitude + 180) / grid.cellDeg)] === null) continue;
        sites.push({ x, y, longitude, latitude });
      }
    const cells: Cell[] = [];
    let next = 0;
    let timer: ReturnType<typeof setTimeout>;
    const slice = (): void => {
      const start = performance.now();
      while (next < sites.length && performance.now() - start < SLICE_MS) {
        const site = sites[next++]!;
        const place = placeAt(site.latitude, site.longitude, elevationAt(world, site.longitude, site.latitude));
        cells.push({ x: site.x, y: site.y, verdict: engine.verdictAt(habitat, place, weather) });
      }
      setState({ cellDeg, cells: [...cells], done: next, total: sites.length });
      if (next < sites.length) timer = setTimeout(slice, 0);
    };
    timer = setTimeout(slice, 0);
    return () => clearTimeout(timer);
  }, [world, engine, habitat, weatherKey, cellDeg, bounds.join()]);
  return state;
}

function Patterns({ id, size = 3 }: { readonly id: string; readonly size?: number }): ReactElement {
  return (
    <defs>
      {Object.entries(VERDICT_MARKS).map(([verdict, { colour, pattern }]) => (
        <pattern key={verdict} id={`${id}-${verdict}`} patternUnits="userSpaceOnUse" width={size} height={size} viewBox="0 0 3 3">
          <rect width="3" height="3" fill={colour} fillOpacity={pattern === "solid" ? 0.85 : 0.22} />
          {pattern === "dots" ? <circle cx="1.5" cy="1.5" r="0.8" fill={colour} /> : null}
          {pattern === "diagonal" ? <path d="M0 3L3 0" stroke={colour} strokeWidth="0.9" /> : null}
          {pattern === "cross" ? <path d="M0 1.5H3M1.5 0V3" stroke={colour} strokeWidth="0.6" /> : null}
          {pattern === "bars" ? <path d="M0 1.5H3" stroke={colour} strokeWidth="0.5" /> : null}
        </pattern>
      ))}
    </defs>
  );
}

type SurfaceProps = { readonly place: Place; readonly label: string; readonly onPlace: (place: Place) => void; readonly engine: Engine | null; readonly habitat?: Habitat; readonly weather: Weather };

/** 🗺️ The drawing of one view of the map and its hands: a click sets the place; without `onView` a drag sets it too, with it a drag pans, wheel and pinch zoom and plus, minus and zero do the same by key. */
function MapSurface(props: SurfaceProps & { readonly world: WorldDocument | null; readonly view: MapView; readonly onView?: (view: MapView) => void; readonly className: string }): ReactElement {
  const { place, onPlace, habitat, world, view, onView } = props;
  const { t } = useArchive();
  const help = useId();
  const id = useId().replace(/:/gu, "");
  const { cellDeg, cells, done, total } = useVerdictCells(world, props.engine, habitat, props.weather, view);
  const svg = useRef<SVGSVGElement>(null);
  const pointers = useRef(new Map<number, { x: number; y: number }>());
  const gesture = useRef({ moved: false, x: 0, y: 0, distance: 0 });
  const latest = useRef(view);
  latest.current = view;
  const land = useMemo(() => (world === null ? "" : world.land.map(ringPath).join("")), [world]);
  const lakes = useMemo(() => (world === null ? "" : world.lakes.map(ringPath).join("")), [world]);
  const point = (latitude: number, longitude: number): void => onPlace(placeAt(latitude, longitude, world === null ? 0 : elevationAt(world, longitude, latitude)));
  const under = (clientX: number, clientY: number): { longitude: number; latitude: number } | null => {
    const box = svg.current!.getBoundingClientRect();
    return box.width === 0 || box.height === 0 ? null : degreesAt(latest.current, box, clientX - box.left, clientY - box.top);
  };
  const pick = (clientX: number, clientY: number): void => {
    const at = under(clientX, clientY);
    if (at !== null && Math.abs(at.latitude) <= 90 && Math.abs(at.longitude) <= 180) point(at.latitude, at.longitude);
  };
  useEffect(() => {
    const node = svg.current;
    if (node === null || onView === undefined) return;
    const wheel = (event: WheelEvent): void => {
      event.preventDefault();
      const at = under(event.clientX, event.clientY);
      if (at !== null) onView(zoomView(latest.current, Math.exp(-event.deltaY * 0.002), at));
    };
    node.addEventListener("wheel", wheel, { passive: false });
    return () => node.removeEventListener("wheel", wheel);
  }, [onView]);
  const spread = (): number => {
    const [a, b] = [...pointers.current.values()];
    return Math.hypot(a!.x - b!.x, a!.y - b!.y);
  };
  const down = (event: PointerEvent<SVGSVGElement>): void => {
    event.currentTarget.setPointerCapture?.(event.pointerId);
    pointers.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
    gesture.current = { moved: pointers.current.size > 1, x: event.clientX, y: event.clientY, distance: pointers.current.size === 2 ? spread() : 0 };
    if (onView === undefined) pick(event.clientX, event.clientY);
  };
  const move = (event: PointerEvent<SVGSVGElement>): void => {
    const before = pointers.current.get(event.pointerId);
    if (before === undefined) return;
    pointers.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
    if (onView === undefined) return pick(event.clientX, event.clientY);
    if (pointers.current.size === 2) {
      const distance = spread();
      const [a, b] = [...pointers.current.values()];
      const at = under((a!.x + b!.x) / 2, (a!.y + b!.y) / 2);
      if (at !== null && gesture.current.distance > 0) onView(zoomView(latest.current, distance / gesture.current.distance, at));
      gesture.current.distance = distance;
      return;
    }
    if (!gesture.current.moved && Math.hypot(event.clientX - gesture.current.x, event.clientY - gesture.current.y) < DRAG_PX) return;
    gesture.current.moved = true;
    const from = under(before.x, before.y);
    const to = under(event.clientX, event.clientY);
    if (from !== null && to !== null) onView(clampView({ ...latest.current, longitude: latest.current.longitude + from.longitude - to.longitude, latitude: latest.current.latitude + from.latitude - to.latitude }));
  };
  const up = (event: PointerEvent<SVGSVGElement>): void => {
    if (!pointers.current.delete(event.pointerId) || onView === undefined || gesture.current.moved || pointers.current.size > 0) return;
    pick(event.clientX, event.clientY);
  };
  const key = (event: KeyboardEvent): void => {
    if (onView !== undefined && (event.key === "+" || event.key === "=" || event.key === "-" || event.key === "0")) {
      event.preventDefault();
      onView(event.key === "0" ? WORLD_VIEW : zoomView(view, event.key === "-" ? 1 / 1.5 : 1.5, place));
      return;
    }
    const step = (event.shiftKey ? 10 : 1) / (onView === undefined ? 1 : Math.max(1, Math.floor(view.zoom / 2)));
    const [north, east] = event.key === "ArrowUp" ? [step, 0] : event.key === "ArrowDown" ? [-step, 0] : event.key === "ArrowRight" ? [0, step] : event.key === "ArrowLeft" ? [0, -step] : [0, 0];
    if (north === 0 && east === 0) return;
    event.preventDefault();
    event.stopPropagation();
    point(place.latitude + north, place.longitude + east);
    if (onView !== undefined && (Math.abs(place.longitude + east - view.longitude) > 150 / view.zoom || Math.abs(place.latitude + north - view.latitude) > 70 / view.zoom)) onView(clampView({ ...view, longitude: place.longitude + east, latitude: place.latitude + north }));
  };
  const natives = habitat?.regions.filter((region) => region.kind === "native") ?? [];
  const width = 360 / view.zoom;
  const height = 180 / view.zoom;
  return (
    <>
      <p id={help} className="sr-only">{t(onView === undefined ? "season.mapKeys" : "season.mapLargeKeys")}</p>
      <div role="application" tabIndex={0} aria-label={t("season.map", { place: props.label })} aria-describedby={help} onKeyDown={key} data-season-map="" data-zoom={view.zoom.toFixed(2)} className={`relative min-h-0 min-w-0 outline-offset-[-2px] ${props.className}`}>
        <svg
          ref={svg}
          viewBox={`${view.longitude - width / 2} ${-view.latitude - height / 2} ${width} ${height}`}
          aria-hidden="true"
          focusable="false"
          className="block h-full w-full cursor-crosshair touch-none select-none bg-muted/30"
          onPointerDown={down}
          onPointerMove={move}
          onPointerUp={up}
          onPointerCancel={(event) => void pointers.current.delete(event.pointerId)}
        >
          <Patterns id={id} size={3 / view.zoom} />
          <clipPath id={`${id}-land`}>
            <path d={land} />
          </clipPath>
          <mask id={`${id}-water`} maskUnits="userSpaceOnUse" x="-180" y="-90" width="360" height="180">
            <rect x="-180" y="-90" width="360" height="180" fill="white" />
            <path data-lakes="" d={lakes} fill="black" />
          </mask>
          <g mask={`url(#${id}-water)`}>
            <path data-land="" d={land} fill="currentColor" fillOpacity="0.16" />
            <g clipPath={`url(#${id}-land)`} data-verdict-cells={cells.length} data-cell-deg={cellDeg}>
              {cells.map((cell) => (
                <rect key={`${cell.x}-${cell.y}`} x={-180 + cell.x * cellDeg} y={-90 + cell.y * cellDeg} width={cellDeg} height={cellDeg} fill={`url(#${id}-${cell.verdict})`} />
              ))}
            </g>
          </g>
          <path d={land} fill="none" stroke="currentColor" strokeWidth="1" vectorEffect="non-scaling-stroke" />
          <g stroke="currentColor" strokeOpacity="0.35" strokeWidth="1">
            {[-150, -120, -90, -60, -30, 0, 30, 60, 90, 120, 150].map((longitude) => <line key={longitude} x1={longitude} x2={longitude} y1="-90" y2="90" vectorEffect="non-scaling-stroke" />)}
            {[-60, -30, 0, 30, 60].map((latitude) => <line key={latitude} x1="-180" x2="180" y1={latitude} y2={latitude} vectorEffect="non-scaling-stroke" />)}
            {[-23.44, 23.44].map((latitude) => <line key={latitude} x1="-180" x2="180" y1={latitude} y2={latitude} strokeDasharray="4 3" strokeOpacity="0.8" vectorEffect="non-scaling-stroke" />)}
          </g>
          {natives.map((region) => <path key={region.id} data-region={region.id} d={ringPath(region.ring)} fill="none" stroke="currentColor" strokeWidth="2" vectorEffect="non-scaling-stroke" />)}
          <g data-place-marker="" transform={`translate(${place.longitude} ${-place.latitude}) scale(${1 / view.zoom})`} stroke="currentColor" fill="none">
            <path d="M-12 0H-3M3 0H12M0 -12V-3M0 3V12" strokeWidth="2" vectorEffect="non-scaling-stroke" />
            <rect x="-3" y="-3" width="6" height="6" strokeWidth="2" vectorEffect="non-scaling-stroke" />
          </g>
        </svg>
      </div>
      {total > 0 && done < total ? <progress aria-label={t("season.mapColouring", { done, total })} value={done} max={total} className="h-1 w-full shrink-0 accent-[var(--accent)]" /> : null}
    </>
  );
}

function Legend(): ReactElement {
  const { t } = useArchive();
  const id = useId().replace(/:/gu, "");
  return (
    <ul aria-label={t("season.legend")} className="m-0 flex list-none flex-wrap gap-x-3 gap-y-1 p-2 text-[0.65rem]">
      {(Object.keys(VERDICT_MARKS) as VerdictName[]).map((verdict) => (
        <li key={verdict} className="flex items-center gap-single">
          <svg viewBox="0 0 9 9" width="12" height="12" aria-hidden="true" focusable="false">
            <Patterns id={id} />
            <rect width="9" height="9" fill={`url(#${id}-${verdict})`} stroke="currentColor" strokeWidth="0.5" />
          </svg>
          {t(`season.verdict.${verdict}`)}
        </li>
      ))}
      <li className="flex items-center gap-single">
        <span aria-hidden="true" className="inline-block size-3 border-2 border-current" />
        {t("season.native")}
      </li>
    </ul>
  );
}

function LargeMap(props: SurfaceProps & { readonly world: WorldDocument | null; readonly onClose: () => void }): ReactElement {
  const { t } = useArchive();
  const { onClose, place, ...rest } = props;
  const [view, setView] = useState<MapView>(WORLD_VIEW);
  const dialog = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const opener = document.activeElement as HTMLElement | null;
    dialog.current?.querySelector<HTMLElement>("[data-season-map]")?.focus();
    const key = (event: globalThis.KeyboardEvent): void => {
      if (event.key === "Escape") {
        event.stopPropagation();
        event.preventDefault();
        onClose();
        return;
      }
      if (event.key !== "Tab" || dialog.current === null) return;
      const stops = [...dialog.current.querySelectorAll<HTMLElement>("button:not(:disabled), [tabindex='0'], a[href]")];
      const at = stops.indexOf(document.activeElement as HTMLElement);
      const next = event.shiftKey ? (at <= 0 ? stops.length - 1 : -1) : at === stops.length - 1 ? 0 : -1;
      if (next >= 0) {
        event.preventDefault();
        stops[next]!.focus();
      }
    };
    window.addEventListener("keydown", key, true);
    return () => {
      window.removeEventListener("keydown", key, true);
      opener?.focus();
    };
  }, []);
  return createPortal(
    <div ref={dialog} role="dialog" aria-modal="true" aria-label={t("season.mapLarge")} data-season-large-map="" className="staffage-app fixed inset-0 z-50 flex flex-col bg-background text-foreground">
      <SharedBorderRow>
        <SharedBorderRowCell className="min-w-0 flex-1 px-double py-single text-sm font-medium">
          <span role="status">{props.label}</span>
        </SharedBorderRowCell>
        <Button grouped icon="minus" className="min-h-11 min-w-11 justify-center" aria-label={t("viewer.zoomOut")} disabled={view.zoom <= 1} onClick={() => setView(zoomView(view, 1 / 1.5))} />
        <Button grouped icon="plus" className="min-h-11 min-w-11 justify-center" aria-label={t("viewer.zoomIn")} onClick={() => setView(zoomView(view, 1.5, place))} />
        <Button grouped icon="maximize-2" className="min-h-11 min-w-11 justify-center" aria-label={t("season.mapWorld")} onClick={() => setView(WORLD_VIEW)} />
        <Button grouped icon="x" className="min-h-11 min-w-11 justify-center" aria-label={t("season.mapClose")} onClick={onClose} />
      </SharedBorderRow>
      <MapSurface {...rest} place={place} view={view} onView={setView} className="flex-1" />
      {props.habitat === undefined ? null : <Legend />}
    </div>,
    document.body,
  );
}

/** 🗺️ The map of the panel with the way to open it large. */
export function WorldMap(props: SurfaceProps): ReactElement {
  const { t } = useArchive();
  const world = useWorld();
  const [large, setLarge] = useState(false);
  return (
    <div data-shared-border-cell="" className="flex min-w-0 flex-col">
      <MapSurface {...props} world={world} view={WORLD_VIEW} className="aspect-[2/1] w-full" />
      <Button variant="quiet" icon="maximize-2" className="min-h-11 justify-center sm:min-h-6" aria-haspopup="dialog" onClick={() => setLarge(true)}>{t("season.mapLarge")}</Button>
      {props.habitat === undefined ? null : <Legend />}
      {large ? <LargeMap {...props} world={world} onClose={() => setLarge(false)} /> : null}
    </div>
  );
}
