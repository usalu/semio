// #region 🧲️Header
/** 🎡️ semio-tech play brands — one native-terminology shell brand per app pane plus the landing introduction. */
// #endregion 🧲️Header

import type { IntroductionDefinition, ShellBrand, ShellLocale, ShellTerminology } from "@semio-tech/framework";
import type { IconName } from "../../🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icons/🟦️.ts";
import { PLAY_GROUPS, PLAY_HOST, PLAY_RUNTIME_PANES, PLAY_SITE } from "./🔨️modules/🧩️runtime/📇️catalog/🟦️.ts";
export { PLAY_HOST };

//#region 🏷️PlayShared
/** 🌐️ User storage or browser language supplies the locale; an absent supported source requires choice. */
export function resolvePlayLocale(stored: string | null, requested: readonly string[]): ShellLocale | null {
  if (stored === "en" || stored === "de") return stored;
  for (const source of requested) {
    const language = source.toLowerCase().split("-")[0];
    if (language === "en" || language === "de") return language;
  }
  return null;
}

/** 🗣️ Play shows every app in its own native vocabulary, never a partner re-skin. */
export const PLAY_TERMINOLOGY: ShellTerminology = "native";

/** ✒️ The semio emblem. */
export const SEMIO_TECH_PLAY_LOGO_SVG = `<svg viewBox="0 0 350 350" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="semio"><path d="M270.589 28.413a175 175 0 0151.24 241.804A175 175 0 0180.155 322.07 175 175 0 0127.691 80.528a175 175 0 01241.408-53.076" fill="#001117"/><path d="M76.25 271.933l35-35.808V118.75h-35z" fill="#fa9500" stroke="#f7f3e3" stroke-width="2.5" stroke-miterlimit="5"/><g fill="#ff344f" stroke="#f7f3e3" stroke-width="2.5" stroke-miterlimit="5"><path d="M76.25 113.75h155.563l37.66-37.5H76.25zM236.263 273.75l-.013-155.606 37.5-37.62V273.75z"/></g><g fill="#34d1bf" stroke="#f7f3e3" stroke-width="2.5" stroke-miterlimit="5"><path d="M160.467 273.75h70.783v-37.5h-34.169zM160.468 193.75h70.782v-37.5h-34.169z"/></g></svg>`;

/** 🎓️ Landing introduction, shown on the overview only (never inside a pane shell). */
const PLAY_INTRODUCTION_EN: IntroductionDefinition = {
  title: "Welcome to semio Play",
  steps: [
    {
      id: "welcome",
      title: "Welcome to semio Play",
      body: `Play puts every semio app into one live grid — ${PLAY_RUNTIME_PANES.length} apps across ${PLAY_GROUPS.length} groups, from CAD and procedural modelling to structural analysis, building standards and notes.\n\nEvery pane runs the real app on its own document, entirely in your browser.`,
      introduce: null,
      show: [],
      placement: "center",
      interactions: [],
      ordered: false,
      logos: [],
      demonstrations: [],
    },
    {
      id: "navigate",
      title: "Find an app",
      body: "Hold the mouse button on a card to preview its app. Select the card to open it. On a narrow screen, swipe or use the arrows to browse. Escape or Overview returns to the apps.",
      introduce: null,
      show: [],
      placement: "center",
      interactions: [],
      ordered: false,
      logos: [],
      demonstrations: [],
    },
    {
      id: "prototype",
      title: "Early prototype",
      body: "Play is under active development. Some apps are still incomplete and show the direction rather than the final state. Reload the page if something stops responding.",
      introduce: null,
      show: [],
      placement: "center",
      interactions: [],
      ordered: false,
      logos: [],
      demonstrations: [],
    },
  ],
};
/** 🎓️ The landing introduction uses the same explicitly supplied locale as its shell chrome. */
export function playIntroduction(locale: ShellLocale): IntroductionDefinition {
  if (locale === "en") return PLAY_INTRODUCTION_EN;
  const steps = [
    ["Willkommen bei semio Play", `Play vereint alle semio Apps in einem Raster — ${PLAY_RUNTIME_PANES.length} Apps in ${PLAY_GROUPS.length} Gruppen, von CAD und prozeduraler Modellierung bis Strukturanalyse, Baunormen und Notizen.\n\nJeder Bereich führt die echte App mit einem eigenen Dokument direkt im Browser aus.`],
    ["Eine App finden", "Halten Sie eine Karte mit der Maustaste gedrückt, um die App anzusehen. Wählen Sie die Karte, um die App zu öffnen. Auf schmalen Bildschirmen können Sie wischen oder die Pfeile nutzen. Mit Escape oder Übersicht kehren Sie zu den Apps zurück."],
    ["Früher Prototyp", "Play wird aktiv entwickelt. Einige Apps sind noch unvollständig. Laden Sie die Seite neu, falls etwas nicht mehr reagiert."],
  ];
  return {...PLAY_INTRODUCTION_EN, title:steps[0]![0]!, steps:PLAY_INTRODUCTION_EN.steps.map((step,index)=>({...step,title:steps[index]![0]!,body:steps[index]![1]!}))};
}
//#endregion 🏷️PlayShared

