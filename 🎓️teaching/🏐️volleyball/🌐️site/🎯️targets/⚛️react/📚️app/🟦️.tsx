/** 📚️ The volleyball site app: language gate, navigation bar, the page of the address and the footer; `mountVolleyball` renders it on a root element.
 *
 * No language is assumed. The reader's stored choice decides; a browser hint is only suggested, and the site asks, in every language at once, before it shows anything else.
 * A finger is a finger at every width: a window as wide as a desktop on a coarse pointer keeps the desktop layout and takes the touch sizes of the tablet device, so every control is a finger target there too.
 * Everything the reader chooses is kept locally (`💾️persistence`); everything a link must reproduce is in the address (`🗺️routing`). Light, dark and system themes come from the design system's surface chrome.
 *
 * @see ../../../🟦️.ts — the entry that mounts it
 * @see ../../../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🔨️modules/📚️app/🟦️.tsx — the course client this shell follows
 */
import { StrictMode, Suspense, lazy, useEffect, useMemo, useRef, type ReactElement } from "react";
import { createRoot } from "react-dom/client";
import { DEFAULT_UI_DRIVER, Navbar, Surface, UI_AVAILABLE_HEIGHT, bootstrapElementsSurfaceChromeDocument, elementsSurfaceDeviceForMatches, navbarFillItem, useElementsSurfaceChrome, useMediaQuery, type NavbarItem } from "@semio-tech/ui-react/chrome";
import { SiteProvider, useSite } from "../🔨️modules/🧭️context/🟦️.tsx";
import { LANGUAGE_NAMES, LANGUAGES, inEveryLanguage, preferredLanguage, resolveLanguage, translator, type Key, type Language } from "../🔨️modules/🌐️i18n/🟦️.ts";
import { Button, ButtonLink, Notice, SharedBorderRow, SharedBorderRowCell, cn } from "../🔨️modules/🪟️chrome/🟦️.tsx";
import { SiteStore, browserStorage, useSiteState, type StorageArea } from "../🔨️modules/💾️persistence/🟦️.ts";
import { routePath, useAddress, type Route } from "../🔨️modules/🗺️routing/🟦️.ts";
import { HomePage } from "../🔨️modules/🏠️home/🟦️.tsx";
import { SettingsPage } from "../🔨️modules/⚙️settings/🟦️.tsx";

const SimulatorPage = lazy(() => import("../🔨️modules/🎮️simulator/🟦️.tsx").then((module) => ({ default: module.SimulatorPage })));
const SystemsPage = lazy(() => import("../🔨️modules/🔄️systems/🟦️.tsx").then((module) => ({ default: module.SystemsPage })));
const TechniquesPage = lazy(() => import("../🔨️modules/🎯️techniques/🟦️.tsx").then((module) => ({ default: module.TechniquesPage })));
const RulesPage = lazy(() => import("../🔨️modules/📜️rules/🟦️.tsx").then((module) => ({ default: module.RulesPage })));
const LessonsPage = lazy(() => import("../🔨️modules/📚️lessons/🟦️.tsx").then((module) => ({ default: module.LessonsPage })));
const GlossaryPage = lazy(() => import("../🔨️modules/📖️glossary/🟦️.tsx").then((module) => ({ default: module.GlossaryPage })));

/** ⚙️ What a host may replace: storage (tests) and the browser's language list. */
export type VolleyballOptions = { readonly storage?: StorageArea; readonly durable?: boolean; readonly languages?: readonly string[] };

const ROUTE_TITLES: Readonly<Record<Route["page"], Key>> = { home: "nav.home", simulator: "nav.simulator", systems: "nav.systems", technique: "nav.techniques", techniques: "nav.techniques", rules: "nav.rules", lessons: "nav.lessons", glossary: "nav.glossary", settings: "nav.settings" };

