// #region 🧲️Header
/** 🏠️ semio-tech play landing — introduction and every app as a live page of one {@link LayeredOverview}: the apps on a strip behind the
 * glass, one card per app above it, the cards tiling their grid edge to edge so neighbours share one line. The shell each page hosts is
 * supplied by the composition root (`renderPane`), so the landing itself owns no wasm. */
// #endregion 🧲️Header

import * as React from "react";
import { useUiCallback as useCallback, useUiMemo as useMemo, useUiState as useState } from "@semio-tech/ui-react/runtime";
import {
  CardGridCell,
  LayeredOverview,
  Navbar,
  ShellBrandLogo,
  UIIntroduction,
  capturePosterFromCanvases,
  centeredLastRowCells,
  nearSquareGrid,
  readStoredUiChromeAppearance,
  readStoredUiChromeLayout,
  readStoredUiDriver,
  registerUiTranslationBundles,
  UI_MOBILE_MEDIA_QUERY,
  useElementsSurfaceChrome,
  useLabel,
  useLabelFormatter,
  useMediaQuery,
  type LayeredCardState,
  type LayeredChromeState,
  type LayeredDirection,
  type LayeredPane,
} from "@semio-tech/ui-react";
import { createBrowserStoragePort, type ShellLocale } from "@semio-tech/framework";
import { PlayCard } from "./⚛️play-card.tsx";
import { PLAY_PANES, playIntroduction, SEMIO_TECH_PLAY_LOGO_SVG, type PlayPaneSpec } from "./🪧️brand.ts";

// 🎡️ Page-owning (single React root, no `ShellScope` of its own) — plain browser storage is correct;
// each pane's own `FrameworkOsShell` gets its own `ShellScope` (ephemeral brands → in-memory storage).
export const playStorage = createBrowserStoragePort();

//#region 🌐️PlayLandingLabels
/** 🌐️ Landing chrome resolves English and German through the explicit user locale. */
export const playLandingUiLabel = registerUiTranslationBundles({
  en: {
    translation: {
      play: {
        landing: {
          appCount: { label: { normal: "{{apps}} apps", beginner: "{{apps}} apps" } },
          overview: { label: { normal: "Overview", beginner: "Back to all apps" } },
          paneWaiting: { label: { normal: "{{label}} is waiting to start", beginner: "{{label}} is waiting to start" } },
          paneFailed: { label: { normal: "{{label}} could not be loaded.", beginner: "{{label}} could not be loaded." } },
          grid: { label: { normal: "Every semio app", beginner: "Every semio app" } },
          neighbourUp: { label: { normal: "Go up to {{label}}", beginner: "Swipe down to reach {{label}} above" } },
          neighbourLeft: { label: { normal: "Go left to {{label}}", beginner: "Swipe right to reach {{label}} on the left" } },
          neighbourRight: { label: { normal: "Go right to {{label}}", beginner: "Swipe left to reach {{label}} on the right" } },
          neighbourDown: { label: { normal: "Go down to {{label}}", beginner: "Swipe up to reach {{label}} below" } },
        },
      },
    },
  },
  de: {
    translation: {
      play: {
        landing: {
          appCount: { label: { normal: "{{apps}} Apps", beginner: "{{apps}} Apps" } },
          overview: { label: { normal: "Übersicht", beginner: "Zurück zu allen Apps" } },
          paneWaiting: { label: { normal: "{{label}} wartet auf den Start", beginner: "{{label}} wartet auf den Start" } },
          paneFailed: { label: { normal: "{{label}} konnte nicht geladen werden.", beginner: "{{label}} konnte nicht geladen werden." } },
          grid: { label: { normal: "Alle semio Apps", beginner: "Alle semio Apps" } },
          neighbourUp: { label: { normal: "Nach oben zu {{label}}", beginner: "Nach unten wischen, um {{label}} oben zu erreichen" } },
          neighbourLeft: { label: { normal: "Nach links zu {{label}}", beginner: "Nach rechts wischen, um {{label}} links zu erreichen" } },
          neighbourRight: { label: { normal: "Nach rechts zu {{label}}", beginner: "Nach links wischen, um {{label}} rechts zu erreichen" } },
          neighbourDown: { label: { normal: "Nach unten zu {{label}}", beginner: "Nach oben wischen, um {{label}} unten zu erreichen" } },
        },
      },
    },
  },
});
//#endregion 🌐️PlayLandingLabels

