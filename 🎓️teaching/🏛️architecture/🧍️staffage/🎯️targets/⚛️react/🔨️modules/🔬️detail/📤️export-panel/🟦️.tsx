/** 📤️ The export controls of an asset: every format with its honest state in this browser, options, progress with cancel, and a spoken result.
 *
 * Capabilities are probed once from the real runtime: an unsupported browser feature (WebM, MP4, canvas) is shown as `unsupported` with the reason, a missing writer (the DWG WebAssembly writer) as `unavailable`.
 * One export runs at a time; cancelling aborts it through the job's signal. `capabilities`, `host`, `exporter` and `save` are seams for hosts and tests.
 *
 * @see ../../📤️downloads/🟦️.ts — `exportFigure`, `exportCapabilities`, `saveExport`
 */
import { authoredScales } from "@teaching/staffage";
import { useEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { EXPORT_FORMATS, MODEL_REFUSALS, VIEWS, formatNumber, modelFormats } from "@teaching/staffage";
import type { Asset, Clip, EvaluationQuery, Language, Text, View } from "@teaching/staffage";
import { DrawingScaleField } from "../../🎛️viewer/📐️scale/🟦️.tsx";
import { exportDwgCapability, exportFigure, frameExportDuration, immediateExportCapabilities, isSpatialExport, saveBlob, saveExport } from "../../📤️downloads/🟦️.ts";
import type { ExportCapabilities, ExportFormat, ExportHost, ExportResult, FormatCapability } from "../../📤️downloads/🟦️.ts";
import { QuickExportMenu } from "../../📤️downloads/⚡️quick/🟦️.tsx";
import type { DepictionRequest } from "../../🧮️pipeline/🟦️.ts";
import { translator, type Key } from "../../🌐️i18n/🟦️.ts";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { VIEW_NAMES } from "../../🗣️labels/🟦️.ts";
import { VIEWPOINT_PHRASES, isDrawn, type ViewpointKey } from "../../🔭️viewpoints/🟦️.ts";
import { namedPoses } from "../../🔎️search/🟦️.ts";
import { Disclosure, Bar, Button, Cell, Column, Note, Notice, NumberField, ProgressNotice, SelectField, Section, SectionTitle, SharedBorderRow, Tag } from "../../🪟️chrome/🟦️.tsx";
import type { ViewportCapture } from "../../🧊️spatial/🖥️stage/🟦️.ts";

const FORMATS: readonly ExportFormat[] = EXPORT_FORMATS.filter((format): format is ExportFormat => format !== "component");
const FRAMED: readonly ExportFormat[] = ["png-sequence", "mp4", "webm"];

const both = (key: Key): Text => ({ en: translator("en")(key), de: translator("de")(key) });

type PanelFormat = ExportFormat | "viewport-png";
type Outcome = { readonly kind: "done"; readonly result: Extract<ExportResult, { status: "done" }> } | { readonly kind: "snapshot"; readonly filename: string; readonly size: number } | { readonly kind: "cancelled"; readonly format: PanelFormat } | { readonly kind: "unavailable"; readonly format: ExportFormat; readonly reason: Text } | { readonly kind: "error" };
type Running = { readonly format: PanelFormat; readonly done: number; readonly total: number; readonly label: string };
type ClipTiming = { readonly startS: number; readonly endS: number | null; readonly fps: number | null };
const DEFAULT_TIMING: ClipTiming = { startS: 0, endS: null, fps: null };

/** 📦️ The props of {@link ExportPanel}. */
export type ExportPanelProps = {
  readonly asset: Asset;
  readonly query: EvaluationQuery;
  readonly request: DepictionRequest;
  readonly viewpoint?: ViewpointKey;
  readonly language: Language;
  readonly capabilities?: ExportCapabilities;
  readonly host?: ExportHost;
  readonly exporter?: typeof exportFigure;
  readonly save?: (result: ExportResult) => void;
  readonly capture3d?: ViewportCapture | null;
  readonly options?: ExportSettings;
  readonly onOptions?: (settings: ExportSettings) => void;
};

/** 🎛️ The export settings a link may carry: PDF sheet, frame rate and duration (seconds, `null` = the clip). */
export type ExportSettings = { readonly sheet: "single" | "all-views"; readonly fps: number | null; readonly durationS: number | null };

/** 🏷️ The export panel. */
export function ExportPanel(props: ExportPanelProps): ReactElement {
  const { asset, query, request, language, host, exporter = exportFigure, save = saveExport } = props;
  const viewpoint: ViewpointKey = props.viewpoint ?? request.viewpoint;
  const drawing = isDrawn(viewpoint);
  const poses = namedPoses(asset);
  const [source, setSource] = useState<{ readonly pose?: string; readonly clip?: string; readonly glbClip?: string; readonly model?: string }>({});
  const pose = source.pose ?? (query.kind === "pose" && poses.some((candidate) => candidate.id === query.pose) ? query.pose : (poses.find((candidate) => candidate.id === asset.presentation.defaultPose) ?? poses[0])?.id ?? "");
  const clip = source.clip ?? (query.kind === "clip" && asset.clips.some((candidate) => candidate.id === query.clip) ? query.clip : asset.presentation.defaultClip);
  const model = source.model ?? (query.kind === "clip" ? `clip:${clip}` : `pose:${pose}`);
  const [glbSource, setGlbSource] = useState<"pose" | "clip">(poses.length > 0 ? "pose" : "clip");
  const glbClip = source.glbClip ?? clip;
  const [glbTiming, setGlbTiming] = useState<ClipTiming>(DEFAULT_TIMING);
  const [fbxTiming, setFbxTiming] = useState<ClipTiming>(DEFAULT_TIMING);
  const [glbQuality, setGlbQuality] = useState<"authored" | "fine">("authored");
  const [fbxQuality, setFbxQuality] = useState<"authored" | "fine">("authored");
  const clipFor = (id: string): Clip | undefined => asset.clips.find((candidate) => candidate.id === id);
  const timingOf = (item: Clip, timing: ClipTiming) => ({ startS: timing.startS, endS: timing.endS ?? item.durationS, fps: timing.fps ?? item.fps });
  const validTiming = (item: Clip | undefined, timing: ClipTiming): boolean => {
    if (item === undefined) return false;
    const { startS, endS, fps } = timingOf(item, timing);
    return Number.isFinite(startS) && Number.isFinite(endS) && Number.isFinite(fps) && fps > 0 && startS >= 0 && endS <= item.durationS && endS - startS >= 1e-6 && Math.ceil(item.durationS * fps) + 1 <= 36000;
  };
  const { t } = useArchive();
  const known = useMemo(() => props.capabilities ?? immediateExportCapabilities(host), [host, props.capabilities]);
  const [dwg, setDwg] = useState<FormatCapability>();
  const probeDwg = props.capabilities === undefined && asset.exports.includes("dwg");
  const [running, setRunning] = useState<Running | null>(null);
  const [copied, setCopied] = useState<"idle" | "done" | "blocked">("idle");
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const [localOptions, setLocalOptions] = useState<ExportSettings>({ sheet: "single", fps: null, durationS: null });
  const [cadScale, setCadScale] = useState<number | null>(null);
  const [cadView, setCadView] = useState<View | null>(null);
  const [rasterDpi, setRasterDpi] = useState(192);
  const settings = props.options ?? localOptions;
  const { sheet, fps, durationS: duration } = settings;
  const naturalDuration = frameExportDuration(asset, query, request);
  const updateOptions = (patch: Partial<ExportSettings>): void => {
    const next = { ...settings, ...patch };
    if (props.options === undefined) setLocalOptions(next);
    props.onOptions?.(next);
  };
  const controller = useRef<AbortController | null>(null);
  useEffect(() => {
    if (!probeDwg) return;
    let live = true;
    setDwg(undefined);
    void exportDwgCapability(host).then((found) => live && setDwg(found));
    return () => {
      live = false;
    };
  }, [host, probeDwg]);
  useEffect(() => () => controller.current?.abort(), []);
  const run = async (format: ExportFormat, quick = false): Promise<void> => {
    if (controller.current !== null) return;
    const job = new AbortController();
    controller.current = job;
    setOutcome(null);
    setRunning({ format, done: 0, total: 1, label: "" });
    const glbItem = clipFor(glbClip), fbxItem = clipFor(clip);
    const spatial = format === "glb" ? (glbSource === "clip" && glbItem !== undefined ? { clip: glbClip, animation: timingOf(glbItem, glbTiming) } : { pose }) : format === "fbx" ? { clip, ...(fbxItem === undefined ? {} : { animation: timingOf(fbxItem, fbxTiming) }) } : format === "model" ? (model.startsWith("clip:") ? { clip: model.slice(5) } : { pose: model.slice(5) }) : {};
    const cad = format === "dxf" || format === "dwg";
    const scale = { denominator: cadScale ?? request.scale.denominator };
    const options = quick ? { ...request } : { ...request, sheet, ...spatial, ...(format === "glb" || format === "fbx" ? { geometryQuality: format === "glb" ? glbQuality : fbxQuality } : {}), ...(cad ? { scale, view: cadView ?? request.view, ...(request.representation?.kind === "scale" ? { representation: { kind: "scale" as const, scale } } : {}) } : {}), ...(FRAMED.includes(format) ? { fps: Math.min(60, Math.max(12, fps ?? 30)), pixelsPerMm: Math.min(1200, Math.max(36, rasterDpi)) / 25.4, ...(duration === null ? {} : { durationS: duration }) } : {}) };
    try {
      const result = await exporter(asset, query, options, format, { signal: job.signal, progress: (done, total, label) => {
        if (controller.current === job && !job.signal.aborted) setRunning({ format, done, total, label: label[language] });
      } }, host);
      if (job.signal.aborted || result.status === "cancelled") setOutcome({ kind: "cancelled", format });
      else if (result.status === "done") {
        save(result);
        setOutcome({ kind: "done", result });
      } else setOutcome({ kind: "unavailable", format, reason: result.reason });
    } catch {
      setOutcome(job.signal.aborted ? { kind: "cancelled", format } : { kind: "error" });
    } finally {
      controller.current = null;
      setRunning(null);
    }
  };
  const capture = async (): Promise<void> => {
    if (props.capture3d == null || controller.current !== null || viewpoint !== "model") return;
    const job = new AbortController();
    controller.current = job;
    setOutcome(null);
    setRunning({ format: "viewport-png", done: 0, total: 1, label: "" });
    try {
      const blob = await props.capture3d(job.signal);
      job.signal.throwIfAborted();
      const filename = `${asset.id}.3d-${request.view}-1-${request.scale.denominator}.png`;
      saveBlob(filename, blob);
      setOutcome({ kind: "snapshot", filename, size: blob.size });
    } catch { setOutcome(job.signal.aborted ? { kind: "cancelled", format: "viewport-png" } : { kind: "error" }); }
    finally { controller.current = null; setRunning(null); }
  };
  const offered = FORMATS.filter((format) => asset.exports.includes(format === "model-zip" ? "model" : format));
  const producible = new Set<string>(modelFormats(asset));
  const snippet = `<staffage-figure asset="${asset.id}" view="${request.view}" viewpoint="${viewpoint}" scale="${request.scale.denominator}" lang="${language}"></staffage-figure>`;
  const needsClip = naturalDuration === null;
  const primaryFormat = drawing ? "svg" : "glb";
  const capabilityOf = (format: ExportFormat): FormatCapability | undefined => {
    if (isSpatialExport(format) && !producible.has(format === "model-zip" ? "model" : format)) {
      return { available: false, reason: authoredScales(asset.volumes).length === 0 ? MODEL_REFUSALS["model-no-authored-scale"] : both(format === "fbx" ? "model.exports.noClip" : "model.exports.noPose") };
    }
    return format === "dwg" ? props.capabilities?.dwg ?? dwg : known[format];
  };
  const reasonUnavailable = (format: ExportFormat): string | undefined => {
    const capability = capabilityOf(format);
    if (capability?.available === false) return capability.reason?.[language] ?? t("detail.export.unsupportedTitle");
    if (!isSpatialExport(format) && !drawing) return t("model.exports.drawingOnly");
    if (FRAMED.includes(format) && needsClip) return t("detail.export.needsClip");
    if (capability === undefined) return t("detail.export.probing");
  };
  return (
    <Section aria-labelledby="detail-export" data-section="export">
      <SectionTitle id="detail-export">{t("detail.export.title")}</SectionTitle>
      <Note>{t("detail.export.lede", { representation: VIEW_NAMES[request.view][language], viewpoint: VIEWPOINT_PHRASES[viewpoint][language], scale: request.scale.denominator })}</Note>
      <Bar>
        <Button grouped variant="primary" icon="file-archive" disabled={running !== null || !offered.includes(primaryFormat) || reasonUnavailable(primaryFormat) !== undefined} onClick={() => void run(primaryFormat, true)}>{t(drawing ? "detail.export.quickSvg" : "detail.export.quickGlb")}</Button>
        {offered.some((format) => format !== primaryFormat) || viewpoint === "model" ? <QuickExportMenu label={t("action.quickExportFormats")} disabled={running !== null} actions={() => [...offered.map((format) => ({ label: t(`detail.format.${format}`), unavailable: reasonUnavailable(format), run: () => void run(format, true) })), ...(viewpoint === "model" ? [{ label: t("detail.format.viewport-png"), unavailable: props.capture3d == null ? t("detail.export.viewportWait") : undefined, run: () => void capture() }] : [])]} /> : null}
      </Bar>
      <Disclosure label={t("detail.export.detailed")} open>
        <SharedBorderRow as="ul" orientation="vertical" data-formats="">
          {viewpoint !== "model" ? null : <SharedBorderRow as="li" orientation="vertical" data-format="viewport-png" data-state={props.capture3d == null ? "checking" : "available"}><Cell><h3 className="m-0 text-sm font-semibold">{t("detail.format.viewport-png")}</h3></Cell><Note>{t("detail.export.viewportHint")}</Note><Bar><Button grouped variant="primary" disabled={props.capture3d == null || running !== null} onClick={() => void capture()}>{t("detail.export.run", { format: t("detail.format.viewport-png") })}</Button></Bar></SharedBorderRow>}
          {offered.map((format) => {
            const spatial = isSpatialExport(format);
            const capability = capabilityOf(format);
            const available = capability?.available === true;
            const kind = capability?.available === false ? (format === "dwg" ? "unavailable" : "unsupported") : null;
            const wrongViewpoint = !spatial && !drawing;
            const blocked = available && !wrongViewpoint && FRAMED.includes(format) && needsClip;
            const timingItem = format === "glb" && glbSource === "clip" ? clipFor(glbClip) : format === "fbx" ? clipFor(clip) : undefined;
            const timing = format === "glb" ? glbTiming : fbxTiming;
            const setTiming = format === "glb" ? setGlbTiming : setFbxTiming;
            const timingBlocked = (format === "fbx" || (format === "glb" && glbSource === "clip")) && !validTiming(timingItem, timing);
            return (
              <SharedBorderRow as="li" orientation="vertical" key={format} data-format={format} data-state={capability === undefined ? "checking" : kind ?? (wrongViewpoint ? "needs-drawing" : blocked ? "needs-clip" : "available")}>
                <Cell className="justify-between">
                  <h3 className="m-0 text-sm font-semibold">{t(`detail.format.${format}`)}</h3>
                  {capability === undefined ? null : <Tag>{t(available ? "detail.export.available" : kind === "unavailable" ? "detail.export.unavailable" : "detail.export.unsupported")}</Tag>}
                </Cell>
                <Note>{t(`detail.format.${format}.body`)}</Note>
                {capability === undefined ? <Notice kind="loading" compact title={t("detail.export.probing")} /> : kind === null ? null : <Notice kind={kind} compact title={t(kind === "unavailable" ? "detail.export.unavailableTitle" : "detail.export.unsupportedTitle")}>{capability.reason?.[language]}</Notice>}
                {blocked ? <Notice kind="info" compact title={t("detail.export.needsClip")} /> : null}
                {wrongViewpoint ? <Notice kind="info" compact title={t("model.exports.drawingBlocked")}>{t("model.exports.drawingOnly")}</Notice> : null}
                {available && format === "glb" ? <><SelectField label={t("detail.export.glbSource")} value={glbSource} onChange={(next: "pose" | "clip") => setGlbSource(next)} options={[...(poses.length > 0 ? [{ value: "pose" as const, label: t("detail.export.staticPose") }] : []), ...(asset.clips.length > 0 ? [{ value: "clip" as const, label: t("detail.export.animatedClip") }] : [])]} />{glbSource === "pose" ? <SelectField label={t("model.exports.pose")} value={pose} onChange={(next) => setSource({ ...source, pose: next })} options={poses.map((candidate) => ({ value: candidate.id, label: candidate.title[language] }))} /> : <SelectField label={t("model.exports.clip")} value={glbClip} onChange={(next) => { setSource({ ...source, glbClip: next }); setGlbTiming(DEFAULT_TIMING); }} options={asset.clips.map((candidate) => ({ value: candidate.id, label: candidate.title[language] }))} />}</> : null}
                {available && format === "fbx" ? <SelectField label={t("model.exports.clip")} value={clip} onChange={(next) => { setSource({ ...source, clip: next }); setFbxTiming(DEFAULT_TIMING); }} options={asset.clips.map((candidate) => ({ value: candidate.id, label: candidate.title[language] }))} /> : null}
                {available && (format === "glb" || format === "fbx") ? <><SelectField label={t("detail.export.geometryQuality")} value={format === "glb" ? glbQuality : fbxQuality} onChange={format === "glb" ? setGlbQuality : setFbxQuality} options={[{ value: "authored" as const, label: t("detail.export.geometryAuthored") }, { value: "fine" as const, label: t("detail.export.geometryFine") }]} /><Note>{t("detail.export.geometryHint")}</Note></> : null}
                {available && timingItem !== undefined ? <><Bar wrap><NumberField label={t("detail.export.clipStart")} unit="s" value={timing.startS} min={0} max={timingItem.durationS} step={0.01} onChange={(value) => value !== null && setTiming({ ...timing, startS: value })} /><NumberField label={t("detail.export.clipEnd")} unit="s" value={timing.endS ?? timingItem.durationS} min={0} max={timingItem.durationS} step={0.01} onChange={(value) => setTiming({ ...timing, endS: value })} /><NumberField label={t("detail.export.clipFps")} unit="fps" value={timing.fps ?? timingItem.fps} min={0} step={0.01} onChange={(value) => setTiming({ ...timing, fps: value })} /></Bar><Note>{t(timingBlocked ? "detail.export.clipInvalid" : "detail.export.clipHint")}</Note></> : null}
                {available && format === "model" ? <SelectField label={t("model.exports.source")} value={model} onChange={(next) => setSource({ ...source, model: next })} options={[...asset.clips.map((candidate) => ({ value: `clip:${candidate.id}`, label: `${t("model.exports.clip")}: ${candidate.title[language]}` })), ...poses.map((candidate) => ({ value: `pose:${candidate.id}`, label: `${t("model.exports.pose")}: ${candidate.title[language]}` }))]} /> : null}
                {available && format === "pdf" ? <SelectField label={t("detail.export.sheet")} value={sheet} onChange={(next) => updateOptions({ sheet: next })} options={[{ value: "single", label: t("detail.export.sheetSingle") }, { value: "all-views", label: t("detail.export.sheetAll") }]} /> : null}
                {available && (format === "dxf" || format === "dwg") ? <Bar wrap><DrawingScaleField inline scale={cadScale ?? request.scale.denominator} onChange={setCadScale} /><SelectField label={t("detail.export.cadView")} value={cadView ?? request.view} onChange={(next: View) => setCadView(next)} options={VIEWS.map((view) => ({ value: view, label: VIEW_NAMES[view][language] }))} /></Bar> : null}
                {available && FRAMED.includes(format) && naturalDuration !== null ? (
                  <><Bar>
                    <NumberField label={t("detail.export.fps")} value={fps ?? 30} min={12} max={60} step={1} onChange={(next) => updateOptions({ fps: next })} />
                    <NumberField label={t("detail.export.duration")} unit="s" value={duration ?? Number(naturalDuration.toFixed(2))} min={0.1} max={600} step={0.1} onChange={(next) => updateOptions({ durationS: next })} />
                    <NumberField label={t("detail.export.resolution")} unit="dpi" value={rasterDpi} min={36} max={1200} step={1} onChange={(next) => next !== null && setRasterDpi(next)} />
                  </Bar><Note>{t(format === "png-sequence" ? "detail.export.frameLimit" : "detail.export.videoLimit")}</Note></>
                ) : null}
                {capability?.available && capability.codec !== undefined ? <Note className="font-mono text-[0.65rem]">{t("detail.export.codec", { codec: capability.codec, alpha: t(capability.alpha === true ? "detail.yes" : "detail.no") })}</Note> : null}
                <Bar className="mt-auto">
                  <Button grouped variant="primary" className="flex-1" icon="file-archive" disabled={!available || blocked || wrongViewpoint || timingBlocked || running !== null} onClick={() => void run(format)}>
                    {t("detail.export.run", { format: t(`detail.format.${format}`) })}
                  </Button>
                </Bar>
              </SharedBorderRow>
            );
          })}
        </SharedBorderRow>
      </Disclosure>
      {asset.exports.includes("component") ? (
        <Column data-format="component">
          <SectionTitle level={3}>{t("detail.format.component")}</SectionTitle>
          <Note>{t("detail.format.component.body")}</Note>
          <Cell className="overflow-x-auto"><code className="block whitespace-pre font-mono text-xs">{snippet}</code></Cell>
          <Bar>
            <Button grouped icon="copy" onClick={() => void (navigator.clipboard?.writeText(snippet).then(() => setCopied("done"), () => setCopied("blocked")) ?? setCopied("blocked"))}>{t("detail.export.copy")}</Button>
            <Cell className="flex-1"><span role="status" aria-live="polite" className="text-xs">{copied === "done" ? t("detail.export.copied") : copied === "blocked" ? t("detail.export.copyBlocked") : ""}</span></Cell>
          </Bar>
        </Column>
      ) : null}
      {running === null ? null : <ProgressNotice label={running.label || t("detail.export.running", { format: t(`detail.format.${running.format}`) })} done={running.done} total={running.total} cancelLabel={t("action.cancel")} onCancel={() => controller.current?.abort()} />}
        {outcome === null ? null : outcome.kind === "snapshot" ? <Notice data={{ "data-result": "" }} kind="info" compact title={t("detail.export.done", { name: outcome.filename })}>{t("detail.export.size", { kb: formatNumber(outcome.size / 1024, 1, language) })}</Notice> : outcome.kind === "done" ? (
          <Notice data={{ "data-result": "" }} kind="info" compact title={t("detail.export.done", { name: outcome.result.filename })}>
            <p className="m-0 font-mono">{t("detail.export.size", { kb: formatNumber(outcome.result.bytes.length / 1024, 1, language) })}{outcome.result.details.codec === undefined ? "" : ` · ${outcome.result.details.codec}`}{outcome.result.details.frames === undefined ? "" : ` · ${t("detail.export.frames", { frames: outcome.result.details.frames })}`}{outcome.result.details.pages === undefined ? "" : ` · ${t("detail.export.pages", { pages: outcome.result.details.pages })}`}{outcome.result.details.alpha === undefined ? "" : ` · ${t("detail.export.alpha", { alpha: t(outcome.result.details.alpha ? "detail.yes" : "detail.no") })}`}</p>
            {outcome.result.details.notes.map((note, index) => <p key={index} className="m-0">{note[language]}</p>)}
          </Notice>
        ) : outcome.kind === "cancelled" ? (
          <Notice data={{ "data-result": "" }} kind="info" compact title={t("detail.export.cancelled")} />
        ) : outcome.kind === "unavailable" ? (
          <Notice data={{ "data-result": "" }} kind="unavailable" compact title={t("detail.export.unavailableTitle")}>{outcome.reason[language]}</Notice>
        ) : (
          <Notice data={{ "data-result": "" }} kind="error" compact title={t("detail.export.failed")}>{t("detail.export.failedBody")}</Notice>
        )}
    </Section>
  );
}
