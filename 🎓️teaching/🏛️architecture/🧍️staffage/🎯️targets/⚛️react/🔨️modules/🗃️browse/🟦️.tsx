import { length, mass as measureMass } from "../📏️measure/🟦️.ts";
/** 🗃️ Browsing the archive: asset cards, the search/filter/sort toolbar, the page of every asset and the page of one category with its own nested grid.
 *
 * Every filter lives in the address (`#/all?q=oak&cat=vegetation&sort=height`), so a result list can be shared. Filters that read asset data (tags, summaries, mass, root motion, completion) load the categories they need with progress and a cancel button;
 * titles are searched at once from the manifest.
 *
 * @see ../🔎️search/🟦️.ts — the pure search, filter and sort
 * @see ../🥞️levels/🟦️.tsx — the nested grid of a category
 */
import { OverviewCardAction } from "@semio-tech/ui-react/chrome";
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ReactElement, type ReactNode } from "react";
import { authoredScales, CATEGORIES, COMPLETION, STYLE_IDS } from "@teaching/staffage";
import type { CategoryId, Completion } from "@teaching/staffage";
import { ContextActions, targetAnchor } from "../🪟️chrome/📋️context/🟦️.tsx";
import { useArchive, useLocal, useRows } from "../🧭️context/🟦️.tsx";
import { ArchiveCard, Bar, CardGrid, CardGridCell, Button, CheckField, Column, Group, Icon, Notice, NumberField, PageFrame, ProgressNotice, SelectField, SharedBorderRow, SharedBorderRowCell, StarIcon, Tag, TextField, cn } from "../🪟️chrome/🟦️.tsx";
import { Level, rowMajorCells, tracks, useBreakpoint, type LevelPage, type PaneView } from "../🥞️levels/🟦️.tsx";
import { CatalogProblem, RowPreview, surfaceView, useDarkSurface } from "../🖼️previews/🟦️.tsx";
import { previewProgress, usePreviewProgress } from "../🖼️previews/📊️progress/🟦️.ts";
import { PreviewViewpointSelector, usePreviewViewpoint } from "../🔭️viewpoints/🪝️preference/🟦️.tsx";
import { formatAddress, navigate, recallParams, rememberParams, useAddress, type Route } from "../🗺️routing/🟦️.ts";
import { ANALYTICS, NO_FILTERS, SORT_KEYS, activeFilterCount, filterAndSort, filtersFromParams, filtersToParams, needsAssets, rowCompletion, formatPowerW, rowHeightM, rowMassKg, rowPowerW, type Analytic, type Filters, type Row, type SortKey } from "../🔎️search/🟦️.ts";
import { useAssetLoading } from "../📚️catalog/🟦️.ts";
import { AssetPage } from "../🔬️detail/🚪️gate/🟦️.tsx";
import { presentationOf } from "../🏛️presentation/🟦️.ts";
import { useConditions } from "../🌍️conditions/📡️live/🟦️.ts";
import { useGrowsHere, useSeasoned } from "../🌍️conditions/🪝️season/🟦️.ts";
import { SeasonPanel } from "../🌍️conditions/🎛️panel/🟦️.tsx";
import { AssetStill } from "../🖼️previews/🏞️stills/🟦️.tsx";
import { freshId, placeAllEvents } from "../⭐️collections/🧮️actions/🟦️.ts";

const NO_PARAMS = new URLSearchParams();
const CATEGORY_ROW_MIN_PX = 190;

/** 🔗️ The route and address query of the asset page of a row. */
export const assetRoute = (row: Row): Route => ({ page: "asset", category: row.entry.category, asset: row.entry.id });

/** ⭐️ The favorite toggle of an asset: a real button whose pressed state and label say what it does. */
export function FavoriteButton(props: { readonly asset: string; readonly title: string; readonly className?: string; readonly grouped?: boolean }): ReactElement {
  const { t, store } = useArchive();
  const { favorites } = useLocal();
  const on = favorites.includes(props.asset);
  return (
    <Button variant="quiet" grouped={props.grouped ?? false} aria-pressed={on} aria-label={t(on ? "favorite.remove" : "favorite.add", { title: props.title })} title={t(on ? "favorite.remove" : "favorite.add", { title: props.title })} className={cn("px-single", props.className)} onClick={() => store.dispatch(on ? { type: "favorite-removed", asset: props.asset } : { type: "favorite-added", asset: props.asset })}>
      <StarIcon filled={on} />
    </Button>
  );
}

