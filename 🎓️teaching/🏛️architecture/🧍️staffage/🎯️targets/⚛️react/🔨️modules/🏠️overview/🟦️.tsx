/** 🏠️ The editorial overview: the hero with a live frieze at true relative scale, a card per category with a live preview of its figures, and the collections, comparison and playground cards, all on one layered grid.
 *
 * The root grid is a {@link Level}: the hero card opens the whole archive, a category card opens that category's own grid of asset cards, and each deeper page opens while the one before stays visible and live behind the glass.
 *
 * @see ../🥞️levels/🟦️.tsx — the layered grid
 * @see ../📍️placed/🟦️.tsx — figures on a ground line
 */
import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ReactElement, type ReactNode } from "react";
import { CATEGORIES, CSS_PX_PER_MM } from "@teaching/staffage";
import type { Asset, CategoryId, PlanarViewpoint } from "@teaching/staffage";
import { APP_CONFIG, categoryPicks, previewLayout, type PreviewSpan } from "../⚙️config/🟦️.ts";
import { useArchive, useLocal, useRows } from "../🧭️context/🟦️.tsx";
import { ArchiveCard, Button, CardButton, Icon, Notice, PageFrame, SharedBorderRow, Tag, cn, type IconName } from "../🪟️chrome/🟦️.tsx";
import { Level, PointerProvider, tracks, useSize, type Breakpoint, type LevelPage, type PaneView } from "../🥞️levels/🟦️.tsx";
import { RowPreview, surfaceView, useDarkSurface } from "../🖼️previews/🟦️.tsx";
import { usePreviewViewpoint } from "../🔭️viewpoints/🪝️preference/🟦️.tsx";
import { VIEWPOINT_PHRASES, viewpointWord } from "../🔭️viewpoints/🟦️.ts";
import { PlacedFigure } from "../📍️placed/🟦️.tsx";
import { defaultQuery, evaluateState } from "../🧮️pipeline/🟦️.ts";
import { formatAddress, openedChain, parentRoute, routePath, useAddress, type Route } from "../🗺️routing/🟦️.ts";
import { completionCounts, type Row } from "../🔎️search/🟦️.ts";
import { BrowsePage, CategoryPage, PhoneAssetPage, PhoneBrowsePage } from "../🗃️browse/🟦️.tsx";
import { CollectionsPage } from "../⭐️collections/🟦️.tsx";
import { ComparePage } from "../⚖️compare/🟦️.tsx";
import { PlaygroundPage } from "../🧪️playground/🟦️.tsx";

/** 🗺️ The pages of the root grid, in cell order. */
export const ROOT_PAGES = ["all", ...CATEGORIES, "collections", "compare", "playground"] as const;

/** 🔖️ One of {@link ROOT_PAGES}. */
export type RootPage = (typeof ROOT_PAGES)[number];

const isCategory = (id: string): id is CategoryId => (CATEGORIES as readonly string[]).includes(id);

/** 🧭️ The route a root page opens. */
export function routeOfRootPage(id: string): Route {
  if (isCategory(id)) return { page: "category", category: id };
  if (id === "collections") return { page: "collections", collection: null };
  if (id === "compare" || id === "playground" || id === "all") return { page: id };
  return { page: "overview" };
}

/** 📏 The drawn width at 1:100, or the nominal width when that representation cannot be drawn. */
function drawnSpan(asset: Asset): { minX: number; maxX: number } {
  try {
    return evaluateState(asset, defaultQuery(asset, null), { kind: "scale", scale: { denominator: 100 } }).bounds;
  } catch {
    const half = Math.max(asset.dimensions.widthM, 0.1) / 2;
    return { minX: -half, maxX: half };
  }
}

/** 🧍️ A frieze: figures side by side on one ground line at one scale, walkers travelling along their lane; metre ticks name the scale. Its figures are previews: the live set of the page decides which of them follow the clock.
 * @see ../🖼️previews/🚦️live/🟦️.ts */
