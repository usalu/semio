/** 📕️ The norms application, loaded only after the gate: the play landing and shells over the fifteen norms. */
import { mountUiRoot, useUiState as useState } from "@semio-tech/ui-react/runtime";
import { LanguageChoice, bootstrapElementsSurfaceChromeDocument, initUiLocaleSync, readStoredUiChromeAppearance, readStoredUiChromeLocale, type LanguageChoiceOption } from "@semio-tech/ui-react";
import type { ShellLocale } from "@semio-tech/framework";
import type { GeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";
import { PlayShell, type PlayShellGateProps } from "../🎡️play/⚛️play-shell.tsx";
import { PlayLanding, playStorage, type PlayProduct } from "../🎡️play/🏠️play-landing.tsx";
import { resolvePlayLocale, SEMIO_TECH_PLAY_LOGO_SVG, type PlayPaneSpec } from "../🎡️play/🪧️brand.ts";
import { NormsCores } from "./🔨️modules/⏳️core-download/⚛️.tsx";
import { NormsStartGuard } from "./🔨️modules/🚨️start-failure/⚛️.tsx";
import { NormsFooter } from "./🔨️modules/📰️notice/⚛️.tsx";
import { NORMS_LIFECYCLE, normsAppCount, normsIntroduction, normsTagline } from "./🪧️brand.ts";
import "./🎨️globals.css";

const previews = import.meta.glob<string>("./🔨️modules/🖼️preview/🖼️images/*.webp", { eager: true, import: "default", query: "?url" });
declare const __SEMIO_NORMS_CATALOG__: GeneratedCatalogProjection | null;
const projection = __SEMIO_NORMS_CATALOG__ ?? undefined;

/** 📕️ One shell at a time and no unasked warm boot, because every module is a large download. */
const NORMS_PRODUCT: PlayProduct = {
  name: { en: "semio Norms", de: "semio Normen" },
  logoSvg: SEMIO_TECH_PLAY_LOGO_SVG,
  introduction: normsIntroduction,
  appCount: normsAppCount,
  tagline: (pane, locale) => normsTagline(pane.variant, pane.tagline, locale),
  gridLabel: (locale) => ({ en: "Every norm", de: "Alle Normen" })[locale],
  poster: ({ variant }) => previews[`./🔨️modules/🖼️preview/🖼️images/${variant}.webp`],
  footer: (locale) => <NormsFooter locale={locale} />,
  lifecycle: () => NORMS_LIFECYCLE,
};

/** 🔌️ The same pane with the hub switched off: the published site has no server to sign in to. Stable per pane, so the shell's memos hold. */
const hubless = new WeakMap<PlayPaneSpec, PlayPaneSpec>();
function withoutHub(pane: PlayPaneSpec): PlayPaneSpec {
  let held = hubless.get(pane);
  if (!held) hubless.set(pane, (held = { ...pane, brand: { ...pane.brand, locks: { ...pane.brand.locks, hub: "off" } } }));
  return held;
}

function NormsGate({ children, ...props }: PlayShellGateProps) {
  return (
    <NormsCores {...props}>
      <NormsStartGuard awaitShell>{children}</NormsStartGuard>
    </NormsCores>
  );
}

const renderPane = (pane: PlayPaneSpec, opened: boolean, locale: ShellLocale) =>
  <PlayShell pane={withoutHub(pane)} opened={opened} locale={locale} projection={projection} gate={NormsGate} />;

const LANGUAGE_OPTIONS: readonly LanguageChoiceOption<ShellLocale>[] = [{ value: "en", endonym: "English" }, { value: "de", endonym: "Deutsch" }];

/** 🗣️ An absent supported user source renders an accessible bilingual choice before any norm boots. */
function NormsBoot({ requested }: { readonly requested: ShellLocale | null }) {
  const [locale, setLocale] = useState<ShellLocale | null>(requested);
  if (locale) return <PlayLanding locale={locale} renderPane={renderPane} product={NORMS_PRODUCT} />;
  const choose = (language: ShellLocale) => { initUiLocaleSync(language); setLocale(language); };
  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-single" aria-labelledby="norms-language-title">
      <h1 id="norms-language-title"><span lang="en">Choose your language</span> / <span lang="de">Sprache auswählen</span></h1>
      <LanguageChoice label="Language · Sprache" options={LANGUAGE_OPTIONS} onChoose={choose} />
    </main>
  );
}

/** 🚀️ Mounts the application into the root the gate left. */
export function mountNorms(root: HTMLElement): void {
  root.replaceChildren();
  bootstrapElementsSurfaceChromeDocument(readStoredUiChromeAppearance(playStorage));
  const requested = resolvePlayLocale(readStoredUiChromeLocale(playStorage), navigator.languages);
  if (requested) initUiLocaleSync(requested);
  mountUiRoot(root, <NormsStartGuard awaitShell={false}><NormsBoot requested={requested} /></NormsStartGuard>);
}
