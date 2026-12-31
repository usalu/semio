import { length, mass } from "../📏️measure/🟦️.ts";
/** ⚖️ The comparison: two to four panes on one shared clock at one scale — other assets, or one asset in other views, styles and analytic states.
 *
 * The opened page reads and writes its state in the address (`#/compare?p=walking-commuter~thermal~clip.walk-cycle&scale=50&t=1.2`); the page behind the glass shows a cheap default built from real ready assets and does not touch the address.
 * All panes follow one `StaffageClock`: seeking, stepping or changing the rate moves every figure on the same frame.
 * A pane in the thermal view shows the air flow of its asset, and has the air controls of the viewer of its own (layers, reference environment, temperatures, humidity, the wind dial, turbulence and mark detail; see {@link ../🎛️viewer/🌬️air/🟦️.tsx}), kept in its address token: two panes of one asset can show it in two airs. Its tracers move with the same clock, and the shared frame of the panes leaves the room the flow needs.
 *
 * @see ./🧮️panes/🟦️.ts — the pure rules
 * @see ../⏯️transport/🟦️.tsx — the transport
 * @see ../🧍️figure/🟦️.tsx — the figure
 */
import { DrawingScaleField } from "../🎛️viewer/📐️scale/🟦️.tsx";
import { useEffect, useMemo, useState, type ReactElement } from "react";
import { PLANAR_VIEWPOINTS, VIEWS, totalPowerW } from "@teaching/staffage";
import type { Asset, ItemValue, StyleId, View, PlanarViewpoint } from "@teaching/staffage";
import { APP_CONFIG } from "../⚙️config/🟦️.ts";
import { StaffageClock } from "../⏱️clock/🟦️.ts";
import { useArchive, useRows } from "../🧭️context/🟦️.tsx";
import { Bar, Button, Cell, Column, Note, Notice, PageFrame, ProgressNotice, SelectField, Tag, asCells } from "../🪟️chrome/🟦️.tsx";
import { FigureBoundary, RowPreview, UnavailableNotice, useDarkSurface } from "../🖼️previews/🟦️.tsx";
import { StaffageFigure } from "../🧍️figure/🟦️.tsx";
import { useSeasoned } from "../🌍️conditions/🪝️season/🟦️.ts";
import { SeasonPanel } from "../🌍️conditions/🎛️panel/🟦️.tsx";
import { flowsIn, unionFrame } from "../🌊️flow/🟦️.ts";
import { DEFAULT_AIR, figureAir, isDefaultAir, type AirView } from "../🌊️flow/🌬️air/🟦️.ts";
import { FlowControls } from "../🎛️viewer/🌬️air/🟦️.tsx";
import { drawingWindow } from "../🧮️pipeline/🎥️framing/🟦️.ts";
import { depictionOptions, type SceneFrame } from "../🧮️pipeline/🟦️.ts";
import { useTextEpoch } from "../🧮️pipeline/🔤️text/⚛️hook/🟦️.tsx";
import { VIEW_NAMES, valueText } from "../🗣️labels/🟦️.ts";
import { Transport } from "../⏯️transport/🟦️.tsx";
import { useSelectedAssets, useStyleLoading } from "../📚️catalog/🟦️.ts";
import { STYLES, drawnStyle, renditionKey, stylingOf, styleName, styleReason, styleUnavailable } from "../🎭️styles/🟦️.ts";
import { useStyles } from "../🎛️viewer/🟦️.tsx";
import { COMPARE_LIMITS, addressProblems, compareFromParams, compareToParams, navigate, useAddress, type ComparePane, type CompareState } from "../🗺️routing/🟦️.ts";
import type { PaneView } from "../🥞️levels/🟦️.tsx";
import { formatPowerW, namedPoses, type Row } from "../🔎️search/🟦️.ts";
import { VIEWPOINT_NAMES, VIEWPOINT_PHRASES, resolveViewpoint, viewpointWord } from "../🔭️viewpoints/🟦️.ts";
import { ACROSS_VIEWS, clockSpan, defaultPanes, differentAssetsSameView, nextPane, paneQuery, sameAssetAcrossViewpoints, sameAssetAcrossViews, selectionFromKey, selectionKey, swapFirstTwo } from "./🧮️panes/🟦️.ts";