export function Frieze(props: { readonly still?: CategoryId | "hero"; readonly compact?: boolean; readonly rows: readonly Row[]; readonly viewpoint?: PlanarViewpoint; readonly label: string; readonly maxPxPerM?: number; readonly ticks?: boolean; readonly travel?: boolean; readonly className?: string }): ReactElement {
  const { rows, label, maxPxPerM = 160, ticks = true, travel = false, className } = props;
  const { language, ambient, t } = useArchive();
  const [preferred] = usePreviewViewpoint();
  const viewpoint = props.viewpoint ?? preferred;
  const dark = useDarkSurface();
  const [attach, size] = useSize({ width: 0, height: 0 });
  const spans = useMemo((): PreviewSpan[] | null => {
    if (!props.still || typeof document === "undefined") return null;
    const suffix = props.still === "hero" || props.compact ? "" : "-wide";
    const encoded = document.getElementById("staffage-still-" + props.still + suffix)?.dataset.spans;
    return encoded ? JSON.parse(encoded) : null;
  }, [props.still, props.compact]);
  const { items, totalM, tallestM } = useMemo(() => previewLayout(spans ?? rows.flatMap((row): PreviewSpan[] => {
    const asset = row.asset;
    if (asset === undefined) return [];
    const clip = asset.clips.find((candidate) => candidate.id === asset.presentation.defaultClip);
    const { minX, maxX } = drawnSpan(asset);
    const width = Math.max(maxX - minX, 0.1);
    const lane = travel && clip?.rootMotion === "plant" && clip.advanceM !== undefined ? Math.max(clip.advanceM * 2, width) : null;
    return [{ id: row.entry.id, minX, width, lane, root: 0, height: asset.dimensions.heightM }];
  })), [spans, rows, travel]);
  const margin = 12;
  const groundGap = ticks ? 22 : 8;
  const pxPerM = Math.max(0.1, Math.min((size.width - 2 * margin) / totalM, (size.height - groundGap - 12) / (tallestM * 1.08), maxPxPerM));
  const scale = 100;
  const pxPerMm = (pxPerM * scale) / 1000;
  const ground = size.height - groundGap;
  const offset = Math.max(margin, (size.width - totalM * pxPerM) / 2);
  const metres = Math.floor(totalM);
  return (
    <div ref={attach} role="group" aria-label={label} data-frieze="" data-border-probe-art="" className={cn("relative min-h-0 w-full flex-1 overflow-hidden", className)}>
      {viewpoint === "elevation" ? null : <p data-frieze-note="" className="absolute left-1 top-1 z-10 m-0 max-w-[90%] bg-background/80 px-single text-[0.65rem] text-muted-foreground">{viewpointWord("viewpoints.friezeNote", language, { view: VIEWPOINT_PHRASES[viewpoint][language] })}</p>}
      {props.still && !spans && !items.length ? <Still id={props.still} label={label} /> : null}
      {size.width === 0 ? null : items.map((item) => {
        const asset = rows.find((row) => row.entry.id === item.id)?.asset;
        const shift = item.lane === null ? -item.root : item.phase;
        const fade = item.lane === null ? 1 : Math.min(1, item.phase / 0.4, (item.lane - item.phase) / 0.4);
        return (
          <div key={item.id} data-preview-slot={item.id} data-scale={pxPerM} className="absolute pointer-events-none" style={{ left: offset + item.x * pxPerM, top: ground }}>
            {spans ? <svg data-still={props.still} aria-hidden="true" width="1" height="1" style={{ position: "absolute", overflow: "visible" }}><use opacity={fade} href={`#staffage-ink-${viewpoint}-${item.id}`} transform={`scale(${pxPerM}) translate(${shift} 0)`} /></svg> : null}
            {asset ? <PlacedFigure preview asset={asset} selection={null} clock={ambient} view={surfaceView(dark)} viewpoint={viewpoint} scale={scale} language={language} pxPerMm={pxPerMm} xPx={0} groundPx={0} travel={item.lane === null ? undefined : { laneM: item.lane, phaseM: item.phase }} /> : null}
          </div>
        );
      })}
      <div aria-hidden="true" className="absolute inset-x-0 border-t border-foreground/50" style={{ top: ground }} />
      {ticks ? (
        <div aria-hidden="true" className="absolute inset-x-0 font-mono text-[0.65rem] text-muted-foreground" style={{ top: ground + 2 }}>
          {Array.from({ length: metres + 1 }, (_, metre) => (
            <span key={metre} className="absolute -translate-x-1/2 border-l border-foreground/50 pl-px" style={{ left: offset + metre * pxPerM, height: metre % 5 === 0 ? 8 : 4 }}>
              {metre % 5 === 0 ? <span className="relative top-2 left-1">{metre === 0 ? "0" : `${metre} m`}</span> : null}
            </span>
          ))}
        </div>
      ) : null}
      <span className="sr-only">{t("hero.friezeScale", { px: Math.round(pxPerM / (CSS_PX_PER_MM / 1)) })}</span>
    </div>
  );
}

