/** 🖥️ The viewer: one asset on a pannable stage with every control synchronized to one state — scale, view, pose or clip, time, background, zoom, analytic options and environment — plus inspector and legends.
 *
 * The whole state is a {@link ViewerState}: the page keeps it in the address, so a link reproduces the view, the instant and the analytic settings. Time is the state of one {@link StaffageClock}; the address follows it only while it is
 * paused or scrubbed, never per frame. Scale (paper) and zoom (screen) are separate controls. Analytic views follow the site theme unless the reader overrides it.
 * The air is the reader's: the reference environment, every value of it, the wind (speed and direction together), the turbulence and wind profile and the detail of the flow marks are controls of the state ({@link ./🌬️air/🟦️.tsx}); the conditions solve the flow again, the mark detail only redraws it, and the single figure, the 3D model and the three-view sheet all take the same.
 *
 * @see ./🗺️stage/🟦️.tsx — pan and zoom
 * @see ../🗺️routing/🟦️.ts — `ViewerState` and its parameters
 */
import { DrawingScaleField } from "./📐️scale/🟦️.tsx";
import { useEffect, useMemo, useRef, useState, useSyncExternalStore, type ReactElement } from "react";
import { CSS_PX_PER_MM, FORCE_QUANTITIES, THERMAL_QUANTITIES, VIEWS, depictDrawing, drawingsAt, flowDetailOf, flowLegends, flowMarks, flowPaint, formatNumber, mmPerMetre, sectionOf, viewpointCaption } from "@teaching/staffage";
import type { Asset, AuthoredRepresentation, DrawingScene, Environment, EvaluatedState, EvaluationQuery, FlowField, ItemValue, StructuralResult, Slug, StyleId, Styling, ThermalField, View, PlanarViewpoint, Viewpoint } from "@teaching/staffage";
import { environmentOf } from "../🌤️environments/🟦️.ts";
import { seasonTag } from "../🌍️conditions/🧬️origin/🟦️.ts";
import { useLate, useSeasonEnvironment, useSeasoned, type Seasoned } from "../🌍️conditions/🪝️season/🟦️.ts";
import { SeasonPanel } from "../🌍️conditions/🎛️panel/🟦️.tsx";
import { HouseConditions } from "../🌍️conditions/☀️solar/🎛️controls.tsx";
import { houseAppearance, type OutdoorActivity } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌳️context/🟦️.ts";
import type { HouseLighting } from "../../../../🔨️modules/🌍️climate/☀️solar/🟦️.ts";
import { houseWeatherNormals } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { getHouseSite, houseViewVector } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { withHouseLandscape } from "../../../../🔨️modules/🗂️catalog/🏠️house/🏞️landscape/🟦️.ts";
import { derivedAsset } from "../📚️catalog/🧩️parts/🧱️asset.ts";
import { flowConditionsOf, flowsIn, unionFrame } from "../🌊️flow/🟦️.ts";
import type { ViewpointKey } from "../🔭️viewpoints/🟦️.ts";
import { StaffageClock } from "../⏱️clock/🟦️.ts";
import { useBreakpoint } from "../🥞️levels/🟦️.tsx";
import { useStyleLoading, useCatalog } from "../📚️catalog/🟦️.ts";
import { useArchive } from "../🧭️context/🟦️.tsx";
import { STYLES, drawnStyle, renditionKey, stylingOf, styleName, styleReason, styleUnavailable, type StyleUnavailable } from "../🎭️styles/🟦️.ts";
import { Bar, Button, ButtonGroup, CheckField, Column, Group, Note, Notice, ProgressNotice, ScrollPane, Segmented, SelectField, SharedBorderRow } from "../🪟️chrome/🟦️.tsx";
import { FigureBoundary, useDarkSurface } from "../🖼️previews/🟦️.tsx";
import { Transport } from "../⏯️transport/🟦️.tsx";
import { scaleChoices } from "../🧊️spatial/🟦️.ts";
import { depictionOptions, inlineSvg } from "../🧮️pipeline/🟦️.ts";
import { drawingWindow } from "../🧮️pipeline/🎥️framing/🟦️.ts";
import { useViewpointReady } from "../🧮️pipeline/🦥️lazy/⚛️hook/🟦️.tsx";
import { useTextEpoch } from "../🧮️pipeline/🔤️text/⚛️hook/🟦️.tsx";
import type { Selection } from "../💾️persistence/🟦️.ts";
import type { ViewerState } from "../🗺️routing/🟦️.ts";
import { VIEW_NAMES } from "../🗣️labels/🟦️.ts";
import { FIGURE_CHOICES, VIEWPOINT_NAMES, VIEWPOINT_PHRASES, isDrawn, resolveFigure, sheetOf, viewpointWord } from "../🔭️viewpoints/🟦️.ts";
import { StaffageFigure } from "../🧍️figure/🟦️.tsx";
import type { ViewportCapture } from "../🧊️spatial/🖥️stage/🟦️.ts";
import { ViewpointSelector } from "../🔭️viewpoints/🎚️selector/🟦️.tsx";
import { ThreeViewSheet } from "../🔭️viewpoints/🪟️sheet/🟦️.tsx";
import { FlowControls } from "./🌬️air/🟦️.tsx";
import { RangeControl } from "./📏️range/🟦️.tsx";
import { GROUND_COLOURS, Stage } from "./🗺️stage/🟦️.tsx";
import { Inspector, Legends, type Inspected } from "./🧾️reading/🟦️.tsx";

