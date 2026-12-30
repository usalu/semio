/** 🏠️ The home page: a hero with a live mini court, the choice between indoor and beach, and the doors to the simulator, the systems, the techniques, the rules, the lessons and the glossary.
 * The mini court loops a demo rally and can be paused (WCAG 2.2.2); it is drawn only while it is on screen, and reduced motion starts it paused.
 *
 * @see ../🎮️simulator/🎬️stage/🟦️.tsx — the stage it reuses
 */
import { lazy, Suspense, useEffect, useState, type ReactElement } from "react";
import type { Timeline } from "../🔌️library/🎞️timeline/🟦️.ts";
import { INITIAL_SETUP } from "../💾️persistence/🟦️.ts";
import { Button, ButtonLink, Icon, SharedBorderRow, type IconName } from "../🪟️chrome/🟦️.tsx";
import { useSite } from "../🧭️context/🟦️.tsx";
import { routePath, simulatorHash, useAddress } from "../🗺️routing/🟦️.ts";
import { usePlayback } from "../🎮️simulator/⏯️transport/🟦️.tsx";
import type { Discipline } from "../🔌️library/🟦️.ts";

const Stage = lazy(() => import("../🎮️simulator/🎬️stage/🟦️.tsx").then((module) => ({ default: module.Stage })));

const DOORS = [
  { page: "systems", icon: "layout-grid", title: "home.systems", body: "home.systemsBody" },
  { page: "techniques", icon: "move", title: "home.techniques", body: "home.techniquesBody" },
  { page: "rules", icon: "file-text", title: "home.rules", body: "home.rulesBody" },
  { page: "lessons", icon: "graduation-cap", title: "home.lessons", body: "home.lessonsBody" },
  { page: "glossary", icon: "book-open", title: "home.glossary", body: "home.glossaryBody" },
] as const satisfies readonly { page: "systems" | "techniques" | "rules" | "lessons" | "glossary"; icon: IconName; title: string; body: string }[];

/** 🏠️ The home page. */
export function HomePage(): ReactElement {
  const { t, store, reducedMotion, preferences } = useSite();
  const { navigate } = useAddress();
  const [demo, setDemo] = useState<Timeline | null>(null);
  useEffect(() => {
    const abort = new AbortController();
    Promise.all([import("../🔌️library/🎬️match/🟦️.ts"), import("../🔌️library/🎬️rally/🟦️.ts")]).then(([match, rally]) => rally.previewRally(match.previewOfSetup(INITIAL_SETUP), { outcome: "kill" }, { signal: abort.signal })).then((staged) => setDemo({ ...staged.timeline, guides: [] }), () => undefined);
    return () => abort.abort();
  }, []);
  const playback = usePlayback(demo?.durationS ?? 1, 1, { autoplay: !reducedMotion, loop: true, resetKey: demo === null ? "home" : "home-ready" });
  const start = (discipline: Discipline): void => {
    store.dispatch({ type: "setup-changed", setup: { ...INITIAL_SETUP, discipline, role: discipline === "beach" ? "P1" : "S" } });
    navigate(routePath({ page: "simulator" }));
  };
  return (
    <div data-page="home" className="relative h-full min-h-0 w-full overflow-auto text-foreground">
      <SharedBorderRow orientation="vertical" framed={false} className="min-h-full">
        <header data-shared-border-cell="" className="grid gap-double p-double sm:p-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)] lg:items-center">
          <div className="flex flex-col gap-double">
            <h1 className="m-0 font-serif text-3xl leading-tight sm:text-5xl">{t("home.headline")}</h1>
            <p className="m-0 max-w-[60ch] text-sm leading-normal text-muted-foreground sm:text-base">{t("home.lede")}</p>
            <SharedBorderRow wrap role="group" aria-label={t("home.choose")}>
              <Button grouped variant="primary" icon="play" className="min-h-11" onClick={() => start("indoor")}>{t("home.startIndoor")}</Button>
              <Button grouped icon="sun" className="min-h-11" onClick={() => start("beach")}>{t("home.startBeach")}</Button>
              <ButtonLink grouped href={simulatorHash({ setup: { ...INITIAL_SETUP }, commands: [] })} icon="sparkles" variant="quiet" className="min-h-11">{t("home.quick")}</ButtonLink>
            </SharedBorderRow>
          </div>
          <div className="relative aspect-[16/10] min-h-56 w-full overflow-hidden bg-muted/40" role="group" aria-label={t("home.heroLabel")}>
            {demo === null ? null : (
              <Suspense fallback={null}>
                <Stage timeline={demo} net="men" timeS={playback.clock.timeS} view="broadcast" onView={() => undefined} layout={preferences.layout === "2d" ? "2d" : "3d"} selectedId="home-s" title={t("home.heroLabel")} description={t("home.heroDescription")} />
              </Suspense>
            )}
            <div className="absolute end-0 top-0 p-single">
              <Button icon={playback.clock.playing ? "pause" : "play"} aria-pressed={!playback.clock.playing} onClick={playback.toggle} className="min-h-11 bg-background/90">{playback.clock.playing ? t("home.pause") : t("home.play")}</Button>
            </div>
          </div>
        </header>
        <nav aria-label={t("home.doors")} className="contents">
          <ul className="m-0 grid list-none gap-0 p-0 sm:grid-cols-2 xl:grid-cols-3">
            {DOORS.map((door) => (
              <li key={door.page} data-shared-border-cell="" className="min-w-0">
                <a href={routePath({ page: door.page })} className="flex h-full flex-col gap-single p-double text-foreground no-underline hover:bg-hover-interactive-fill focus-visible:bg-hover-interactive-fill sm:p-4">
                  <h2 className="m-0 flex items-center gap-single font-serif text-lg"><Icon icon={door.icon} size="small" />{t(door.title)}</h2>
                  <p className="m-0 max-w-[50ch] text-sm leading-normal text-muted-foreground">{t(door.body)}</p>
                </a>
              </li>
            ))}
          </ul>
        </nav>
      </SharedBorderRow>
    </div>
  );
}
