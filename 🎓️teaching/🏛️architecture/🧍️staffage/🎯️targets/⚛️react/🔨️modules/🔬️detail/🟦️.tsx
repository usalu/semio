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
import { useEffect, useMemo, useRef, useState, type ReactElement } from "react";
import type { Asset, EvaluationQuery } from "@teaching/staffage";
import { useClock } from "../⏱️clock/🟦️.ts";
import { ViewerBoundary } from "../🎛️viewer/🛡️boundary/🟦️.tsx";
import { Viewer, useStyles, type ViewerFrame } from "../🎛️viewer/🟦️.tsx";
import { environmentOf } from "../🌤️environments/🟦️.ts";
import { flowConditionsOf } from "../🌊️flow/🟦️.ts";
import { useArchive, useLocal, useRows } from "../🧭️context/🟦️.tsx";
import { Button, ButtonLink, Cell, Notice, PageFrame, Tag } from "../🪟️chrome/🟦️.tsx";
import type { PaneView } from "../🥞️levels/🟦️.tsx";
import { FavoriteButton, RowFacts } from "../🗃️browse/🟦️.tsx";
import { FindingsNotice, RowPreview, UnavailableNotice } from "../🖼️previews/🟦️.tsx";
import { freshId, placeAllEvents } from "../⭐️collections/🧮️actions/🟦️.ts";
import type { Row } from "../🔎️search/🟦️.ts";
import { addressProblems, compareToParams, formatAddress, navigate, useAddress, viewerFromParams, viewerToParams, type ViewerState } from "../🗺️routing/🟦️.ts";
import { PosesAndClips, ClipTimeline } from "./🎞️clips/🟦️.tsx";
import { DimensionsSection } from "./📐️dimensions/🟦️.tsx";
import { comparisonOf } from "../⚖️compare/🧮️panes/🟦️.ts";
import { ExportPanel } from "./📤️export-panel/🟦️.tsx";
import { ModelSection } from "./🧬️model/🟦️.tsx";
import { isDrawn } from "../🔭️viewpoints/🟦️.ts";
import { ProvenanceSection } from "./📚️provenance/🟦️.tsx";

function Timeline(props: { readonly asset: Asset; readonly frame: ViewerFrame | null; readonly viewer: ViewerState; readonly onSeek: (timeS: number) => void }): ReactElement | null {
  const { asset, frame, viewer } = props;
  const clock = useClock(frame?.clock);
  const clipId = viewer.selection?.kind === "clip" ? viewer.selection.clip : asset.presentation.defaultClip;
  const clip = asset.clips.find((candidate) => candidate.id === clipId);
  if (clip === undefined || viewer.selection?.kind === "pose") return null;
  return <ClipTimeline asset={asset} clip={clip} timeS={clock?.timeS ?? viewer.timeS ?? 0} onSeek={(timeS) => { frame?.clock.pause(); frame?.clock.seek(timeS); props.onSeek(timeS); }} />;
}

/** 🔭️ The asset page. */
export function AssetPage({ row, view }: { readonly row: Row; readonly view: PaneView }): ReactElement {
  const { route, params } = useAddress();
  return view.opened && route.page === "asset" && route.asset === row.entry.id ? <OpenedAssetPage row={row} params={params} /> : <AssetPreview row={row} />;
}

function AssetPreview({ row }: { readonly row: Row }): ReactElement {
  const { language } = useArchive();
  const pose = row.asset?.presentation.defaultPose;
  const query = useMemo(() => pose === undefined ? undefined : { kind: "pose", pose } as const, [pose]);
  return (
    <PageFrame page={`asset:${row.entry.id}`} title={row.entry.title[language]} lede={row.asset?.summary[language] ?? row.entry.distinction[language]}>
      <Cell className="items-center"><RowFacts row={row} /></Cell>
      <Cell className="h-[clamp(12rem,35vh,24rem)]"><RowPreview row={row} viewpoint="elevation" {...(query === undefined ? {} : { query })} compact /></Cell>
    </PageFrame>
  );
}

