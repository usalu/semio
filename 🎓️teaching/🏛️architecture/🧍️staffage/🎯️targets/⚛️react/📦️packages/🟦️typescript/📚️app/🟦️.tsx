/** 📚️ The archive app of the staffage site: language gate, navigation bar, the nested overview and the footer; `mountArchive` renders it on a root element.
 *
 * No language is assumed. The reader's stored choice, else the first language of the browser's list the app speaks, decides; with neither the app asks, in every language at once, before it shows anything else.
 * A finger is a finger at every width: a window as wide as a desktop on a coarse pointer keeps the desktop layout and takes the touch sizes of the tablet device, so every control is a finger target there too.
 * Everything the reader chooses is kept locally (`💾️persistence`); everything a link must reproduce is in the address (`🗺️routing`). Light, dark and system themes come from the design system's surface chrome.
 *
 * @see ../../../🔨️modules/🥞️levels/🟦️.tsx — the nested layered overview
 * @see ../../../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/📚️app/🟦️.tsx — the course client this shell follows
 * @see ../../../../../🌐️site/🟦️.ts — the entry that mounts it
 */
import { StrictMode, useEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { createPortal } from "react-dom";
import { createRoot } from "react-dom/client";
import { DEFAULT_UI_DRIVER, Navbar, Surface, SurfaceScope, UI_AVAILABLE_HEIGHT, bootstrapElementsSurfaceChromeDocument, elementsSurfaceDeviceForMatches, navbarFillItem, useElementsSurfaceChrome, useMediaQuery, type NavbarItem } from "@semio-tech/ui-react/chrome";
import { VIEWS } from "@teaching/staffage";
import "../../../🎨️.css";
import { ArchiveProvider, useArchive, useLocal, useRows } from "../../../🔨️modules/🧭️context/🟦️.tsx";
import { LANGUAGE_NAMES, OFFERED, inEveryLanguage, resolveLanguage, translator } from "../../../🔨️modules/🌐️i18n/🟦️.ts";
import { Bar, Button, ButtonLink, Segmented, SharedBorderRow, SharedBorderRowCell, asCells, cn } from "../../../🔨️modules/🪟️chrome/🟦️.tsx";
import { readBreakpoint, useBreakpoint, type Breakpoint } from "../../../🔨️modules/🥞️levels/📏️breakpoint/🟦️.ts";
import { RootLevel } from "../../../🔨️modules/🏠️overview/🟦️.tsx";
import { phoneCatalog, warmArchivePage } from "../../../🔨️modules/🏠️overview/🚪️routes/🟦️.tsx";
import { isWorkspace, warmWorkspace } from "../../../🔨️modules/🏠️overview/🦥️pages/🟦️.tsx";
import { ArchiveStore, browserStorage, useArchiveState, type StorageArea, type Theme } from "../../../🔨️modules/💾️persistence/🟦️.ts";
import { CatalogStore, bundledCatalog, type AssetCheck, type CatalogSource } from "../../../🔨️modules/📚️catalog/🟦️.ts";
import { requirePreloadRecovery, watchIntentPreload } from "../../../🔨️modules/⚡️intent-preload/🟦️.ts";
import { warmModel } from "../../../🔨️modules/🧊️spatial/🚪️gate/🟦️.tsx";
import { warmAssetDetail } from "../../../🔨️modules/🔬️detail/🪶️load/🟦️.ts";
import { warmAssetExports } from "../../../🔨️modules/🔬️detail/📤️export-panel/🪶️load/🟦️.ts";
import { useConditionsAddress } from "../../../🔨️modules/🌍️conditions/📡️live/🟦️.ts";
import { formatAddress, parentRoute, parseAddress, recallParams, routePath, useAddress, viewerFromParams } from "../../../🔨️modules/🗺️routing/🟦️.ts";
import { pageTitle, useShownSeason } from "../../../🔨️modules/🗺️routing/🏷️title/🟦️.ts";

/** ⚙️ What a host may replace: storage (tests), the browser's language list, the catalog source and how the findings of an asset are found. */
export type ArchiveOptions = { readonly storage?: StorageArea; readonly durable?: boolean; readonly languages?: readonly string[]; readonly catalog?: CatalogSource; readonly check?: AssetCheck };

function LanguageGate(props: { readonly onChoose: (language: (typeof OFFERED)[number]) => void }): ReactElement {
  return (
    <Surface level="base" data-staffage-language-gate="" className="staffage-app flex min-h-0 flex-col overflow-hidden text-foreground" style={{ height: UI_AVAILABLE_HEIGHT }}>
      <main id="staffage-main" className="relative flex min-h-0 flex-1 flex-col overflow-auto">
        <SharedBorderRow orientation="vertical" className="w-full flex-1">
          <SharedBorderRowCell className="flex-col items-start gap-double p-4">
            {inEveryLanguage("brand.title").map(({ language, text }) => (
              <h1 key={language} lang={language} className="m-0 font-serif text-3xl leading-tight">
                {text}
              </h1>
            ))}
          </SharedBorderRowCell>
          {OFFERED.map((language) => (
            <SharedBorderRow key={language} lang={language}>
              <Button grouped variant="primary" icon="globe" className="min-w-32 justify-start" onClick={() => props.onChoose(language)}>
                {LANGUAGE_NAMES[language]}
              </Button>
              <SharedBorderRowCell className="flex-1 px-double py-single text-sm">{translator(language)("language.invite")}</SharedBorderRowCell>
            </SharedBorderRow>
          ))}
        </SharedBorderRow>
      </main>
    </Surface>
  );
}

const THEMES: readonly Theme[] = ["system", "light", "dark"];

function SettingsMenu({ phone }: { readonly phone: boolean }): ReactElement {
  const { t, store } = useArchive();
  const { preferences } = useLocal();
  const menuName = t(phone ? "nav.menu" : "settings.title");
  const { route } = useAddress();
  const [open, setOpen] = useState(false);
  const [confirm, setConfirm] = useState(false);
  const root = useRef<HTMLDivElement>(null);
  const panel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === "Escape") {
        event.stopPropagation();
        setOpen(false);
        root.current?.querySelector<HTMLElement>("button[aria-expanded]")?.focus();
      }
    };
    const onPointer = (event: PointerEvent): void => {
      if (root.current !== null && panel.current !== null && event.target instanceof Node && !root.current.contains(event.target) && !panel.current.contains(event.target)) setOpen(false);
    };
    const onFocus = (event: FocusEvent): void => {
      if (root.current !== null && panel.current !== null && event.target instanceof Node && !root.current.contains(event.target) && !panel.current.contains(event.target)) setOpen(false);
    };
    panel.current?.querySelector<HTMLElement>("a[href], button[tabindex='0']")?.focus();
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("pointerdown", onPointer);
    window.addEventListener("focusin", onFocus);
    return () => {
      window.removeEventListener("focusin", onFocus);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("pointerdown", onPointer);
    };
  }, [open, phone]);
  const patch = (next: Partial<typeof preferences>): void => store.dispatch({ type: "preferences-changed", patch: next });
  return (
    <div ref={root} className="relative">
      <Button variant="quiet" icon={phone ? "list" : "settings"} aria-expanded={open} aria-controls={open ? "staffage-settings" : undefined} aria-label={menuName} title={menuName} onClick={() => setOpen(!open)}>
        <span className={phone ? undefined : "hidden lg:inline"}>{menuName}</span>
      </Button>
      {open ? createPortal(
        <SurfaceScope level="menu" fill="glass">
          <SharedBorderRow orientation="vertical" id="staffage-settings" data-level="menu" data-staffage-phone={phone ? "" : undefined} ref={panel} role="group" aria-label={menuName} className="staffage-app ui-glass fixed right-double top-[calc(max(44px,var(--size-workbench))+0.5rem)] z-50 max-h-[85vh] w-72 max-w-[90vw] overflow-auto text-foreground">
            {phone ? (
              <SharedBorderRow as="nav" orientation="vertical" aria-label={t("nav.label")}>
                {([{ page: "all", label: t("all.title") }, { page: "collections", label: t("collections.title") }, { page: "compare", label: t("compare.title") }, { page: "playground", label: t("playground.title") }] as const).map((link) => (
                  <ButtonLink key={link.page} grouped href={formatAddress(link.page === "collections" ? { page: "collections", collection: null } : { page: link.page })} variant="quiet" aria-current={route.page === link.page ? "page" : undefined} className={cn("justify-start", route.page === link.page && "text-primary")}>{link.label}</ButtonLink>
                ))}
              </SharedBorderRow>
            ) : null}
            <Segmented label={t("settings.textSize")} value={preferences.textSize} onChange={(textSize) => patch({ textSize })} options={[{ value: "normal", label: t("settings.textSize.normal") }, { value: "large", label: t("settings.textSize.large") }]} />
            <Segmented label={t("settings.motion")} value={preferences.motion} onChange={(motion) => patch({ motion })} options={[{ value: "system", label: t("settings.motion.system") }, { value: "reduced", label: t("settings.motion.reduced") }, { value: "full", label: t("settings.motion.full") }]} />
            <Segmented label={t("settings.theme")} value={preferences.theme} onChange={(theme) => patch({ theme })} options={THEMES.map((theme) => ({ value: theme, label: t(`settings.theme.${theme}`) }))} />
            <Segmented label={t("settings.playful")} value={preferences.playful ? "on" : "off"} onChange={(value) => patch({ playful: value === "on" })} options={[{ value: "on", label: t("settings.on") }, { value: "off", label: t("settings.off") }]} />
            <SharedBorderRowCell className="px-double py-double"><p className="m-0 text-xs text-muted-foreground">{t("settings.clearBody")}</p></SharedBorderRowCell>
            <Bar>
              {asCells(confirm ? (
                <>
                  <Button variant="primary" icon="check" onClick={() => { store.dispatch({ type: "everything-cleared" }); setConfirm(false); }}>{t("settings.clearConfirm")}</Button>
                  <Button icon="x" onClick={() => setConfirm(false)}>{t("action.cancel")}</Button>
                </>
              ) : (
                <Button icon="trash-2" className="flex-1" onClick={() => setConfirm(true)}>{t("settings.clear")}</Button>
              ))}
            </Bar>
          </SharedBorderRow>
        </SurfaceScope>,
        document.body,
      ) : null}
    </div>
  );
}

