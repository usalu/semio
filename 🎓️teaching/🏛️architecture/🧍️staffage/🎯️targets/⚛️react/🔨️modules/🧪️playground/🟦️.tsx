import { length } from "../📏️measure/🟦️.ts";
/** 🧪️ The playgrounds: one shared scene of placed assets, seen in three playgrounds — the section (side or front elevation), the floor plan (top view) and the 3D model — each at its own address.
 *
 * The scene is one thing: placements with a position (x ahead, z sideways), a turn, a pose or clip and a window on one timeline, a scale, a representation and a ground. Switching playgrounds keeps all of it; the tab only chooses how it is looked at. One shared clock plays the timeline (play, pause, scrub, rate, loop); every placement can also be paused, scrubbed, looped, sped up and moved on the timeline on its own.
 * One pixel-per-millimetre factor serves every figure of a 2D playground, so relative scale is exact whatever drawing scale the line weights use; zoom is a separate screen factor (1 = print size on screen). The 3D playground is loaded on demand.
 * Edits are events on the local store (persisted, undoable in memory); the address carries a shareable scene (and the tab) that only the open page reads and only applies when the reader agrees. The pages follow the catalog: placements read the current asset of their row, so a new revision replaces a figure's geometry at once and a pose or clip it no longer has is named.
 * In the thermal view every placement that moves air shows the thermodynamic flow of its asset in all three playgrounds ({@link ./🌊️flow/🟦️.tsx} on the stages, the flow layers of the 3D scene in {@link ./🧊️model/🟦️.tsx}), under one air the page holds (ephemeral, local: the layers, the reference environment, the wind dial, temperatures, humidity, turbulence and mark detail of the viewer's controls).
 * A little play, kept restrained: a dropped figure squashes and hops once, the ground takes a soft pat; reduced motion and the "playful" switch both silence it.
 *
 * @see ./🧱️compose/🟦️.ts — SVG composition
 * @see ./📐️geometry/🟦️.ts — positions of the 2D stages
 * @see ./🎞️timeline/🟦️.ts — the shared timeline rules
 * @see ./🖼️stage/🟦️.tsx — the 2D stage
 * @see ./🧊️model/🟦️.tsx — the 3D playground
 * @see ../📍️placed/🟦️.tsx — the figure on a ground line
 */
import { DrawingScaleField } from "../🎛️viewer/📐️scale/🟦️.tsx";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactElement, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { CSS_PX_PER_MM, DwgUnavailableError, VIEWS, authoredScales, dwgAvailability, formatNumber, mmPerMetre } from "@teaching/staffage";
import type { Asset, CategoryId, PlanarViewpoint, Styling, View } from "@teaching/staffage";
import { defaultQuery, evaluateState } from "../🧮️pipeline/🟦️.ts";
import { StaffageClock } from "../⏱️clock/🟦️.ts";
import { useArchive, useLocal, useRows } from "../🧭️context/🟦️.tsx";
import { Bar, Button, ButtonLink, CheckField, Cell, Column, Note, Notice, NumberField, PageFrame, ProgressNotice, ScrollPane, Segmented, SelectField, TextField, cn } from "../🪟️chrome/🟦️.tsx";
import { useSize, type PaneView } from "../🥞️levels/🟦️.tsx";
import { RowPreview } from "../🖼️previews/🟦️.tsx";
import { seasonedStylings, useSeasonedAssets } from "../🌍️conditions/🪝️season/🟦️.ts";
import { seasonLabel, seasonedName } from "../🌍️conditions/🟦️.ts";
import { useConditions } from "../🌍️conditions/📡️live/🟦️.ts";
import { originOf } from "../🌍️conditions/🧬️origin/🟦️.ts";
import { SeasonPanel } from "../🌍️conditions/🎛️panel/🟦️.tsx";
import { DEFAULT_AIR, type AirView } from "../🌊️flow/🌬️air/🟦️.ts";
import { flowsIn } from "../🌊️flow/🟦️.ts";
import { FlowControls } from "../🎛️viewer/🌬️air/🟦️.tsx";
import { VIEWPOINT_NAMES, isViewpoint } from "../🔭️viewpoints/🟦️.ts";
import { ViewpointSelector } from "../🔭️viewpoints/🎚️selector/🟦️.tsx";
import { fitGround } from "../⭐️collections/🧮️actions/🟦️.ts";
import { BACKGROUNDS, MAX_GROUND_M, SECTION_VIEWPOINTS, TRACK_DEFAULTS, samePlayground, wrapYaw, type Background, type Placement, type Playground, type SectionViewpoint } from "../💾️persistence/🟦️.ts";
import { addressProblems, formatAddress, navigate, playgroundFromParams, playgroundToParams, useAddress, type PlaygroundTab, PLAYGROUND_TABS } from "../🗺️routing/🟦️.ts";
import { matches, NO_FILTERS, type Row } from "../🔎️search/🟦️.ts";
import { useCatalog, usePlacedStyleLoading, useSelectedAssets } from "../📚️catalog/🟦️.ts";
import { AssetVolumesGate } from "../📚️catalog/🧩️parts/⚛️gate/🟦️.tsx";
import { assetVolumesReady, isIndexedAsset } from "../📚️catalog/🧩️parts/🧱️asset.ts";
import { STYLES, isStyled, renditionKey, stylingOf, styleName, styleReason, styleUnavailable } from "../🎭️styles/🟦️.ts";
import { SpatialPlayground } from "../🧊️spatial/🚪️gate/🟦️.tsx";
import { AssetPanel } from "./🎛️asset/🟦️.tsx";
import { TimelinePanel } from "./🎞️timeline/🖼️panel/🟦️.tsx";
import { clipDurationS, routeDuration, timelineLengthS } from "./🎞️timeline/🟦️.ts";
import { PlanarStage, type Reaction } from "./🖼️stage/🟦️.tsx";
import type { Point } from "./🚶️movement/🟦️.ts";
import { translateRoute } from "./🚶️movement/🧭️translate/🟦️.ts";
import { snap } from "./🧱️compose/🟦️.ts";
import { extentM, fitZoomOf, stageGeometry, GROUND_GAP_PX, MIN_HEIGHT_M, PAD_PX } from "./📐️geometry/🟦️.ts";
import { compositionRasterSize, downloadBlob, downloadText, exportComposition, exportCompositionPdf } from "./📤️export/🟦️.ts";
import { QuickExportMenu } from "../📤️downloads/⚡️quick/🟦️.tsx";
import { browserRasteriser, canRasterise, recorderMimes } from "../📤️downloads/🖼️raster/🟦️.ts";
import { keyAction } from "./🧲️keys/🟦️.ts";
import { useHistory } from "./📜️history/🟦️.ts";
import { appendWaypoint } from "./🚶️movement/📍️waypoint/🟦️.ts";

const ASSETS_PER_PAGE = 24;
const PLANAR_FORMATS = ["svg", "png", "pdf", "dxf", "dwg", "webm", "mp4", "png-sequence"] as const;
type PlanarFormat = (typeof PLANAR_FORMATS)[number];
const DEFAULT_DPI = 192;
const DEFAULT_EXPORT_FPS = 24;
const isFrameExport = (format: PlanarFormat) => format === "webm" || format === "mp4" || format === "png-sequence";
const DARK_VIEWS: readonly View[] = ["dark-line", "dark-solid"];