/** 🏷️ Dimension chips of a row with units: height, mass once loaded, and the total power of all elements. */
export function RowFacts(props: { readonly row: Row }): ReactElement {
  const { language, t } = useArchive();
  const mass = rowMassKg(props.row);
  return (
    <>
      <Tag title={t("fact.height")}>{length(rowHeightM(props.row), language)}</Tag>
      {mass === null ? null : <Tag title={t("fact.mass")}>{measureMass(mass, language)}</Tag>}
      <Tag title={t("fact.power")}>{formatPowerW(rowPowerW(props.row), language)}</Tag>
    </>
  );
}

function AssetLoadingPreview({ row, children }: { readonly row: Row; readonly children: ReactNode }): ReactNode {
  const { catalog } = useArchive();
  useEffect(() => {
    if (row.status !== "pending") return;
    const run = new AbortController();
    void catalog.loadAsset(row.entry, run.signal);
    return () => run.abort();
  }, [catalog, row.entry.id]);
  return children;
}

/** 🌸️ The stage a plant of the grid is in under the reader's conditions. */
function StageTag({ row }: { readonly row: Row }): ReactElement | null {
  const { language } = useArchive();
  const { stage } = useSeasoned(row.asset);
  return stage === undefined ? null : <Tag className="ml-single">{stage[language]}</Tag>;
}

/** 🏞️ The picture of a row whose category presents stills: the still, else the live preview of the asset, loaded for it. */
function RowStill({ row, tracked }: { readonly row: Row; readonly tracked?: boolean }): ReactElement {
  const dark = useDarkSurface();
  const presentation = presentationOf(row.entry.category);
  const pose = row.asset?.presentation.defaultPose;
  const query = useMemo(() => pose === undefined ? undefined : { kind: "pose", pose } as const, [pose]);
  return <AssetStill category={row.entry.category} asset={row.entry.id} view={surfaceView(dark, true)} tracked={tracked ?? false} fallback={<AssetLoadingPreview row={row}><RowPreview row={row} viewpoint={presentation.card!} {...(query === undefined ? {} : { query })} solid compact /></AssetLoadingPreview>} />;
}