function Navigation({ phone }: { readonly phone: boolean }): ReactElement {
  const { t, store, language } = useArchive();
  useConditionsAddress();
  const { route, navigate } = useAddress();
  const [query, setQuery] = useState("");
  const search = useRef<HTMLInputElement>(null);
  const up = parentRoute(route);
  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (event.key !== "/" || event.ctrlKey || event.metaKey || event.altKey) return;
      if (event.target instanceof Element && event.target.closest("input, textarea, select, [contenteditable]") !== null) return;
      const input = search.current ?? document.querySelector<HTMLInputElement>('[data-page="all"] form:not([inert]) input[type="search"]');
      if (input === null || input.getClientRects().length === 0) return;
      event.preventDefault();
      input.focus();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);
  const links = [
    { href: formatAddress({ page: "all" }), label: t("all.title"), icon: "layout-grid", active: route.page === "all" },
    { href: formatAddress({ page: "collections", collection: null }), label: t("collections.title"), icon: "folder", active: route.page === "collections" },
    { href: formatAddress({ page: "compare" }), label: t("compare.title"), icon: "combine", active: route.page === "compare" },
    { href: formatAddress({ page: "playground" }), label: t("playground.title"), icon: "move", active: route.page === "playground" },
  ] as const;
  const items: NavbarItem[] = [
    {
      key: "pages",
      content: (
        <SharedBorderRow>
          <a href="#/" data-staffage-nav-home="" data-shared-border-cell="" data-shared-border-state={route.page === "overview" ? "active" : undefined} aria-label={`${t("brand.short")}, ${t("nav.home")}`} aria-current={route.page === "overview" ? "page" : undefined} className={cn("inline-flex min-h-6 items-center gap-single px-single text-sm font-semibold no-underline", route.page === "overview" ? "text-primary" : "text-foreground")}>
            <span aria-hidden="true" className="font-serif text-lg leading-none">⌂</span>
            <span className="hidden sm:inline">{t("brand.short")}</span>
          </a>
          {up === null ? null : (
            <Button grouped variant="quiet" icon="arrow-left" aria-label={t("nav.up")} title={t("nav.up")} onClick={() => navigate(up, recallParams(up))}>
              <span className="hidden xl:inline">{t("nav.up")}</span>
            </Button>
          )}
          {phone ? null : links.map(link => (
            <ButtonLink key={link.href} grouped href={link.href} icon={link.icon} variant="quiet" aria-label={link.label} title={link.label} aria-current={link.active ? "page" : undefined} className={cn(link.active && "text-primary")}>
              <span className="hidden xl:inline">{link.label}</span>
            </ButtonLink>
          ))}
        </SharedBorderRow>
      ),
    },
    navbarFillItem("fill"),
    ...(phone || route.page === "all" ? [] : [{
      key: "search",
      className: "hidden min-w-0 shrink lg:flex",
      content: (
        <SharedBorderRow as="form" role="search" aria-label={t("nav.search")} className="min-w-0" onSubmit={(event) => { event.preventDefault(); navigate({ page: "all" }, new URLSearchParams(query === "" ? "" : { q: query })); }}>
          <input ref={search} type="search" value={query} onChange={(event) => setQuery(event.target.value)} aria-label={t("nav.search")} placeholder={t("nav.searchPlaceholder")} data-shared-border-cell="" className="min-h-6 w-28 min-w-0 px-double py-single text-xs text-foreground sm:w-44" />
          <Button grouped type="submit" variant="quiet" icon="search" aria-label={t("nav.searchSubmit")} title={t("nav.searchSubmit")} />
        </SharedBorderRow>
      ),
    }]),
    { key: "language", content: <Segmented hideLabel label={t("settings.language")} value={language} onChange={(chosen) => store.dispatch({ type: "preferences-changed", patch: { language: chosen } })} options={OFFERED.map((option) => ({ value: option, label: option.toUpperCase(), title: LANGUAGE_NAMES[option], name: LANGUAGE_NAMES[option], lang: option }))} /> },
    { key: "settings", content: <SettingsMenu phone={phone} /> },
  ];
  return <Navbar label={t("nav.label")} items={items} showFullscreenToggle={false} />;
}