/** 🧾️ What the page needs back from the viewer: the evaluated instant with its analyses and the effective environment and clock. */
export type ViewerFrame = { readonly state: EvaluatedState; readonly thermal: ThermalField; readonly structure: StructuralResult; readonly scene: DrawingScene; readonly environment: Environment; readonly clock: StaffageClock };

/** ⚙️ The props of {@link Viewer}. */
const HOUSE_ACTIVITY_LABELS: Record<OutdoorActivity, { readonly en: string; readonly de: string }> = {
  sheltered: { en: "No outdoor activity", de: "Keine Aktivität im Freien" },
  walk: { en: "Walking", de: "Spaziergang" },
  garden: { en: "Tending the garden", de: "Gartenarbeit" },
  play: { en: "Outdoor sport", de: "Sport im Freien" },
  harvest: { en: "Gathering the harvest", de: "Ernte" },
  snow: { en: "Walking in snow", de: "Spaziergang im Schnee" },
  rain: { en: "Walking in rain", de: "Spaziergang im Regen" },
  rest: { en: "Water break in the loggia", de: "Trinkpause in der Loggia" },
};
const COVERED_READING = { en: "Reading in the loggia", de: "Lesen in der Loggia" };

export type ViewerProps = { readonly asset: Asset; readonly seasoned?: Seasoned; readonly viewer: ViewerState; readonly onChange: (patch: Partial<ViewerState>, replace?: boolean) => void; readonly onFrame?: (frame: ViewerFrame) => void; readonly onCapture?: (capture: ViewportCapture | null) => void; readonly interactive?: boolean };

const ANALYTIC_VIEWS: readonly View[] = ["thermal", "forces", "moments"];
const DARK_VIEWS: readonly View[] = ["dark-line", "dark-solid"];

/** 🕰️ The clip whose time the clock follows. */
function clipOf(asset: Asset, selection: Selection | null) {
  const id = selection?.kind === "clip" ? selection.clip : asset.presentation.defaultClip;
  return asset.clips.find((clip) => clip.id === id) ?? asset.clips[0]!;
}

/** 🎭️ The styles of an asset in a viewer state: the styles its manifest row lists, why one is not offered (`unavailable`, `null` when offered) and the style the drawing really uses (`drawn`: the chosen one once offered and loaded, else realistic). */
export function useStyles(assetId: Slug, viewer: Pick<ViewerState, "style" | "view" | "scale"> & Partial<Pick<ViewerState, "viewpoint" | "layout">>): { readonly listed: readonly StyleId[]; readonly registry: ReturnType<typeof useCatalog>["styles"]; readonly unavailable: (style: StyleId) => StyleUnavailable | null; readonly drawn: StyleId; readonly styling: Styling | undefined } {
  const { catalog } = useArchive();
  const { rows, renditions, styles } = useCatalog(catalog);
  const listed = rows.find(({ entry }) => entry.id === assetId)?.entry.styles ?? ["realistic"];
  const input = (style: StyleId) => ({ style, view: viewer.view, ...(viewer.viewpoint === undefined || viewer.layout === "all" ? {} : { viewpoint: viewer.viewpoint }), scale: viewer.scale, listed, ...(renditions[renditionKey(assetId, style)] === undefined ? {} : { rendition: renditions[renditionKey(assetId, style)]! }) });
  const drawn = drawnStyle(input(viewer.style));
  return { listed, registry: styles, unavailable: (style) => styleUnavailable(input(style)), drawn, styling: stylingOf(styles, drawn, renditions[renditionKey(assetId, drawn)]) };
}