/** 📋️ The same archive actions are available from a secondary click, keyboard or touch. */
function AssetContext({ row, open, children, listItem = false }: { readonly row: Row; readonly open: () => void; readonly children: (menuTrigger: ReactElement) => ReactNode; readonly listItem?: boolean }): ReactElement {
  const { language, store, catalog, t } = useArchive();
  const { favorites } = useLocal();
  const [shown, setShown] = useState(false);
  const [anchor, setAnchor] = useState({ x: 0, y: 0 });
  const origin = useRef<HTMLElement | null>(null);
  const trigger = useRef<HTMLButtonElement>(null);
  const title = row.entry.title[language];
  const favorite = favorites.includes(row.entry.id);
  const request = useRef<AbortController | null>(null);
  const [loading, setLoading] = useState(false);
  const [fraction, setFraction] = useState<number | undefined>();
  const [message, setMessage] = useState("");
  useEffect(() => () => { request.current?.abort(); request.current = null; }, []);
  const restore = (): void => { const target = origin.current ?? trigger.current; requestAnimationFrame(() => { if (target?.isConnected) target.focus({ preventScroll: true }); }); };
  const place = async (): Promise<void> => {
    if (request.current !== null) return;
    const run = new AbortController();
    request.current = run;
    setMessage("");
    setFraction(undefined);
    setLoading(true);
    try {
      const current = catalog.getSnapshot().rows.find((item) => item.entry.id === row.entry.id && item.entry.category === row.entry.category);
      let asset = current?.status === "ready" ? current.asset : undefined;
      if (asset === undefined) {
        setMessage(language === "de" ? `${title} wird für den Spielplatz geladen.` : `Loading ${title} for the playground.`);
        await catalog.loadAsset(row.entry, run.signal);
        if (run.signal.aborted) return;
        const loaded = catalog.getSnapshot().rows.find((item) => item.entry.id === row.entry.id && item.entry.category === row.entry.category);
        if (loaded?.status === "ready") asset = loaded.asset;
      }
      if (run.signal.aborted) return;
      if (asset === undefined) { setMessage(language === "de" ? `${title} konnte nicht zum Spielplatz hinzugefügt werden.` : `${title} could not be added to the playground.`); return; }
      setMessage(language === "de" ? `${title} wird für den Spielplatz geladen.` : `Loading ${title} for the playground.`);
      const { ensureAssetVolumes } = await import("../📚️catalog/🧩️parts/🧱️asset.ts");
      if (run.signal.aborted) return;
      while (!run.signal.aborted) {
        await ensureAssetVolumes(asset, authoredScales(asset.volumes), { signal: run.signal, progress: (value) => { if (!run.signal.aborted && request.current === run) setFraction(value); } });
        if (run.signal.aborted) return;
        const latest = catalog.getSnapshot().rows.find((item) => item.entry.id === row.entry.id && item.entry.category === row.entry.category);
        if (latest?.status !== "ready" || latest.asset === undefined) { setMessage(language === "de" ? `${title} konnte nicht zum Spielplatz hinzugefügt werden.` : `${title} could not be added to the playground.`); return; }
        if (latest.asset === asset) break;
        asset = latest.asset;
        setFraction(undefined);
      }
      if (run.signal.aborted) return;
      for (const event of placeAllEvents([asset], store.getSnapshot().playground, () => freshId("placed"))) store.dispatch(event);
      setMessage(t("detail.placed", { title }));
    } catch {
      if (!run.signal.aborted) setMessage(language === "de" ? `${title} konnte nicht zum Spielplatz hinzugefügt werden.` : `${title} could not be added to the playground.`);
    } finally {
      if (request.current === run) { request.current = null; setLoading(false); }
    }
  };
  const cancel = (): void => { request.current?.abort(); request.current = null; setLoading(false); setMessage(language === "de" ? "Hinzufügen abgebrochen." : "Adding cancelled."); restore(); };
  const triggerProps = {
    ref: trigger,
    "aria-label": language === "de" ? `Aktionen für ${title}` : `Actions for ${title}`,
    "aria-haspopup": "menu" as const,
    "aria-expanded": shown,
    onClick: (event: React.MouseEvent<HTMLButtonElement>) => {
      origin.current = event.currentTarget;
      setAnchor(targetAnchor(event.currentTarget));
      setShown(value => !value);
    },
  };
  const menuTrigger = listItem
    ? <Button {...triggerProps} grouped className="min-w-11 shrink-0" icon="ellipsis" />
    : <OverviewCardAction {...triggerProps}><Icon icon="ellipsis" size="small" /></OverviewCardAction>;
  const content = <>
    {children(menuTrigger)}
    {shown ? <ContextActions anchor={anchor} label={language === "de" ? `Aktionen für ${title}` : `Actions for ${title}`} actions={[{ label: language === "de" ? "Öffnen" : "Open", run: open }, { label: t("detail.place"), ...(loading ? { unavailable: language === "de" ? "Wird geladen" : "Loading" } : {}), run: () => { restore(); void place(); } }, { label: t(favorite ? "favorite.remove" : "favorite.add", { title }), run: () => store.dispatch(favorite ? { type: "favorite-removed", asset: row.entry.id } : { type: "favorite-added", asset: row.entry.id }) }]} close={(restore) => { if (restore) origin.current?.focus(); setShown(false); }} /> : null}
    {loading ? <div className="flex items-center gap-2 p-2"><progress aria-label={language === "de" ? `${title} wird für den Spielplatz geladen` : `Loading ${title} for playground`} max={1} value={fraction} /><Button type="button" onClick={cancel}>{t("action.cancel")}</Button></div> : null}
    <span role="status" aria-live="polite" className="sr-only">{message}</span>
  </>;
  const handlers = { onContextMenu: (event: React.MouseEvent) => { event.preventDefault(); origin.current = event.target instanceof Element ? event.target.closest<HTMLElement>("a, button, [tabindex]") ?? trigger.current : trigger.current; setAnchor(event.clientX || event.clientY ? { x: event.clientX, y: event.clientY } : targetAnchor(event.currentTarget)); setShown(true); }, onKeyDown: (event: React.KeyboardEvent) => { if (event.key === "ContextMenu" || (event.shiftKey && event.key === "F10")) { event.preventDefault(); origin.current = event.target instanceof Element ? event.target.closest<HTMLElement>("a, button, [tabindex]") ?? trigger.current : trigger.current; setAnchor(targetAnchor(event.target as Element)); setShown(true); } } };
  return listItem ? <li className="relative list-none" {...handlers}>{content}</li> : <div className="relative h-full" {...handlers}>{content}</div>;
}