function Shell({ breakpoint }: { readonly breakpoint: Breakpoint }): ReactElement {
  const phone = breakpoint === "mobile";
  const { t, store, catalog, language, reducedMotion } = useArchive();
  const { route } = useAddress();
  const { manifest, rows } = useRows();
  const { preferences } = useLocal();
  const main = useRef<HTMLElement>(null);
  const season = useShownSeason(store);
  const path = routePath(route);
  const seen = useRef(route);
  useEffect(() => {
    const direct = manifest ?? { entries: rows.map((row) => row.entry), categories: catalog.bootstrapCategories ?? [], collections: [] };
    document.title = pageTitle(route, direct, language, t, season);
  }, [route, manifest, rows, catalog, language, t, season]);
  useEffect(() => {
    const previous = seen.current;
    seen.current = route;
    if (routePath(previous) === path) return;
    const returning = previous.page === "asset" && (route.page === "all" || (route.page === "category" && route.category === previous.category));
    const href = returning ? formatAddress(previous) : null;
    main.current?.focus({ preventScroll: true });
    if (href === null || main.current === null) return;
    const root = main.current;
    let observer: MutationObserver | undefined;
    const restore = (): boolean => {
      if (document.activeElement !== root) return true;
      const link = Array.from(root.querySelectorAll<HTMLAnchorElement>("a[href]")).find((candidate) => candidate.getAttribute("href") === href && candidate.closest("[inert], [aria-hidden='true']") === null && candidate.getClientRects().length > 0);
      if (link === undefined) return false;
      link.focus({ preventScroll: true });
      if (document.activeElement !== link) return false;
      const scroller = link.closest<HTMLElement>("[data-staffage-results]");
      if (scroller !== null) {
        const bounds = scroller.getBoundingClientRect();
        const target = link.getBoundingClientRect();
        if (target.bottom <= bounds.top || target.top >= bounds.bottom) link.scrollIntoView({ block: "nearest", inline: "nearest" });
      }
      return true;
    };
    if (restore()) return;
    observer = new MutationObserver(() => { if (restore()) observer?.disconnect(); });
    observer.observe(root, { subtree: true, childList: true, attributes: true, attributeFilter: ["inert", "aria-hidden", "class"] });
    const timeout = window.setTimeout(() => observer?.disconnect(), 5000);
    return () => { observer?.disconnect(); window.clearTimeout(timeout); };
  }, [path]);
  return (
    <Surface level="base" className="staffage-app flex min-h-0 flex-col overflow-hidden text-foreground" style={{ height: UI_AVAILABLE_HEIGHT }} lang={language} data-staffage-phone={phone ? "" : undefined} data-motion={reducedMotion ? "reduced" : "full"} data-playful={preferences.playful ? "on" : "off"}>
      <a href="#staffage-main" data-shared-border-frame="" data-shared-border-edges="" className="sr-only focus:not-sr-only focus:absolute focus:left-double focus:top-double focus:z-50 focus:bg-background focus:p-double focus:text-sm focus:text-foreground" onClick={(event) => { event.preventDefault(); main.current?.focus(); }}>
        {t("nav.skip")}
      </a>
      <header className="relative z-40 shrink-0">
        <Navigation phone={phone} />
      </header>
      <main id="staffage-main" ref={main} data-staffage-shell-main="" tabIndex={-1} className="flex min-h-0 flex-1 flex-col outline-none">
        {route.page === "overview" && !phone ? <h1 className="sr-only">{t("brand.title")}</h1> : null}
        <div className="relative min-h-0 flex-1">
          <RootLevel breakpoint={breakpoint} route={route} />
        </div>
      </main>
      {store.problems.length > 0 || store.mode === "volatile" ? (
        <SharedBorderRow as="footer" wrap edges={["top"]} role="status" className="shrink-0 text-xs text-muted-foreground">
          {store.problems.map((problem) => <SharedBorderRowCell key={problem.en} className="px-double py-single">{problem[language]}</SharedBorderRowCell>)}
          {store.mode === "volatile" ? <SharedBorderRowCell className="px-double py-single">{t("footer.volatile")}</SharedBorderRowCell> : null}
        </SharedBorderRow>
      ) : null}
    </Surface>
  );
}

