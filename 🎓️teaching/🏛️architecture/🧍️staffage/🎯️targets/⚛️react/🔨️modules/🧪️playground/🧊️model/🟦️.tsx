/** 🧊️ The 3D playground: every placed asset in one neutral 3D scene, driven by the playground's own clock.
 *
 * Each placement's model is prepared by the model pipeline of the 3D view (`prepareModel`, one scale, its pose or clip; kept per asset object, so a new revision of an asset is a new model, never a stale one), then the parts are composed into one document (`composePlayground`): positions and turns from the shared scene, every clip laid on the master animation `timeline` with the window, speed, loop and hold of its placement.
 * The shared clock only seeks that animation; time is never the viewer's own. A change of scale, placements or timeline prepares and composes again after a short settle, with progress and a cancel button; a change of representation or camera only switches the scene, the variant or the preset of the loaded document.
 * Picking a part selects its placement. Assets without a model at the scale are named, never replaced by another scale.
 *
 * Loaded on demand through `../../🧊️spatial/🚪️gate/🟦️.tsx`, so the viewer, the pipeline and the kernel stay out of the entry chunk.
 *
 * @see ./🧩️compose/🟦️.ts — the composition
 * @see ./🎞️retime/🟦️.ts — the clips on the timeline
 * @see ../../🧊️spatial/🏭️prepare/🟦️.ts — the model pipeline
 */
import { useEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { VIEWS, authoredScales, modeOf, sceneIdOf } from "@teaching/staffage";
import type { Asset, Language, StyleId, Styling, View } from "@teaching/staffage";
import { ModelViewer, encodeViewportPng, type ViewerStatus } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import type { ModelDocument } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { StaffageClock } from "../../⏱️clock/🧱️core/🟦️.ts";
import { translator, type Key } from "../../🌐️i18n/🟦️.ts";
import type { Placement } from "../../💾️persistence/🟦️.ts";
import { seasonedName, type SeasonLabel } from "../../🌍️conditions/🟦️.ts";
import { flowsIn } from "../../🌊️flow/🟦️.ts";
import { figureAir, type AirView } from "../../🌊️flow/🌬️air/🟦️.ts";
import { FlowStage } from "../../🌊️flow/🖥️stage/🟦️.ts";
import { evaluateState } from "../../🧮️pipeline/🟦️.ts";
import { trackedQuery } from "../../📍️placed/🟦️.tsx";
import { newMatrices, viewerProjection } from "../../🧊️spatial/🌊️projection/🟦️.ts";
import { CAMERA_PRESETS, variantOf, type CameraPresetName } from "../../🧊️spatial/🟦️.ts";
import { ContextActions, targetAnchor } from "../../🪟️chrome/📋️context/🟦️.tsx";
import { Bar, Button, Note, Notice, NumberField, ProgressNotice, SelectField } from "../../🪟️chrome/🟦️.tsx";
import { downloadBlob } from "../📤️export/🟦️.ts";
import { QuickExportMenu } from "../../📤️downloads/⚡️quick/🟦️.tsx";
import type { PlaygroundModelFormat } from "../📤️export/🧊️model/🟦️.ts";
import { restQuery, routePlayback } from "../🎞️timeline/🟦️.ts";
import { positionAt } from "../🚶️movement/🟦️.ts";
import { placementOf, TIMELINE_ANIMATION } from "./🧩️compose/🟦️.ts";
import { preparePlayground } from "./🏭️prepare/🟦️.ts";
import { routeOverlayPath } from "./🛤️route/🟦️.ts";
import { WaypointHandles } from "./🛤️route/🎚️handles/🟦️.tsx";
import { DrawSurface } from "./🛤️route/🖊️draw/🟦️.tsx";

const MODEL_FORMATS: readonly { readonly value: PlaygroundModelFormat; readonly label: string }[] = [{ value: "glb", label: "GLB" }, { value: "fbx", label: "FBX" }, { value: "json", label: "JSON" }];
type ModelExportOption = PlaygroundModelFormat | "png";

/** 🧾️ What {@link ModelPlayground} shows. */
export type ModelPlaygroundProps = {
  readonly placements: readonly Placement[];
  readonly assets: ReadonlyMap<string, Asset>;
  readonly scale: number;
  readonly view: View;
  /** 🎭️ The style of the models: every placement whose asset has a loaded rendition in `stylings` is made in it, the others are realistic. */
  readonly style: StyleId;
  /** 🧩️ The registry entry and loaded rendition of `style` for each placed asset that is offered in it at `scale`. */
  readonly stylings?: ReadonlyMap<string, Styling>;
  readonly season?: SeasonLabel;
  /** ⏳️ Whether the placed plants are still on their way into the season, so that nothing is exported under its name yet. */
  readonly pending?: boolean;
  readonly camera: CameraPresetName;
  readonly surface: string;
  readonly language: Language;
  readonly clock: StaffageClock;
  readonly timelineS: number;
  /** 🌬️ The air of the thermal view: every placement that moves air shows its flow in the scene under it; `null` shows none. */
  readonly air?: AirView | null;
  readonly flowTheme?: "light" | "dark";
  readonly selected?: string | null;
  readonly onSelect?: (id: string) => void;
  readonly onDuplicate?: (id: string) => void;
  readonly onRemove?: (id: string) => void;
  readonly ground?: { readonly lengthM: number; readonly depthM: number };
  readonly onPath?: (placement: Placement, path: readonly { readonly xM: number; readonly zM: number }[]) => void;
  readonly onAddWaypoint?: (placement: Placement, point: { readonly xM: number; readonly zM: number }) => void;
  readonly onCamera?: (camera: CameraPresetName) => void;
  readonly reducedMotion?: boolean;
  readonly settleMs?: number;
  readonly className?: string;
};

type Stage = { readonly phase: "idle" | "preparing" | "ready" | "cancelled" | "error"; readonly fraction: number; readonly message: string };

let serial = 0;
const serials = new WeakMap<Asset, number>();
const serialOf = (asset: Asset): number => {
  let known = serials.get(asset);
  if (known === undefined) serials.set(asset, (known = ++serial));
  return known;
};

const isAbort = (error: unknown): boolean => (error instanceof DOMException || error instanceof Error) && error.name === "AbortError";
const WEIGHTS = { prepare: 0.8, compose: 0.05 } as const;

/** 🧊️ The 3D playground. */
export function ModelPlayground(props: ModelPlaygroundProps): ReactElement {
  const { placements, assets, scale, view, style, stylings, season, camera, surface, language, clock, timelineS, settleMs = 200 } = props;
  const t = useMemo(() => translator(language), [language]);
  const canvas = useRef<HTMLCanvasElement | null>(null);
  const viewer = useRef<ModelViewer | null>(null);
  const latest = useRef(props);
  latest.current = props;
  const [stage, setStage] = useState<Stage>({ phase: "idle", fraction: 0, message: "" });
  const [attempt, setAttempt] = useState(0);
  const job = useRef<AbortController | null>(null);
  const documentRef = useRef<ModelDocument | null>(null);
  const exportJob = useRef<AbortController | null>(null);
  const [exportFormat, setExportFormat] = useState<ModelExportOption>("glb");
  const [contextLost, setContextLost] = useState(false);
  const [exportView, setExportView] = useState<View | null>(null);
  const [geometryQuality, setGeometryQuality] = useState<"authored" | "fine">("authored");
  const [exportMotion, setExportMotion] = useState<"animation" | "still">("animation");
  const [exportStart, setExportStart] = useState(0);
  const [exportEnd, setExportEnd] = useState<number | null>(null);
  const [exportFps, setExportFps] = useState(30);
  const [exportProgress, setExportProgress] = useState<{ done: number; total: number; label: string } | null>(null);
  const [exportOutcome, setExportOutcome] = useState<{ kind: "info" | "error"; text: string } | null>(null);
  const loaded = useRef("");
  const order = useRef<readonly string[]>([]);
  const host = useRef<HTMLDivElement | null>(null);
  const marker = useRef<HTMLDivElement | null>(null);
  const hoverMarker = useRef<HTMLDivElement | null>(null);
  const routeOverlay = useRef<SVGSVGElement | null>(null);
  const waypointPreview = useRef<{ readonly id: string; readonly index: number; readonly point: { readonly xM: number; readonly zM: number } } | null>(null);
  const hovered = useRef<string | null>(null);
  const hoverFrame = useRef(0);
  const [menu, setMenu] = useState<string | null>(null);
  const [drawingId, setDrawingId] = useState<string | null>(null);
  const drawOrigin = useRef<HTMLElement | null>(null);
  const [menuAnchor, setMenuAnchor] = useState({ x: 0, y: 0 });
  const menuOrigin = useRef<HTMLButtonElement | null>(null);
  const finishDrawing = (): void => { setDrawingId(null); const target = drawOrigin.current; requestAnimationFrame(() => { if (target?.isConnected) target.focus({ preventScroll: true }); else canvas.current?.focus({ preventScroll: true }); }); };
  useEffect(() => { if (drawingId !== null && drawingId !== props.selected) setDrawingId(null); }, [drawingId, props.selected]);
  const flows = useRef(new Map<string, FlowStage>());
  const matrices = useMemo(newMatrices, []);
  const updateMarker = (): void => {
    const target = viewer.current, element = canvas.current;
    for (const [mark, id] of [[marker.current, latest.current.selected], [hoverMarker.current, hovered.current]] as const) {
      if (mark === null) continue;
      const placement = latest.current.placements.find((item) => item.id === id);
      if (target === null || element === null || loaded.current === "" || placement === undefined) { mark.hidden = true; continue; }
      const time = latest.current.clock.state.frame / latest.current.clock.state.fps;
      const asset = latest.current.assets.get(placement.asset);
      const position = asset === undefined ? positionAt(placement, time, latest.current.timelineS) : routePlayback(asset, placement, time, latest.current.timelineS).position;
      const projection = viewerProjection(target, element, matrices);
      const point: [number, number] = [0, 0];
      if (projection === null || !projection.project({ x: position.xM, y: 0, z: position.zM }, point)) { mark.hidden = true; continue; }
      mark.hidden = false;
      mark.style.left = `${point[0]}px`;
      mark.style.top = `${point[1]}px`;
    }
  };
  const updateRoute = (): void => {
    const overlay = routeOverlay.current;
    if (overlay === null) return;
    const target = viewer.current, element = canvas.current;
    const placement = latest.current.placements.find((item) => item.id === latest.current.selected);
    const projection = target === null || element === null || loaded.current === "" ? null : viewerProjection(target, element, matrices);
    const preview = waypointPreview.current;
    const shown = placement !== undefined && preview?.id === placement.id ? { ...placement, path: (placement.path ?? []).map((point, index) => index === preview.index ? preview.point : point) } : placement;
    const path = shown === undefined || projection === null ? "" : routeOverlayPath(shown, projection);
    for (const line of overlay.querySelectorAll("path")) line.setAttribute("d", path);
  };
  const drawn = useMemo(() => placements.filter((placement) => {
    const asset = assets.get(placement.asset);
    return asset !== undefined && authoredScales(asset.volumes).includes(scale);
  }), [placements, assets, scale]);
  const skipped = useMemo(() => placements.filter((placement) => !drawn.includes(placement) && assets.has(placement.asset)), [placements, drawn, assets]);
  const stylingOf = (placement: Placement): Styling | undefined => (style === "realistic" ? undefined : stylings?.get(placement.asset));
  const key = JSON.stringify([scale, season?.tag ?? "", timelineS, drawn.map((placement) => [placement.id, serialOf(assets.get(placement.asset)!), stylingOf(placement) === undefined ? "realistic" : style, placement.xM, placement.zM, placement.yawDeg, placement.pick, placement.offsetS, placement.startS, placement.durationS, placement.speed, placement.loop, placement.holdS, placement.holdRouteS, placement.path, placement.autoTiming, placement.speedMS, placement.facing, placement.phases, placement.dwells])]);
  useEffect(() => {
    const element = canvas.current;
    if (element === null) return;
    const status = (s: ViewerStatus): string => {
      switch (s.kind) {
        case "ready": return t("model.status.ready");
        case "preset": return t("model.status.preset", { camera: t(`model.camera.${s.preset}` as Key) });
        case "fit": return t("model.status.fit");
        case "orbit": return t("model.status.orbit");
        case "pan": return t("model.status.pan");
        case "zoom": return t("model.status.zoom");
        default: return "";
      }
    };
    const created = new ModelViewer({ canvas: element, strings: { label: t("playground.model.label", { count: latest.current.placements.length }), roleDescription: t("model.roleDescription"), description: t("playground.model.instructions"), status }, fallback: true, background: null, autoplay: false, ...(latest.current.reducedMotion === undefined ? {} : { reducedMotion: latest.current.reducedMotion }), preset: latest.current.camera });
    viewer.current = created;
    setContextLost(false);
    created.on("backend", ({ status }) => setContextLost(status === "lost"));
    created.on("pick", ({ hit }) => {
      if (hit === null) return;
      const id = placementOf(hit.node, order.current);
      if (id !== null) latest.current.onSelect?.(id);
    });
    created.on("camera", () => {
      for (const flow of flows.current.values()) flow.redraw();
      updateMarker();
      updateRoute();
    });
    created.on("preset", ({ preset }) => {
      if (preset !== null && preset !== latest.current.camera) latest.current.onCamera?.(preset as CameraPresetName);
    });
    return () => {
      cancelAnimationFrame(hoverFrame.current);
      created.dispose();
      viewer.current = null;
      loaded.current = "";
    };
  }, [t]);
  const flowing = stage.phase === "ready" && props.air !== null && props.air !== undefined && props.air.flow.length > 0 ? drawn.filter((placement) => flowsIn(assets.get(placement.asset)!, view)) : [];
  useEffect(() => {
    const known = flows.current;
    for (const [id, layer] of known) {
      if (flowing.some((placement) => placement.id === id)) continue;
      layer.dispose();
      known.delete(id);
    }
    if (host.current === null || props.air === null || props.air === undefined) return;
    for (const placement of flowing) {
      const asset = assets.get(placement.asset)!;
      const air = figureAir(asset, props.air);
      const options = {
        asset,
        query: restQuery(asset, placement.pick),
        environment: air.environment ?? asset.thermal.environment,
        conditions: air.flowConditions,
        detail: air.flowDetail,
        clock,
        layers: air.flow,
        theme: props.flowTheme ?? "light",
        range: { mode: "auto" } as const,
        scale,
        language,
        projection: () => {
          const target = viewer.current;
          const element = canvas.current;
          if (target === null || element === null || loaded.current === "") return null;
          const rootM = evaluateState(asset, trackedQuery({ asset, selection: placement.pick, offsetS: placement.offsetS, track: { input: placement, timelineS } }, clock.state.frame / clock.state.fps)).bones[asset.rig.root]?.origin.x ?? 0;
          const reading = routePlayback(asset, placement, clock.state.frame / clock.state.fps, timelineS);
          return viewerProjection(target, element, matrices, { ...reading.position, yawDeg: placement.yawDeg + reading.heading, rootM });
        },
      };
      const layer = known.get(placement.id);
      if (layer === undefined) known.set(placement.id, new FlowStage(host.current, options));
      else layer.update(options);
    }
  });
  useEffect(() => () => {
    for (const layer of flows.current.values()) layer.dispose();
    flows.current.clear();
  }, []);
  const apply = (): void => {
    const current = viewer.current;
    if (current === null || loaded.current === "") return;
    const wanted = latest.current;
    current.setVariant(variantOf(wanted.view));
    current.setScene(sceneIdOf(wanted.scale, modeOf(wanted.view)));
    current.setAnimation(TIMELINE_ANIMATION, wanted.clock.state.frame / wanted.clock.state.fps);
    current.setLoop(false);
    current.setFollow("off");
    current.setPreset(wanted.camera);
  };
  useEffect(() => {
    if (canvas.current === null) return;
    canvas.current.style.setProperty("--semio-viewer-background", surface);
    viewer.current?.requestRender();
  }, [surface]);
  useEffect(() => {
    if (loaded.current !== "" && viewer.current !== null) apply();
  }, [view, camera]);
  useEffect(() => {
    const seek = (): void => { viewer.current?.seek(clock.state.frame / clock.state.fps); updateMarker(); };
    seek();
    return clock.subscribe(seek);
  }, [clock]);
  useEffect(() => {
    job.current?.abort();
    exportJob.current?.abort();
    documentRef.current = null;
    job.current = null;
    if (drawn.length === 0) {
      loaded.current = "";
      setStage({ phase: "idle", fraction: 0, message: "" });
      return;
    }
    setStage({ phase: "preparing", fraction: 0, message: t("model.phase.model") });
    const timer = setTimeout(() => {
      const controller = new AbortController();
      job.current = controller;
      void (async () => {
        setStage({ phase: "preparing", fraction: 0, message: t("model.phase.model") });
        try {
          const document = await preparePlayground({ placements: drawn, assets, scale, view, style, stylings, language, timelineS, ...(season && { season }) }, {
            signal: controller.signal,
            progress: (fraction, phase) => setStage({ phase: "preparing", fraction: fraction * WEIGHTS.prepare, message: fraction === 1 ? t("playground.model.composing") : t(`model.phase.${phase}` as Key) }),
          });
          order.current = drawn.map((placement) => placement.id);
          const target = viewer.current;
          if (target === null) return;
          let ready = false;
          const stopProgress = target.on("progress", ({ fraction }) => setStage({ phase: "preparing", fraction: WEIGHTS.prepare + WEIGHTS.compose + (1 - WEIGHTS.prepare - WEIGHTS.compose) * fraction, message: t("model.phase.scene") }));
          const stopReady = target.on("ready", () => (ready = true));
          try {
            await target.setDocument(document, controller.signal);
          } finally {
            stopProgress();
            stopReady();
          }
          if (controller.signal.aborted || !ready) return;
          documentRef.current = document;
          loaded.current = key;
          job.current = null;
          apply();
          setStage({ phase: "ready", fraction: 1, message: "" });
        } catch (error) {
          if (controller.signal.aborted && isAbort(controller.signal.reason ?? error)) return setStage({ phase: "cancelled", fraction: 0, message: "" });
          if (isAbort(error)) return setStage({ phase: "cancelled", fraction: 0, message: "" });
          setStage({ phase: "error", fraction: 0, message: error instanceof Error ? error.message : String(error) });
        }
      })();
    }, settleMs);
    return () => {
      clearTimeout(timer);
    };
  }, [key, attempt, t]);
  useEffect(() => () => { job.current?.abort(); exportJob.current?.abort(); }, []);
  useEffect(() => { updateMarker(); updateRoute(); }, [props.selected, placements, stage.phase, timelineS]);
  useEffect(() => {
    if (host.current === null || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => { updateMarker(); updateRoute(); });
    observer.observe(host.current);
    return () => observer.disconnect();
  }, []);
  const cancel = (): void => {
    job.current?.abort();
    job.current = null;
    setStage({ phase: "cancelled", fraction: 0, message: "" });
  };
  const names = skipped.map((placement) => assets.get(placement.asset)?.title[language] ?? placement.asset);
  const rangeEnd = exportEnd ?? timelineS;
  const animatedExport = exportFormat === "json" || (exportFormat !== "png" && exportMotion === "animation");
  const trackCount = documentRef.current?.animations.find((animation) => animation.id === TIMELINE_ANIMATION)?.tracks.length ?? 0;
  const validRange = Number.isFinite(exportStart) && Number.isFinite(rangeEnd) && exportStart >= 0 && rangeEnd <= timelineS && rangeEnd - exportStart >= 1e-6 && Number.isInteger(exportFps) && exportFps >= 1 && exportFps <= 60 && Math.ceil((rangeEnd - exportStart) * exportFps) + 1 <= 36000 && (Math.ceil((rangeEnd - exportStart) * exportFps) + 1) * trackCount <= 2000000;
  const canExport = stage.phase === "ready" && !props.pending && loaded.current === key && skipped.length === 0 && exportProgress === null;
  const canCapture = canExport && !contextLost && viewer.current !== null;
  const exportModel = async (format: ModelExportOption, quick = false): Promise<void> => {
    const document = documentRef.current;
    if (document === null || exportJob.current !== null || skipped.length > 0) return;
    const controller = new AbortController();
    exportJob.current = controller;
    setExportOutcome(null);
    setExportProgress({ done: 0, total: 1, label: t("playground.export.progress") });
    try {
      if (format === "png") {
        controller.signal.throwIfAborted();
        if (viewer.current === null || contextLost || stage.phase !== "ready") throw new Error(t("detail.export.viewportWait"));
        const timeS = clock.state.frame / clock.state.fps;
        const blob = await encodeViewportPng(viewer.current.snapshot(), [...flows.current.values()].map((flow) => flow.captureCanvas()), controller.signal);
        controller.signal.throwIfAborted();
        const filename = seasonedName(`staffage-playground_${view}_1-${scale}-t${timeS.toFixed(2).replace(".", "p")}.png`, latest.current.season);
        downloadBlob(filename, blob);
        setExportOutcome({ kind: "info", text: t("playground.export.done", { filename, kb: Math.max(1, Math.round(blob.size / 1024)) }) });
        return;
      }
      const timeS = clock.state.frame / clock.state.fps;
      const { exportPlaygroundModel } = await import("../📤️export/🧊️model/🟦️.ts");
      const selectedView = quick ? view : exportView ?? view;
      const still = !quick && format !== "json" && exportMotion === "still";
      const options = { signal: controller.signal, ...(format === "json" ? {} : { scene: sceneIdOf(scale, modeOf(selectedView)), variant: variantOf(selectedView) }), ...(still ? { stillTimeS: timeS } : !quick ? { range: { startS: exportStart, endS: rangeEnd, fps: exportFps } } : {}), progress: (fraction: number) => setExportProgress({ done: Math.round(fraction * 100), total: 100, label: t("playground.export.progress") }) };
      const fine = !quick && format !== "json" && geometryQuality === "fine";
      const blob = fine
        ? await (await import("../📤️export/🧊️model/🎚️quality/🟦️.ts")).exportFinePlaygroundModel({ placements: drawn, assets: new Map(drawn.map((placement) => [placement.asset, assets.get(placement.asset)!])), scale, view, style, ...(stylings === undefined ? {} : { stylings: new Map(drawn.flatMap((placement) => { const styling = stylings.get(placement.asset); return styling === undefined ? [] : [[placement.asset, styling] as const]; })) }), language, timelineS, ...(season && { season }) }, format, options)
        : await exportPlaygroundModel(document, format, options);
      controller.signal.throwIfAborted();
      const filename = seasonedName(`staffage-playground${format === "json" ? "" : `_${selectedView}`}_1-${scale}${fine ? "-fine" : ""}${still ? `-t${timeS.toFixed(2).replace(".", "p")}` : !quick ? `-t${exportStart.toFixed(2).replace(".", "p")}-${rangeEnd.toFixed(2).replace(".", "p")}` : ""}.${format}`, latest.current.season);
      downloadBlob(filename, blob);
      setExportOutcome({ kind: "info", text: t("playground.export.done", { filename, kb: Math.max(1, Math.round(blob.size / 1024)) }) });
    } catch (error) {
      setExportOutcome(controller.signal.aborted ? { kind: "info", text: t("playground.export.cancelled") } : { kind: "error", text: t("playground.export.failed", { reason: error instanceof Error ? error.message : String(error) }) });
    } finally {
      exportJob.current = null;
      setExportProgress(null);
    }
  };
  return (
    <div className={props.className} data-model-playground="" data-state={stage.phase} data-scale={scale} data-parts={drawn.length} lang={language} style={{ display: "flex", flexDirection: "column", gap: "0.5rem", blockSize: "100%", minBlockSize: 0 }}>
      <Bar below="never" wrap>
        {CAMERA_PRESETS.map((name) => (
          <Button key={name} grouped aria-pressed={camera === name} onClick={() => props.onCamera?.(name)} data-preset={name}>{t(`model.camera.${name}` as Key)}</Button>
        ))}
        {drawingId === null ? null : <><Button onClick={finishDrawing}>{t("playground.path.done")}</Button><Button title={language === "de" ? "Bereits hinzugefügte Wegpunkte bleiben erhalten" : "Waypoints already added remain"} onClick={finishDrawing}>{language === "de" ? "Zeichnen abbrechen" : "Cancel drawing"}</Button></>}
        {props.selected && placements.some((placement) => placement.id === props.selected) ? <button type="button" aria-label={language === "de" ? "Aktionen für Platzierung" : "Placement actions"} aria-haspopup="menu" aria-expanded={menu !== null} className="min-h-11 min-w-11 border border-current bg-background px-2 text-foreground focus-visible:outline-2" onClick={(event) => { menuOrigin.current = event.currentTarget; setMenuAnchor(targetAnchor(event.currentTarget)); setMenu(props.selected ?? null); }}>{language === "de" ? "Aktionen" : "Actions"} ⋯</button> : null}
      </Bar>
      <Bar wrap>
        <Button grouped variant="primary" disabled={!canExport} onClick={() => void exportModel("glb", true)}>{t("playground.export.quickGlb")}</Button>
        <QuickExportMenu label={t("action.quickExportFormats")} disabled={!canExport} actions={() => [...MODEL_FORMATS.map(({ value, label }) => ({ label, run: () => void exportModel(value, true) })), { label: t("detail.format.viewport-png"), unavailable: canCapture ? undefined : t("detail.export.viewportWait"), run: () => void exportModel("png", true) }]} />
        <SelectField label={t("playground.export.format")} value={exportFormat} onChange={setExportFormat} options={[...MODEL_FORMATS, { value: "png", label: t("detail.format.viewport-png") }]} />
        {exportFormat === "json" || exportFormat === "png" ? null : <SelectField label={t("playground.export.modelView")} value={exportView ?? view} onChange={(value: View) => setExportView(value)} options={VIEWS.map((candidate) => ({ value: candidate, label: t(`playground.view.${candidate}` as Key) }))} />}
        {exportFormat !== "json" && exportFormat !== "png" ? <SelectField label={t("detail.export.geometryQuality")} value={geometryQuality} onChange={(value: "authored" | "fine") => setGeometryQuality(value)} options={[{ value: "authored", label: t("detail.export.geometryAuthored") }, { value: "fine", label: t("detail.export.geometryFine") }]} /> : null}
        {exportFormat !== "json" && exportFormat !== "png" ? <SelectField label={t("playground.export.motion")} value={exportMotion} onChange={(value: "animation" | "still") => setExportMotion(value)} options={[{ value: "animation", label: t("playground.export.animated") }, { value: "still", label: t("playground.export.still") }]} /> : null}
        {animatedExport ? <><NumberField label={t("playground.export.start")} unit="s" value={exportStart} min={0} max={timelineS} step={0.1} onChange={(value) => value !== null && setExportStart(value)} /><NumberField label={t("playground.export.end")} unit="s" value={rangeEnd} min={0} max={timelineS} step={0.1} onChange={setExportEnd} /><NumberField label={t("playground.export.modelFps")} unit="fps" value={exportFps} min={1} max={60} step={1} onChange={(value) => value !== null && setExportFps(value)} /></> : null}
        <Button grouped disabled={!canExport || (exportFormat === "png" && !canCapture) || (animatedExport && !validRange)} onClick={() => void exportModel(exportFormat)}>{t("playground.export.run")}</Button>
      </Bar>
      {animatedExport ? <Note>{t(validRange ? "playground.export.modelRangeHint" : "playground.export.modelRangeInvalid")}</Note> : null}
      {exportFormat === "png" ? <Note>{t("detail.export.viewportHint")}</Note> : exportFormat !== "json" ? <Note>{t("detail.export.geometryHint")}</Note> : null}
      {exportFormat === "fbx" ? <Note>{t("playground.export.fbxLimits")}</Note> : null}
      {exportProgress === null ? null : <ProgressNotice label={exportProgress.label} done={exportProgress.done} total={exportProgress.total} cancelLabel={t("action.cancel")} onCancel={() => exportJob.current?.abort()} />}
      {exportOutcome === null ? null : <Notice kind={exportOutcome.kind} compact title={exportOutcome.text} />}
      {stage.phase === "preparing" ? <ProgressNotice label={`${stage.message === "" ? t("model.progress") : stage.message}`} done={Math.round(stage.fraction * 100)} total={100} cancelLabel={t("model.cancel")} onCancel={cancel} /> : null}
      {stage.phase === "cancelled" ? <Notice kind="info" compact title={t("model.cancelled")} actions={<Button onClick={() => setAttempt((count) => count + 1)}>{t("model.retry")}</Button>} /> : null}
      {stage.phase === "error" ? <Notice kind="error" compact title={t("model.error")} actions={<Button onClick={() => setAttempt((count) => count + 1)}>{t("model.retry")}</Button>}>{t("model.errorBody", { message: stage.message })}</Notice> : null}
      {skipped.length > 0 ? <Notice kind="unavailable" compact title={t("playground.model.skipped", { count: skipped.length, scale })}>{names.join(", ")}</Notice> : null}
      {drawn.length === 0 && skipped.length === 0 ? <Notice kind="empty" compact title={t("playground.empty.title")}>{t("playground.model.empty")}</Notice> : null}
      <div ref={host} style={{ position: "relative", flex: "1 1 0", minBlockSize: "6rem", border: "1px solid currentColor" }}>
        <canvas ref={canvas} tabIndex={0} data-model-canvas="" onKeyDown={(event) => { if ((event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) && props.selected) { event.preventDefault(); menuOrigin.current = null; setMenuAnchor(targetAnchor(marker.current && !marker.current.hidden ? marker.current : event.currentTarget)); setMenu(props.selected); } }} style={{ display: "block", inlineSize: "100%", blockSize: "100%", minBlockSize: 0 }} onPointerMove={(event) => {
          if (event.pointerType === "touch" || event.buttons !== 0) return;
          const { clientX, clientY } = event;
          cancelAnimationFrame(hoverFrame.current);
          hoverFrame.current = requestAnimationFrame(() => { const hit = viewer.current?.pickAt(clientX, clientY); hovered.current = hit ? placementOf(hit.node, order.current) : null; updateMarker(); });
        }} onPointerLeave={() => { cancelAnimationFrame(hoverFrame.current); hovered.current = null; updateMarker(); }} onContextMenu={(event) => {
          const hit = viewer.current?.pickAt(event.clientX, event.clientY);
          const id = hit ? placementOf(hit.node, order.current) : null;
          if (id !== null) { event.preventDefault(); menuOrigin.current = null; props.onSelect?.(id); setMenuAnchor({ x: event.clientX, y: event.clientY }); setMenu(id); }
        }} />
        <svg ref={routeOverlay} aria-hidden="true" data-model-route="" style={{ position: "absolute", inset: 0, width: "100%", height: "100%", pointerEvents: "none", overflow: "hidden" }}>
          <path d="" fill="none" stroke="var(--background, white)" strokeWidth="5" strokeDasharray="5 4" strokeLinecap="round" strokeLinejoin="round" />
          <path d="" fill="none" stroke="currentColor" strokeWidth="2" strokeDasharray="5 4" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
        {viewer.current !== null && canvas.current !== null && host.current !== null && loaded.current !== "" && props.ground !== undefined && props.onPath !== undefined && drawingId === null && props.selected !== null && props.selected !== undefined ? (() => {
          const placement = placements.find((item) => item.id === props.selected);
          return placement === undefined ? null : <WaypointHandles viewer={viewer.current!} canvas={canvas.current!} host={host.current!} placement={placement} lengthM={props.ground!.lengthM} depthM={props.ground!.depthM} language={language} onPath={props.onPath!} onPreview={(index, point) => { waypointPreview.current = point === null ? null : { id: placement.id, index, point }; updateRoute(); }} />;
        })() : null}
        {drawingId !== null && viewer.current !== null && canvas.current !== null && host.current !== null && loaded.current !== "" && props.ground !== undefined && props.onAddWaypoint !== undefined ? (() => {
          const placement = placements.find((item) => item.id === drawingId);
          return placement === undefined ? null : <DrawSurface viewer={viewer.current!} canvas={canvas.current!} host={host.current!} placement={placement} lengthM={props.ground!.lengthM} depthM={props.ground!.depthM} language={language} onAdd={props.onAddWaypoint!} onDone={finishDrawing} />;
        })() : null}
        <div ref={hoverMarker} hidden aria-hidden="true" data-hover-marker="" style={{ position: "absolute", pointerEvents: "none", width: "2rem", height: "2rem", border: "2px dashed currentColor", borderRadius: "50%", transform: "translate(-50%, -50%)" }} />
        <div ref={marker} hidden aria-hidden="true" data-selection-marker="" style={{ position: "absolute", pointerEvents: "none", width: "2rem", height: "2rem", border: "3px solid currentColor", borderRadius: "50%", boxShadow: "0 0 0 2px var(--background, white)", transform: "translate(-50%, -50%)" }} />
        {menu !== null ? <ContextActions anchor={menuAnchor} label={language === "de" ? "Aktionen für Platzierung" : "Placement actions"} actions={[...(props.onAddWaypoint === undefined || props.ground === undefined ? [] : [{ label: t("playground.path.draw"), run: () => { drawOrigin.current = menuOrigin.current ?? canvas.current; setDrawingId(menu); } }]), { label: language === "de" ? "Duplizieren" : "Duplicate", run: () => props.onDuplicate?.(menu) }, { label: language === "de" ? "Entfernen" : "Remove", run: () => props.onRemove?.(menu) }]} close={(restore) => { if (restore) { if (menuOrigin.current?.isConnected) menuOrigin.current.focus(); else canvas.current?.focus(); } setMenu(null); }} /> : null}
      </div>
    </div>
  );
}