/** 🃏️ The card of one asset: live preview, title, facts and the favorite toggle; it opens the asset page. */
export function AssetCard(props: { readonly row: Row; readonly card?: { readonly revealed: boolean; readonly open: () => void }; readonly className?: string; readonly previewClassName?: string; readonly footer?: ReactNode }): ReactElement {
  const { row, card, className, previewClassName, footer } = props;
  const { language } = useArchive();
  const id = useId();
  const title = row.entry.title[language];
  const open = card?.open ?? (() => navigate(assetRoute(row)));
  const [preferred] = usePreviewViewpoint();
  const presentation = presentationOf(row.entry.category);
  const [conditions] = useConditions();
  const seasonal = conditions !== null && row.entry.category === "vegetation";
  return (
    <AssetContext row={row} open={open}>{menuTrigger => <ArchiveCard
      id={id}
      card={`asset:${row.entry.id}`}
      href={`#/${row.entry.category}/${row.entry.id}`}
      preloadKey={`asset:${row.entry.id}`}
      onOpen={open}
      revealed={card?.revealed}
      icon={<span aria-hidden="true" className="inline-block size-2 shrink-0 bg-foreground" />}
      title={<span title={title}>{title}</span>}
      footerLeft={<><RowFacts row={row} />{seasonal ? <StageTag row={row} /> : null}</>}
      footerRight={
        <>
          <FavoriteButton asset={row.entry.id} title={title} />
          {menuTrigger}
          {footer}
        </>
      }
      className={cn("h-full", className)}
    >
      <div className={cn("min-h-0 flex-1", previewClassName)}>
        {presentation.card === null ? <RowPreview row={row} viewpoint={preferred} solid compact /> : seasonal ? <AssetLoadingPreview row={row}><RowPreview row={row} viewpoint={presentation.card} solid compact /></AssetLoadingPreview> : <RowStill row={row} tracked />}
      </div>
    </ArchiveCard>}</AssetContext>
  );
}

const COMPLETION_KEYS = { planned: "completion.planned", authored: "completion.authored", verified: "completion.verified" } as const satisfies Record<Completion, string>;

function toggle<T>(list: readonly T[], item: T): readonly T[] {
  return list.includes(item) ? list.filter((candidate) => candidate !== item) : [...list, item];
}