function OpenedAssetPage({ row, params }: { readonly row: Row; readonly params: URLSearchParams }): ReactElement {
  const { t, language, store, catalog } = useArchive();
  const entry = row.entry;
  const request = useRef<AbortController | null>(null);
  const [cancelled, setCancelled] = useState(false);
  const [attempt, retry] = useState(0);
  useEffect(() => {
    if (cancelled) return;
    const run = new AbortController();
    request.current = run;
    void catalog.loadAsset(entry, run.signal);
    return () => run.abort();
  }, [catalog, entry, cancelled, attempt]);
  const { manifest } = useRows();
  const { playground } = useLocal();
  const viewer = useMemo(() => viewerFromParams(params), [params]);
  const styles = useStyles(row.entry.id, viewer);
  const latest = useRef(viewer);
  latest.current = viewer;
  const [frame, setFrame] = useState<ViewerFrame | null>(null);
  const [copied, setCopied] = useState<"idle" | "done" | "blocked">("idle");
  const [announce, setAnnounce] = useState("");
  const route = { page: "asset", category: row.entry.category, asset: row.entry.id } as const;
  const change = (patch: Partial<ViewerState>, replace = true): void => {
    latest.current = { ...latest.current, ...patch };
    navigate(route, viewerToParams(latest.current), replace);
  };
  const asset = row.asset;
  const title = row.entry.title[language];
  const category = manifest?.categories.find((entry) => entry.id === row.entry.category)?.title[language] ?? row.entry.category;
  const selected: EvaluationQuery | undefined =
    asset === undefined
      ? undefined
      : viewer.selection?.kind === "pose"
        ? { kind: "pose", pose: viewer.selection.pose }
        : { kind: "clip", clip: viewer.selection?.kind === "clip" ? viewer.selection.clip : asset.presentation.defaultClip, timeS: frame?.clock.timeS ?? viewer.timeS ?? 0 };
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
  const reload = (): void => {
    setCancelled(false);
    retry((count) => count + 1);
  };
  const progress = cancelled && asset === undefined
    ? <Notice kind="info" compact title={t("state.cancelled.title")} actions={<Button onClick={reload}>{t("action.retry")}</Button>} />
    : row.status === "failed"
      ? <Notice kind="error" compact title={t("state.failed.short")} actions={<Button onClick={reload}>{t("action.retry")}</Button>} />
      : row.status === "pending"
        ? <Notice kind="loading" data={{ "data-asset-state": "loading" }} title={t("state.assetLoading.title", { title })} actions={<Button onClick={() => { request.current?.abort(); setCancelled(true); }}>{t("action.cancel")}</Button>} />
        : row.check === undefined
          ? undefined
          : <Notice kind="loading" compact data={{ "data-asset-state": "checking" }} title={t("state.checking.title")}>{row.check.total > 0 && row.check.label !== undefined ? t("state.checking.progress", { done: row.check.done, total: row.check.total, label: row.check.label[language] }) : t("state.checking.body")}</Notice>;
  const actions = (
    <>
      <FavoriteButton grouped asset={row.entry.id} title={title} className="border-0" />
      {asset === undefined ? null : (
        <>
          <ButtonLink href={formatAddress({ page: "compare" }, compareToParams(comparisonOf(asset.id, viewer)))} icon="combine">{t("detail.compare")}</ButtonLink>
          <Button icon="plus" onClick={() => { for (const event of placeAllEvents([asset], playground, () => freshId("placed"))) store.dispatch(event); setAnnounce(t("detail.placed", { title })); }}>{t("detail.place")}</Button>
        </>
      )}
      <Button icon="link" onClick={() => void share()}>{t("detail.share")}</Button>
    </>
  );
  return (
    <PageFrame page={`asset:${row.entry.id}`} wide eyebrow={category} title={title} lede={asset?.summary[language] ?? row.entry.distinction[language]} actions={actions}>
      <p role="status" className="sr-only">{announce}</p>
      {progress}
      {row.findings === undefined ? null : <FindingsNotice findings={row.findings} />}
      {addressProblems(params, "asset").map((problem) => <Notice key={problem.en} kind="info" compact title={problem[language]} />)}
      {copied === "idle" ? null : <Notice kind="info" compact title={t(copied === "done" ? "detail.shareDone" : "detail.shareBlocked")} />}
      <Cell className="items-center">
        <RowFacts row={row} />
        {asset === undefined ? null : asset.tags.map((tag) => <Tag key={tag.id}>{tag.title[language]}</Tag>)}
        <Tag>{t(`completion.${asset?.completion ?? row.entry.completion}`)}</Tag>
        {row.entry.analytics.map((analytic) => <Tag key={analytic}>{t(`analytic.${analytic}`)}</Tag>)}
      </Cell>
      {asset === undefined ? (
        progress === undefined ? (
          <>
            <UnavailableNotice row={row} />
            {row.status === "missing" ? <Notice kind="info" compact title={t("detail.planned")}>{row.entry.distinction[language]}</Notice> : null}
          </>
        ) : null
      ) : (
        <>
          <h2 className="sr-only">{t("detail.viewerHeading")}</h2>
          <ViewerBoundary resetKey={asset}>
            <Viewer asset={asset} viewer={viewer} onChange={change} onFrame={setFrame} />
          </ViewerBoundary>
          <PosesAndClips asset={asset} selection={viewer.selection} onSelect={(selection) => change({ selection, timeS: null })} />
          <Timeline asset={asset} frame={frame} viewer={viewer} onSeek={(timeS) => change({ timeS })} />
          <DimensionsSection asset={asset} row={row} />
          <ModelSection asset={asset} state={frame?.state ?? null} thermal={frame?.thermal ?? null} structure={frame?.structure ?? null} environment={frame?.environment ?? asset.thermal.environment} language={language} />
          <ProvenanceSection asset={asset} />
          <ExportPanel asset={asset} query={query} language={language} options={{ sheet: viewer.sheet, fps: viewer.fps, durationS: viewer.durationS }} onOptions={(settings) => change({ sheet: settings.sheet, fps: settings.fps, durationS: settings.durationS })} viewpoint={viewer.viewpoint} request={{ view: viewer.view, style: styles.drawn, ...(styles.styling === undefined ? {} : { styling: styles.styling }), viewpoint: isDrawn(viewer.viewpoint) ? viewer.viewpoint : "elevation", scale: { denominator: viewer.scale }, language, theme: viewer.theme === "auto" ? (document.documentElement.classList.contains("dark") ? "dark" : "light") : viewer.theme, thermalQuantity: viewer.thermalQuantity, forceQuantity: viewer.forceQuantity, range: viewer.range, patterns: viewer.patterns, diagrams: viewer.diagrams, flow: viewer.flow, flowConditions: flowConditionsOf(viewer.flowSettings), flowDetail: viewer.flowDetail, ...(environmentOf(asset, viewer.preset, viewer.environment).own ? {} : { environment: environmentOf(asset, viewer.preset, viewer.environment).environment }) }} />
        </>
      )}
    </PageFrame>
  );
}