function useCategoryRows(category: CategoryId): readonly Row[] {
  const { rows } = useRows();
  return useMemo(() => rows.filter((row) => row.entry.category === category), [rows, category]);
}

const CATEGORY_ICONS: Readonly<Record<CategoryId, IconName>> = { humans: "user", vegetation: "sparkles", animals: "hand", furniture: "layout", appliances: "plug", objects: "box", vehicles: "wrench", machinery: "cpu", components: "building", houses: "home" };

/** 🏞️ A first frame stays in place until the drawing worker has painted a figure. */
function Still({ id, label }: { readonly id: CategoryId | "hero"; readonly label?: string }): ReactElement {
  return <svg data-still={id} role={label ? "img" : undefined} aria-label={label} aria-hidden={!label} className="pointer-events-none h-full w-full text-foreground"><use href={`#staffage-still-${id}`} /></svg>;
}

/** 🗂️ The card of a category: its description, how many assets it holds and a live frieze of the first of them. The manifest says which assets the frieze shows, and the card asks for those alone, never for its category; it asks only while the overview is the page the reader is on (`live`): behind an opened page it asks for nothing. */
function CategoryCard(props: { readonly category: CategoryId; readonly card: { readonly revealed: boolean; readonly open: () => void }; readonly compact: boolean; readonly live: boolean }): ReactElement {
  const { category, card, compact, live } = props;
  const { t, language, catalog } = useArchive();
  const { manifest } = useRows();
  const rows = useCategoryRows(category);
  const id = useId();
  const holder = useRef<HTMLDivElement>(null);
  const picks = useMemo(() => categoryPicks(manifest?.entries ?? [], category, compact), [manifest, category, compact]);
  const [attempt, retry] = useState(0);
  useEffect(() => {
    const element = holder.current;
    if (!live || !element || !picks.length) return;
    const controller = new AbortController();
    const load = () => {
      for (const pick of picks) void catalog.loadPreview(pick, controller.signal);
    };
    if (typeof IntersectionObserver === "undefined" || attempt > 0) load();
    else {
      const observer = new IntersectionObserver(([entry]) => {
        if (!entry?.isIntersecting || controller.signal.aborted) return;
        observer.disconnect();
        load();
      }, { rootMargin: "100px 0px" });
      observer.observe(element);
      controller.signal.addEventListener("abort", () => observer.disconnect(), { once: true });
    }
    return () => controller.abort();
  }, [catalog, live, picks, attempt]);
  const entry = manifest?.categories.find((candidate) => candidate.id === category);
  const shown = useMemo(() => picks.flatMap((pick) => rows.filter((row) => row.entry.id === pick.id)), [picks, rows]);
  const preview = useMemo(() => shown.filter((row) => row.status === "ready"), [shown]);
  const waiting = shown.some((row) => row.status === "pending");
  return (
    <ArchiveCard
      id={id}
      card={`category:${category}`}
      href={formatAddress({ page: "category", category })}
      onOpen={card.open}
      revealed={card.revealed}
      icon={<Icon icon={CATEGORY_ICONS[category]} size="small" className="shrink-0 text-muted-foreground" />}
      title={entry?.title[language] ?? category}
      footerLeft={<span className="px-single text-xs font-medium text-muted-foreground">{t("category.count", completionCounts(rows))}</span>}
      footerRight={<CardButton icon="chevron-right" onClick={card.open}>{t("card.explore")}</CardButton>}
      className="h-full"
    >
      {compact ? null : <p className="m-0 line-clamp-2 text-xs leading-normal text-muted-foreground">{entry?.description[language]}</p>}
      <div ref={holder} className="staffage-first-frame min-h-0 flex-1">
        {waiting || preview.length > 0 || !manifest ? (
          <Frieze still={category} compact={compact} rows={preview} label={t("category.previewLabel", { category: entry?.title[language] ?? category })} ticks={false} className="h-full" maxPxPerM={90} />
        ) : shown.some((row) => row.status === "failed") ? (
          <Notice kind="error" compact plain title={t("state.categoryFailed.title")} actions={<Button icon="rotate-cw" onClick={() => retry((count) => count + 1)}>{t("action.retry")}</Button>} />
        ) : (
          <Notice kind="unavailable" compact plain title={t("state.missing.title")}>{t("state.categoryEmpty.body")}</Notice>
        )}
      </div>
    </ArchiveCard>
  );
}