/** 🎚️ The search, filter and sort controls; every change goes through `onChange`. */
export function FilterToolbar(props: { readonly filters: Filters; readonly onChange: (filters: Filters) => void; readonly fixedCategory?: CategoryId; readonly shown: number; readonly total: number; readonly phone?: boolean; readonly disabled?: boolean }): ReactElement {
  const { filters, onChange, fixedCategory, shown, total, phone, disabled } = props;
  const { t, language } = useArchive();
  const { manifest } = useRows();
  const [conditions] = useConditions();
  const [open, setOpen] = useState(false);
  const panel = useId();
  const count = activeFilterCount(filters) - (fixedCategory === undefined || filters.categories.length === 0 ? 0 : 1);
  const patch = (next: Partial<Filters>): void => onChange({ ...filters, ...next });
  const sort = <SelectField label={t("filters.sort")} value={filters.sort} onChange={(sort: SortKey) => patch({ sort })} options={SORT_KEYS.map((key) => ({ value: key, label: t(`sort.${key}`) }))} className="lg:max-w-60" />;
  const direction = (
    <Button grouped aria-pressed={filters.descending} onClick={() => patch({ descending: !filters.descending })} icon={filters.descending ? "arrow-down" : "arrow-up"}>
      {t(filters.descending ? "sort.descending" : "sort.ascending")}
    </Button>
  );
  return (
    <Column as="form" role="search" aria-label={t("filters.label")} onSubmit={(event) => event.preventDefault()} inert={disabled} data-staffage-filters={phone ? "" : undefined}>
      <Bar below="never" wrap>
        <TextField type="search" className="min-w-[min(100%,12rem)] flex-1" label={t("filters.search")} placeholder={t("filters.searchPlaceholder")} value={filters.q} onChange={(q) => patch({ q })} />
        {phone ? null : sort}
        {phone || (fixedCategory !== undefined && presentationOf(fixedCategory).card !== null) ? null : <PreviewViewpointSelector inline />}
        {phone ? null : direction}
        <Button grouped aria-expanded={open} aria-controls={panel} onClick={() => setOpen(!open)} icon="sliders-horizontal">
          {t("filters.toggle")}
          {count > 0 ? <Tag className="ml-single">{count}</Tag> : null}
        </Button>
        {count > 0 || filters.q !== "" ? (
          <Button grouped variant="quiet" icon="x" onClick={() => onChange({ ...NO_FILTERS, sort: filters.sort, descending: filters.descending, categories: fixedCategory === undefined ? [] : [fixedCategory] })}>
            {t("filters.clear")}
          </Button>
        ) : null}
        <SharedBorderRowCell role="status" aria-live="polite" className="justify-end font-mono text-xs text-muted-foreground lg:ml-auto">
          {t("filters.results", { shown, total })}
        </SharedBorderRowCell>
      </Bar>
      {open ? (
        <Column id={panel}>
          {phone ? <Bar>{sort}{direction}</Bar> : null}
          <Group legend={t("season.title")} below="tablet">
            <CheckField label={conditions === null ? `${t("season.growsHere")} — ${t("season.growsHereHelp")}` : t("season.growsHere")} checked={filters.here} disabled={conditions === null && !filters.here} onChange={(here) => patch({ here })} />
          </Group>
          {fixedCategory === undefined ? (
            <Group legend={t("filters.category")} below="tablet">
              {CATEGORIES.map((category) => (
                <CheckField key={category} label={manifest?.categories.find((entry) => entry.id === category)?.title[language] ?? category} checked={filters.categories.includes(category)} onChange={() => patch({ categories: toggle(filters.categories, category) })} />
              ))}
            </Group>
          ) : null}
          <Group legend={t("filters.analytics")} below="tablet">
            {ANALYTICS.map((analytic: Analytic) => (
              <CheckField key={analytic} label={t(`analytic.${analytic}`)} checked={filters.analytics.includes(analytic)} onChange={() => patch({ analytics: toggle(filters.analytics, analytic) })} />
            ))}
            <CheckField label={t("filters.rootMotion")} checked={filters.rootMotion} onChange={(rootMotion) => patch({ rootMotion })} />
          </Group>
          <Group legend={t("filters.styles")} below="tablet">
            {STYLE_IDS.map((style) => (
              <CheckField key={style} label={t(`style.${style}`)} checked={filters.styles.includes(style)} onChange={() => patch({ styles: toggle(filters.styles, style) })} />
            ))}
          </Group>
          <Group legend={t("filters.height")}>
            <NumberField label={t("filters.heightMin")} unit="m" min={0} step={0.1} value={filters.heightMinM} onChange={(heightMinM) => patch({ heightMinM })} />
            <NumberField label={t("filters.heightMax")} unit="m" min={0} step={0.1} value={filters.heightMaxM} onChange={(heightMaxM) => patch({ heightMaxM })} />
          </Group>
          <Group legend={t("filters.power")}>
            <NumberField label={t("filters.powerMin")} unit="W" min={0} step={100} value={filters.powerMinW} onChange={(powerMinW) => patch({ powerMinW })} />
            <NumberField label={t("filters.powerMax")} unit="W" min={0} step={100} value={filters.powerMaxW} onChange={(powerMaxW) => patch({ powerMaxW })} />
          </Group>
          <Group legend={t("filters.completion")} below="tablet">
            {COMPLETION.map((completion) => (
              <CheckField key={completion} label={t(COMPLETION_KEYS[completion])} checked={filters.completion.includes(completion)} onChange={() => patch({ completion: toggle(filters.completion, completion) })} />
            ))}
          </Group>
        </Column>
      ) : null}
    </Column>
  );
}

/** 🔎️ Filters read from the address of the page that is open, and the way to change them (replacing the history entry). */
export function useAddressFilters(route: Route, active: boolean, fixed?: CategoryId): { readonly filters: Filters; readonly set: (filters: Filters) => void } {
  const address = useAddress();
  const filters = active ? filtersFromParams(address.params) : NO_FILTERS;
  const effective = useMemo(() => (fixed === undefined ? filters : { ...filters, categories: [fixed] }), [filters.q, filters.categories.join(), filters.analytics.join(), filters.styles.join(), filters.heightMinM, filters.heightMaxM, filters.powerMinW, filters.powerMaxW, filters.rootMotion, filters.completion.join(), filters.sort, filters.descending, fixed]);
  return {
    filters: effective,
    set: (next) => {
      const params = filtersToParams(fixed === undefined ? next : { ...next, categories: [] });
      rememberParams(route, params);
      navigate(route, params, true);
    },
  };
}