//#region 🎡️PlayPages
const PLAY_GRID = nearSquareGrid(PLAY_PANES.length);

/** 📍️ The strip and its cards share column widths and a centred final row. */
function playGrid(columns: number) {
  const positions = centeredLastRowCells(PLAY_PANES.length, columns);
  const cells = Object.fromEntries(positions.map((cell, index) => [PLAY_PANES[index]!.id, cell]));
  const style = {
    gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
    gridTemplateRows: `repeat(${Math.ceil(PLAY_PANES.length / columns)}, minmax(min(10rem, 100%), 1fr))`,
    paddingBlockStart: "var(--navbar-band-height)",
    scrollPaddingBlockStart: "var(--navbar-band-height)",
  };
  return { cells, style };
}

/** 🧮️ Four shells live at most (the least recently touched pristine one goes to its poster first); the first warm boot waits 4 s so the
 * introduction never fights a wasm boot, every later one a 35 s plugin-load budget; a pristine shell untouched for two minutes is released. */
const PLAY_LIFECYCLE = { budget: 4, warmStartMs: 4_000, warmIntervalMs: 35_000, suspendIdleMs: 2 * 60_000 } as const;

/** 📏️ When swiping, the cards and the neighbour hints stay below the navbar, which lies over the top of the overview. */
const PLAY_INSETS = { top: "var(--navbar-band-height)" } as const;


const playPaneShortLabel = (pane: (typeof PLAY_PANES)[number]): string => pane.brand.shortWindowTitle?.replace(/^semio · /u, "") ?? pane.label;

const PLAY_SPECS = new Map(PLAY_PANES.map((pane) => [pane.id, pane]));

/** 🃏️ An app's card, in its own cell of the card grid (when swiping, the overview centres it on its page itself). */
function renderPlayCard(page: LayeredPane, state: LayeredCardState, cells: ReturnType<typeof playGrid>["cells"]) {
  const card = <PlayCard pane={PLAY_SPECS.get(page.id)!} onClick={state.open} />;
  if (state.mode === "swipe") return card;
  const cell = cells[page.id]!;
  return (
    <CardGridCell column={cell.column} row={cell.row}>
      {card}
    </CardGridCell>
  );
}
//#endregion 🎡️PlayPages