/** 🌟️ The hero card: what the archive is, the live frieze and the way into the whole archive. It asks for the featured assets alone, never for their categories, and only while the overview is the page the reader is on (`live`). */
function HeroCard(props: { readonly card: { readonly revealed: boolean; readonly open: () => void }; readonly live: boolean }): ReactElement {
  const { card, live } = props;
  const { t, catalog } = useArchive();
  const { rows, manifest, manifestState } = useRows();
  const id = useId();
  const featured = useMemo(() => manifest?.collections.find((collection) => collection.id === APP_CONFIG.featuredCollection)?.assets ?? [], [manifest]);
  const frieze = useMemo(() => featured.flatMap((asset) => rows.filter((row) => row.entry.id === asset && row.status === "ready")), [featured, rows]);
  const pending = featured.some((asset) => rows.some((row) => row.entry.id === asset && row.status === "pending"));
  const needed = useMemo(() => featured.flatMap((asset) => (manifest?.entries ?? []).filter((entry) => entry.id === asset)), [featured, manifest]);
  useEffect(() => {
    if (!live || needed.length === 0) return;
    const controller = new AbortController();
    for (const entry of needed) void catalog.loadPreview(entry, controller.signal);
    return () => controller.abort();
  }, [needed, catalog, live]);
  return (
    <ArchiveCard
      id={id}
      card="hero"
      href={formatAddress({ page: "all" })}
      onOpen={card.open}
      revealed={card.revealed}
      headingLevel={2}
      icon={<Icon icon="scaling" size="small" className="shrink-0 text-muted-foreground" />}
      title={t("hero.title")}
      footerLeft={<span className="px-single text-xs font-medium text-muted-foreground">{t("hero.count", completionCounts(rows))}</span>}
      footerRight={<CardButton icon="chevron-right" onClick={card.open}>{t("hero.browse")}</CardButton>}
      className="h-full"
    >
      <p className="m-0 max-w-[75ch] text-xs leading-normal text-muted-foreground">{t("hero.lede")}</p>
      <div className="staffage-first-frame min-h-0 flex-1">
        {manifestState === "failed" ? <Notice kind="error" plain title={t("state.manifestFailed.title")}>{t("state.manifestFailed.body")}</Notice> : frieze.length || pending || manifestState !== "ready" ? (
          <Frieze still="hero" rows={frieze} label={t("hero.friezeLabel")} className="h-full" travel />
        ) : <Notice kind="unavailable" plain title={t("state.missing.title")}>{t("hero.friezeEmpty")}</Notice>}
      </div>
    </ArchiveCard>
  );
}

