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
import { ModelViewer, type ViewerStatus } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🟦️.ts";
import type { ModelDocument } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { StaffageClock } from "../../⏱️clock/🧱️core/🟦️.ts";
import { translator, type Key } from "../../🌐️i18n/🟦️.ts";
import type { Placement } from "../../💾️persistence/🟦️.ts";
import { flowsIn } from "../../🌊️flow/🟦️.ts";
import { figureAir, type AirView } from "../../🌊️flow/🌬️air/🟦️.ts";
import { FlowStage } from "../../🌊️flow/🖥️stage/🟦️.ts";
import { evaluateState } from "../../🧮️pipeline/🟦️.ts";
import { trackedQuery } from "../../📍️placed/🟦️.tsx";
import { prepareModel } from "../../🧊️spatial/🏭️prepare/🟦️.ts";
import { newMatrices, viewerProjection } from "../../🧊️spatial/🌊️projection/🟦️.ts";
import { CAMERA_PRESETS, variantOf, type CameraPresetName } from "../../🧊️spatial/🟦️.ts";
import { ContextActions, targetAnchor } from "../../🪟️chrome/📋️context/🟦️.tsx";
import { Bar, Button, Note, Notice, NumberField, ProgressNotice, SelectField } from "../../🪟️chrome/🟦️.tsx";
import { downloadBlob } from "../📤️export/🟦️.ts";
import { QuickExportMenu } from "../📤️export/⚡️quick/🟦️.tsx";
import type { PlaygroundModelFormat } from "../📤️export/🧊️model/🟦️.ts";
import { clipOf, restQuery, routeClips, windowEndS, playable } from "../🎞️timeline/🟦️.ts";
import { headingAt, positionAt } from "../🚶️movement/🟦️.ts";
import { composePlayground, placementOf, TIMELINE_ANIMATION, type Floor, type Part } from "./🧩️compose/🟦️.ts";

const MODEL_FORMATS: readonly { readonly value: PlaygroundModelFormat; readonly label: string }[] = [{ value: "glb", label: "GLB" }, { value: "fbx", label: "FBX" }, { value: "json", label: "JSON" }];

