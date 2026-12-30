/** 🔬️ The page of one asset: header and actions, the viewer, poses and clips with their timeline, dimensions, the model assumptions inspector, provenance and the export panel.
 *
 * The viewer's state is the address while this page is open (`#/humans/walking-commuter?view=thermal&scale=50&clip=walk-cycle&t=1.2`). Behind the glass it shows the asset's presentation pose.
 * The opened page asks the catalog for its one asset and for nothing else, and withdraws the request when the reader leaves or cancels. While the asset loads the page says so in a live region; while its findings
 * are still being computed the viewer is already there and a notice says how far the check is; findings that arrive are listed above the viewer, which keeps showing the asset they are about. An asset that is
 * not authored, or that came with findings, gets the reason in place of the viewer, never a crash; only an asset the manifest plans and nobody authored is called planned.
 *
 * @see ../🎛️viewer/🟦️.tsx — the viewer
 * @see ./📐️dimensions/🟦️.tsx — and the other sections
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ComponentType, type ReactElement } from "react";
import type { Asset, EvaluationQuery } from "@teaching/staffage";
import { useClock } from "../⏱️clock/🟦️.ts";
import { ViewerBoundary } from "../🎛️viewer/🛡️boundary/🟦️.tsx";
import { Viewer, useStyles, type ViewerFrame } from "../🎛️viewer/🟦️.tsx";
import { environmentOf } from "../🌤️environments/🟦️.ts";
import { houseWeatherNormals } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌦️weather/🌍️normals/🟦️.ts";
import { getHouseSite } from "../../../../🔨️modules/🗂️catalog/🏠️house/🌍️context/🟦️.ts";
import { CONDITION_PARAMS, houseSeasonLabel, seasonLabel } from "../🌍️conditions/🟦️.ts";
import { useConditions } from "../🌍️conditions/📡️live/🟦️.ts";
import { useSeasonEnvironment, useSeasoned } from "../🌍️conditions/🪝️season/🟦️.ts";
import { flowConditionsOf } from "../🌊️flow/🟦️.ts";
import { useArchive, useLocal, useRows } from "../🧭️context/🟦️.tsx";
import { Button, ButtonLink, Notice, PageFrame } from "../🪟️chrome/🟦️.tsx";
import { FavoriteButton } from "../🗃️browse/🟦️.tsx";
import { FindingsNotice, UnavailableNotice } from "../🖼️previews/🟦️.tsx";
import { freshId, placeAllEvents } from "../⭐️collections/🧮️actions/🟦️.ts";
import type { Row } from "../🔎️search/🟦️.ts";
import { addressProblems, compareToParams, formatAddress, navigate, viewerFromParams, viewerToParams, type ViewerState } from "../🗺️routing/🟦️.ts";
import { PosesAndClips, ClipTimeline } from "./🎞️clips/🟦️.tsx";
import { GardenSection } from "./🌿️garden/🟦️.tsx";
import { DimensionsSection } from "./📐️dimensions/🟦️.tsx";
import { comparisonOf } from "../⚖️compare/🧮️panes/🟦️.ts";
import { requirePreloadRecovery } from "../⚡️intent-preload/🟦️.ts";
import type { ExportPanelProps } from "./📤️export-panel/🟦️.tsx";
import { warmAssetExports } from "./📤️export-panel/🪶️load/🟦️.ts";
import { ModelSection } from "./🧬️model/🟦️.tsx";
import { isDrawn } from "../🔭️viewpoints/🟦️.ts";
import { ProvenanceSection } from "./📚️provenance/🟦️.tsx";
import type { ViewportCapture } from "../🧊️spatial/🖥️stage/🟦️.ts";

function Timeline(props: { readonly asset: Asset; readonly frame: ViewerFrame | null; readonly viewer: ViewerState; readonly onSeek: (timeS: number) => void }): ReactElement | null {
  const { asset, frame, viewer } = props;
  const clock = useClock(frame?.clock);
  const clipId = viewer.selection?.kind === "clip" ? viewer.selection.clip : asset.presentation.defaultClip;
  const clip = asset.clips.find((candidate) => candidate.id === clipId);
  if (clip === undefined || viewer.selection?.kind === "pose") return null;
  return <ClipTimeline asset={asset} clip={clip} timeS={clock?.timeS ?? viewer.timeS ?? 0} onSeek={(timeS) => { frame?.clock.pause(); frame?.clock.seek(timeS); props.onSeek(timeS); }} />;
}

/** 🔭️ The full asset page, mounted while its address is open. */
export function OpenedAssetPage({ row, params, cancelled, cancel, retry }: { readonly row: Row; readonly params: URLSearchParams; readonly cancelled: boolean; readonly cancel: () => void; readonly retry: () => void }): ReactElement {
  const { t, language, store, catalog } = useArchive();
  const { manifest } = useRows();
  const { playground } = useLocal();
  const viewer = useMemo(() => viewerFromParams(params), [params]);
  const styles = useStyles(row.entry.id, viewer);
  const [conditions] = useConditions();
  const site = getHouseSite(row.entry.id);
  const seasonAir = useSeasonEnvironment(site, houseWeatherNormals(row.entry.id));
  const seasoned = useSeasoned(row.asset, styles.styling, true);
  const season = site && seasoned.houseCalendar ? houseSeasonLabel(seasoned.houseCalendar, site)
    : conditions === null || seasoned.state === undefined || seasoned.stage === undefined ? undefined
      : seasonLabel(conditions, { id: seasoned.state.stage, title: seasoned.stage });
  useEffect(() => {
    if (season === undefined) return;
    const plain = document.title;
    queueMicrotask(() => (document.title = `${season.text[language]} · ${plain}`));
    return () => void (document.title = plain);
  }, [season?.tag, language, manifest]);
  const latest = useRef(viewer);
  latest.current = viewer;
  const [frame, setFrame] = useState<ViewerFrame | null>(null);
  const [capture3d, setCapture3d] = useState<ViewportCapture | null>(null);
  const onCapture = useCallback((capture: ViewportCapture | null) => setCapture3d(() => capture), []);
  const [copied, setCopied] = useState<"idle" | "done" | "blocked">("idle");
  const [exportOpen, setExportOpen] = useState(false);
  const [ExportPanel, setExportPanel] = useState<ComponentType<ExportPanelProps> | null>(null);
  const [exportFailed, setExportFailed] = useState(false);
  useEffect(() => {
    if (!exportOpen || ExportPanel !== null || exportFailed) return;
    let active = true;
    void warmAssetExports().then(({ ExportPanel: Panel }) => {
      if (active) setExportPanel(() => Panel);
    }, (error: unknown) => {
      if (!active) return;
      requirePreloadRecovery(error);
      setExportFailed(true);
    });
    return () => { active = false; };
  }, [exportOpen, ExportPanel, exportFailed]);
  const [announce, setAnnounce] = useState("");
  const route = { page: "asset", category: row.entry.category, asset: row.entry.id } as const;
  const change = (patch: Partial<ViewerState>, replace = true): void => {
    latest.current = { ...latest.current, ...patch };
    const next = viewerToParams(latest.current);
    for (const name of [...CONDITION_PARAMS, "wx"]) { const value = params.get(name); if (value !== null) next.set(name, value); }
    navigate(route, next, replace);
  };
  const asset = row.asset;
  const title = row.entry.title[language];
  const category = (manifest?.categories ?? catalog.bootstrapCategories)?.find((entry) => entry.id === row.entry.category)?.title[language] ?? row.entry.category;
  const selected: EvaluationQuery | undefined =
    asset === undefined
      ? undefined
      : viewer.selection?.kind === "pose"
        ? { kind: "pose", pose: viewer.selection.pose }
        : { kind: "clip", clip: viewer.selection?.kind === "clip" ? viewer.selection.clip : asset.presentation.defaultClip, timeS: frame?.clock.timeS ?? viewer.timeS ?? 0, space: "world" };
  const query: EvaluationQuery = (isDrawn(viewer.viewpoint) ? frame?.scene.metadata.query : undefined) ?? selected ?? { kind: "pose", pose: asset?.presentation.defaultPose ?? "" };
  const share = async (): Promise<void> => {
    const href = window.location.href;
    try {
      await navigator.clipboard.writeText(href);
      setCopied("done");
    } catch {
      setCopied("blocked");
    }
  };
  const progress = cancelled && asset === undefined
    ? <Notice kind="info" compact title={t("state.cancelled.title")} actions={<Button onClick={retry}>{t("action.retry")}</Button>} />
    : row.status === "failed"
      ? <Notice kind="error" compact title={t("state.failed.short")} actions={<Button onClick={retry}>{t("action.retry")}</Button>} />
      : row.status === "pending"
        ? <Notice kind="loading" data={{ "data-asset-state": "loading" }} title={t("state.assetLoading.title", { title })} actions={<Button onClick={cancel}>{t("action.cancel")}</Button>} />
        : row.check === undefined
          ? undefined
          : <Notice kind="loading" compact data={{ "data-asset-state": "checking" }} title={t("state.checking.title")}>{row.check.total > 0 && row.check.label !== undefined ? t("state.checking.progress", { done: row.check.done, total: row.check.total, label: row.check.label[language] }) : t("state.checking.body")}</Notice>;
  const actions = (
    <>
      <FavoriteButton grouped asset={row.entry.id} title={title} className="border-0" />
      {asset === undefined ? null : (
        <>
          <Button icon="file-image" variant="primary" aria-expanded={exportOpen} aria-controls="asset-export" data-staffage-preload="export:asset" onClick={() => { setExportFailed(false); setExportOpen(!exportOpen); }}>{t("detail.export.title")}</Button>
          <ButtonLink href={formatAddress({ page: "compare" }, compareToParams(comparisonOf(asset.id, viewer)))} icon="combine">{t("detail.compare")}</ButtonLink>
          <Button icon="plus" onClick={() => { for (const event of placeAllEvents([asset], playground, () => freshId("placed"))) store.dispatch(event); setAnnounce(t("detail.placed", { title })); }}>{t("detail.place")}</Button>
        </>
      )}
      <Button icon="link" aria-label={t("detail.share")} title={t("detail.share")} onClick={() => void share()}><span className="hidden sm:inline">{t("detail.share")}</span></Button>
    </>
  );
  return (
    <PageFrame page={`asset:${row.entry.id}`} wide eyebrow={category} title={title} lede={asset === undefined ? row.entry.distinction[language] : undefined} actions={actions}>
      <p role="status" className="sr-only">{announce}</p>
      {progress}
      {row.findings === undefined ? null : <FindingsNotice findings={row.findings} />}
      {addressProblems(params, "asset").map((problem) => <Notice key={problem.en} kind="info" compact title={problem[language]} />)}
      {copied === "idle" ? null : <Notice kind="info" compact title={t(copied === "done" ? "detail.shareDone" : "detail.shareBlocked")} />}
      {asset === undefined ? (
        progress === undefined ? (
          <UnavailableNotice row={row} />
        ) : null
      ) : (
        <>
          <div id="asset-export" hidden={!exportOpen}>
            {ExportPanel === null ? exportOpen && (exportFailed ? <Notice kind="error" compact title={t("detail.export.failed")} actions={<Button onClick={() => setExportFailed(false)}>{t("model.retry")}</Button>} /> : <Notice kind="loading" compact title={t("detail.export.probing")} />) :
              <ExportPanel asset={seasoned.asset ?? asset} query={query} language={language} capture3d={capture3d} options={{ sheet: viewer.sheet, fps: viewer.fps, durationS: viewer.durationS }} onOptions={(settings) => change({ sheet: settings.sheet, fps: settings.fps, durationS: settings.durationS })} viewpoint={viewer.viewpoint} request={{ view: viewer.view, style: styles.drawn, ...(seasoned.styling === undefined ? {} : { styling: seasoned.styling }), ...(season === undefined ? {} : { season }), viewpoint: isDrawn(viewer.viewpoint) ? viewer.viewpoint : "elevation", scale: { denominator: viewer.scale }, language, theme: viewer.theme === "auto" ? (document.documentElement.classList.contains("dark") ? "dark" : "light") : viewer.theme, thermalQuantity: viewer.thermalQuantity, forceQuantity: viewer.forceQuantity, range: viewer.range, patterns: viewer.patterns, diagrams: viewer.diagrams, flow: viewer.flow, flowConditions: flowConditionsOf(viewer.flowSettings), flowDetail: viewer.flowDetail, ...(environmentOf(asset, viewer.preset, viewer.environment, seasonAir).own ? {} : { environment: environmentOf(asset, viewer.preset, viewer.environment, seasonAir).environment }) }} />}
          </div>
          <h2 className="sr-only">{t("detail.viewerHeading")}</h2>
          <ViewerBoundary resetKey={asset}>
            <Viewer asset={asset} seasoned={site && seasoned.asset ? { ...seasoned, asset: seasoned.asset } : undefined} viewer={viewer} onChange={change} onFrame={setFrame} onCapture={onCapture} />
          </ViewerBoundary>
          <PosesAndClips asset={asset} selection={viewer.selection} onSelect={(selection) => change({ selection, timeS: null })} />
          <Timeline asset={asset} frame={frame} viewer={viewer} onSeek={(timeS) => change({ timeS })} />
          <GardenSection asset={seasoned.asset ?? asset} language={language} t={t} />
          <DimensionsSection asset={asset} row={row} />
          <ModelSection asset={asset} state={frame?.state ?? null} thermal={frame?.thermal ?? null} structure={frame?.structure ?? null} environment={frame?.environment ?? asset.thermal.environment} language={language} />
          <ProvenanceSection asset={asset} />
        </>
      )}
    </PageFrame>
  );
}