function LanguageGate(props: { readonly suggested: Language | undefined; readonly onChoose: (language: Language) => void }): ReactElement {
  return (
    <Surface level="base" data-volleyball-language-gate="" className="volleyball-app flex min-h-0 flex-col overflow-hidden text-foreground" style={{ height: UI_AVAILABLE_HEIGHT }}>
      <main id="volleyball-main" className="relative flex min-h-0 flex-1 flex-col overflow-auto">
        <SharedBorderRow orientation="vertical" className="w-full flex-1">
          <SharedBorderRowCell className="flex-col items-start gap-double p-4">
            <h1 className="m-0 flex flex-wrap items-baseline gap-x-double gap-y-single font-serif text-3xl leading-tight">
              {inEveryLanguage("brand.title").map(({ language, text }) => (
                <span key={language} lang={language}>{text}</span>
              ))}
            </h1>
          </SharedBorderRowCell>
          {LANGUAGES.map((language) => (
            <SharedBorderRow key={language} lang={language}>
              <Button grouped variant="primary" icon="globe" className="min-w-40 justify-start" aria-describedby={`gate-${language}`} onClick={() => props.onChoose(language)}>{LANGUAGE_NAMES[language]}</Button>
              <SharedBorderRowCell id={`gate-${language}`} className="flex-1 flex-wrap gap-double px-double py-single text-sm">
                <span>{translator(language)("language.invite")}</span>
                {props.suggested === language ? <strong className="text-xs text-primary">{translator(language)("language.suggested")}</strong> : null}
              </SharedBorderRowCell>
            </SharedBorderRow>
          ))}
        </SharedBorderRow>
      </main>
    </Surface>
  );
}

function Navigation({ phone }: { readonly phone: boolean }): ReactElement {
  const { t } = useSite();
  const { route } = useAddress();
  const links = [
    { route: { page: "simulator" }, label: t("nav.simulator"), icon: "play" },
    { route: { page: "systems" }, label: t("nav.systems"), icon: "layout-grid" },
    { route: { page: "techniques" }, label: t("nav.techniques"), icon: "move" },
    { route: { page: "rules" }, label: t("nav.rules"), icon: "file-text" },
    { route: { page: "lessons" }, label: t("nav.lessons"), icon: "graduation-cap" },
    { route: { page: "glossary" }, label: t("nav.glossary"), icon: "book-open" },
  ] as const;
  const current = (page: Route["page"]): boolean => route.page === page || (page === "techniques" && route.page === "technique");
  const items: NavbarItem[] = [
    {
      key: "pages",
      content: (
        <SharedBorderRow>
          <a href="#/" data-shared-border-cell="" data-shared-border-state={route.page === "home" ? "active" : undefined} aria-label={t("nav.home")} aria-current={route.page === "home" ? "page" : undefined} className={cn("inline-flex min-h-6 items-center gap-single px-single text-sm font-semibold no-underline", route.page === "home" ? "text-primary" : "text-foreground")}>
            <span aria-hidden="true" className="font-serif text-lg leading-none">🏐</span>
            <span className="hidden sm:inline">{t("brand.short")}</span>
          </a>
          {phone ? null : links.map((link) => (
            <ButtonLink key={link.route.page} grouped href={routePath(link.route)} icon={link.icon} variant="quiet" aria-current={current(link.route.page) ? "page" : undefined} aria-label={link.label} title={link.label} className={cn("hidden md:inline-flex", current(link.route.page) && "text-primary")}>
              <span className="hidden xl:inline">{link.label}</span>
            </ButtonLink>
          ))}
        </SharedBorderRow>
      ),
    },
    navbarFillItem("fill"),
    { key: "settings", content: <ButtonLink href={routePath({ page: "settings" })} icon="settings" variant="quiet" aria-label={t("nav.settings")} title={t("nav.settings")} aria-current={route.page === "settings" ? "page" : undefined}><span className="hidden lg:inline">{t("nav.settings")}</span></ButtonLink> },
  ];
  return <Navbar label={t("nav.label")} items={items} showFullscreenToggle={false} />;
}