/** 🎨️ The ground the figures really stand on: "paper" follows the view, so light ink never lands on cream and dark ink never on night. */
export const effectiveBackground = (view: View, background: Background): Background => (background === "paper" ? (DARK_VIEWS.includes(view) ? "dark" : "paper") : background);

const SURFACE: Readonly<Record<Background, string>> = { paper: "bg-[#f4efe1] text-[#1b1b1b]", dark: "bg-[#0b1a1f] text-[#e8e4d4]", light: "bg-white text-[#1b1b1b]", transparent: "staffage-checker text-[#1b1b1b]" };
const SURFACE_COLOUR: Readonly<Record<Background, string>> = { paper: "#f4efe1", dark: "#0b1a1f", light: "#ffffff", transparent: "#ffffff" };

const newId = (): string => `p-${(globalThis.crypto?.randomUUID?.() ?? Math.random().toString(36).slice(2)).slice(0, 8)}`;
const sameComposition = (a: Playground, b: Playground): boolean => playgroundToParams(a).toString() === playgroundToParams(b).toString();
const TAB_ICONS = { section: "layout", plan: "layout-grid", model: "box" } as const;

function siteOf(asset: Asset) {
  const state = evaluateState(asset, defaultQuery(asset, null), { kind: "scale", scale: { denominator: 100 } });
  let { minX, maxX } = state.bounds;
  let radius = asset.dimensions.depthM / 2;
  for (const shape of state.shapes.plan) {
    for (const ring of shape.rings) {
      for (const point of ring) {
        minX = Math.min(minX, point.x);
        maxX = Math.max(maxX, point.x);
        radius = Math.max(radius, Math.abs(point.y));
      }
    }
  }
  return { ...state.bounds, minX, maxX, radius };
}

function footprint(row: Row | undefined) {
  if (row?.asset?.building) return siteOf(row.asset);
  const half = (row?.asset?.dimensions.widthM ?? row?.entry.widthM ?? 0.6) / 2;
  return { minX: -half, maxX: half, radius: (row?.asset?.dimensions.depthM ?? 0) / 2 };
}

function nextX(pg: Playground, rows: ReadonlyMap<string, Row>, span: ReturnType<typeof footprint>): number {
  const end = Math.max(0, ...pg.placements.map((placement) => {
    const previous = footprint(rows.get(placement.asset));
    return placement.xM + (placement.mirrored ? -previous.minX : previous.maxX);
  }));
  return snap(Math.min(MAX_GROUND_M - span.maxX, Math.max(1.5, end + 0.5 - span.minX)));
}

function PaletteRow({ row, viewpoint, add, visibility }: { readonly row: Row; readonly viewpoint: PlanarViewpoint; readonly add: (row: Row) => void; readonly visibility: (id: string, visible: boolean) => void }): ReactElement {
  const { language, t } = useArchive();
  const element = useRef<HTMLLIElement>(null);
  const { entry } = row;
  useEffect(() => {
    const node = element.current;
    if (!node) return;
    const observer = typeof IntersectionObserver === "function" ? new IntersectionObserver((records) => visibility(entry.id, records.at(-1)?.isIntersecting === true)) : null;
    if (observer) observer.observe(node);
    else visibility(entry.id, true);
    return () => { observer?.disconnect(); visibility(entry.id, false); };
  }, [entry.id, visibility]);
  const title = entry.title[language];
  return (
    <li ref={element} data-shared-border-cell="">
      <button type="button" disabled={entry.category === "houses" && !row.asset} onClick={() => add(row)} title={t("playground.add", { title })} className="flex min-h-11 w-full items-center gap-double border-0 bg-transparent px-single text-left text-xs hover:bg-hover-interactive-fill">
        <span aria-hidden="true" className="h-10 w-12 shrink-0 overflow-hidden"><RowPreview row={row} viewpoint={viewpoint} compact /></span>
        <span className="min-w-0 flex-1 break-words font-medium">{title}</span>
        <span className="shrink-0 font-mono text-muted-foreground">{length(entry.heightM, language)}</span>
      </button>
    </li>
  );
}

/** 🔭️ The playgrounds page; indexed placed assets hydrate before any synchronous stage or worker sees them. */
export function PlaygroundPage(props: { readonly view: PaneView }): ReactElement {
  const { language } = useArchive();
  const { playground } = useLocal();
  const { rows } = useRows();
  const placed = new Set(playground.placements.map((placement) => placement.asset));
  const partial = rows.flatMap((row) => row.asset !== undefined && placed.has(row.entry.id) && isIndexedAsset(row.asset) && !assetVolumesReady(row.asset, authoredScales(row.asset.volumes)) ? [row.asset] : []);
  if (partial.length > 0 && !props.view.opened && !props.view.revealed) return <div data-playground-pending="" />;
  return partial.reduceRight<ReactElement>((child, asset) => <AssetVolumesGate key={asset.id} asset={asset} scales={authoredScales(asset.volumes)} language={language}>{child}</AssetVolumesGate>, <PlaygroundContent {...props} />);
}

