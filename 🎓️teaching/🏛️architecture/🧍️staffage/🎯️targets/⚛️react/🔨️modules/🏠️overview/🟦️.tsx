/** 🏠️ Starts the lightweight phone overview or opens the loaded desktop grid. */
import { Suspense, lazy, useCallback, useLayoutEffect, useRef, type ReactElement } from "react";
import { useArchive, useRows } from "../🧭️context/🟦️.tsx";
import { useConditions } from "../🌍️conditions/📡️live/🟦️.ts";
import { Icon, PageFrame, SharedBorderRow } from "../🪟️chrome/🟦️.tsx";
import type { Breakpoint } from "../🥞️levels/📏️breakpoint/🟦️.ts";
import { formatAddress, routePath, type Route } from "../🗺️routing/🟦️.ts";
import { CATEGORY_ICONS, ROOT_PAGES, isCategory, routeOfRootPage } from "./🧭️index/🟦️.ts";
import { Still } from "./🏞️still/🟦️.tsx";
import { desktopOverview, isPhoneCatalog, phoneCatalog } from "./🚪️routes/🟦️.tsx";
import { isWorkspace, WorkspacePane } from "./🦥️pages/🟦️.tsx";

const OPEN = { opened: true, revealed: false } as const;

const PhoneSeasonPanel = lazy(() => import("./🌳️seasonal/🟦️.tsx").then((module) => ({ default: module.PhoneSeasonPanel })));
const SeasonalTile = lazy(() => import("./🌳️seasonal/🟦️.tsx").then((module) => ({ default: module.SeasonalTile })));

function scrollOwner(outlet: HTMLElement | null): HTMLElement | null {
  const page = outlet?.querySelector("[data-staffage-results]") ?? outlet?.firstElementChild;
  return page instanceof HTMLElement ? page : null;
}

/** 🌳️ Presents the viewport's overview and keeps each phone route's scroll position. */
export function RootLevel({ breakpoint, route }: { readonly breakpoint: Breakpoint; readonly route: Route }): ReactElement {
  const path = routePath(route);
  const outlet = useRef<HTMLDivElement>(null);
  const positions = useRef(new Map<string, number>());
  const restore = useCallback(() => {
    const page = scrollOwner(outlet.current);
    if (page !== null) page.scrollTop = positions.current.get(path) ?? 0;
  }, [path]);
  useLayoutEffect(restore, [breakpoint, restore]);
  if (breakpoint !== "mobile") return <desktopOverview.View page={{ breakpoint }} />;
  return (
    <div ref={outlet} className="h-full min-h-0" onScrollCapture={(event) => {
      const page = scrollOwner(outlet.current);
      if (page !== null && event.target === page) positions.current.set(path, page.scrollTop);
    }}>
      {route.page === "overview" ? <PhoneOverview /> : isPhoneCatalog(route) ? <phoneCatalog.View page={{ route }} onReady={restore} /> : <WorkspacePane id={route.page} view={OPEN} />}
    </div>
  );
}

function PhoneOverview(): ReactElement {
  const { language, t, catalog } = useArchive();
  const { manifest } = useRows();
  const [conditions] = useConditions();
  return (
    <PageFrame page="overview" title={t("brand.title")}>
      <Suspense fallback={null}><PhoneSeasonPanel /></Suspense>
      <SharedBorderRow as="nav" orientation="vertical" aria-label={t("overview.label")}>
        {ROOT_PAGES.flatMap((id) => {
          const category = (manifest?.categories ?? catalog.bootstrapCategories)?.find((entry) => entry.id === id);
          if (isCategory(id) && category === undefined) return [];
          const title = category?.title[language] ?? (id === "all" ? t("all.title") : id === "collections" ? t("collections.title") : id === "compare" ? t("compare.title") : t("playground.title"));
          const icon = isCategory(id) ? CATEGORY_ICONS[id] : id === "all" ? "layout-grid" : id === "collections" ? "folder" : id === "compare" ? "combine" : "move";
          return (
            <a key={id} href={formatAddress(routeOfRootPage(id))} data-staffage-preload={isWorkspace(id) ? `workspace:${id}` : "catalog:browse"} data-shared-border-cell="" className="staffage-phone-link flex min-w-0 items-center gap-double px-double py-double text-sm font-medium text-foreground no-underline hover:bg-hover-panel">
              <Icon icon={icon} size="small" className="shrink-0" />
              <span className="min-w-0 flex-1 break-words">{title}</span>
              {isCategory(id) ? <span className="h-10 w-24 shrink-0">{id === "vegetation" && conditions !== null ? <Suspense fallback={null}><SeasonalTile category={id} /></Suspense> : <Still id={id} phone />}</span> : null}
              <Icon icon="chevron-right" size="small" className="shrink-0" />
            </a>
          );
        })}
      </SharedBorderRow>
    </PageFrame>
  );
}