function LoadingNotice(props: { readonly loading: ReturnType<typeof useAssetLoading> }): ReactNode {
  const { t } = useArchive();
  const { loading } = props;
  if (loading.busy) return <ProgressNotice label={t("state.loadingAssets")} done={loading.done} total={loading.total} cancelLabel={t("action.cancel")} onCancel={loading.cancel} />;
  if (loading.cancelled)
    return (
      <Notice kind="info" compact title={t("state.cancelled.title")} actions={<Button onClick={loading.retry} icon="rotate-cw">{t("action.retry")}</Button>}>
        {t("state.cancelled.body")}
      </Notice>
    );
  return null;
}

function DrawingNotice(): ReactNode {
  const { t } = useArchive();
  const progress = usePreviewProgress();
  if (progress.waiting === 0) return null;
  if (progress.held) return <Notice kind="info" compact title={t("state.drawingStopped.title")} actions={<Button onClick={() => previewProgress.retry()} icon="rotate-cw">{t("action.retry")}</Button>}>{t("state.drawingStopped.body")}</Notice>;
  return <ProgressNotice label={t("state.drawingPreviews")} done={progress.done} total={progress.total} cancelLabel={t("action.cancel")} onCancel={() => previewProgress.cancel()} />;
}

/** 🗂️ The page of every asset: toolbar and a grid of cards. */
export function BrowsePage(props: { readonly view: PaneView }): ReactElement {
  const { view } = props;
  const { t, language, catalog } = useArchive();
  const { rows, manifestIssues, manifest } = useRows();
  const route: Route = { page: "all" };
  const { filters, set } = useAddressFilters(route, view.opened);
  const loading = useAssetLoading(catalog, view.opened || view.revealed, "all", JSON.stringify(filters.q));
  const growsHere = useGrowsHere(filters.here);
  const shown = useMemo(() => filterAndSort(rows, filters, language, growsHere), [rows, filters, language, growsHere]);
  const [grid, setGrid] = useState<HTMLElement | null>(null);
  const [visible, setVisible] = useState<ReadonlySet<string>>(() => new Set());
  useLayoutEffect(() => {
    if (view.opened || !grid || typeof IntersectionObserver === "undefined") return;
    const observer = new IntersectionObserver(entries => {
      setVisible(previous => {
        const next = new Set(previous);
        for (const entry of entries) {
          const id = (entry.target as HTMLElement).dataset.previewAsset!;
          if (entry.isIntersecting) next.add(id);
          else next.delete(id);
        }
        return next;
      });
    }, { root: grid.closest("[data-staffage-results]") });
    for (const cell of grid.children) if ((cell as HTMLElement).dataset.previewAsset) observer.observe(cell);
    return () => observer.disconnect();
  }, [view.opened, grid, shown]);
  return (
    <PageFrame page="all" title={t("all.title")} resultsLabel={t("all.title")} tools={view.opened ? <FilterToolbar filters={filters} onChange={set} shown={shown.length} total={rows.length} /> : null}>
      {view.opened ? <SeasonPanel wide /> : null}
      <LoadingNotice loading={loading} />
      <DrawingNotice />
      {manifestIssues !== null && manifestIssues.length > 0 ? (
        <Notice kind="info" compact title={t("state.manifestIssues.title", { count: manifestIssues.length })}>
          {manifestIssues.slice(0, 3).map((issue, index) => <p key={index} className="m-0">{issue.message[language]}</p>)}
        </Notice>
      ) : null}
      {manifest === null ? <CatalogProblem><Notice kind="loading" title={t("state.loading.title")} /></CatalogProblem> : shown.length === 0 ? (
        <Notice kind="empty" title={t("state.noResults.title")} actions={<Button onClick={() => set(NO_FILTERS)} icon="x">{t("filters.clear")}</Button>}>
          {t("state.noResults.body")}
        </Notice>
      ) : (
        <CardGrid ref={setGrid} as="ul" minColumn="16rem" className="m-0 list-none">
          {shown.map((row) => (
            <CardGridCell as="li" key={row.entry.id} data-preview-asset={row.entry.id} className="h-72">
              {view.opened || typeof IntersectionObserver === "undefined" || visible.has(row.entry.id) ? <AssetCard row={row} /> : null}
            </CardGridCell>
          ))}
        </CardGrid>
      )}
    </PageFrame>
  );
}