/** 📚️ The collections card: the curated collections and the reader's favorites with a live preview of them. */
function CollectionsCard(props: { readonly card: { readonly revealed: boolean; readonly open: () => void } }): ReactElement {
  const { card } = props;
  const { t, language } = useArchive();
  const { manifest, rows } = useRows();
  const { favorites, collections } = useLocal();
  const id = useId();
  const favorite = useMemo(() => favorites.flatMap((asset) => rows.filter((row) => row.entry.id === asset && row.status === "ready")).slice(0, 4), [favorites, rows]);
  return (
    <ArchiveCard id={id} card="collections" href={formatAddress({ page: "collections", collection: null })} onOpen={card.open} revealed={card.revealed} icon={<Icon icon="folder" size="small" className="shrink-0 text-muted-foreground" />} title={t("collections.title")} footerLeft={<span className="px-single text-xs font-medium text-muted-foreground">{t("collections.count", { count: (manifest?.collections.length ?? 0) + collections.length })}</span>} footerRight={<CardButton icon="chevron-right" onClick={card.open}>{t("card.explore")}</CardButton>} className="h-full">
      <ul className="m-0 flex list-none flex-wrap gap-single p-0">
        {(manifest?.collections ?? []).slice(0, 5).map((collection) => (
          <li key={collection.id}><Tag>{collection.title[language]}</Tag></li>
        ))}
      </ul>
      <div className="min-h-0 flex-1">
        {favorite.length > 0 ? <Frieze rows={favorite} label={t("collections.favoritesLabel")} ticks={false} className="h-full" maxPxPerM={90} /> : <p className="m-0 text-xs text-muted-foreground">{t("collections.noFavorites")}</p>}
      </div>
    </ArchiveCard>
  );
}

/** ⚖️ The comparison card: one asset side by side in two views, on one clock. */
function CompareCard(props: { readonly card: { readonly revealed: boolean; readonly open: () => void } }): ReactElement {
  const { card } = props;
  const { t } = useArchive();
  const { rows, manifest } = useRows();
  const dark = useDarkSurface();
  const [viewpoint] = usePreviewViewpoint();
  const id = useId();
  const featured = manifest?.collections.find((collection) => collection.id === APP_CONFIG.featuredCollection)?.assets ?? [];
  const row = featured.flatMap((asset) => rows.filter((candidate) => candidate.status === "ready" && candidate.entry.id === asset))[0] ?? rows.find((candidate) => candidate.status === "ready");
  return (
    <ArchiveCard id={id} card="compare" href={formatAddress({ page: "compare" })} onOpen={card.open} revealed={card.revealed} icon={<Icon icon="combine" size="small" className="shrink-0 text-muted-foreground" />} title={t("compare.title")} footerRight={<CardButton icon="chevron-right" onClick={card.open}>{t("card.explore")}</CardButton>} className="h-full">
      <div className="grid min-h-0 flex-1 grid-cols-2 gap-double">
        {row === undefined ? (rows.some((candidate) => candidate.status === "pending") ? <div role="status" aria-busy="true" aria-label={t("state.loading.title")} className="col-span-2 h-full min-h-12 animate-pulse bg-muted/60 motion-reduce:animate-none" /> : <p className="col-span-2 m-0 text-xs text-muted-foreground">{t("compare.lede")}</p>) : (
          <>
            <RowPreview row={row} viewpoint={viewpoint} view={surfaceView(dark)} compact {...(row.asset === undefined ? {} : { query: { kind: "pose", pose: row.asset.presentation.defaultPose } })} />
            <RowPreview row={row} viewpoint={viewpoint} view="thermal" compact {...(row.asset === undefined ? {} : { query: { kind: "pose", pose: row.asset.presentation.defaultPose } })} />
          </>
        )}
      </div>
    </ArchiveCard>
  );
}

/** 🧪️ The playground card: the reader's own composition, or the invitation to start one. */
function PlaygroundCard(props: { readonly card: { readonly revealed: boolean; readonly open: () => void } }): ReactElement {
  const { card } = props;
  const { t } = useArchive();
  const { rows } = useRows();
  const { playground } = useLocal();
  const id = useId();
  const placed = useMemo(() => playground.placements.flatMap((placement) => rows.filter((row) => row.entry.id === placement.asset && row.status === "ready")), [playground.placements, rows]);
  return (
    <ArchiveCard id={id} card="playground" href={formatAddress({ page: "playground" })} onOpen={card.open} revealed={card.revealed} icon={<Icon icon="move" size="small" className="shrink-0 text-muted-foreground" />} title={t("playground.title")} footerLeft={<span className="px-single text-xs font-medium text-muted-foreground">{t("playground.count", { count: playground.placements.length })}</span>} footerRight={<CardButton icon="chevron-right" onClick={card.open}>{t("card.explore")}</CardButton>} className="h-full">
      <div className="min-h-0 flex-1">
        {placed.length > 0 ? <Frieze viewpoint={playground.viewpoint} rows={placed.slice(0, 5)} label={t("playground.previewLabel")} ticks={false} className="h-full" maxPxPerM={90} /> : <p className="m-0 text-xs leading-normal text-muted-foreground">{t("playground.emptyInvite")}</p>}
      </div>
    </ArchiveCard>
  );
}