type PaneProps = {
  readonly pane: ComparePane;
  readonly index: number;
  readonly row: Row | undefined;
  readonly ready: readonly Row[];
  readonly clock: StaffageClock;
  readonly scale: number;
  readonly frame: SceneFrame | undefined;
  readonly theme: "light" | "dark";
  readonly editable: boolean;
  readonly canRemove: boolean;
  readonly onChange: (pane: ComparePane) => void;
  readonly onRemove: () => void;
};

function ComparePaneCard(props: PaneProps): ReactElement {
  const { pane, index, row, ready, clock, scale, frame, theme, editable, canRemove, onChange, onRemove } = props;
  const { t, language, catalog } = useArchive();
  const styles = useStyles(pane.asset, { style: pane.style, view: pane.view, viewpoint: pane.viewpoint, scale });
  const selectedStyleReason = styles.unavailable(pane.style);
  const styleLoading = useStyleLoading(catalog, row?.entry, editable && (selectedStyleReason === null || selectedStyleReason.why === "failed") ? pane.style : undefined, editable);
  const [inspected, setInspected] = useState<{ readonly value: ItemValue; readonly item: string } | null>(null);
  const asset: Asset | undefined = row?.asset;
  const seasoned = useSeasoned(asset, styles.styling, true);
  const title = row?.entry.title[language] ?? pane.asset;
  const options = ready.some((candidate) => candidate.entry.id === pane.asset) ? ready : row === undefined ? ready : [row, ...ready];
  const query = useMemo(() => (asset === undefined ? undefined : paneQuery(asset, pane.selection)), [asset, pane.selection]);
  const previewPose = useMemo(() => asset === undefined ? undefined : { kind: "pose", pose: asset.presentation.defaultPose } as const, [asset]);
  const resolution = useMemo(() => (asset === undefined ? undefined : resolveViewpoint(asset, pane.viewpoint, scale, language)), [asset, pane.viewpoint, scale, language]);
  const air = pane.air ?? DEFAULT_AIR;
  const airKey = JSON.stringify(air);
  const figure = useMemo(() => (asset === undefined ? undefined : figureAir(asset, air)), [asset, airKey]);
  const flowable = asset !== undefined && flowsIn(asset, pane.view);
  const setAir = (patch: Partial<AirView>): void => {
    const next = { ...air, ...patch };
    const { air: _dropped, ...rest } = pane;
    onChange(isDefaultAir(next) ? rest : { ...rest, air: next });
  };
  return (
    <Column as="section" aria-labelledby={`compare-pane-${index}`} data-compare-pane={index} className="min-w-0 flex-1">
      <Bar>
        {editable ? (
          <>
            <h2 id={`compare-pane-${index}`} className="sr-only">{title}</h2>
            <SelectField className="flex-1" label={t("compare.asset")} value={pane.asset} onChange={(next) => onChange({ ...pane, asset: next, selection: null })} options={options.map((candidate) => ({ value: candidate.entry.id, label: candidate.entry.title[language] }))} />
          </>
        ) : (
          <Cell className="flex-1">
            <h2 id={`compare-pane-${index}`} className="m-0 font-serif text-lg leading-tight">
              {title}
              <span className="block font-sans text-xs font-normal text-muted-foreground">{`${VIEW_NAMES[pane.view][language]} · ${VIEWPOINT_PHRASES[pane.viewpoint][language]}`}</span>
            </h2>
          </Cell>
        )}
        {editable && canRemove ? <Button grouped variant="quiet" icon="x" aria-label={t("compare.removePane", { index: index + 1 })} title={t("compare.removePane", { index: index + 1 })} onClick={onRemove} /> : null}
      </Bar>
      <div data-shared-border-cell="" data-border-probe-art="" className="relative flex h-[clamp(10rem,36dvh,26rem)] min-h-0 items-center justify-center overflow-hidden" data-compare-figure={index} style={{ backgroundColor: pane.view === "dark-line" || pane.view === "dark-solid" || (theme === "dark" && (pane.view === "thermal" || pane.view === "forces" || pane.view === "moments")) ? "#001117" : "#f7f3e3" }}>
        {asset === undefined ? (
          row === undefined ? <Notice kind="unavailable" compact plain title={t("compare.unknownAsset")} /> : row.status === "pending" ? <Notice kind="loading" compact plain title={t("state.loading.title")} /> : <UnavailableNotice row={row} compact />
        ) : resolution !== undefined && !resolution.available ? (
          <Notice kind="unavailable" compact plain className="h-full w-full overflow-auto" title={viewpointWord("viewpoints.unavailable", language, { view: VIEWPOINT_PHRASES[pane.viewpoint][language] })}>
            <p className="m-0">{resolution.message[language]}</p>
            <p className="m-0 text-muted-foreground">{viewpointWord("viewpoints.nothingInstead", language)}</p>
          </Notice>
        ) : !editable ? (
          <RowPreview row={row!} viewpoint={pane.viewpoint} view={pane.view} scale={scale} {...(previewPose === undefined ? {} : { query: previewPose })} compact />
        ) : (
          <FigureBoundary resetKey={seasoned.asset} fallback={(message) => <Notice kind="error" compact plain title={title}>{message}</Notice>}>
            <StaffageFigure asset={seasoned.asset!} {...(query === undefined ? {} : { query })} clock={clock} view={pane.view} style={styles.drawn} {...(seasoned.styling === undefined ? {} : { styling: seasoned.styling })} viewpoint={pane.viewpoint} scale={{ denominator: scale }} language={language} theme={theme} {...(frame === undefined ? {} : { frame })} fit="contain" {...figure} onInspect={(value, item) => setInspected(value === null ? null : { value, item: item?.region ?? item?.bone ?? "" })} />
          </FigureBoundary>
        )}
      </div>
      {editable && (pane.view === "thermal" || pane.view === "forces" || pane.view === "moments") ? <Cell role="status" aria-live="polite" className="min-h-4 font-mono text-[0.65rem] text-muted-foreground">
        {inspected === null ? t("compare.inspectHint") : `${inspected.value.label[language]}: ${valueText(inspected.value, language)}`}
      </Cell> : null}
      {asset === undefined ? null : (
        <Cell>
          {seasoned.stage === undefined ? null : <Tag title={t("season.stageName")}>{seasoned.stage[language]}</Tag>}
          <Tag title={t("fact.height")}>{length(asset.dimensions.heightM, language)}</Tag>
          <Tag title={t("compare.width")}>{length(asset.dimensions.widthM, language)}</Tag>
          <Tag title={t("fact.mass")}>{mass(asset.dimensions.massKg, language)}</Tag>
          <Tag title={t("fact.power")}>{formatPowerW(totalPowerW(asset), language)}</Tag>
        </Cell>
      )}
      {editable ? (
        <>
          <Bar><SelectField label={t("compare.view")} value={pane.view} onChange={(next: View) => onChange({ ...pane, view: next })} options={VIEWS.map((candidate) => ({ value: candidate, label: VIEW_NAMES[candidate][language] }))} /></Bar>
          <Bar><SelectField label={t("style.label")} value={pane.style} onChange={(next: StyleId) => onChange({ ...pane, style: next })} options={STYLES.map((candidate) => { const why = styles.unavailable(candidate); const name = styleName(t, candidate); return { value: candidate, label: why === null ? name : `${name} — ${styleReason(t, name, scale, why)}`, ...(why === null ? {} : { disabled: true }) }; })} /></Bar>
          {selectedStyleReason === null ? null : <Note>{styleReason(t, styleName(t, pane.style), scale, selectedStyleReason)}</Note>}
          {styleLoading.busy ? <ProgressNotice label={t("style.loadingProgress")} done={styleLoading.done} total={styleLoading.total} cancelLabel={t("action.cancel")} onCancel={styleLoading.cancel} /> : null}
          {styleLoading.cancelled || styleLoading.failed ? <Bar><Button onClick={styleLoading.retry} icon="rotate-cw">{t("action.retry")}</Button></Bar> : null}
          <Bar><SelectField label={viewpointWord("viewpoints.label", language)} value={pane.viewpoint} onChange={(next: PlanarViewpoint) => onChange({ ...pane, viewpoint: next })} options={PLANAR_VIEWPOINTS.map((candidate) => ({ value: candidate, label: VIEWPOINT_NAMES[candidate][language] }))} /></Bar>
          <Bar>
            <SelectField
              label={t("compare.pick")}
              value={selectionKey(pane.selection)}
              onChange={(key) => onChange({ ...pane, selection: selectionFromKey(key) })}
              options={[{ value: "default", label: t("compare.pickDefault") }, ...(asset === undefined ? [] : namedPoses(asset)).map((pose) => ({ value: `pose:${pose.id}`, label: `${t("compare.pose")}: ${pose.title[language]}` })), ...(asset?.clips ?? []).map((clip) => ({ value: `clip:${clip.id}`, label: `${t("compare.clip")}: ${clip.title[language]}` }))]}
            />
          </Bar>
          {pane.view === "thermal" && asset !== undefined ? (
            <details data-compare-air={index} data-shared-border-cell="">
              <summary className="cursor-pointer px-double py-single text-sm font-medium">{t("compare.air", { index: index + 1 })}</summary>
              <FlowControls asset={asset} air={air} onChange={setAir} t={t} language={language} thermal flowable={flowable} dial={{ view: pane.viewpoint, name: VIEWPOINT_NAMES[pane.viewpoint][language] }} open={{ environment: false, wind: true }} />
            </details>
          ) : null}
        </>
      ) : null}
    </Column>
  );
}