function PhoneAssetList({ rows }: { readonly rows: readonly Row[] }): ReactElement {
  const { language } = useArchive();
  const listId = useId();
  return (
    <Column as="ul" data-staffage-asset-list="" className="m-0 list-none p-0">
      {rows.map((row) => (
        <AssetContext key={row.entry.id} row={row} open={() => navigate(assetRoute(row))} listItem>{menuTrigger => <SharedBorderRow className="staffage-asset-list-row">
          {presentationOf(row.entry.category).card === null ? null : <span data-shared-border-cell="" className="block h-20 w-24 shrink-0"><RowStill row={row} /></span>}
          <a href={formatAddress(assetRoute(row))} aria-labelledby={`${listId}-${row.entry.id}-title`} aria-describedby={`${listId}-${row.entry.id}-facts`} data-staffage-preload={`asset:${row.entry.id}`} data-shared-border-cell="" className="staffage-asset-list-link flex min-w-0 flex-1 items-center justify-between gap-double px-double py-single text-sm text-foreground no-underline hover:bg-hover-panel">
            <span className="min-w-0 break-words">
              <span id={`${listId}-${row.entry.id}-title`} className="block font-medium">{row.entry.title[language]}</span>
              <span id={`${listId}-${row.entry.id}-facts`} className="flex flex-wrap gap-single"><RowFacts row={row} /></span>
            </span>
            <Icon icon="chevron-right" size="small" className="shrink-0" />
          </a>
          <FavoriteButton grouped asset={row.entry.id} title={row.entry.title[language]} />
          {menuTrigger}
        </SharedBorderRow>}</AssetContext>
      ))}
    </Column>
  );
}

/** 📱️ A phone's catalog is a scrollable index backed by the manifest until a filter needs authored data. */
export function PhoneBrowsePage({ category }: { readonly category?: CategoryId }): ReactElement {
  const { catalog, language, t } = useArchive();
  const { manifest, rows } = useRows();
  const entry = manifest?.categories.find(({ id }) => id === category);
  const route: Route = category === undefined ? { page: "all" } : { page: "category", category };
  const { filters, set } = useAddressFilters(route, true, category);
  const scope = filters.categories.length > 0 ? filters.categories : "all";
  const loading = useAssetLoading(catalog, needsAssets(filters), scope);
  const own = useMemo(() => category === undefined ? rows : rows.filter((row) => row.entry.category === category), [rows, category]);
  const growsHere = useGrowsHere(filters.here);
  const shown = useMemo(() => filterAndSort(own, filters, language, growsHere), [own, filters, language, growsHere]);
  const title = entry?.title[language] ?? (category ?? t("all.title"));
  return (
    <PageFrame page={category === undefined ? "all" : `category:${category}`} title={title} lede={entry?.description[language]} resultsLabel={title} tools={<FilterToolbar filters={filters} onChange={set} {...(category === undefined ? {} : { fixedCategory: category })} shown={shown.length} total={own.length} phone />}>
      <SeasonPanel wide />
      <LoadingNotice loading={loading} />
      {manifest === null ? <CatalogProblem><Notice kind="loading" title={t("state.loading.title")} /></CatalogProblem>
        : shown.length > 0 ? <PhoneAssetList rows={shown} />
          : loading.busy ? null
            : <Notice kind="empty" title={t("state.noResults.title")} actions={<Button onClick={() => set(NO_FILTERS)} icon="x">{t("filters.clear")}</Button>}>{t("state.noResults.body")}</Notice>}
    </PageFrame>
  );
}

/** 🔎️ The phone's asset page: the opened asset alone, which loads itself and stops when the reader leaves or cancels. */
export function PhoneAssetPage({ category, id }: { readonly category: CategoryId; readonly id: string }): ReactElement {
  const { t } = useArchive();
  const { manifest, rows } = useRows();
  const row = rows.find((candidate) => candidate.entry.category === category && candidate.entry.id === id);
  if (row === undefined) return (
    <PageFrame page={`asset:${id}`} title={t("nav.asset")}>
      {manifest === null ? <CatalogProblem><Notice kind="loading" title={t("state.loading.title")} /></CatalogProblem> : <Notice kind="unavailable" title={t("state.assetUnknown")} />}
    </PageFrame>
  );
  return <AssetPage row={row} view={{ opened: true, revealed: false }} />;
}