const COLUMNS = { desktop: 3, tablet: 2 } as const;
const ROW_MIN_PX = 210;
const HERO_MIN_PX = 280;
const HEAD_WEIGHTS = { desktop: 1.5, tablet: 1.4 } as const;
const TAIL_WEIGHTS = { desktop: 0.9, tablet: 1 } as const;

export type Placement = { readonly column: number; readonly row: number; readonly span: number };

/** 🧮️ The rows of the root grid: the hero row and one row for every `columns` of the other pages. */
export function rootRows(columns: number): number {
  return 1 + Math.ceil((ROOT_PAGES.length - 1) / columns);
}

/** 🧮️ The weight of every row of the root grid at a breakpoint: the hero row, the card rows and the last row. */
export function rowWeightsOf(breakpoint: "desktop" | "tablet"): readonly number[] {
  const rows = rootRows(COLUMNS[breakpoint]);
  return Array.from({ length: rows }, (_, row) => (row === 0 ? HEAD_WEIGHTS[breakpoint] : row === rows - 1 ? TAIL_WEIGHTS[breakpoint] : 1));
}

/** 📍️ The cell of a page in the root grid: the hero spans the row and the last page stretches over the free columns of the last row, so the grid has no hole. */
export function placementOf(id: string, columns: number): Placement {
  if (id === "all") return { column: 1, row: 1, span: columns };
  const index = ROOT_PAGES.indexOf(id as RootPage) - 1;
  const column = (index % columns) + 1;
  const last = index === ROOT_PAGES.length - 2;
  return { column, row: 2 + Math.floor(index / columns), span: last ? columns - column + 1 : 1 };
}

function RootPageContent(props: { readonly id: string; readonly view: PaneView }): ReactElement {
  const { id, view } = props;
  if (isCategory(id)) return <CategoryPage category={id} view={view} />;
  switch (id) {
    case "collections":
      return <CollectionsPage view={view} />;
    case "compare":
      return <ComparePage view={view} />;
    case "playground":
      return <PlaygroundPage view={view} />;
    default:
      return <BrowsePage view={view} />;
  }
}

/** 🌳️ The root grid: its opened page is derived from the address, and under it pages open their own nested grids. */
export function RootLevel({ breakpoint, route }: { readonly breakpoint: Breakpoint; readonly route: Route }): ReactElement {
  const path = routePath(route);
  const outlet = useRef<HTMLDivElement>(null);
  const positions = useRef(new Map<string, number>());
  const scrollOwner = () => outlet.current?.querySelector<HTMLElement>("[data-staffage-results]") ?? outlet.current?.firstElementChild;
  useLayoutEffect(() => {
    const page = scrollOwner();
    if (page instanceof HTMLElement) page.scrollTop = positions.current.get(path) ?? 0;
  }, [path, breakpoint]);
  if (breakpoint !== "mobile") return <LayeredPages breakpoint={breakpoint} />;
  return (
    <div ref={outlet} className="h-full min-h-0" onScrollCapture={(event) => {
      const page = scrollOwner();
      if (event.target === page && page instanceof HTMLElement) positions.current.set(path, page.scrollTop);
    }}>
      <PhonePages route={route} />
    </div>
  );
}

function PhonePages({ route }: { readonly route: Route }): ReactElement {
  if (route.page === "overview") return <PhoneOverview />;
  if (route.page === "category") return <PhoneBrowsePage key={route.category} category={route.category} />;
  if (route.page === "all") return <PhoneBrowsePage />;
  if (route.page === "asset") return <PhoneAssetPage key={`${route.category}/${route.asset}`} id={route.asset} category={route.category} />;
  return <RootPageContent id={route.page} view={{ opened: true, revealed: false }} />;
}