/** 🔭️ The comparison page. */
export function ComparePage(props: { readonly view: PaneView }): ReactElement {
  const { view } = props;
  const { t, language, catalog, reducedMotion } = useArchive();
  const { rows, manifest, renditions, styles: registry } = useRows();
  const paneStyle = (pane: ComparePane): StyleId => drawnStyle({ style: pane.style, view: pane.view, scale, listed: rows.find((row) => row.entry.id === pane.asset)?.entry.styles ?? ["realistic"], ...(renditions[renditionKey(pane.asset, pane.style)] === undefined ? {} : { rendition: renditions[renditionKey(pane.asset, pane.style)]! }) });
  const stylingOfPane = (pane: ComparePane) => stylingOf(registry, paneStyle(pane), renditions[renditionKey(pane.asset, paneStyle(pane))]);
  const address = useAddress();
  const ready = useMemo(() => rows.filter((row) => row.status === "pending" || row.status === "ready"), [rows]);
  const readyIds = useMemo(() => ready.map((row) => row.entry.id), [ready]);
  const parsed = useMemo<CompareState | null>(() => (view.opened ? compareFromParams(address.params) : null), [view.opened, address.hash]);
  const featured = manifest?.collections.find((collection) => collection.id === APP_CONFIG.featuredCollection)?.assets.find((asset) => readyIds.includes(asset));
  const fallback = useMemo(() => defaultPanes(readyIds, featured), [readyIds.join(), featured]);
  const panes = parsed !== null && parsed.panes.length >= COMPARE_LIMITS.min ? parsed.panes : fallback;
  const loading = useSelectedAssets(catalog, view.opened || view.revealed, panes.map((pane) => pane.asset));
  const scale = parsed?.scale ?? 100;
  const find = (id: string): Asset | undefined => rows.find((row) => row.entry.id === id)?.asset;
  const span = clockSpan(panes, find);
  const clock = useMemo(() => new StaffageClock({ fps: 30, durationS: null, loop: true, playing: false, reducedMotion: true }), []);
  useEffect(() => () => clock.dispose(), [clock]);
  useEffect(() => clock.setDuration(span > 0 ? span : null), [clock, span]);
  useEffect(() => {
    if (view.opened && !reducedMotion) clock.play();
    else clock.pause();
  }, [clock, view.opened, reducedMotion]);
  useEffect(() => {
    clock.setRate(parsed?.rate ?? 1);
    clock.setLoop(parsed?.loop ?? true);
  }, [clock, parsed?.rate, parsed?.loop]);
  const seeded = parsed?.timeS ?? null;
  useEffect(() => {
    if (seeded === null || span <= 0) return;
    clock.pause();
    clock.seek(seeded);
  }, [clock, seeded === null, span > 0]);
  const write = (next: Partial<CompareState>): void => {
    if (!view.opened) return;
    const state: CompareState = { panes, scale, timeS: clock.state.playing ? null : clock.timeS, ...(parsed?.rate === undefined ? {} : { rate: parsed.rate }), ...(parsed?.loop === undefined ? {} : { loop: parsed.loop }), ...next };
    navigate({ page: "compare" }, compareToParams(state), true);
  };
  const setPanes = (next: readonly ComparePane[]): void => write({ panes: next.slice(0, COMPARE_LIMITS.max) });
  const rowOf = (id: string): Row | undefined => rows.find((row) => row.entry.id === id);
  const first = panes[0];
  const dark = useDarkSurface();
  const theme = dark ? "dark" : "light";
  const faces = useTextEpoch();
  const frame = useMemo(() => {
    if (!view.opened) return undefined;
    try {
      const frames = panes.flatMap((pane) => {
        const asset = find(pane.asset);
        if (asset === undefined || !resolveViewpoint(asset, pane.viewpoint, scale, language).available) return [];
        const query = paneQuery(asset, pane.selection) ?? { kind: "clip" as const, clip: asset.presentation.defaultClip, timeS: 0 };
        const styling = stylingOfPane(pane);
        const air = figureAir(asset, pane.air ?? DEFAULT_AIR);
        const options = depictionOptions({ ...air, flow: [], view: pane.view, style: paneStyle(pane), viewpoint: pane.viewpoint, scale: { denominator: scale }, language, theme });
        const flowing = (air.flow?.length ?? 0) > 0 && flowsIn(asset, pane.view);
        return [drawingWindow(asset, query, options, styling, flowing)];
      });
      return frames.length === 0 ? undefined : frames.reduce(unionFrame);
    } catch {
      return undefined;
    }
  }, [view.opened, panes, rows, renditions, scale, language, theme, faces]);
  const body =
    panes.length < COMPARE_LIMITS.min ? (
      loading.busy ? null : (
        <Notice kind="unavailable" title={t("compare.needTwo.title")}>
          {t("compare.needTwo.body", { count: ready.length })}
        </Notice>
      )
    ) : (
      <>
        {view.opened ? (
          <>
            <Bar below="tablet">
              <DrawingScaleField inline scale={scale} onChange={(scale) => write({ scale })} />
            </Bar>
            <Bar below="tablet" role="group" aria-label={t("compare.quick")}>
              {asCells(
                <>
                  <Button icon="layout-grid" disabled={first === undefined} onClick={() => first !== undefined && setPanes(sameAssetAcrossViews(first.asset, panes.length, first.selection, first.viewpoint))}>{t("compare.sameAsset")}</Button>
                  <Button icon="users" disabled={first === undefined} onClick={() => first !== undefined && setPanes(differentAssetsSameView(readyIds, first.asset, first.view, panes.length, first.viewpoint))}>{t("compare.sameView")}</Button>
                  <Button icon="box" disabled={first === undefined} onClick={() => first !== undefined && setPanes(sameAssetAcrossViewpoints(first.asset, first.view, first.selection))}>{t("compare.threeViews")}</Button>
                  <Button icon="plus" disabled={panes.length >= COMPARE_LIMITS.max} onClick={() => setPanes([...panes, nextPane(panes)])}>{t("compare.addPane")}</Button>
                  <Button icon="rotate-cw" onClick={() => setPanes(swapFirstTwo(panes))}>{t("compare.swap")}</Button>
                  <Button icon="rotate-ccw" onClick={() => navigate({ page: "compare" }, new URLSearchParams(), true)}>{t("compare.reset")}</Button>
                </>,
              )}
            </Bar>
            <Transport clock={clock} label={t("compare.transport")} onUserTime={(timeS) => write({ timeS })} onRate={(rate) => write({ rate })} onLoop={(loop) => write({ loop })} />
          </>
        ) : null}
        <Bar below="tablet" className="items-stretch">
          {panes.map((pane, index) => (
            <ComparePaneCard key={index} pane={pane} index={index} row={rowOf(pane.asset)} ready={ready} clock={clock} scale={scale} frame={frame} theme={theme} editable={view.opened} canRemove={panes.length > COMPARE_LIMITS.min} onChange={(next) => setPanes(panes.map((candidate, at) => (at === index ? next : candidate)))} onRemove={() => setPanes(panes.filter((_, at) => at !== index))} />
          ))}
        </Bar>
        {view.opened ? <Note>{t("compare.sharedClock", { views: ACROSS_VIEWS.length })}</Note> : null}
      </>
    );
  return (
    <PageFrame page="compare" wide title={t("compare.title")} lede={t("compare.lede")}>
      {view.opened ? addressProblems(address.params, "compare").map((problem) => <Notice key={problem.en} kind="info" compact title={problem[language]} />) : null}
      {loading.busy ? <ProgressNotice label={t("state.loadingAssets")} done={loading.done} total={loading.total} cancelLabel={t("action.cancel")} onCancel={loading.cancel} /> : null}
      {loading.cancelled ? <Notice kind="info" compact title={t("state.cancelled.title")} actions={<Button onClick={loading.retry} icon="rotate-cw">{t("action.retry")}</Button>}>{t("state.cancelled.body")}</Notice> : null}
      {view.opened ? <SeasonPanel wide dense /> : null}
      {body}
    </PageFrame>
  );
}