/** 🎛️ The viewer. */
export function Viewer(props: ViewerProps): ReactElement {
  const { viewer, onChange } = props;
  const site = getHouseSite(props.asset.id);
  const normals = houseWeatherNormals(props.asset.id);
  const [houseLight, setHouseLight] = useState<HouseLighting | undefined>();
  const { t, language, reducedMotion, catalog } = useArchive();
  const styles = useStyles(props.asset.id, viewer);
  const standalone = useSeasoned(props.seasoned === undefined ? props.asset : undefined, styles.styling, true);
  const seasoned = props.seasoned ?? standalone;
  const seasonLate = useLate(seasoned.pending);
  const asset = seasoned.asset ?? props.asset;
  const staffage = houseAppearance(asset)?.staffage;
  const styling = seasoned.styling;
  const seasonAir = useSeasonEnvironment(site, normals);
  const { rows } = useCatalog(catalog);
  const styleReasonForSelection = styles.unavailable(viewer.style);
  const styleLoading = useStyleLoading(catalog, rows.find(({ entry }) => entry.id === asset.id)?.entry, styleReasonForSelection === null || styleReasonForSelection.why === "failed" ? viewer.style : undefined, props.interactive !== false);
  const breakpoint = useBreakpoint();
  const phone = breakpoint === "mobile";
  const dark = useDarkSurface();
  const [scene, setScene] = useState<DrawingScene | null>(null);
  const [inspected, setInspected] = useState<Inspected | null>(null);
  const clip = clipOf(asset, viewer.selection);
  const isPose = viewer.selection?.kind === "pose";
  const clipKey = `${asset.id}:${clip.id}`;
  const clock = useMemo(() => new StaffageClock({ fps: Math.min(clip.fps, 30), durationS: clip.durationS, loop: clip.loop && viewer.loop, rate: viewer.rate, playing: false, reducedMotion: true }), [clipKey]);
  const initial = useRef(viewer.timeS);
  useEffect(() => {
    if (initial.current !== null) {
      clock.seek(initial.current);
      clock.pause();
    } else if (!reducedMotion && !phone) clock.play();
    return () => clock.dispose();
  }, [clock]);
  useEffect(() => {
    if (reducedMotion) clock.pause();
  }, [reducedMotion, clock]);
  useEffect(() => {
    clock.setRate(viewer.rate);
    clock.setLoop(clip.loop && viewer.loop);
  }, [clock, viewer.rate, viewer.loop]);
  const playing = useSyncExternalStore(clock.subscribe, () => clock.state.playing, () => false);
  useEffect(() => {
    if (playing && viewer.timeS !== null) onChange({ timeS: null }, true);
  }, [playing]);
  const poseId = viewer.selection?.kind === "pose" ? viewer.selection.pose : null;
  const query: EvaluationQuery = useMemo(() => (poseId === null ? { kind: "clip", clip: clip.id, timeS: 0, space: "world" } : { kind: "pose", pose: poseId }), [poseId, clip.id]);
  const analytic = ANALYTIC_VIEWS.includes(viewer.view);
  const flowable = flowsIn(asset, viewer.view);
  const flowLayers = flowable && viewer.flow.length > 0 ? viewer.flow : undefined;
  const [flow, setFlow] = useState<FlowField | null>(null);
  const theme = viewer.theme === "auto" ? (dark ? "dark" : "light") : viewer.theme;
  const drawnViewpoint: Viewpoint = isDrawn(viewer.viewpoint) ? viewer.viewpoint : "elevation";
  const drawings = useMemo(() => drawingsAt(asset, viewer.scale), [asset, viewer.scale]);
  const drawing = drawings.find((candidate) => candidate.id === viewer.drawing);
  const model = drawing === undefined && viewer.viewpoint === "model" && viewer.layout !== "all";
  const [surroundings, setSurroundings] = useState(false);
  const landscapeAvailable = model && site !== undefined && !analytic && flowLayers === undefined;
  const outlook = useMemo(() => landscapeAvailable && viewer.siteOutlook && site?.outlook
    ? { ...site.outlook, heading: houseViewVector(site), label: site.outlook.label[language] }
    : undefined, [landscapeAvailable, viewer.siteOutlook, site, language]);
  const outlookShown = outlook !== undefined;
  const landscapeShown = landscapeAvailable && (surroundings || outlookShown);
  const spatial = useMemo(() => {
    if (!landscapeShown) return { asset, styling };
    const view = withHouseLandscape(asset, styling, outlookShown);
    return { asset: derivedAsset(asset, view.asset), styling: view.styling };
  }, [asset, styling, landscapeShown, outlookShown]);
  const planarFocus: PlanarViewpoint = viewer.viewpoint === "front" || viewer.viewpoint === "plan" ? viewer.viewpoint : "elevation";
  const drawable = useViewpointReady(drawnViewpoint);
  const faces = useTextEpoch();
  const all = !drawing && viewer.layout === "all";
  const { environment, own } = useMemo(() => environmentOf(asset, viewer.preset, viewer.environment, seasonAir), [asset, viewer.preset, JSON.stringify(viewer.environment), seasonAir]);
  const overridden = !own;
  const depiction = { view: viewer.view, style: styles.drawn, scale: { denominator: viewer.scale }, language, theme, thermalQuantity: viewer.thermalQuantity, forceQuantity: viewer.forceQuantity, range: viewer.range, patterns: viewer.patterns, diagrams: viewer.diagrams, ...(overridden ? { environment } : {}) };
  const depictionKey = JSON.stringify(depiction);
  const frames = useMemo(() => {
    if (all || !isDrawn(viewer.viewpoint) || !drawable) return undefined;
    try {
      const flow = flowLayers !== undefined;
      const baseOptions = depictionOptions({ ...depiction, viewpoint: drawnViewpoint, view: "dark-line" });
      const activeOptions = depictionOptions({ ...depiction, viewpoint: drawnViewpoint });
      const base = drawingWindow(asset, query, baseOptions, styling);
      const active = drawingWindow(asset, query, activeOptions, styling, flow);
      return { base, active: unionFrame(base, active) };
    } catch {
      return undefined;
    }
  }, [all, asset, query, styling, viewer.viewpoint, drawnViewpoint, drawable, depictionKey, flowLayers === undefined, faces]);
  const resolutions = useMemo(() => resolveFigure(asset, viewer.scale, language), [asset, viewer.scale, language]);
  const sheet = useMemo(() => (all ? sheetOf(asset, [query], { ...depiction, ...(styling === undefined ? {} : { styling }), denominator: viewer.scale, flow: flowLayers !== undefined }) : undefined), [all, asset, query, styling, depictionKey, flowLayers === undefined, faces]);
  const flowConditions = useMemo(() => flowConditionsOf(viewer.flowSettings), [JSON.stringify(viewer.flowSettings)]);
  const flowDetail = useMemo(() => viewer.flowDetail, [JSON.stringify(viewer.flowDetail)]);
  const dialView = all ? planarFocus : viewer.viewpoint === "model" ? (viewer.camera === "elevation" || viewer.camera === "front" || viewer.camera === "plan" ? viewer.camera : "axonometric") : viewer.viewpoint;
  const flowScene = useMemo(() => {
    if (flow === null || flowLayers === undefined) return null;
    const legends = flowLegends(flow, flowMarks(flow, flow.timeS, flowDetailOf(viewer.scale, flowDetail)), flowPaint(theme, flow, viewer.range, flowDetail.strokeMm), flowLayers);
    return legends.length === 0 ? null : legends;
  }, [flow, flowLayers, viewer.scale, flowDetail, theme, JSON.stringify(viewer.range)]);
  const bg = viewer.background === "auto" ? (DARK_VIEWS.includes(viewer.view) ? "dark" : analytic && theme === "dark" ? "dark" : "light") : viewer.background;
  const explicit = viewer.background !== "auto";
  const sky = outlookShown && !explicit && houseLight !== undefined ? `rgb(${houseLight.sky.map((channel) => Math.round(channel * 255)).join(",")})` : undefined;
  const mismatch = explicit && viewer.background !== "transparent" && ((DARK_VIEWS.includes(viewer.view) && viewer.background !== "dark") || (viewer.view.startsWith("light") && viewer.background === "dark"));
  const latest = useRef<ViewerFrame | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const fitZoom = useRef(1);
  const hasValues = analytic || (scene?.legends.length ?? 0) > 0;
  const emit = (): void => {
    timer.current = null;
    const current = latest.current;
    if (current === null) return;
    setScene((previous) => (previous !== null && previous.metadata.view === current.scene.metadata.view && previous.metadata.viewpoint === current.scene.metadata.viewpoint && JSON.stringify(previous.legends) === JSON.stringify(current.scene.legends) ? previous : current.scene));
    props.onFrame?.(current);
  };
  useEffect(
    () => () => {
      if (timer.current !== null) clearTimeout(timer.current);
      timer.current = null;
    },
    [],
  );
  const onEvaluated = (frame: { state: EvaluatedState; thermal: ThermalField; structure: StructuralResult; scene: DrawingScene }): void => {
    latest.current = {
      get state() {
        return frame.state;
      },
      get thermal() {
        return frame.thermal;
      },
      get structure() {
        return frame.structure;
      },
      scene: frame.scene,
      environment,
      clock,
    };
    if (scene === null || scene.metadata.view !== frame.scene.metadata.view || scene.metadata.viewpoint !== frame.scene.metadata.viewpoint) setScene(frame.scene);
    if (timer.current === null) timer.current = setTimeout(emit, 400);
  };
  const zoomText = viewer.zoom === "fit" ? t("viewer.zoomFit") : `${Math.round(viewer.zoom * 100)} %`;
  const printSize = viewer.zoom === 1;
  const reference100 = asset.dimensions.heightM * mmPerMetre({ denominator: viewer.scale });
  const authored = useMemo(() => {
    const candidates = Object.values(asset.representations).filter((rep): rep is AuthoredRepresentation => rep.status === "authored");
    return candidates.find((rep) => rep.denominator === viewer.scale) ?? candidates.find((rep) => rep.validRange.minDenominator <= viewer.scale && viewer.scale <= rep.validRange.maxDenominator);
  }, [asset, viewer.scale]);
  const viewpointName = (viewpoint: ViewpointKey): string => {
    if (viewpoint === "model" || viewpoint === "axonometric") return VIEWPOINT_NAMES[viewpoint][language];
    const section = sectionOf(authored, viewpoint);
    return section === undefined ? t(`viewer.viewpoint.${viewpoint}`) : viewpointCaption(viewpoint, section, language);
  };
  const sectionNames = (["elevation", "front", "plan"] as const).flatMap((viewpoint) => (sectionOf(authored, viewpoint) === undefined ? [] : [[viewpoint, viewpointName(viewpoint)] as const]));
  const unavailable = !drawing && !all ? resolutions[viewer.viewpoint] : undefined;
  const groundColour = bg === "transparent" ? "transparent" : GROUND_COLOURS[bg];
  const reasons = useMemo(() => new Map(scaleChoices(asset, language).flatMap((choice) => (choice.available ? [] : [[choice.scale, t("model.scaleUnavailable", { scale: choice.scale, reason: choice.reason })] as const]))), [asset, language]);
  const patch = (next: Partial<ViewerState>, replace = true): void => onChange(next, replace);
  const drawingScene = useMemo(() => {
    if (drawing === undefined) return undefined;
    try {
      return { scene: depictDrawing(asset, viewer.scale, drawing.id, { ...depictionOptions({ ...depiction, viewpoint: drawing.viewpoint }), query }) };
    } catch (error) {
      return { error: error instanceof Error ? error.message : String(error) };
    }
  }, [asset, viewer.scale, drawing, query, depictionKey, faces]);
  const plan = drawingScene?.scene;
  const drawingSheet = plan && drawing ? {
    widthMm: plan.widthMm,
    heightMm: plan.heightMm,
    render: (zoom: number) => (
      <div role="img" aria-label={t("viewer.drawingStage", { title: drawing.title[language] })} data-drawing={drawing.id} style={{ width: plan.widthMm * CSS_PX_PER_MM * zoom, height: plan.heightMm * CSS_PX_PER_MM * zoom }} dangerouslySetInnerHTML={{ __html: inlineSvg(plan) }} />
    ),
  } : undefined;
  const controls = (
    <details open={breakpoint === "desktop"} data-shared-border-cell="" className={breakpoint === "desktop" ? "relative min-h-[75dvh] w-[clamp(18rem,25vw,22rem)] min-w-0 shrink-0 self-stretch" : "w-full min-w-0"}>
      <summary hidden={breakpoint === "desktop"} className="cursor-pointer px-double py-double text-sm font-medium">{t("viewer.controls")}</summary>
      <ScrollPane as="form" aria-label={t("viewer.controls")} onSubmit={(event) => event.preventDefault()} className={breakpoint === "desktop" ? "absolute inset-0 min-w-0 overflow-y-auto" : "w-full min-w-0"}>
        <Column>
          {site === undefined ? null : <HouseConditions key={props.asset.id} site={site} normals={normals} onLight={setHouseLight} />}
          {staffage && <Note><span role="status" data-house-activity={staffage.activity} data-house-outfit={staffage.outfit} data-house-umbrella={staffage.umbrella ? "" : undefined}>{(staffage.activity === "sheltered" && staffage.covered ? COVERED_READING : HOUSE_ACTIVITY_LABELS[staffage.activity])[language]}</span></Note>}
          {landscapeAvailable && <Column>
            <Bar><CheckField label={language === "de" ? "Landschaft im Modell zeigen" : "Show landscape in model"} checked={landscapeShown} onChange={(show) => { setSurroundings(show); if (!show && outlook) patch({ siteOutlook: false }); }} /></Bar>
            {site?.outlook && <Bar><CheckField label={language === "de" ? `Aussicht vom Standort ${site.outlook.label.de}` : `View from ${site.outlook.label.en}`} checked={outlook !== undefined} onChange={(siteOutlook) => patch({ siteOutlook })} /></Bar>}
            {landscapeShown && <Note>{language === "de"
              ? "Der Vordergrund ist ein Entwurf. Das verkürzte Fernprofil folgt fünf Blickrichtungen aus EU-DEM v1.1, mit EU-Mitteln erstellt, über Open Topo Data."
              : "The foreground is a design study. The compressed skyline uses five bearings from EU-DEM v1.1, produced with EU funding, via Open Topo Data."}</Note>}
          </Column>}
          <SeasonPanel asset={props.asset} />
          <Segmented label={t("viewer.view")} value={viewer.view} onChange={(view) => patch({ view })} options={VIEWS.map((view) => ({ value: view, label: VIEW_NAMES[view][language], title: VIEW_NAMES[view][language] }))} />
          <Column>
            <Segmented label={t("style.label")} value={styles.drawn} onChange={(style) => patch({ style })} options={STYLES.map((candidate) => {
              const why = styles.unavailable(candidate);
              const name = styleName(t, candidate);
              const summary = styles.registry.find((entry) => entry.id === candidate)?.summary[language];
              return { value: candidate, label: name, title: summary === undefined ? name : t("style.summary", { name, summary }), ...(why === null ? {} : { unavailable: styleReason(t, name, viewer.scale, why) }) };
            })} />
            {analytic ? <Note>{t("style.reason.analytic")}</Note> : null}
            {!analytic && viewer.style !== styles.drawn && styles.unavailable(viewer.style) !== null ? <Note>{styleReason(t, styleName(t, viewer.style), viewer.scale, styles.unavailable(viewer.style)!)}</Note> : null}
            {styleLoading.busy && styles.drawn === "realistic" ? <Note>{t("style.loading", { name: styleName(t, viewer.style) })}</Note> : null}
            {styleLoading.busy ? <ProgressNotice label={t("style.loadingProgress")} done={styleLoading.done} total={styleLoading.total} cancelLabel={t("action.cancel")} onCancel={styleLoading.cancel} /> : null}
            {styleLoading.cancelled || styleLoading.failed ? <Button onClick={styleLoading.retry} icon="rotate-cw">{t("action.retry")}</Button> : null}
          </Column>
          {drawings.length === 0 ? null : (
            <Segmented label={t("viewer.drawings")} value={drawing?.id ?? ""} onChange={(id) => patch({ drawing: id === "" ? null : (id as Slug), layout: "single", zoom: "fit", pan: { xMm: 0, yMm: 0 } })} options={[{ value: "", label: t("viewer.drawingNone"), title: t("viewer.drawingNone") }, ...drawings.map((candidate) => ({ value: candidate.id as string, label: candidate.title[language], title: candidate.title[language] }))]} />
          )}
          <ViewpointSelector value={all ? "all" : viewer.viewpoint} focus={planarFocus} language={language} choices={FIGURE_CHOICES} resolutions={resolutions} names={Object.fromEntries(sectionNames)} onChange={(choice) => patch({ ...(drawing && { drawing: null }), ...(choice === "all" ? { layout: "all" } : { viewpoint: choice, layout: "single" }) })} />
          <DrawingScaleField scale={viewer.scale} onChange={(scale) => patch({ scale })} unavailable={model ? reasons : undefined} />
          <Note>{t("viewer.onPaper", { height: formatNumber(reference100, 1, language), mm: "mm", metres: formatNumber(asset.dimensions.heightM, 2, language) })}</Note>
          <Segmented label={t("viewer.background")} value={viewer.background} onChange={(background) => patch({ background })} options={[{ value: "auto", label: t("viewer.background.auto") }, { value: "dark", label: t("viewer.background.dark") }, { value: "light", label: t("viewer.background.light") }, { value: "paper", label: t("viewer.background.paper") }, { value: "transparent", label: t("viewer.background.transparent") }]} />
          {analytic ? (
            <Group stacked legend={t("viewer.analytics")}>
              <Segmented label={t("viewer.theme")} value={viewer.theme} onChange={(next) => patch({ theme: next })} options={[{ value: "auto", label: t("viewer.theme.auto") }, { value: "light", label: t("viewer.theme.light") }, { value: "dark", label: t("viewer.theme.dark") }]} />
              {viewer.view === "thermal" ? <Bar><SelectField label={t("viewer.thermalQuantity")} value={viewer.thermalQuantity} onChange={(thermalQuantity) => patch({ thermalQuantity })} options={THERMAL_QUANTITIES.map((quantity) => ({ value: quantity, label: t(`viewer.thermal.${quantity}`) }))} /></Bar> : null}
              {viewer.view === "forces" ? <Bar><SelectField label={t("viewer.forceQuantity")} value={viewer.forceQuantity} onChange={(forceQuantity) => patch({ forceQuantity })} options={FORCE_QUANTITIES.map((quantity) => ({ value: quantity, label: t(`viewer.force.${quantity}`) }))} /></Bar> : null}
              <RangeControl range={viewer.range} {...(scene?.legends[0] === undefined ? {} : { legend: scene.legends[0] })} onChange={(range) => patch({ range })} />
              <Bar><CheckField label={t("viewer.patterns")} checked={viewer.patterns} onChange={(patterns) => patch({ patterns })} /></Bar>
              {viewer.view === "thermal" ? null : (
                <Group stacked legend={t("viewer.diagrams")}>
                  {(viewer.view === "forces" ? ["axial", "shear", "freeBody"] as const : ["moment"] as const).map((key) => (
                    <CheckField key={key} label={t(`viewer.diagram.${key}`)} checked={viewer.diagrams[key]} onChange={(checked) => patch({ diagrams: { ...viewer.diagrams, [key]: checked } })} />
                  ))}
                </Group>
              )}
            </Group>
          ) : null}
          {viewer.view === "thermal" ? (
            <FlowControls asset={asset} air={viewer} onChange={(next) => patch(next)} t={t} language={language} thermal flowable={flowable} dial={{ view: dialView, name: viewer.viewpoint === "model" && !all ? t(`model.camera.${viewer.camera}`) : viewpointName(all ? planarFocus : viewer.viewpoint) }} open={{ environment: false, wind: false }} />
          ) : null}
        </Column>
      </ScrollPane>
    </details>
  );
  return (
    <SharedBorderRow orientation={breakpoint === "desktop" ? "horizontal" : "vertical"} data-viewer="" data-season={seasonTag(asset) || undefined} data-season-pending={seasoned.pending ? "" : undefined} data-staffage-scroll-parent="" className="items-stretch">
      {breakpoint === "desktop" ? null : controls}
      <Column className="min-w-0 flex-1">
        {model ? null : (
          <Bar>
            <ButtonGroup below={phone ? "never" : "mobile"}>
              <Button grouped icon="minus" aria-label={t("viewer.zoomOut")} title={t("viewer.zoomOut")} onClick={() => patch({ zoom: Math.max(0.05, Number(((viewer.zoom === "fit" ? fitZoom.current : viewer.zoom) / 1.25).toFixed(3))) })} />
              <output data-shared-border-cell="" className="inline-flex min-w-16 items-center justify-center whitespace-nowrap px-double font-mono" aria-label={t("viewer.zoom")}>{zoomText}</output>
              <Button grouped icon="plus" aria-label={t("viewer.zoomIn")} title={t("viewer.zoomIn")} onClick={() => patch({ zoom: Math.min(64, Number(((viewer.zoom === "fit" ? fitZoom.current : viewer.zoom) * 1.25).toFixed(3))) })} />
            </ButtonGroup>
            <ButtonGroup below={phone ? "never" : "mobile"}>
              <Button grouped aria-pressed={viewer.zoom === "fit"} onClick={() => patch({ zoom: "fit", pan: { xMm: 0, yMm: 0 } })} icon="maximize-2">{t("viewer.fit")}</Button>
              <Button grouped aria-pressed={printSize} onClick={() => patch({ zoom: printSize ? "fit" : 1 })} icon="scaling" title={t("viewer.printSizeHelp")}>{t("viewer.printSize")}</Button>
              <Button grouped icon="crosshair" aria-label={t("viewer.centre")} title={t("viewer.centre")} onClick={() => patch({ pan: { xMm: 0, yMm: 0 } })} />
            </ButtonGroup>
          </Bar>
        )}
        {unavailable !== undefined && !unavailable.available ? (
          <Notice kind="unavailable" title={viewpointWord("viewpoints.unavailable", language, { view: VIEWPOINT_PHRASES[viewer.viewpoint][language] })}>
            <p className="m-0">{unavailable.message[language]}</p>
            <p className="m-0 text-muted-foreground">{viewpointWord("viewpoints.nothingInstead", language)}</p>
          </Notice>
        ) : drawing && drawingScene?.error !== undefined ? (
          <Notice kind="error" title={drawing.title[language]}>{t("viewer.drawingFailed", { reason: drawingScene.error })}</Notice>
        ) : model ? (
          <div role="group" aria-label={t("model.viewerStage", { title: asset.title[language] })} aria-describedby={`${asset.id}-model-help`} data-stage="" data-model="" data-shared-border-cell="" data-border-probe-art="" className="relative h-[clamp(22rem,64vh,42rem)] w-full">
            <span id={`${asset.id}-model-help`} className="sr-only">{t("model.viewerHelp")}</span>
            <FigureBoundary resetKey={spatial.asset} fallback={(message) => <Notice kind="error" title={asset.title[language]}>{message}</Notice>}>
              <StaffageFigure asset={spatial.asset} outlook={outlook} lighting={site === undefined ? undefined : houseLight} query={query} clock={clock} view={viewer.view} viewpoint="model" style={styles.drawn} {...(spatial.styling === undefined ? {} : { styling: spatial.styling })} scale={{ denominator: viewer.scale }} language={language} theme={theme} fit="contain" preset={viewer.camera} onPreset={(camera) => patch({ camera, siteOutlook: false })} toolbar="camera" background={sky ?? groundColour} thermalQuantity={viewer.thermalQuantity} forceQuantity={viewer.forceQuantity} range={viewer.range} {...(overridden ? { environment } : {})} {...(flowLayers === undefined ? {} : { flow: flowLayers })} flowConditions={flowConditions} flowDetail={flowDetail} onFlow={setFlow} {...(props.onCapture === undefined ? {} : { onCapture: props.onCapture })} live />
            </FigureBoundary>
          </div>
        ) : (
        <Stage
          asset={asset}
          query={query}
          clock={clock}
          view={viewer.view}
          style={styles.drawn}
          {...(styling === undefined ? {} : { styling })}
          viewpoint={drawnViewpoint}
          scale={viewer.scale}
          language={language}
          theme={theme}
          ground={bg}
          transparent={explicit}
          frame={frames?.active}
          anchor={frames?.base}
          zoom={viewer.zoom}
          pan={viewer.pan}
          onZoom={(zoom, pan) => patch({ zoom, ...(pan && { pan }) })}
          onPan={(pan) => patch({ pan })}
          onFit={(value) => void (fitZoom.current = value)}
          label={t("viewer.stage", { title: asset.title[language] })}
          help={t("viewer.stageHelp")}
          thermalQuantity={viewer.thermalQuantity}
          forceQuantity={viewer.forceQuantity}
          range={viewer.range}
          patterns={viewer.patterns}
          diagrams={viewer.diagrams}
          environment={overridden ? environment : undefined}
          {...(flowLayers === undefined ? {} : { flow: flowLayers })}
          flowConditions={flowConditions}
          flowDetail={flowDetail}
          onFlow={setFlow}
          onEvaluated={onEvaluated}
          onInspect={(value: ItemValue | null, item) => setInspected(value === null ? null : { value, item })}
          {...(drawingSheet ? { sheet: drawingSheet } : sheet === undefined
            ? {}
            : {
                sheet: {
                  widthMm: sheet.layout.widthMm,
                  heightMm: sheet.layout.heightMm,
                  render: (zoom: number) => (
                    <ThreeViewSheet
                      asset={asset}
                      query={query}
                      clock={clock}
                      view={viewer.view}
                      scale={{ denominator: viewer.scale }}
                      language={language}
                      sheet={sheet}
                      zoom={zoom}
                      focus={planarFocus}
                      onFocus={(viewpoint) => patch({ viewpoint })}
                      onEvaluated={onEvaluated}
                      figure={{ style: styles.drawn, ...(styling === undefined ? {} : { styling }), theme, transparent: explicit, thermalQuantity: viewer.thermalQuantity, forceQuantity: viewer.forceQuantity, range: viewer.range, patterns: viewer.patterns, diagrams: viewer.diagrams, ...(overridden ? { environment } : {}), ...(flowLayers === undefined ? {} : { flow: flowLayers }), flowConditions, flowDetail, onFlow: setFlow, onInspect: (value: ItemValue | null, item: { bone?: string; region?: string } | null) => setInspected(value === null ? null : { value, item }) }}
                    />
                  ),
                },
              })}
        />
        )}
        {seasonLate ? <Note className="text-[0.65rem]"><span role="status" data-season-progress="">{t("season.computing")}</span></Note> : null}
        {seasoned.failure === undefined ? null : <Notice kind="error" compact title={t("season.failed", { reason: seasoned.failure })} />}
        {mismatch ? <Notice kind="info" compact title={t("viewer.contrast")} /> : null}
        {isPose && flowLayers !== undefined ? (
          <>
            <Notice kind="info" compact title={t("flow.poseClock", { title: (asset.poses.find((pose) => pose.id === (viewer.selection as { pose: string }).pose)?.title ?? { en: "", de: "" })[language] })} />
            <Transport clock={clock} label={t("viewer.transport")} onRate={(rate) => patch({ rate })} onLoop={(loop) => patch({ loop })} />
          </>
        ) : isPose ? (
          <Notice kind="info" compact title={t("viewer.poseStatic", { title: (asset.poses.find((pose) => pose.id === (viewer.selection as { pose: string }).pose)?.title ?? { en: "", de: "" })[language] })} />
        ) : (
          <Transport clock={clock} label={t("viewer.transport")} onUserTime={(timeS) => patch({ timeS })} onRate={(rate) => patch({ rate })} onLoop={(loop) => patch({ loop })} />
        )}
        {model ? (analytic ? <Notice kind="info" compact title={t("model.analyticNote")} /> : null) : <Inspector inspected={inspected} language={language} hasValues={hasValues} asset={asset} />}
        {model ? (flowScene === null ? null : <Legends scene={null} legends={flowScene} language={language} patterns={false} />) : <Legends scene={scene} {...(flowScene === null || scene === null ? {} : { legends: [...scene.legends, ...flowScene] })} language={language} patterns={viewer.patterns} />}
      </Column>
      {breakpoint === "desktop" ? controls : null}
    </SharedBorderRow>
  );
}