function Client(props: { readonly store: ArchiveStore; readonly catalog: CatalogStore; readonly languages: readonly string[] }): ReactElement {
  const { store, catalog, languages } = props;
  const state = useArchiveState(store);
  const { language } = resolveLanguage(state.preferences.language, languages);
  const breakpoint = useBreakpoint();
  const { route, params } = useAddress();
  const finger = useMediaQuery("(pointer: coarse)");
  useElementsSurfaceChrome({ appearance: state.preferences.theme, device: elementsSurfaceDeviceForMatches({ mobile: breakpoint === "mobile", tablet: breakpoint === "tablet" || finger }), driver: DEFAULT_UI_DRIVER, browserDefaults: "native" });
  useEffect(() => {
    document.documentElement.style.fontSize = state.preferences.textSize === "large" ? "112.5%" : "";
  }, [state.preferences.textSize]);
  useEffect(() => {
    if (language === undefined) document.documentElement.removeAttribute("lang");
    else document.documentElement.lang = language;
  }, [language]);
  const directCategory = route.page === "asset" ? route.category : undefined;
  const directId = route.page === "asset" ? route.asset : undefined;
  const directModel = route.page === "asset" && viewerFromParams(params).viewpoint === "model";
  const directScale = directModel ? viewerFromParams(params).scale : undefined;
  useEffect(() => {
    if (language === undefined) return;
    if (directCategory !== undefined && directId !== undefined) {
      if (catalog.bootstrapCategories === undefined) { void catalog.loadManifest(); return; }
      const controller = new AbortController();
      void catalog.loadDirect(directCategory, directId, controller.signal, directModel, directScale);
      return () => controller.abort();
    }
    if (breakpoint !== "mobile" || route.page !== "overview" || catalog.bootstrapCategories === undefined) void catalog.loadManifest();
  }, [catalog, language, breakpoint, route.page, directCategory, directId, directModel, directScale]);
  useEffect(() => store.watch(window), [store]);
  useEffect(() => watchIntentPreload(document, async (key, signal) => {
    if (key === "model:figure") return warmModel("figure");
    if (key === "model:playground") return warmModel("playground");
    if (key === "export:asset") return warmAssetExports();
    if (key === "catalog:browse") { await Promise.all([phoneCatalog.warm(), catalog.loadManifest()]); return; }
    const workspace = key.startsWith("workspace:") ? key.slice("workspace:".length) : "";
    if (isWorkspace(workspace)) return warmWorkspace(workspace);
    if (key.startsWith("asset:")) await Promise.all([warmAssetDetail(), catalog.warmAsset(key.slice(6), signal)]);
  }), [catalog]);
  const t = useMemo(() => (language === undefined ? undefined : translator(language)), [language]);
  if (language === undefined || t === undefined) {
    document.title = inEveryLanguage("brand.title").map((entry) => entry.text).join(" · ");
    return <LanguageGate onChoose={(chosen) => store.dispatch({ type: "preferences-changed", patch: { language: chosen } })} />;
  }
  return (
    <ArchiveProvider language={language} t={t} catalog={catalog} store={store}>
      <Shell breakpoint={breakpoint} />
    </ArchiveProvider>
  );
}