function PhoneTabs(): ReactElement {
  const { t } = useSite();
  const { route } = useAddress();
  const tabs = [
    { page: "simulator", label: t("nav.simulator"), icon: "play" },
    { page: "systems", label: t("nav.systems"), icon: "layout-grid" },
    { page: "techniques", label: t("nav.techniques"), icon: "move" },
    { page: "lessons", label: t("nav.lessons"), icon: "graduation-cap" },
    { page: "rules", label: t("nav.rules"), icon: "file-text" },
  ] as const;
  return (
    <nav aria-label={t("nav.tabs")} data-volleyball-tabs="" className="volleyball-tabs shrink-0">
      <SharedBorderRow edges={["top"]} className="w-full">
        {tabs.map((tab) => {
          const active = route.page === tab.page || (tab.page === "techniques" && route.page === "technique");
          return (
            <ButtonLink key={tab.page} grouped href={routePath({ page: tab.page } as Route)} icon={tab.icon} variant="quiet" aria-current={active ? "page" : undefined} className={cn("min-w-0 flex-1 flex-col text-[0.65rem]", active && "text-primary")}>
              <span className="truncate">{tab.label}</span>
            </ButtonLink>
          );
        })}
      </SharedBorderRow>
    </nav>
  );
}

function PageOutlet(): ReactElement {
  const { route } = useAddress();
  switch (route.page) {
    case "home": return <HomePage />;
    case "simulator": return <SimulatorPage />;
    case "systems": return <SystemsPage route={route} />;
    case "techniques":
    case "technique": return <TechniquesPage route={route} />;
    case "rules": return <RulesPage route={route} />;
    case "lessons": return <LessonsPage route={route} />;
    case "glossary": return <GlossaryPage route={route} />;
    case "settings": return <SettingsPage />;
  }
}

function Loading(): ReactElement {
  const { t } = useSite();
  return <div className="p-4"><Notice kind="loading" title={t("state.loading")} /></div>;
}

function Shell(props: { readonly phone: boolean; readonly landscape: boolean; readonly focusMain: boolean }): ReactElement {
  const { phone, landscape } = props;
  const { t, store, language, reducedMotion, preferences } = useSite();
  const { route, hash } = useAddress();
  const main = useRef<HTMLElement>(null);
  const seen = useRef(hash.split("?")[0]);
  const immersive = route.page === "simulator" && phone && landscape;
  useEffect(() => {
    if (props.focusMain) main.current?.focus({ preventScroll: true });
  }, []);
  useEffect(() => {
    document.title = `${t(ROUTE_TITLES[route.page])} · ${t("brand.title")}`;
  }, [route.page, t]);
  useEffect(() => {
    const path = hash.split("?")[0];
    if (seen.current !== path) main.current?.focus({ preventScroll: true });
    seen.current = path;
  }, [hash]);
  return (
    <Surface level="base" className="volleyball-app flex min-h-0 flex-col overflow-hidden text-foreground" style={{ height: UI_AVAILABLE_HEIGHT }} lang={language} data-volleyball-phone={phone ? "" : undefined} data-volleyball-landscape={landscape ? "" : undefined} data-motion={reducedMotion ? "reduced" : "full"} data-contrast={preferences.contrast} data-hand={preferences.hand}>
      <a href="#volleyball-main" data-shared-border-frame="" data-shared-border-edges="" className="sr-only focus:not-sr-only focus:absolute focus:left-double focus:top-double focus:z-50 focus:bg-background focus:p-double focus:text-sm focus:text-foreground" onClick={(event) => { event.preventDefault(); main.current?.focus(); }}>{t("nav.skip")}</a>
      {immersive ? <header className="relative z-40 shrink-0"><nav aria-label={t("nav.label")}><ButtonLink href={routePath({ page: "home" })} icon="home" variant="quiet" className="min-h-11">{t("nav.home")}</ButtonLink></nav></header> : <header className="relative z-40 shrink-0"><Navigation phone={phone} /></header>}
      <main id="volleyball-main" ref={main} tabIndex={-1} className="flex min-h-0 flex-1 flex-col outline-none">
        <div className="relative min-h-0 flex-1">
          <Suspense fallback={<Loading />}><PageOutlet /></Suspense>
        </div>
      </main>
      {phone && !immersive ? <PhoneTabs /> : null}
      {store.mode === "volatile" && (
        <SharedBorderRow as="footer" edges={["top"]} className="shrink-0 text-xs text-muted-foreground">
          <SharedBorderRowCell role="status" className="px-double py-single">{t("footer.volatile")}</SharedBorderRowCell>
        </SharedBorderRow>
      )}
    </Surface>
  );
}

