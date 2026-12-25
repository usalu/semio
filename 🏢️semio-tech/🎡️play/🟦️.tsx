// #region 🧲️Header
/** 🎡️ semio-tech play — composition root of the landing ({@link PlayLanding}): binds the host ports, boots the user's locale and hosts each app's live shell on its own storage namespace. */
// #endregion 🧲️Header

import { mountUiRoot, useUiState as useState } from "@semio-tech/ui-react/runtime";
import {
  LanguageChoice,
  bootstrapElementsSurfaceChromeDocument,
  initUiLocaleSync,
  readStoredUiChromeAppearance,
  readStoredUiChromeLocale,
  type LanguageChoiceOption,
} from "@semio-tech/ui-react";
import { type ShellLocale } from "@semio-tech/framework";
import { PlayLanding, playStorage } from "./🏠️play-landing.tsx";
import { PlayShell } from "./⚛️play-shell.tsx";
import { resolvePlayLocale, type PlayPaneSpec } from "./🪧️brand.ts";
import "./🎨️globals.css";

bootstrapElementsSurfaceChromeDocument(readStoredUiChromeAppearance(playStorage));
const requestedLocale = resolvePlayLocale(readStoredUiChromeLocale(playStorage), typeof navigator === "undefined" ? [] : navigator.languages);
if (requestedLocale) initUiLocaleSync(requestedLocale);

//#region 🎡️PlayPages
const renderPlayPane = (pane: PlayPaneSpec, opened: boolean, locale: ShellLocale) => <PlayShell pane={pane} opened={opened} locale={locale} />;
//#endregion 🎡️PlayPages

const PLAY_LANGUAGE_OPTIONS: readonly LanguageChoiceOption<ShellLocale>[] = [{value:"en",endonym:"English"},{value:"de",endonym:"Deutsch"}];

/** 🗣️ An absent supported user source renders an accessible bilingual choice before any app boots. */
function PlayBoot() {
  const [locale, setLocale] = useState<ShellLocale | null>(requestedLocale);
  if (locale) return <PlayLanding locale={locale} renderPane={renderPlayPane}/>;
  const choose = (language: ShellLocale) => {initUiLocaleSync(language);setLocale(language);};
  return <main className="flex min-h-screen flex-col items-center justify-center gap-single" data-slot="play-language-choice" aria-labelledby="play-language-title">
    <h1 id="play-language-title"><span lang="en">Choose your language</span> / <span lang="de">Sprache auswählen</span></h1>
    <LanguageChoice label="Language · Sprache" options={PLAY_LANGUAGE_OPTIONS} onChoose={choose}/>
  </main>;
}

mountUiRoot(document.getElementById("root")!, <PlayBoot />);