//#region 🎡️PlayPanes
/** 🎡️ One live pane of the play grid — order here IS grid order (row-major). */
export type PlayPaneSpec = {
  readonly id: string;
  readonly variant: string;
  readonly group: string;
  readonly brand: ShellBrand;
  readonly label: string;
  readonly tagline: string;
  readonly description: string;
  readonly icon: IconName;
  /** 📚️ The curated example the pane boots on, or `undefined` when its app publishes none. */
  readonly example?: string;
};

/** 🏷️ The shell brand one pane boots with — native terminology, ephemeral so a refresh
 * always starts clean, and the catalog's curated example as the boot default so the grid opens every app
 * on real content instead of `exampleOptions[0]`. Exactly how the demonstrator's brands carry
 * `defaults.exampleId`: a DEFAULT, never a lock, so the pane's own example picker stays usable. */
export function playPaneBrand(variant: string, label: string, exampleId?: string, shortLabel?: string): ShellBrand {
  const short = shortLabel ?? label;
  return {
    id: `semio-tech-play-${variant}`,
    windowTitle: `semio · ${label}`,
    ...(short === label ? {} : { shortWindowTitle: `semio · ${short}` }),
    logoSvg: SEMIO_TECH_PLAY_LOGO_SVG,
    locks: { terminology: PLAY_TERMINOLOGY, themeId: "semio" },
    ...(exampleId ? { defaults: { exampleId } } : {}),
    ...(PLAY_SITE.standalone ? {} : { ephemeral: true }),
  };
}

/** 🔭️ The scope a scoped development server was started for (pane variants or group ids, comma separated); absent in the full grid and the release. */
const PLAY_SCOPE: readonly string[] | undefined = import.meta.env?.SEMIO_TECH_PLAY_SCOPE ? String(import.meta.env.SEMIO_TECH_PLAY_SCOPE).split(",") : undefined;

export const PLAY_PANES: readonly PlayPaneSpec[] = PLAY_RUNTIME_PANES.filter(pane => PLAY_SCOPE === undefined || PLAY_SCOPE.includes(pane.variant) || PLAY_SCOPE.includes(pane.group)).map(pane => ({
  id: pane.variant,
  variant: pane.variant,
  group: pane.group,
  brand: playPaneBrand(pane.variant, pane.label, pane.example, pane.shortLabel),
  label: pane.label,
  tagline: pane.tagline,
  description: pane.description,
  icon: pane.icon as IconName,
  example: pane.example,
}));
//#endregion 🎡️PlayPanes

if (import.meta.vitest) {
  const { registerTests1 } = await import("./🧪️tests/🧪️playgrid/🟦️.ts");
  await registerTests1(import.meta.vitest, { PLAY_PANES, resolvePlayLocale, PLAY_TERMINOLOGY });
  const { join } = await import("node:path");
  const { PLAY_RUNTIME_TARGETS } = await import("./🔨️modules/🧩️runtime/🟦️.ts");
  const { registerTests1: registerPaneDefaultTests } = await import("./🧪️tests/🧪️playpanedefaults/🟦️.ts");
  await registerPaneDefaultTests(import.meta.vitest, { PLAY_RUNTIME_PANES, PLAY_RUNTIME_TARGETS, PLAY_PANES }, join(import.meta.dirname, "../.."));
}