/** 🟫️ The floor under the placements: their footprints and a margin, at least 4 m by 4 m, a grid line every metre. */
export function floorOf(placements: readonly Placement[], assets: ReadonlyMap<string, Asset>): Floor {
  const margin = 1.5;
  const boxes = placements.map((placement) => {
    const asset = assets.get(placement.asset);
    const reach = Math.max(asset?.dimensions.widthM ?? 0.5, asset?.dimensions.depthM ?? 0.5) / 2;
    return { minX: placement.xM - reach, maxX: placement.xM + reach, minZ: placement.zM - reach, maxZ: placement.zM + reach };
  });
  const minX = Math.min(...boxes.map((box) => box.minX), 0) - margin;
  const maxX = Math.max(...boxes.map((box) => box.maxX), 0) + margin;
  const minZ = Math.min(...boxes.map((box) => box.minZ), 0) - margin;
  const maxZ = Math.max(...boxes.map((box) => box.maxZ), 0) + margin;
  const grow = (low: number, high: number): readonly [number, number] => (high - low >= 4 ? [low, high] : [(low + high) / 2 - 2, (low + high) / 2 + 2]);
  const [lowX, highX] = grow(minX, maxX);
  const [lowZ, highZ] = grow(minZ, maxZ);
  return { minXM: Math.floor(lowX), maxXM: Math.ceil(highX), minZM: Math.floor(lowZ), maxZM: Math.ceil(highZ), stepM: 1 };
}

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
  const { placements, assets, scale, view, style, stylings, camera, surface, language, clock, timelineS, settleMs = 200 } = props;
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
  const [exportFormat, setExportFormat] = useState<PlaygroundModelFormat>("glb");
  const [exportView, setExportView] = useState<View | null>(null);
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
  const hovered = useRef<string | null>(null);
  const hoverFrame = useRef(0);
  const [menu, setMenu] = useState<string | null>(null);
  const [menuAnchor, setMenuAnchor] = useState({ x: 0, y: 0 });
  const menuOrigin = useRef<HTMLButtonElement | null>(null);
  const flows = useRef(new Map<string, FlowStage>());
  const matrices = useMemo(newMatrices, []);
  const updateMarker = (): void => {
    const target = viewer.current, element = canvas.current;
    for (const [mark, id] of [[marker.current, latest.current.selected], [hoverMarker.current, hovered.current]] as const) {
      if (mark === null) continue;
      const placement = latest.current.placements.find((item) => item.id === id);
      if (target === null || element === null || loaded.current === "" || placement === undefined) { mark.hidden = true; continue; }
      const position = positionAt(placement, latest.current.clock.state.frame / latest.current.clock.state.fps, latest.current.timelineS);
      const projection = viewerProjection(target, element, matrices);
      const point: [number, number] = [0, 0];
      if (projection === null || !projection.project({ x: position.xM, y: 0, z: position.zM }, point)) { mark.hidden = true; continue; }
      mark.hidden = false;
      mark.style.left = `${point[0]}px`;
      mark.style.top = `${point[1]}px`;
    }
  };
  const drawn = useMemo(() => placements.filter((placement) => {
    const asset = assets.get(placement.asset);
    return asset !== undefined && authoredScales(asset.volumes).includes(scale);
  }), [placements, assets, scale]);
  const skipped = useMemo(() => placements.filter((placement) => !drawn.includes(placement) && assets.has(placement.asset)), [placements, drawn, assets]);
  const stylingOf = (placement: Placement): Styling | undefined => (style === "realistic" ? undefined : stylings?.get(placement.asset));
  const key = JSON.stringify([scale, timelineS, drawn.map((placement) => [placement.id, serialOf(assets.get(placement.asset)!), stylingOf(placement) === undefined ? "realistic" : style, placement.xM, placement.zM, placement.yawDeg, placement.pick, placement.offsetS, placement.startS, placement.durationS, placement.speed, placement.loop, placement.holdS, placement.path, placement.autoTiming, placement.speedMS, placement.phases])]);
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
    created.on("pick", ({ hit }) => {
      if (hit === null) return;
      const id = placementOf(hit.node, order.current);
      if (id !== null) latest.current.onSelect?.(id);
    });
    created.on("camera", () => {
      for (const flow of flows.current.values()) flow.redraw();
      updateMarker();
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
          return viewerProjection(target, element, matrices, { ...positionAt(placement, clock.state.frame / clock.state.fps, timelineS), yawDeg: placement.yawDeg + headingAt(placement, clock.state.frame / clock.state.fps, timelineS), rootM });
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
          const parts: Part[] = [];
          for (const [index, placement] of drawn.entries()) {
            const asset = assets.get(placement.asset)!;
            const styling = stylingOf(placement);
            const chosen = playable(asset, placement.pick);
            const query = restQuery(asset, chosen);
            let document = await prepareModel(asset, { view, style: styling === undefined ? "realistic" : style, ...(styling === undefined ? {} : { styling }), scale, language, query, scales: [scale] }, {
              signal: controller.signal,
              progress: (fraction, phase) => setStage({ phase: "preparing", fraction: ((index + fraction) / drawn.length) * WEIGHTS.prepare, message: t(`model.phase.${phase}` as Key) }),
            });
            const routeWindows = routeClips(asset, placement, chosen, timelineS);
            const additional = [...new Set(routeWindows.flatMap((entry) => entry.pick?.kind === "clip" ? [entry.pick.clip] : []))].filter((id) => !document.animations.some((animation) => animation.id === id));
            for (const id of additional) {
              const phaseDocument = await prepareModel(asset, { view, style: styling === undefined ? "realistic" : style, ...(styling === undefined ? {} : { styling }), scale, language, query: { kind: "clip", clip: id, timeS: 0 }, scales: [scale] }, { signal: controller.signal, progress: (fraction, phase) => setStage({ phase: "preparing", fraction: ((index + fraction) / drawn.length) * WEIGHTS.prepare, message: t(`model.phase.${phase}` as Key) }) });
              document = { ...document, animations: [...document.animations, ...phaseDocument.animations] };
            }
            const segments = routeWindows.flatMap((entry, phaseIndex) => {
              const phaseClip = clipOf(asset, entry.pick);
              return phaseClip === undefined ? [] : [{ animation: phaseClip.id, window: { startS: entry.startS, endS: entry.endS, speed: entry.speed, offsetS: phaseIndex === 0 ? placement.offsetS : 0, loop: placement.loop, holdS: placement.holdS, clipS: phaseClip.durationS } }];
            });
            const clip = clipOf(asset, chosen);
            parts.push({
              id: placement.id,
              document,
              xM: placement.xM,
              zM: placement.zM,
              yawDeg: placement.yawDeg,
              route: placement,
              segments,
              animation: query.kind === "clip" ? query.clip : null,
              pose: query.kind === "pose" ? query.pose : null,
              window: clip === undefined ? null : { startS: placement.startS, endS: windowEndS(placement, timelineS), speed: placement.speed, offsetS: placement.offsetS, loop: placement.loop, holdS: placement.holdS, clipS: clip.durationS },
              plantNode: asset.rig.root,
            });
          }
          controller.signal.throwIfAborted();
          setStage({ phase: "preparing", fraction: WEIGHTS.prepare, message: t("playground.model.composing") });
          order.current = parts.map((part) => part.id);
          const document = composePlayground(parts, { id: "playground", timelineS, floor: floorOf(drawn, assets) });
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
  useEffect(() => { updateMarker(); }, [props.selected, placements, stage.phase, timelineS]);
  useEffect(() => {
    if (host.current === null || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(updateMarker);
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
  const animatedExport = exportFormat === "json" || exportMotion === "animation";
  const trackCount = documentRef.current?.animations.find((animation) => animation.id === TIMELINE_ANIMATION)?.tracks.length ?? 0;
  const validRange = Number.isFinite(exportStart) && Number.isFinite(rangeEnd) && exportStart >= 0 && rangeEnd <= timelineS && rangeEnd - exportStart >= 1e-6 && Number.isInteger(exportFps) && exportFps >= 1 && exportFps <= 60 && Math.ceil((rangeEnd - exportStart) * exportFps) + 1 <= 36000 && (Math.ceil((rangeEnd - exportStart) * exportFps) + 1) * trackCount <= 2000000;
  const canExport = stage.phase === "ready" && skipped.length === 0 && exportProgress === null;
  const exportModel = async (format: PlaygroundModelFormat, quick = false): Promise<void> => {
    const document = documentRef.current;
    if (document === null || exportJob.current !== null || skipped.length > 0) return;
    const controller = new AbortController();
    exportJob.current = controller;
    setExportOutcome(null);
    setExportProgress({ done: 0, total: 1, label: t("playground.export.progress") });
    const timeS = clock.state.frame / clock.state.fps;
    try {
      const { exportPlaygroundModel } = await import("../📤️export/🧊️model/🟦️.ts");
      const selectedView = quick ? view : exportView ?? view;
      const still = !quick && format !== "json" && exportMotion === "still";
      const blob = await exportPlaygroundModel(document, format, { signal: controller.signal, scene: sceneIdOf(scale, modeOf(selectedView)), variant: variantOf(selectedView), ...(still ? { stillTimeS: timeS } : !quick ? { range: { startS: exportStart, endS: rangeEnd, fps: exportFps } } : {}), progress: (fraction) => setExportProgress({ done: Math.round(fraction * 100), total: 100, label: t("playground.export.progress") }) });
      controller.signal.throwIfAborted();
      const filename = `staffage-playground_${selectedView}_1-${scale}${still ? `-t${timeS.toFixed(2).replace(".", "p")}` : !quick ? `-t${exportStart.toFixed(2).replace(".", "p")}-${rangeEnd.toFixed(2).replace(".", "p")}` : ""}.${format}`;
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
        {props.selected && placements.some((placement) => placement.id === props.selected) ? <button type="button" aria-label={language === "de" ? "Aktionen für Platzierung" : "Placement actions"} aria-haspopup="menu" aria-expanded={menu !== null} className="min-h-11 min-w-11 border border-current bg-background px-2 text-foreground focus-visible:outline-2" onClick={(event) => { menuOrigin.current = event.currentTarget; setMenuAnchor(targetAnchor(event.currentTarget)); setMenu(props.selected ?? null); }}>{language === "de" ? "Aktionen" : "Actions"} ⋯</button> : null}
      </Bar>
      <Bar wrap>
        <Button grouped variant="primary" disabled={!canExport} onClick={() => void exportModel("glb", true)}>{t("playground.export.quickGlb")}</Button>
        <QuickExportMenu label={t("playground.export.quickFormats")} disabled={!canExport} actions={() => MODEL_FORMATS.map(({ value, label }) => ({ label, run: () => void exportModel(value, true) }))} />
        <SelectField label={t("playground.export.format")} value={exportFormat} onChange={setExportFormat} options={MODEL_FORMATS} />
        {exportFormat === "json" ? null : <SelectField label={t("playground.export.modelView")} value={exportView ?? view} onChange={(value: View) => setExportView(value)} options={VIEWS.map((candidate) => ({ value: candidate, label: t(`playground.view.${candidate}` as Key) }))} />}
        {exportFormat !== "json" ? <SelectField label={t("playground.export.motion")} value={exportMotion} onChange={(value: "animation" | "still") => setExportMotion(value)} options={[{ value: "animation", label: t("playground.export.animated") }, { value: "still", label: t("playground.export.still") }]} /> : null}
        {animatedExport ? <><NumberField label={t("playground.export.start")} unit="s" value={exportStart} min={0} max={timelineS} step={0.1} onChange={(value) => value !== null && setExportStart(value)} /><NumberField label={t("playground.export.end")} unit="s" value={rangeEnd} min={0} max={timelineS} step={0.1} onChange={setExportEnd} /><NumberField label={t("playground.export.modelFps")} unit="fps" value={exportFps} min={1} max={60} step={1} onChange={(value) => value !== null && setExportFps(value)} /></> : null}
        <Button grouped disabled={!canExport || (animatedExport && !validRange)} onClick={() => void exportModel(exportFormat)}>{t("playground.export.run")}</Button>
      </Bar>
      {animatedExport ? <Note>{t(validRange ? "playground.export.modelRangeHint" : "playground.export.modelRangeInvalid")}</Note> : null}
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
        <div ref={hoverMarker} hidden aria-hidden="true" data-hover-marker="" style={{ position: "absolute", pointerEvents: "none", width: "2rem", height: "2rem", border: "2px dashed currentColor", borderRadius: "50%", transform: "translate(-50%, -50%)" }} />
        <div ref={marker} hidden aria-hidden="true" data-selection-marker="" style={{ position: "absolute", pointerEvents: "none", width: "2rem", height: "2rem", border: "3px solid currentColor", borderRadius: "50%", boxShadow: "0 0 0 2px var(--background, white)", transform: "translate(-50%, -50%)" }} />
        {menu !== null ? <ContextActions anchor={menuAnchor} label={language === "de" ? "Aktionen für Platzierung" : "Placement actions"} actions={[{ label: language === "de" ? "Duplizieren" : "Duplicate", run: () => props.onDuplicate?.(menu) }, { label: language === "de" ? "Entfernen" : "Remove", run: () => props.onRemove?.(menu) }]} close={(restore) => { if (restore) { if (menuOrigin.current?.isConnected) menuOrigin.current.focus(); else canvas.current?.focus(); } setMenu(null); }} /> : null}
      </div>
    </div>
  );
}