/** 🗂️ The page of one category: its filters and a nested grid of asset cards; an asset opens its page while the grid stays behind it. The grid loads its category while it is the page the reader is on; an opened asset page loads its one asset itself, so the grid behind it asks for nothing. */
export function CategoryPage(props: { readonly category: CategoryId; readonly view: PaneView }): ReactElement {
  const { category, view } = props;
  const { t, language, catalog } = useArchive();
  const { rows, manifest } = useRows();
  const { route, navigate: go } = useAddress();
  const breakpoint = useBreakpoint();
  const here: Route = { page: "category", category };
  const inside = view.opened && (route.page === "category" || route.page === "asset") && route.category === category;
  const { filters, set } = useAddressFilters(here, inside, category);
  const opened = inside && route.page === "asset" ? route.asset : null;
  const loading = useAssetLoading(catalog, ((inside && opened === null) || view.revealed) && (presentationOf(category).card === null || needsAssets(filters)), [category], category);
  const own = useMemo(() => rows.filter((row) => row.entry.category === category), [rows, category]);
  const growsHere = useGrowsHere(filters.here);
  const filtered = useMemo(() => filterAndSort(own, filters, language, growsHere), [own, filters, language, growsHere]);
  const withOpened = useMemo(() => (opened === null || filtered.some((row) => row.entry.id === opened) ? filtered : [...filtered, ...own.filter((row) => row.entry.id === opened)]), [filtered, own, opened]);
  const entry = manifest?.categories.find((candidate) => candidate.id === category);
  const grid = presentationOf(category).grid;
  const columns = grid?.columns ?? (breakpoint === "tablet" ? 3 : 4);
  const rowCount = Math.max(1, Math.ceil(withOpened.length / columns));
  const pages: readonly LevelPage[] = useMemo(() => withOpened.map((row): LevelPage => ({ id: row.entry.id, label: row.entry.title[language], render: (pane) => <AssetPage row={row} view={pane} /> })), [withOpened, language]);
  const cells = useMemo(() => rowMajorCells(pages.map((page) => page.id), columns), [pages, columns]);
  const byId = useMemo(() => new Map(withOpened.map((row) => [row.entry.id, row])), [withOpened]);
  const positions = useMemo(() => new Map(pages.map((page, index) => [page.id, index])), [pages]);
  return (
    <div data-page={`category:${category}`} className="relative flex h-full min-h-0 w-full flex-col text-foreground">
      <Column edges={["bottom"]} className={cn("staffage-results-tools", opened !== null && "hidden")}>
        <SharedBorderRowCell className="flex-wrap items-baseline justify-between gap-double p-double sm:px-4">
          <h1 tabIndex={-1} className="m-0 font-serif text-3xl leading-tight outline-none">
            {entry?.title[language] ?? category}
          </h1>
          <p className="m-0 max-w-[70ch] text-xs leading-normal text-muted-foreground">{entry?.description[language]}</p>
        </SharedBorderRowCell>
        {inside && opened === null ? <FilterToolbar filters={filters} onChange={set} fixedCategory={category} shown={filtered.length} total={own.length} /> : null}
        {inside && opened === null && category === "vegetation" ? <SeasonPanel wide /> : null}
        <LoadingNotice loading={loading} />
        <DrawingNotice />
      </Column>
      <div className="relative min-h-0 flex-1">
        {pages.length === 0 ? (
          <Column>
            {own.length === 0 ? <CatalogProblem category={category}><Notice kind="loading" title={t("state.loading.title")} /></CatalogProblem> : (
              <Notice kind="empty" title={t("state.noResults.title")} actions={<Button onClick={() => set({ ...NO_FILTERS, categories: [category] })} icon="x">{t("filters.clear")}</Button>}>
                {t("state.noResults.body")}
              </Notice>
            )}
          </Column>
        ) : (
          <Level
            label={entry?.title[language] ?? category}
            pages={pages}
            cells={cells}
            openedId={opened}
            interactive={inside}
            mode="strip"
            onOpen={(id) => go(id === null ? here : assetRoute(byId.get(id)!), id === null ? recallParams(here) : undefined)}
            onEscape={() => go({ page: "overview" })}
            renderCard={(page, card) => {
              const row = byId.get(page.id)!;
              const place = positions.get(page.id)!;
              const body = <AssetCard row={row} card={card} />;
              return (
                <div className="staffage-cell" data-card-grid-cell="" style={{ gridColumn: (place % columns) + 1, gridRow: Math.floor(place / columns) + 1 }}>
                  <div className="staffage-card">{body}</div>
                </div>
              );
            }}
            columns={tracks(Array.from({ length: columns }, () => 1))}
            rows={tracks(Array.from({ length: rowCount }, () => 1), grid?.rowMinPx ?? CATEGORY_ROW_MIN_PX)}
            budget={4}
          />
        )}
      </div>
    </div>
  );
}