function Client(props: { readonly store: SiteStore; readonly languages: readonly string[] }): ReactElement {
  const { store, languages } = props;
  const state = useSiteState(store);
  const { language } = resolveLanguage(state.preferences.language, []);
  const focusMain = useRef(language === undefined);
  const mobile = useMediaQuery("(max-width: 767px)");
  const tablet = useMediaQuery("(min-width: 768px) and (max-width: 1099px)");
  const finger = useMediaQuery("(pointer: coarse)");
  const landscape = useMediaQuery("(orientation: landscape) and (max-height: 500px)");
  const systemReduced = useMediaQuery("(prefers-reduced-motion: reduce)");
  const systemContrast = useMediaQuery("(prefers-contrast: more)");
  const reducedMotion = state.preferences.motion === "reduced" || (state.preferences.motion === "system" && systemReduced);
  const phone = mobile || (landscape && finger);
  useElementsSurfaceChrome({ appearance: state.preferences.theme, device: elementsSurfaceDeviceForMatches({ mobile: phone, tablet: tablet || finger }), driver: DEFAULT_UI_DRIVER, browserDefaults: "native" });
  useEffect(() => {
    const scale = { normal: "", large: "112.5%", larger: "131.25%" }[state.preferences.textSize];
    document.documentElement.style.fontSize = scale;
  }, [state.preferences.textSize]);
  useEffect(() => {
    document.documentElement.dataset.contrast = state.preferences.contrast === "high" || systemContrast ? "high" : "normal";
  }, [state.preferences.contrast, systemContrast]);
  useEffect(() => {
    if (language === undefined) document.documentElement.removeAttribute("lang");
    else document.documentElement.lang = language;
  }, [language]);
  useEffect(() => store.watch(window), [store]);
  const t = useMemo(() => (language === undefined ? undefined : translator(language)), [language]);
  if (language === undefined || t === undefined) {
    document.title = inEveryLanguage("brand.title").map((entry) => entry.text).join(" · ");
    return <LanguageGate suggested={preferredLanguage(languages)} onChoose={(chosen) => store.dispatch({ type: "preferences-changed", patch: { language: chosen } })} />;
  }
  return (
    <SiteProvider language={language} t={t} store={store} reducedMotion={reducedMotion} touch={finger}>
      <Shell phone={phone} landscape={landscape} focusMain={focusMain.current} />
    </SiteProvider>
  );
}

/** 🚀️ Renders the site on `root` and returns the function that unmounts it. */
export function mountVolleyball(root: HTMLElement, options: VolleyballOptions = {}): () => void {
  const host = options.storage === undefined ? browserStorage() : { area: options.storage, durable: options.durable ?? true };
  const store = new SiteStore(host.area, host.durable);
  bootstrapElementsSurfaceChromeDocument(store.getSnapshot().preferences.theme);
  const languages = options.languages ?? (typeof navigator === "undefined" ? [] : navigator.languages);
  const reactRoot = createRoot(root);
  reactRoot.render(
    <StrictMode>
      <Client store={store} languages={languages} />
    </StrictMode>,
  );
  return () => reactRoot.unmount();
}