/** 🧪️ The playground with complete placed assets. */
function PlaygroundContent(props: { readonly view: PaneView }): ReactElement {
  const { view } = props;
  const { t, language, store, ambient, reducedMotion, catalog } = useArchive();
  const { playground: pg, preferences, linkedRecovery } = useLocal();
  const snapshot = useRows();
  const { rows } = snapshot;
  const address = useAddress();
  const tab: PlaygroundTab = view.opened && address.route.page === "playground" ? (address.route.tab ?? "section") : "section";
  const viewpoint: PlanarViewpoint = tab === "plan" ? "plan" : pg.viewpoint;
  const [attach, size] = useSize({ width: 1000, height: 600 });
  const stageElement = useRef<HTMLDivElement | null>(null);
  const cancelDrag = useRef<(() => void) | null>(null);
  const pendingScroll = useRef<{ node: HTMLElement; x: number; y: number } | null>(null);
  const attachStage = useCallback((node: HTMLDivElement | null) => { stageElement.current = node; attach(node); }, [attach]);
  const [selected, setSelected] = useState<string | null>(null);
  const [exportFormat, setExportFormat] = useState<PlanarFormat>("svg");
  const [exportDpi, setExportDpi] = useState(DEFAULT_DPI);
  const [exportFps, setExportFps] = useState(DEFAULT_EXPORT_FPS);
  const [fromPlayhead, setFromPlayhead] = useState(true);
  const [exportStart, setExportStart] = useState(0);
  const [exportEnd, setExportEnd] = useState<number | null>(null);
  const [dwg, setDwg] = useState<Awaited<ReturnType<typeof dwgAvailability>> | null>(null);
  useEffect(() => { if (exportFormat !== "dwg" || dwg !== null) return; let live = true; void dwgAvailability().then((result) => { if (live) setDwg(result); }); return () => { live = false; }; }, [exportFormat, dwg]);
  const [air, setAir] = useState<AirView>(DEFAULT_AIR);
  const [zoom, setZoom] = useState<"fit" | number>(() => {
    const value = Number(address.params.get("pz"));
    return view.opened && Number.isFinite(value) && value > 0 ? Math.min(value, 64) : "fit";
  });
  useEffect(() => {
    if (!view.opened) return;
    const params = new URLSearchParams(window.location.hash.split("?")[1] ?? "");
    const wanted = zoom === "fit" || tab === "model" ? null : String(Number(zoom.toFixed(3)));
    if (params.get("pz") === wanted) return;
    if (wanted === null) params.delete("pz");
    else params.set("pz", wanted);
    navigate({ page: "playground", tab }, params, true);
  }, [zoom, view.opened, tab]);
  const [reaction, setReaction] = useState<Reaction | null>(null);
  const [message, setMessage] = useState("");
  const [search, setSearch] = useState("");
  const [category, setCategory] = useState<CategoryId | "">("");
  const [palettePage, setPalettePage] = useState(0);
  const [visiblePalette, setVisiblePalette] = useState<ReadonlySet<string>>(() => new Set());
  const paletteVisibility = useCallback((id: string, visible: boolean): void => {
    setVisiblePalette((previous) => {
      if (previous.has(id) === visible) return previous;
      const next = new Set(previous);
      if (visible) next.add(id);
      else next.delete(id);
      return next;
    });
  }, []);
  const [dismissed, setDismissed] = useState("");
  const [link, setLink] = useState<{ readonly href: string; readonly copied: boolean } | null>(null);
  const [job, setJob] = useState<{ readonly done: number; readonly total: number; readonly controller: AbortController } | null>(null);
  const exportJob = useRef<AbortController | null>(null);
  const [outcome, setOutcome] = useState<{ readonly kind: "done" | "cancelled" | "error"; readonly text: string } | null>(null);
  const playful = preferences.playful && !reducedMotion;
  const byId = useMemo(() => new Map(rows.map((row) => [row.entry.id, row])), [rows]);
  const authoredAssets = useMemo(() => new Map<string, Asset | undefined>(pg.placements.map((placement) => [placement.asset, byId.get(placement.asset)?.asset])), [pg.placements, byId]);
  const { assets, pending: seasoning } = useSeasonedAssets(authoredAssets);
  const readyAssets = useMemo(() => new Map(pg.placements.flatMap((placement) => (assets.get(placement.asset) === undefined ? [] : [[placement.asset, assets.get(placement.asset)!] as const]))), [pg.placements, assets]);
  const [conditions] = useConditions();
  const season = conditions !== null && [...readyAssets.values()].some((asset) => originOf(asset) !== undefined) ? seasonLabel(conditions) : undefined;
  const palette = useMemo(() => rows.filter((row) => matches(row, { ...NO_FILTERS, q: search, categories: category === "" ? [] : [category] })), [rows, search, category]);
  const page = Math.min(palettePage, Math.max(0, Math.ceil(palette.length / ASSETS_PER_PAGE) - 1));
  const start = page * ASSETS_PER_PAGE;
  const pageRows = palette.slice(start, start + ASSETS_PER_PAGE);
  const requested = new Set(pg.placements.map((placement) => placement.asset));
  const paletteRequested = pageRows.filter(({ entry }) => visiblePalette.has(entry.id) && !requested.has(entry.id)).map(({ entry }) => entry.id);
  const placedLoading = useSelectedAssets(catalog, view.opened || view.revealed || address.route.page === "overview", [...requested]);
  const paletteLoading = useSelectedAssets(catalog, view.opened, paletteRequested);
  const everything = {
    busy: placedLoading.busy || paletteLoading.busy,
    cancelled: placedLoading.cancelled || paletteLoading.cancelled,
    done: placedLoading.done + paletteLoading.done,
    total: placedLoading.total + paletteLoading.total,
    cancel: () => { placedLoading.cancel(); paletteLoading.cancel(); },
    retry: () => { placedLoading.retry(); paletteLoading.retry(); },
  };
  const { renditions, styles: registry } = useCatalog(catalog);
  const placedEntries = useMemo(() => [...new Set(pg.placements.map((placement) => placement.asset))].flatMap((id) => (byId.get(id) === undefined ? [] : [byId.get(id)!.entry])), [pg.placements, byId]);
  const styleViewpoint = tab === "model" ? "model" : viewpoint;
  const styleLoading = usePlacedStyleLoading(catalog, placedEntries, view.opened && isStyled(pg.view) ? pg.style : undefined);
  const authoredStylings = useMemo(() => new Map<string, Styling>(placedEntries.flatMap((entry) => {
    const rendition = renditions[renditionKey(entry.id, pg.style)];
    const styling = stylingOf(registry, pg.style, rendition);
    return styling && styleUnavailable({ style: pg.style, view: pg.view, viewpoint: styleViewpoint, scale: pg.scale, listed: entry.styles, ...(rendition && { rendition }) }) === null ? [[entry.id, styling] as const] : [];
  })), [placedEntries, renditions, registry, pg.style, pg.scale, pg.view, styleViewpoint]);
  const stylings = useMemo(() => seasonedStylings(assets, authoredStylings), [assets, authoredStylings]);
  const unstyled = pg.style === "realistic" || !isStyled(pg.view) ? 0 : pg.placements.filter((placement) => assets.get(placement.asset) !== undefined && !stylings.has(placement.asset)).length;
  const styleOffered = (style: (typeof STYLES)[number]) => {
    const request = { style, view: pg.view, viewpoint: styleViewpoint, scale: pg.scale };
    const reasons = placedEntries.map((entry) => {
      const rendition = renditions[renditionKey(entry.id, style)];
      return styleUnavailable({ ...request, listed: entry.styles, ...(rendition && { rendition }) });
    });
    return reasons.includes(null) ? null : reasons[0] ?? styleUnavailable({ ...request, listed: STYLES });
  };
  const timelineS = useMemo(() => timelineLengthS(pg.placements.map((placement) => {
    const asset = readyAssets.get(placement.asset);
    const automatic = placement.autoTiming && (placement.path?.length ?? 0) > 0;
    const durationS = automatic ? routeDuration(asset, placement, 0) : placement.durationS;
    return { ...placement, durationS, clipS: asset === undefined ? 0 : clipDurationS(asset, placement.pick) };
  }), pg.timelineS), [pg.placements, pg.timelineS, readyAssets]);
  const clock = useMemo(() => new StaffageClock({ fps: 30, durationS: 1, loop: true, playing: false, reducedMotion, drawBudgetMs: 5 }), []);
  useEffect(() => clock.setDuration(timelineS), [clock, timelineS]);
  useEffect(() => {
    if (view.opened && !reducedMotion) clock.play();
    return () => clock.pause();
  }, [clock, view.opened, reducedMotion]);
  const current = useCallback(() => store.getSnapshot().playground, [store]);
  const history = useHistory(current, useCallback((next: Playground, expected: Playground) => {
    const state = store.getSnapshot(), recovery = state.linkedRecovery;
    if (recovery && !recovery.undone && samePlayground(next, recovery.before)) store.dispatch({ type: "linked-playground-undone", expected: state.playground });
    else if (recovery && recovery.undone && samePlayground(next, recovery.after)) store.dispatch({ type: "linked-playground-redone", expected: state.playground });
    else store.dispatch({ type: "playground-replaced", playground: next, expected });
  }, [store]));
  const durableUndo = linkedRecovery !== undefined && !linkedRecovery.undone && samePlayground(pg, linkedRecovery.after);
  const durableRedo = linkedRecovery !== undefined && linkedRecovery.undone && samePlayground(pg, linkedRecovery.before);
  const offerRecovery = linkedRecovery !== undefined && !linkedRecovery.undone && !durableUndo;
  const say = (text: string): void => setMessage(text);
  const k = mmPerMetre({ denominator: pg.scale });
  const { ground, tallestM, belowM } = useMemo(() => {
    let tallestM = MIN_HEIGHT_M, belowM = 0, lengthM = pg.lengthM, depthM = pg.depthM;
    for (const placement of pg.placements) {
      const asset = readyAssets.get(placement.asset);
      if (!asset?.building) {
        tallestM = Math.max(tallestM, asset?.dimensions.heightM ?? 0);
        continue;
      }
      const site = siteOf(asset);
      tallestM = Math.max(tallestM, site.maxY);
      belowM = Math.max(belowM, -site.minY);
      lengthM = Math.max(lengthM, placement.xM + (placement.mirrored ? -site.minX : site.maxX));
      depthM = Math.max(depthM, 2 * (Math.abs(placement.zM) + site.radius));
    }
    return { ground: { ...pg, lengthM, depthM }, tallestM, belowM };
  }, [pg, readyAssets]);
  const { acrossM, downM } = extentM(viewpoint, ground);
  const heightForFit = size.height - GROUND_GAP_PX + PAD_PX;
  const zoomFit = Math.min(fitZoomOf(size.width, acrossM, k, CSS_PX_PER_MM), fitZoomOf(heightForFit, viewpoint === "plan" ? downM : tallestM + belowM, k, CSS_PX_PER_MM));
  const zoomValue = zoom === "fit" ? zoomFit : zoom;
  const currentZoom = useRef(zoomValue);
  currentZoom.current = zoomValue;
  useLayoutEffect(() => {
    const pending = pendingScroll.current;
    if (pending) {
      pending.node.scrollLeft = pending.x;
      pending.node.scrollTop = pending.y;
      pendingScroll.current = null;
    }
  }, [zoomValue]);
  useEffect(() => {
    const node = stageElement.current?.querySelector<HTMLElement>('[role="region"]');
    if (!node || !view.opened || tab === "model") return;
    const points = new Map<number, { x: number; y: number }>();
    let drag: { x: number; y: number; left: number; top: number } | null = null;
    let pinch: { distance: number; zoom: number } | null = null;
    const zoomAt = (value: number, x: number, y: number): void => {
      const next = Math.max(0.05, Math.min(64, value));
      const rect = node.getBoundingClientRect();
      const localX = x - rect.left;
      const localY = y - rect.top;
      const ratio = next / currentZoom.current;
      pendingScroll.current = { node, x: (node.scrollLeft + localX - PAD_PX) * ratio + PAD_PX - localX, y: (node.scrollTop + localY - PAD_PX) * ratio + PAD_PX - localY };
      setZoom(next);
    };
    const wheel = (event: WheelEvent): void => {
      event.preventDefault();
      zoomAt(currentZoom.current * Math.exp(-event.deltaY * 0.0015), event.clientX, event.clientY);
    };
    const down = (event: PointerEvent): void => {
      const target = event.target;
      if (event.button !== 0 || !(target instanceof Element) || target.closest("[data-selection-actions], [data-path-surface], [data-waypoint], input")) return;
      const placement = target.closest("[data-placement]");
      if (placement && event.pointerType !== "touch") return;
      points.set(event.pointerId, { x: event.clientX, y: event.clientY });
      if (points.size === 1 && placement) return;
      if (points.size > 1) {
        cancelDrag.current?.();
        event.stopPropagation();
      }
      for (const id of points.keys()) node.setPointerCapture?.(id);
      if (points.size === 1) drag = { x: event.clientX, y: event.clientY, left: node.scrollLeft, top: node.scrollTop };
      if (points.size === 2) {
        const [a, b] = [...points.values()];
        pinch = { distance: Math.hypot(a.x - b.x, a.y - b.y), zoom: currentZoom.current };
        drag = null;
      }
    };
    const move = (event: PointerEvent): void => {
      if (!points.has(event.pointerId)) return;
      points.set(event.pointerId, { x: event.clientX, y: event.clientY });
      if (pinch && points.size === 2) {
        const [a, b] = [...points.values()];
        zoomAt(pinch.zoom * Math.hypot(a.x - b.x, a.y - b.y) / Math.max(1, pinch.distance), (a.x + b.x) / 2, (a.y + b.y) / 2);
      } else if (drag) {
        node.scrollLeft = drag.left - (event.clientX - drag.x);
        node.scrollTop = drag.top - (event.clientY - drag.y);
      }
    };
    const up = (event: PointerEvent): void => { points.delete(event.pointerId); drag = null; pinch = null; };
    node.addEventListener("wheel", wheel, { passive: false });
    node.addEventListener("pointerdown", down);
    node.addEventListener("pointermove", move);
    node.addEventListener("pointerup", up);
    node.addEventListener("pointercancel", up);
    return () => {
      node.removeEventListener("wheel", wheel);
      node.removeEventListener("pointerdown", down);
      node.removeEventListener("pointermove", move);
      node.removeEventListener("pointerup", up);
      node.removeEventListener("pointercancel", up);
    };
  }, [tab, view.opened]);
  const pxPerMm = CSS_PX_PER_MM * zoomValue;
  const metrePx = k * pxPerMm;
  const sizes = { pxPerMm, metrePx, ...stageGeometry(viewpoint, ground, tallestM, metrePx, belowM) };
  const surface = effectiveBackground(pg.view, pg.background);
  const mismatch = (DARK_VIEWS.includes(pg.view) && pg.background === "light") || (!DARK_VIEWS.includes(pg.view) && pg.background === "dark");
  const linked = view.opened && address.route.page === "playground" ? playgroundFromParams(address.params) : null;
  const offered = linked !== null && !sameComposition(linked, pg) && dismissed !== address.hash;
  const selectedPlacement = pg.placements.find((placement) => placement.id === selected) ?? null;
  const thermal = pg.view === "thermal";
  const flowTheme = surface === "dark" ? "dark" : "light";
  const airPlacement = [selectedPlacement, ...pg.placements].find((placement) => placement !== null && readyAssets.has(placement.asset) && flowsIn(readyAssets.get(placement.asset)!, pg.view)) ?? null;
  const airAsset = airPlacement === null ? undefined : readyAssets.get(airPlacement.asset);
  const titleOf = (id: string): string => byId.get(id)?.entry.title[language] ?? id;
  const mirrorAllowed = tab === "plan" || (tab === "section" && pg.viewpoint === "elevation");
  const act = (event: Parameters<typeof store.dispatch>[0], text: string): void => {
    const finish = history.record();
    store.dispatch(event);
    finish();
    say(text);
  };
  const config = (patch: Partial<Pick<Playground, "scale" | "view" | "viewpoint" | "camera" | "style" | "background" | "lengthM" | "depthM" | "timelineS">>): void => act({ type: "playground-configured", patch }, t("playground.said.configured"));
  const react = (id: string): void => setReaction((previous) => ({ id, token: (previous?.token ?? 0) + 1 }));
  const add = (row: Row): void => {
    const span = footprint(row);
    const placement: Placement = { id: newId(), asset: row.entry.id, xM: nextX(pg, byId, span), pick: null, offsetS: 0, mirrored: false, zM: 0, yawDeg: 0, ...TRACK_DEFAULTS };
    const patch = fitGround(pg, placement.xM + span.maxX + 0.5, [span.radius * 2]);
    if (patch !== null) config(patch);
    act({ type: "placement-added", placement }, t("playground.said.added", { title: row.entry.title[language] }));
    setSelected(placement.id);
    react(placement.id);
  };
  const change = (id: string, patch: Partial<Omit<Placement, "id">>, text: string): void => act({ type: "placement-changed", id, patch }, text);
  const move = (placement: Placement, position: Partial<Point>, origin: Point = placement, dropped = false): void => {
    const moved = translateRoute(placement, {
      xM: placement.xM + (position.xM ?? origin.xM) - origin.xM,
      zM: placement.zM + (position.zM ?? origin.zM) - origin.zM,
    }, pg);
    const title = titleOf(placement.asset);
    const x = formatNumber(origin.xM + moved.xM - placement.xM, 2, language);
    const z = formatNumber(origin.zM + moved.zM - placement.zM, 2, language);
    const message = position.xM === undefined ? t("playground.said.lateral", { title, z })
      : dropped && position.zM !== undefined ? t("playground.said.droppedPlan", { title, x, z })
      : t(dropped ? "playground.said.dropped" : "playground.said.moved", { title, x });
    if (moved.xM === placement.xM && moved.zM === placement.zM) { say(message); return; }
    change(placement.id, moved, message);
    if (dropped) react(placement.id);
  };
  const select = (step: -1 | 1, from: string): void => {
    const index = pg.placements.findIndex((placement) => placement.id === from);
    const target = pg.placements[(index + step + pg.placements.length) % pg.placements.length];
    if (target === undefined) return;
    setSelected(target.id);
    document.querySelector<HTMLElement>(`[data-placement="${target.id}"]`)?.focus();
  };
  const remove = (id: string, focusStage = true): void => {
    const index = pg.placements.findIndex((placement) => placement.id === id);
    const after = pg.placements.filter((placement) => placement.id !== id);
    act({ type: "placement-removed", id }, t("playground.said.removed", { title: titleOf(pg.placements[index]?.asset ?? id) }));
    const neighbour = after[Math.min(index, after.length - 1)];
    setSelected(neighbour?.id ?? null);
    if (focusStage && neighbour !== undefined) setTimeout(() => document.querySelector<HTMLElement>(`[data-placement="${neighbour.id}"]`)?.focus(), 0);
  };
  const duplicate = (id: string): string => {
    const newOne = newId();
    act({ type: "placement-duplicated", id, newId: newOne }, t("playground.said.duplicated", { title: titleOf(pg.placements.find((placement) => placement.id === id)?.asset ?? id) }));
    setSelected(newOne);
    react(newOne);
    return newOne;
  };
  const onKey = (placement: Placement) => (event: ReactKeyboardEvent): void => {
    const action = keyAction(event);
    if (action === null) return;
    event.preventDefault();
    event.stopPropagation();
    if (action.kind === "move") {
      move(placement, { xM: snap(placement.xM + action.deltaM, Math.abs(action.deltaM) < 0.05 ? 0.01 : 0.05) });
    } else if (action.kind === "to") {
      move(placement, { xM: action.end === "start" ? 0 : pg.lengthM });
    } else if (action.kind === "lateral") {
      move(placement, { zM: snap(placement.zM + action.deltaM, Math.abs(action.deltaM) < 0.05 ? 0.01 : 0.05) });
    } else if (action.kind === "yaw") {
      const yawDeg = wrapYaw(placement.yawDeg + action.deltaDeg);
      change(placement.id, { yawDeg }, t("playground.said.turned", { title: titleOf(placement.asset), yaw: formatNumber(yawDeg, 0, language) }));
    } else if (action.kind === "remove") remove(placement.id);
    else if (action.kind === "duplicate") duplicate(placement.id);
    else select(action.step, placement.id);
  };
  const onDrop = (placement: Placement, position: Partial<Point>, origin: Point): void => move(placement, position, origin, true);
  const copyLink = async (): Promise<void> => {
    const href = new URL(formatAddress({ page: "playground", tab }, playgroundToParams(pg)), window.location.href).href;
    try {
      await navigator.clipboard.writeText(href);
      setLink({ href, copied: true });
    } catch {
      setLink({ href, copied: false });
    }
  };
  const unavailableFormat = (format: PlanarFormat, rasterising?: boolean): string | undefined => {
    if ((format === "dxf" || format === "dwg") && pg.view === "thermal") return t("playground.export.cadThermal");
    if ((format === "png" || isFrameExport(format)) && !(rasterising ?? canRasterise())) return t("playground.export.rasterUnavailable");
    if (format === "webm" && recorderMimes("webm").length === 0) return t("playground.export.webmUnavailable");
    if (format === "dwg" && dwg && !dwg.available) return dwg.reason[language];
  };
  const unplaceable = pg.placements.filter((placement) => assets.get(placement.asset) === undefined);
  const canExport = tab !== "model" && pg.placements.length > 0 && unplaceable.length === 0 && job === null && !seasoning;
  const formatOptions = PLANAR_FORMATS.map((value) => ({ value, label: value === "png-sequence" ? t("detail.format.png-sequence") : value === "webm" ? "WebM" : value.toUpperCase() }));
  const quickFormats = () => {
    const rasterising = canRasterise();
    return formatOptions.map(({ value, label }) => ({ label, unavailable: unavailableFormat(value, rasterising), run: () => void runExport(value, true) }));
  };
  const runExport = async (format: PlanarFormat, quick = false): Promise<void> => {
    if (exportJob.current !== null || !canExport) return;
    const controller = new AbortController();
    exportJob.current = controller;
    setOutcome(null);
    setJob({ done: 0, total: pg.placements.length, controller });
    try {
      const composition = { placements: pg.placements, assets: readyAssets, scale: pg.scale, view: pg.view, style: pg.style, stylings, viewpoint, background: surface, lengthM: ground.lengthM, depthM: ground.depthM, language, timeS: clock.state.frame / clock.state.fps, timelineS, title: season === undefined ? t("playground.title") : `${t("playground.title")} · ${season.text[language]}` };
      const control = { signal: controller.signal, progress: (done: number, total: number) => { if (exportJob.current === controller) setJob({ done, total, controller }); } };
      const filename = seasonedName(`staffage-playground_${viewpoint}_${pg.view}_1-${pg.scale}.${format === "png-sequence" ? "zip" : format}`, season);
      let size: number;
      const pixelsPerMm = Math.min(1200, Math.max(36, quick ? DEFAULT_DPI : exportDpi)) / 25.4;
      if (isFrameExport(format)) {
        const { exportPlanarAnimation } = await import("./📤️export/🎞️animation/🟦️.ts");
        const result = await exportPlanarAnimation(composition, format, { fps: quick ? DEFAULT_EXPORT_FPS : Math.max(1, Math.min(120, Math.round(exportFps))), pixelsPerMm, startS: quick ? 0 : fromPlayhead ? composition.timeS : exportStart, endS: quick ? timelineS : exportEnd ?? timelineS, control });
        controller.signal.throwIfAborted();
        size = result.blob.size;
        downloadBlob(filename, result.blob);
      } else if (format === "pdf") {
        const blob = await exportCompositionPdf(composition, control);
        controller.signal.throwIfAborted();
        size = blob.size;
        downloadBlob(filename, blob);
      } else if (format === "dxf" || format === "dwg") {
        const { exportPlanarCad } = await import("./📤️export/📐️cad/🟦️.ts");
        const blob = await exportPlanarCad(composition, format, control);
        controller.signal.throwIfAborted();
        size = blob.size;
        downloadBlob(filename, blob);
      } else {
        const svg = await exportComposition(composition, control);
        size = new TextEncoder().encode(svg).length;
        if (format === "png") {
          const dimensions = compositionRasterSize(svg, pixelsPerMm);
          const bytes = await browserRasteriser(svg, dimensions.widthPx, dimensions.heightPx, controller.signal);
          controller.signal.throwIfAborted();
          size = bytes.length;
          downloadBlob(filename, new Blob([bytes as BlobPart], { type: "image/png" }));
        } else downloadText(filename, svg);
      }
      setOutcome({ kind: "done", text: t("playground.export.done", { filename, kb: Math.max(1, Math.round(size / 1024)) }) });
    } catch (error) {
      setOutcome(controller.signal.aborted ? { kind: "cancelled", text: t("playground.export.cancelled") } : { kind: "error", text: t("playground.export.failed", { reason: error instanceof DwgUnavailableError ? error.reason[language] : error instanceof Error ? error.message : String(error) }) });
    } finally {
      exportJob.current = null;
      setJob(null);
    }
  };
  useEffect(() => () => exportJob.current?.abort(), []);
  const interactive = view.opened;
  const catalogBusy = everything.busy || snapshot.manifestState === "loading" || Object.values(snapshot.categories).some((category) => category.state === "loading");
  const tabLink = (next: PlaygroundTab): string => formatAddress({ page: "playground", tab: next }, new URLSearchParams(next === "model" || zoom === "fit" ? "" : { pz: String(Number((zoom as number).toFixed(3))) }));
  return (
    <PageFrame
      page="playground"
      wide
      title={t("playground.title")}
      {...(interactive ? { resultsLabel: t("playground.title") } : {})}
      actions={interactive ? (
        <span className="flex flex-wrap">
          <Button grouped icon="link" onClick={() => void copyLink()}>{t("playground.copyLink")}</Button>
          <Button grouped icon="file-image" title={t(tab === "model" ? "playground.exportNote3d" : "playground.exportNote", { scale: pg.scale })} variant="primary" disabled={!canExport} onClick={() => void runExport("svg", true)}>{t("playground.exportSvg")}</Button>
          {tab === "model" ? null : <QuickExportMenu label={t("action.quickExportFormats")} disabled={!canExport} actions={quickFormats} />}
        </span>
      ) : undefined}
      tools={interactive ? (
        <Column>
          <SeasonPanel wide dense />
          {link === null ? null : link.copied ? <Cell role="status"><span className="text-xs">{t("playground.copied")}</span></Cell> : (
            <>
              <Notice kind="unsupported" compact title={t("playground.copyFailed.title")} />
              <Bar><TextField readOnly label={t("playground.copyFailed.field")} value={link.href} onChange={() => undefined} inputRef={(element) => element?.select()} /></Bar>
            </>
          )}
          {job === null ? null : <ProgressNotice label={t("playground.export.progress")} done={job.done} total={job.total} cancelLabel={t("action.cancel")} onCancel={() => job.controller.abort()} />}
          {outcome === null ? null : <Notice kind={outcome.kind === "error" ? "error" : "info"} compact title={outcome.text} />}
          {tab === "model" ? null : <details data-shared-border-cell="">
            <summary className="cursor-pointer px-double py-single text-sm font-medium">{t("playground.export.options")}</summary>
            <Bar wrap>
              <SelectField label={t("playground.export.format")} value={exportFormat} onChange={setExportFormat} options={formatOptions} />
              {["png", "webm", "mp4", "png-sequence"].includes(exportFormat) ? <NumberField label={t("playground.export.resolution")} unit="dpi" value={exportDpi} min={36} max={1200} step={1} onChange={(value) => value !== null && setExportDpi(value)} /> : null}
              {["webm", "mp4", "png-sequence"].includes(exportFormat) ? <>
                <NumberField label={language === "de" ? "Bildrate" : "Frame rate"} unit="fps" value={exportFps} min={1} max={120} step={1} onChange={(value) => value !== null && setExportFps(value)} />
                <CheckField label={language === "de" ? "Ab Abspielposition" : "From playhead"} checked={fromPlayhead} onChange={setFromPlayhead} />
                {!fromPlayhead ? <NumberField label={language === "de" ? "Beginn" : "Start"} unit="s" value={exportStart} min={0} max={timelineS} step={0.1} onChange={(value) => value !== null && setExportStart(value)} /> : null}
                <NumberField label={language === "de" ? "Ende" : "End"} unit="s" value={exportEnd ?? timelineS} min={0} max={timelineS} step={0.1} onChange={setExportEnd} />
              </> : null}
              <Button grouped disabled={!canExport || unavailableFormat(exportFormat) !== undefined || (exportFormat === "dwg" && dwg === null)} onClick={() => void runExport(exportFormat)}>{t("playground.export.run")}</Button>
            </Bar>
            {exportFormat === "png" ? <Note>{t("playground.export.rasterLimit")}</Note> : null}
            {(exportFormat === "webm" || exportFormat === "mp4") ? <Note>{language === "de" ? "Video wird mit der Bildrate aufgenommen; Transparenz und exakte Bildabstände hängen vom Browser ab. MP4 ohne Browser-Encoder kann große Dateien erzeugen." : "Video is recorded at the selected frame rate; transparency and exact frame timing depend on the browser. MP4 without a browser encoder can produce large files."}</Note> : null}
            {["png", "webm", "mp4", "png-sequence"].includes(exportFormat) && !canRasterise() ? <Notice kind="unsupported" compact title={t("playground.export.noCanvas")} /> : null}
            {exportFormat === "webm" && recorderMimes("webm").length === 0 ? <Notice kind="unsupported" compact title={language === "de" ? "Dieses Videoformat wird von diesem Browser nicht unterstützt." : "This browser cannot record this video format."} /> : null}
            {exportFormat === "dwg" && dwg !== null && !dwg.available ? <Notice kind="unavailable" compact title={t("detail.export.unavailableTitle")}>{dwg.reason[language]}</Notice> : null}
            {(exportFormat === "dwg" || exportFormat === "dxf") && pg.view === "thermal" ? <Notice kind="unavailable" compact title={t("playground.export.cadThermal")} /> : null}
          </details>}
          <p role="status" aria-live="polite" className="sr-only">{message}</p>
          <Bar below="never" wrap as="nav" aria-label={t("playground.tabs")}>
            {PLAYGROUND_TABS.map((next) => (
              <ButtonLink key={next} grouped href={tabLink(next)} icon={TAB_ICONS[next]} variant={tab === next ? "primary" : "default"} aria-current={tab === next ? "page" : undefined} data-tab={next} {...(next === "model" && tab !== next && { preloadKey: "model:playground" })}>{t(`playground.tab.${next}`)}</ButtonLink>
            ))}
          </Bar>
          <details data-shared-border-cell="">
            <summary className="cursor-pointer px-double py-single text-sm font-medium">{t("playground.settings")}</summary>
            <Note>{t("playground.lede")}</Note>
            <Bar below="never" wrap>
              <DrawingScaleField inline scale={pg.scale} onChange={(scale) => config({ scale })} />
              {tab === "section" ? <ViewpointSelector inline value={pg.viewpoint} language={language} choices={SECTION_VIEWPOINTS} onChange={(choice) => isViewpoint(choice) && (SECTION_VIEWPOINTS as readonly string[]).includes(choice) && config({ viewpoint: choice as SectionViewpoint })} /> : null}
              <SelectField label={t("playground.view")} value={pg.view} onChange={(next: View) => config({ view: next })} options={VIEWS.map((v) => ({ value: v, label: t(`playground.view.${v}`) }))} />
              <Segmented inline label={t("style.label")} value={pg.style} onChange={(style) => config({ style })} options={STYLES.map((candidate) => {
                const why = styleOffered(candidate);
                const name = styleName(t, candidate);
                return { value: candidate, label: name, title: name, ...(why === null ? {} : { unavailable: styleReason(t, name, pg.scale, why) }) };
              })} />
              <Segmented className="max-w-full" label={t("playground.background")} value={pg.background} onChange={(background) => config({ background })} options={BACKGROUNDS.map((b) => ({ value: b, label: t(`playground.background.${b}`) }))} />
              <NumberField label={t("playground.length")} unit="m" value={pg.lengthM} min={4} max={MAX_GROUND_M} step={1} onChange={(lengthM) => lengthM !== null && lengthM >= 4 && lengthM <= MAX_GROUND_M && config({ lengthM })} className="lg:max-w-40" />
              <NumberField label={t("playground.depth")} unit="m" value={pg.depthM} min={2} max={MAX_GROUND_M} step={1} onChange={(depthM) => depthM !== null && depthM >= 2 && depthM <= MAX_GROUND_M && config({ depthM })} className="lg:max-w-40" />
            </Bar>
          </details>
          {tab === "model" ? null : (
            <Bar below="never" wrap>
              <CheckField label={t("playground.printSize")} checked={zoom === 1} onChange={(on) => setZoom(on ? 1 : "fit")} />
              <Button grouped icon="minus" aria-label={t("viewer.zoomOut")} onClick={() => setZoom(Math.max(0.05, zoomValue / 1.25))} />
              <Button grouped icon="plus" aria-label={t("viewer.zoomIn")} onClick={() => setZoom(Math.min(64, zoomValue * 1.25))} />
              <Button grouped onClick={() => setZoom("fit")} aria-pressed={zoom === "fit"} icon="maximize-2">{t("playground.fit")}</Button>
              <Cell className="flex-1 py-single"><span className="font-mono text-xs text-muted-foreground">{t("playground.zoomNow", { percent: Math.round(zoomValue * 100) })}</span></Cell>
            </Bar>
          )}
          {thermal ? (
            <details data-shared-border-cell="" data-playground-air="">
              <summary className="cursor-pointer px-double py-single text-sm font-medium">{t("playground.air")}</summary>
              {airAsset === undefined || airPlacement === null ? <Note>{t("flow.none")}</Note> : (
                <>
                  <Note>{t("playground.airFor", { title: titleOf(airPlacement.asset) })}</Note>
                  <FlowControls asset={airAsset} air={air} onChange={(patch) => setAir((before) => ({ ...before, ...patch }))} t={t} language={language} thermal flowable dial={{ view: tab === "model" ? "axonometric" : viewpoint, name: tab === "model" ? t("playground.tab.model") : VIEWPOINT_NAMES[viewpoint][language] }} open={{ environment: false, wind: true }} />
                </>
              )}
            </details>
          ) : null}
        </Column>
      ) : undefined}
    >
      {offered ? (
        <Notice kind="info" title={t("playground.linked.title", { count: linked.placements.length })} actions={<><Button variant="primary" onClick={() => { history.clear(); store.dispatch({ type: "linked-playground-accepted", playground: linked }); say(t("playground.said.linked")); }}>{t("playground.linked.use")}</Button><Button onClick={() => setDismissed(address.hash)}>{t("playground.linked.keep")}</Button></>}>
          {t("playground.linked.body")}
        </Notice>
      ) : null}
      {view.opened && history.blocked && !durableUndo && !durableRedo ? <Notice kind="info" compact title={t("playground.history.conflict")} /> : null}
      {view.opened && offerRecovery ? <Notice kind="info" title={t("playground.recovery.title")} actions={<Button onClick={() => { history.clear(); store.dispatch({ type: "linked-playground-recovered", expected: store.getSnapshot().playground }); say(t("playground.recovery.requested")); }}>{t("playground.recovery.replace")}</Button>}>{t("playground.recovery.body")}</Notice> : null}
      {view.opened ? addressProblems(address.params, "playground", tab).map((problem) => <Notice key={problem.en} kind="info" compact title={problem[language]} />) : null}
      {interactive && styleLoading.busy ? <ProgressNotice label={t("style.loadingProgress")} done={styleLoading.done} total={styleLoading.total} cancelLabel={t("action.cancel")} onCancel={styleLoading.cancel} /> : null}
      {interactive && styleLoading.cancelled ? <Button onClick={styleLoading.retry} icon="rotate-cw">{t("action.retry")}</Button> : null}
      {interactive && unstyled > 0 && !styleLoading.busy && !styleLoading.cancelled ? <Notice kind="info" compact title={t("playground.styleFallback", { count: unstyled, name: styleName(t, pg.style), scale: pg.scale })} /> : null}
      {!mirrorAllowed && pg.placements.some((placement) => placement.mirrored) ? <Notice kind="info" compact title={t("playground.mirroredIgnored", { count: pg.placements.filter((placement) => placement.mirrored).length })} /> : null}
      {mismatch && interactive && tab !== "model" ? <Notice kind="info" compact title={t("playground.contrast.title")}>{t("playground.contrast.body")}</Notice> : null}
      <Bar below="never" className={interactive ? "staffage-playground-workspace" : "items-stretch"}>
        <Column className="min-w-0 flex-1">
          {tab === "model" && interactive ? (
            <div className="relative" data-surface={surface} data-stage="model">
              <SpatialPlayground placements={pg.placements} assets={readyAssets} {...(season && { season })} pending={seasoning} scale={pg.scale} view={pg.view} style={pg.style} stylings={stylings} camera={pg.camera} surface={SURFACE_COLOUR[surface]} language={language} clock={clock} timelineS={timelineS} air={thermal ? air : null} flowTheme={flowTheme} reducedMotion={reducedMotion} selected={selected} onSelect={setSelected} onDuplicate={duplicate} onRemove={remove} ground={{ lengthM: pg.lengthM, depthM: pg.depthM }} onPath={(placement, path) => change(placement.id, { path }, language === "de" ? "Wegpunkt geändert" : "Waypoint changed")} onAddWaypoint={(placement, point) => { const current = store.getSnapshot().playground.placements.find((item) => item.id === placement.id); if (current !== undefined) change(current.id, appendWaypoint(current, readyAssets.get(current.asset), point), t("playground.path.added")); }} onCamera={(camera) => camera !== pg.camera && config({ camera })} />
            </div>
          ) : (
            <div ref={attachStage} data-shared-border-cell="" data-border-probe-art="" data-staffage-scroll-parent="" className={cn("relative min-h-40", SURFACE[surface])} data-surface={surface} data-stage={tab}>
              <ScrollPane role="region" aria-label={t(`playground.tab.${tab}`)} tabIndex={interactive ? undefined : -1} className="absolute inset-0 overflow-auto overscroll-contain touch-none">
                <PlanarStage cancelDrag={cancelDrag} pg={ground} viewpoint={viewpoint} byId={byId} stylings={stylings} sizes={sizes} interactive={interactive} selected={selected} reaction={reaction} playful={playful} clock={interactive ? clock : ambient} timelineS={timelineS} air={interactive && thermal ? air : null} flowTheme={flowTheme} onSelect={setSelected} onDuplicate={duplicate} onRemove={remove} onKey={onKey} onDrop={onDrop} onPath={(placement, path) => change(placement.id, { path }, language === "de" ? "Wegpunkt geändert" : "Waypoint changed")} onAddWaypoint={(placement, point) => change(placement.id, appendWaypoint(placement, byId.get(placement.asset)?.asset, point), t("playground.path.added"))} />
              </ScrollPane>
              {pg.placements.length === 0 ? (
                <div className="pointer-events-none absolute inset-x-0 top-0 p-double"><div data-empty-plan=""><Notice kind="empty" plain title={t("playground.empty.title")}>{t(tab === "plan" ? "playground.empty.bodyPlan" : "playground.empty.body")}</Notice></div></div>
              ) : null}
            </div>
          )}
        </Column>
        {interactive ? (
          <Column as="aside" data-staffage-scroll-parent="" aria-label={t("playground.palette")} className="staffage-playground-picker">
            <Bar below="never"><TextField type="search" label={t("playground.paletteSearch")} value={search} onChange={value => { setSearch(value); setPalettePage(0); }} /></Bar>
            <Bar below="never"><SelectField label={t("playground.paletteCategory")} value={category} onChange={(value) => { setCategory(value); setPalettePage(0); }} options={[{ value: "", label: t("playground.paletteAllCategories") }, ...(snapshot.manifest?.categories.map((entry) => ({ value: entry.id, label: entry.title[language] })) ?? [])]} /></Bar>
            <ScrollPane key={category + ":" + search + ":" + page} role="region" aria-label={t("playground.palette")} tabIndex={0} className="min-h-0 flex-1 overflow-y-auto overscroll-contain">
              {palette.length === 0 ? <Notice kind="empty" compact title={t(everything.busy || snapshot.manifestState === "loading" ? "state.loading.title" : "playground.paletteEmpty")} /> : (
                <Column as="ul" className="m-0 list-none p-0">
                  {pageRows.map((row) => <PaletteRow key={row.entry.id} row={row} viewpoint={viewpoint} add={add} visibility={paletteVisibility} />)}
                </Column>
              )}
            </ScrollPane>
            {palette.length > ASSETS_PER_PAGE ? (
              <Bar below="never" data-playground-pages="">
                <Button grouped icon="chevron-left" aria-label={t("playground.previousPage")} disabled={page === 0} onClick={() => setPalettePage(page - 1)} />
                <Cell role="status" className="flex-1 justify-center text-xs">{t("playground.pageRange", { start: start + 1, end: start + pageRows.length, total: palette.length })}</Cell>
                <Button grouped icon="chevron-right" aria-label={t("playground.nextPage")} disabled={start + pageRows.length >= palette.length} onClick={() => setPalettePage(page + 1)} />
              </Bar>
            ) : null}
          </Column>
        ) : null}
      </Bar>
      {interactive && everything.busy ? <ProgressNotice label={t("state.loadingAssets")} done={everything.done} total={everything.total} cancelLabel={t("action.cancel")} onCancel={everything.cancel} /> : null}
      {interactive && everything.cancelled ? (
        <Notice kind="info" compact title={t("state.cancelled.title")} actions={<Button onClick={everything.retry} icon="rotate-cw">{t("action.retry")}</Button>} />
      ) : null}
      {interactive && !everything.busy && !everything.cancelled && [...requested, ...paletteRequested].some((id) => byId.get(id)?.status === "failed") ? <Notice kind="error" compact title={t("state.failed.short")} actions={<Button onClick={everything.retry} icon="rotate-cw">{t("action.retry")}</Button>} /> : null}
      {unplaceable.length > 0 ? <Notice kind={catalogBusy ? "loading" : "unavailable"} compact title={t("playground.unavailable.title", { count: unplaceable.length })}>{t("playground.unavailable.body")}</Notice> : null}
      {interactive ? (
        <>
          <details data-shared-border-cell="" data-playground-shortcuts="">
            <summary>{t("playground.shortcuts")}</summary>
            <Note>{t(tab === "plan" ? "playground.keysPlan" : tab === "model" ? "playground.keys3d" : "playground.keys")}</Note>
          </details>
          {tab === "model" ? (
            <Column as="section" aria-label={t("playground.placements")} data-placement-list="">
              <Cell><h2 className="m-0 text-sm font-semibold">{t("playground.placements")}</h2></Cell>
              {pg.placements.length === 0 ? <Cell className="py-single"><span className="text-xs text-muted-foreground">{t("playground.timeline.empty")}</span></Cell> : (
                <Bar className="flex-wrap">
                  {pg.placements.map((placement) => (
                    <Button key={placement.id} grouped data-placement={placement.id} aria-pressed={selected === placement.id} aria-label={t("playground.placementLabelPlan", { title: titleOf(placement.asset), x: formatNumber(placement.xM, 2, language), z: formatNumber(placement.zM, 2, language) })} onClick={() => setSelected(placement.id)} onFocus={() => setSelected(placement.id)} onKeyDown={onKey(placement)}>
                      {titleOf(placement.asset)}
                    </Button>
                  ))}
                </Bar>
              )}
            </Column>
          ) : null}
          <Bar below="never" wrap>
            <Button grouped icon="rotate-ccw" disabled={!history.canUndo && !durableUndo} onClick={() => { if (history.canUndo) history.undo(); else store.dispatch({ type: "linked-playground-undone", expected: store.getSnapshot().playground }); say(t("playground.recovery.undoRequested")); }}>{t("playground.undo")}</Button>
            <Button grouped icon="rotate-cw" disabled={!history.canRedo && !durableRedo} onClick={() => { if (durableRedo) store.dispatch({ type: "linked-playground-redone", expected: store.getSnapshot().playground }); else history.redo(); say(t("playground.recovery.redoRequested")); }}>{t("playground.redo")}</Button>
            <Button grouped icon="trash-2" disabled={pg.placements.length === 0} onClick={() => act({ type: "playground-cleared" }, t("playground.said.cleared"))}>{t("playground.clear")}</Button>
          </Bar>
          <TimelinePanel placements={pg.placements} assets={assets} titleOf={titleOf} timelineS={timelineS} chosenS={pg.timelineS} clock={clock} selected={selected} onSelect={setSelected} onChange={change} onTimeline={(next) => config({ timelineS: next })} onDuplicate={duplicate} onRemove={(id) => remove(id, false)} />
          {selectedPlacement !== null ? <AssetPanel placement={selectedPlacement} asset={assets.get(selectedPlacement.asset)} title={titleOf(selectedPlacement.asset)} clock={clock} timelineS={timelineS} lengthM={pg.lengthM} depthM={pg.depthM} mirrorAllowed={mirrorAllowed} change={(patch, text) => change(selectedPlacement.id, patch, text)} move={(position) => move(selectedPlacement, position)} duplicate={() => duplicate(selectedPlacement.id)} remove={() => remove(selectedPlacement.id)} /> : null}
        </>
      ) : null}
    </PageFrame>
  );
}