/** 🚀️ Renders the archive on `root` and returns the function that unmounts it. */
export function mountArchive(root: HTMLElement, options: ArchiveOptions = {}): () => void {
  const host = options.storage === undefined ? browserStorage() : { area: options.storage, durable: options.durable ?? true };
  const store = new ArchiveStore(host.area, VIEWS, host.durable);
  const catalog = new CatalogStore(options.catalog ?? bundledCatalog, options.check);
  bootstrapElementsSurfaceChromeDocument(store.getSnapshot().preferences.theme);
  const languages = options.languages ?? (typeof navigator === "undefined" ? [] : navigator.languages);
  const startup = new AbortController();
  const { route, params } = parseAddress(root.ownerDocument.defaultView?.location.hash ?? "");
  if (resolveLanguage(store.getSnapshot().preferences.language, languages).language !== undefined) {
    const breakpoint = readBreakpoint(root.ownerDocument.defaultView);
    const pending = route.page !== "asset" && (breakpoint !== "mobile" || route.page !== "overview" || catalog.bootstrapCategories === undefined) ? catalog.loadManifest() : Promise.resolve();
    void warmArchivePage(breakpoint, route)?.catch(requirePreloadRecovery);
    if (isWorkspace(route.page)) void warmWorkspace(route.page).catch(requirePreloadRecovery);
    if (route.page === "asset") {
      void warmAssetDetail().catch(requirePreloadRecovery);
      const warming = catalog.bootstrapCategories === undefined ? catalog.loadManifest().then(() => catalog.warmAsset(route.asset, startup.signal)) : catalog.loadDirect(route.category, route.asset, startup.signal, viewerFromParams(params).viewpoint === "model");
      void warming.catch((error: unknown) => {
        if (!startup.signal.aborted) requirePreloadRecovery(error);
      });
      if (viewerFromParams(params).viewpoint === "model") void warmModel("figure").catch(requirePreloadRecovery);
    }
    if (route.page === "playground" && route.tab === "model") void warmModel("playground").catch(requirePreloadRecovery);
  }
  const reactRoot = createRoot(root);
  reactRoot.render(
    <StrictMode>
      <Client store={store} catalog={catalog} languages={languages} />
    </StrictMode>,
  );
  return () => { startup.abort(); reactRoot.unmount(); };
}