function PhoneOverview(): ReactElement {
  const { language, t } = useArchive();
  const { manifest } = useRows();
  return (
    <PageFrame page="overview" title={t("brand.title")}>
      <SharedBorderRow as="nav" orientation="vertical" aria-label={t("overview.label")}>
        {ROOT_PAGES.flatMap((id) => {
          const category = manifest?.categories.find((entry) => entry.id === id);
          if (isCategory(id) && category === undefined) return [];
          const title = category?.title[language] ?? (id === "all" ? t("all.title") : id === "collections" ? t("collections.title") : id === "compare" ? t("compare.title") : t("playground.title"));
          const icon = isCategory(id) ? CATEGORY_ICONS[id] : id === "all" ? "layout-grid" : id === "collections" ? "folder" : id === "compare" ? "combine" : "move";
          return (
            <a key={id} href={formatAddress(routeOfRootPage(id))} data-shared-border-cell="" className="staffage-phone-link flex min-w-0 items-center gap-double px-double py-double text-sm font-medium text-foreground no-underline hover:bg-hover-panel">
              <Icon icon={icon} size="small" className="shrink-0" />
              <span className="min-w-0 flex-1 break-words">{title}</span>
              {isCategory(id) ? <span className="h-10 w-24 shrink-0"><Still id={id} /></span> : null}
              <Icon icon="chevron-right" size="small" className="shrink-0" />
            </a>
          );
        })}
      </SharedBorderRow>
    </PageFrame>
  );
}

function LayeredPages({ breakpoint }: { readonly breakpoint: Exclude<Breakpoint, "mobile"> }): ReactElement {
  const { t, language } = useArchive();
  const { manifest } = useRows();
  const { route, navigate } = useAddress();
  const [attach, size] = useSize({ width: 1280, height: typeof window === "undefined" ? 800 : window.innerHeight });
  const chain = openedChain(route);
  const depth = route.page === "category" || route.page === "asset" ? 1 : 0;
  const live = chain.length === 0;
  const columns = COLUMNS[breakpoint];
  const weights = rowWeightsOf(breakpoint);
  const compact = size.height < 760;
  const labels = useMemo(() => Object.fromEntries([["all", t("all.title")], ["collections", t("collections.title")], ["compare", t("compare.title")], ["playground", t("playground.title")], ...(manifest?.categories ?? []).map((category) => [category.id, category.title[language]])]) as Readonly<Record<string, string>>, [t, language, manifest]);
  const pages: readonly LevelPage[] = useMemo(() => ROOT_PAGES.map((id): LevelPage => ({ id, label: labels[id] ?? id, render: (view) => <RootPageContent id={id} view={view} /> })), [labels]);
  const cells = useMemo(() => Object.fromEntries(ROOT_PAGES.map((id) => { const p = placementOf(id, columns); return [id, { column: p.column - 1, row: p.row - 1 }]; })), [columns]);
  const renderCard = (page: LevelPage, card: { readonly revealed: boolean; readonly opened: boolean; readonly open: () => void }): ReactNode => {
    const content: ReactNode = isCategory(page.id) ? <CategoryCard category={page.id} card={card} compact={compact} live={live} /> : page.id === "all" ? <HeroCard card={card} live={live} /> : page.id === "collections" ? <CollectionsCard card={card} /> : page.id === "compare" ? <CompareCard card={card} /> : <PlaygroundCard card={card} />;
    const place = placementOf(page.id, columns);
    return (
      <div className="staffage-cell" data-card-grid-cell="" style={{ gridColumn: `${place.column} / span ${place.span}`, gridRow: place.row }}>
        <div className="staffage-card">{content}</div>
      </div>
    );
  };
  return (
    <div ref={attach} className="relative h-full min-h-0 w-full">
      <PointerProvider>
        <Level label={t("overview.label")} pages={pages} cells={cells} openedId={chain[0] ?? null} interactive={depth === 0} mode="strip" onOpen={(id) => navigate(id === null ? { page: "overview" } : routeOfRootPage(id))} renderCard={renderCard} columns={tracks(Array.from({ length: columns }, () => 1))} rows={weights.map((weight, row) => tracks([weight], row === 0 ? HERO_MIN_PX : ROW_MIN_PX)).join(" ")} budget={5} />
      </PointerProvider>
    </div>
  );
}

/** ⬆️ Where Escape and the back button lead from a route. */
export const upFrom = parentRoute;