//#region 🎡️PlayLanding
export function PlayLanding({locale, renderPane}: {readonly locale: ShellLocale; readonly renderPane: (pane: PlayPaneSpec, opened: boolean, locale: ShellLocale) => React.ReactNode}) {
  const pages: readonly LayeredPane[] = useMemo(() => PLAY_PANES.map(pane => ({id:pane.id,label:pane.label,shortLabel:playPaneShortLabel(pane),icon:pane.icon,capturePoster:capturePosterFromCanvases,render:({opened}:{opened:boolean})=>renderPane(pane,opened,locale) })), [locale, renderPane]);
  const viewportMobile = useMediaQuery(UI_MOBILE_MEDIA_QUERY);
  const wide = useMediaQuery("(min-width: 90rem)");
  const desktop = useMediaQuery("(min-width: 64rem)");
  const extraWide = useMediaQuery("(min-width: 120rem)");
  const availableColumns = extraWide ? 8 : wide ? 6 : desktop ? 4 : 3;
  const columns = viewportMobile ? PLAY_GRID.columns : Math.min(availableColumns, PLAY_GRID.columns);
  const grid = useMemo(() => playGrid(columns), [columns]);
  const renderCard = useCallback((page: LayeredPane, card: LayeredCardState) => renderPlayCard(page, card, grid.cells), [grid]);
  const surfaceChrome = useMemo(() => {
    const device: "mobile" | "tablet" | "desktop" = viewportMobile ? "mobile" : !desktop || readStoredUiChromeLayout(playStorage) === "tablet" ? "tablet" : "desktop";
    return { appearance: readStoredUiChromeAppearance(playStorage), device, driver: readStoredUiDriver(playStorage) };
  }, [desktop, viewportMobile]);
  useElementsSurfaceChrome(surfaceChrome);

  const [introductionStep, setIntroductionStep] = useState(0);
  const [introductionDismissed, setIntroductionDismissed] = useState(false);
  const appCountLabel = useLabel(playLandingUiLabel("play.landing.appCount"), { apps: PLAY_PANES.length });
  const overviewLabel = useLabel(playLandingUiLabel("play.landing.overview"));
  const gridLabel = useLabel(playLandingUiLabel("play.landing.grid"));
  const waitingLabel = useLabelFormatter(playLandingUiLabel("play.landing.paneWaiting"));
  const failedLabel = useLabelFormatter(playLandingUiLabel("play.landing.paneFailed"));
  const up = useLabelFormatter(playLandingUiLabel("play.landing.neighbourUp"));
  const left = useLabelFormatter(playLandingUiLabel("play.landing.neighbourLeft"));
  const right = useLabelFormatter(playLandingUiLabel("play.landing.neighbourRight"));
  const down = useLabelFormatter(playLandingUiLabel("play.landing.neighbourDown"));
  const labels = useMemo(
    () => ({
      grid: gridLabel,
      overview: overviewLabel,
      waiting: (page: LayeredPane) => waitingLabel({ label: page.label }),
      failed: (page: LayeredPane) => failedLabel({ label: page.label }),
      neighbour: (page: LayeredPane, direction: LayeredDirection) => ({ up, left, right, down })[direction]({ label: page.label }),
    }),
    [gridLabel, overviewLabel, waitingLabel, failedLabel, up, left, right, down],
  );
  const dismissIntroduction = useCallback((id: string | null) => id !== null && setIntroductionDismissed(true), []);

  const renderChrome = ({ revealed, opened }: LayeredChromeState) =>
    opened ? null : (
      <>
        {introductionDismissed ? null : (
          <UIIntroduction introduction={playIntroduction(locale)} stepIndex={introductionStep} completedInteractionIndices={[]} onStepIndexChange={setIntroductionStep} onDismiss={() => setIntroductionDismissed(true)} />
        )}
        {revealed ? null : (
          <div className="pointer-events-none absolute inset-x-0 top-0 z-40">
            <Navbar
              label="semio Play"
              items={[
                {
                  key: "logoAndTitle",
                  centered: true,
                  content: (
                    <div className="flex min-w-0 shrink-0 items-center gap-single">
                      <ShellBrandLogo svg={SEMIO_TECH_PLAY_LOGO_SVG} className="size-workbench shrink-0" />
                      <span data-slot="app-name" className="px-single text-sm font-semibold text-foreground">
                        semio Play
                      </span>
                      <span data-slot="play-app-count" className="text-xs text-muted-foreground">
                        {appCountLabel}
                      </span>
                    </div>
                  ),
                },
              ]}
              showFullscreenToggle={false}
            />
          </div>
        )}
      </>
    );

  return (
    <LayeredOverview
      panes={pages}
      cells={grid.cells}
      renderCard={renderCard}
      overlayClassName="grid items-stretch"
      overlayStyle={grid.style}
      renderChrome={renderChrome}
      mode={viewportMobile ? "swipe" : "strip"}
      insets={PLAY_INSETS}
      lifecycle={PLAY_LIFECYCLE}
      labels={labels}
      onOpenedIdChange={dismissIntroduction}
    />
  );
}
//#endregion 🎡️PlayLanding
