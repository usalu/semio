/** 🎯️ The techniques pages: a gallery of the catalog's techniques, filterable by family and discipline, and one technique on its own stage — the clip and the ball's flight in a loop, with slow motion, the camera views and the coaching cues.
 * @see ../🔌️library/🎯️technique-demo/🟦️.ts — the looping timeline of a technique
 * @see ../🎮️simulator/🎬️stage/🟦️.tsx — the stage */
import { lazy, Suspense, useEffect, useMemo, useState, type ReactElement } from "react";
import { techniqueTimeline } from "../🔌️library/🎯️technique-demo/🟦️.ts";
import { FAMILIES, loadTechniques, type Family, type Technique } from "../🔌️library/📚️catalogs/🟦️.ts";
import { contactTimes } from "../🔌️library/🎞️timeline/🟦️.ts";
import type { Discipline } from "../🔌️library/🟦️.ts";
import { Bar, ButtonLink, Cell, Notice, PageFrame, Section, Segmented, Tag } from "../🪟️chrome/🟦️.tsx";
import { useSession, useSite } from "../🧭️context/🟦️.tsx";
import { formatLength } from "../🌐️i18n/🟦️.ts";
import type { ViewId } from "../💾️persistence/🟦️.ts";
import { routePath, type Route } from "../🗺️routing/🟦️.ts";
import { Transport, usePlayback } from "../🎮️simulator/⏯️transport/🟦️.tsx";
import { ViewSwitcher } from "../🎮️simulator/🎬️stage/🟦️.tsx";

const Stage = lazy(() => import("../🎮️simulator/🎬️stage/🟦️.tsx").then((module) => ({ default: module.Stage })));

function TechniqueDetail(props: { readonly technique: Technique }): ReactElement {
  const { t, language, preferences, store } = useSite();
  const { setup } = useSession();
  const { technique } = props;
  const [discipline, setDiscipline] = useState<Discipline>(technique.discipline[0] ?? "indoor");
  const [view, setView] = useState<ViewId>(preferences.view === "first-person" || preferences.view === "third-person" ? "side" : preferences.view);
  const timeline = useMemo(() => techniqueTimeline(technique, discipline), [technique, discipline]);
  const playback = usePlayback(timeline.durationS, preferences.speed, { autoplay: true, loop: true, resetKey: `${technique.id}:${discipline}` });
  const contacts = useMemo(() => contactTimes(timeline), [timeline]);
  const caption = useMemo(() => t("caption.contact", { technique: technique.title[language] }), [t, technique, language]);
  return (
    <PageFrame page="technique" title={technique.title[language]} lede={technique.summary[language]} eyebrow={t(`family.${technique.family}`)} actions={<ButtonLink href={routePath({ page: "techniques" })} icon="arrow-left" variant="quiet">{t("techniques.all")}</ButtonLink>}>
      <Cell className="grid gap-double p-0 lg:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <div className="flex min-w-0 flex-col">
          <div className="flex flex-wrap">
            {technique.discipline.length > 1 ? <Segmented hideLabel label={t("discipline.label")} value={discipline} onChange={setDiscipline} options={technique.discipline.map((value) => ({ value, label: t(`discipline.${value}`) }))} /> : null}
            <ViewSwitcher view={view} onChange={setView} compact />
          </div>
          <div className="aspect-[16/10] min-h-64 w-full">
            <Suspense fallback={<Notice kind="loading" title={t("stage.loading")} />}>
              <Stage timeline={timeline} net={setup.net ?? "men"} timeS={playback.clock.timeS} view={view} onView={setView} layout={preferences.layout === "2d" ? "2d" : preferences.layout === "split" ? "split" : "3d"} selectedId="home-demo" title={technique.title[language]} description={technique.summary[language]} caption={caption} />
            </Suspense>
          </div>
          <Transport clock={playback.clock} durationS={timeline.durationS} contacts={contacts} speed={preferences.speed} onToggle={playback.toggle} onSeek={playback.seek} onReplay={playback.replay} onSpeed={(speed) => store.dispatch({ type: "preferences-changed", patch: { speed } })} />
        </div>
        <div className="flex min-w-0 flex-col gap-double p-double">
          <h2 className="m-0 font-serif text-lg">{t("techniques.cues")}</h2>
          <ol className="m-0 ps-5 text-sm leading-normal">{technique.cues.map((cue) => <li key={cue.en} className="mb-single">{cue[language]}</li>)}</ol>
          <h2 className="m-0 font-serif text-lg">{t("techniques.numbers")}</h2>
          <dl className="m-0 grid grid-cols-[auto_1fr] gap-x-double gap-y-single text-sm">
            <dt className="text-muted-foreground">{t("techniques.speed")}</dt><dd className="m-0 font-mono">{technique.launch.speed.min}–{technique.launch.speed.max} m/s</dd>
            <dt className="text-muted-foreground">{t("techniques.angle")}</dt><dd className="m-0 font-mono">{technique.launch.angle.min}–{technique.launch.angle.max}°</dd>
            <dt className="text-muted-foreground">{t("techniques.height")}</dt><dd className="m-0 font-mono">{formatLength(technique.contactHeight.min, preferences.units, language)} – {formatLength(technique.contactHeight.max, preferences.units, language)}</dd>
          </dl>
        </div>
      </Cell>
    </PageFrame>
  );
}

/** 🎯️ The techniques page of a route: the gallery or one technique. */
export function TechniquesPage(props: { readonly route: Extract<Route, { page: "techniques" | "technique" }> }): ReactElement {
  const { t, language } = useSite();
  const [techniques, setTechniques] = useState<readonly Technique[] | null>(null);
  const [failed, setFailed] = useState(false);
  const [family, setFamily] = useState<Family | "all">("all");
  const [discipline, setDiscipline] = useState<Discipline | "all">("all");
  useEffect(() => {
    let live = true;
    loadTechniques().then((loaded) => live && setTechniques(loaded), () => live && setFailed(true));
    return () => void (live = false);
  }, []);
  const selected = props.route.page === "technique" ? techniques?.find((candidate) => candidate.id === (props.route as { id: string }).id) : undefined;
  if (selected !== undefined) return <TechniqueDetail technique={selected} />;
  const shown = (techniques ?? []).filter((item) => (family === "all" || item.family === family) && (discipline === "all" || item.discipline.includes(discipline)));
  return (
    <PageFrame page="techniques" title={t("techniques.title")} lede={t("techniques.lede")}>
      <Segmented label={t("techniques.family")} value={family} onChange={setFamily} options={[{ value: "all", label: t("techniques.all") }, ...FAMILIES.map((value) => ({ value, label: t(`family.${value}`) }))]} />
      <Segmented label={t("discipline.label")} value={discipline} onChange={setDiscipline} options={[{ value: "all", label: t("techniques.all") }, { value: "indoor", label: t("discipline.indoor") }, { value: "beach", label: t("discipline.beach") }]} />
      {failed ? <Notice kind="error" title={t("state.failed")} /> : null}
      {techniques === null && !failed ? <Notice kind="loading" title={t("state.loading")} /> : null}
      {props.route.page === "technique" && techniques !== null ? <Notice kind="empty" title={t("techniques.unknown")} /> : null}
      {techniques === null ? null : <Cell role="status" className="text-xs text-muted-foreground">{t("techniques.count", { count: shown.length })}</Cell>}
      <Section aria-label={t("techniques.title")}>
        <ul className="m-0 grid list-none gap-0 p-0 sm:grid-cols-2 xl:grid-cols-3">
          {shown.map((item) => (
            <li key={item.id} data-shared-border-cell="" className="flex flex-col gap-single p-double sm:p-4">
              <h2 className="m-0 font-serif text-base"><a href={routePath({ page: "technique", id: item.id })} className="text-inherit hover:underline">{item.title[language]}</a></h2>
              <p className="m-0 text-sm leading-normal text-muted-foreground">{item.summary[language]}</p>
              <div className="flex flex-wrap gap-single"><Tag>{t(`family.${item.family}`)}</Tag>{item.discipline.map((value) => <Tag key={value}>{t(`discipline.${value}`)}</Tag>)}</div>
              <Bar below="never" className="self-start"><ButtonLink grouped href={routePath({ page: "technique", id: item.id })} icon="play" variant="quiet">{t("techniques.watch")}</ButtonLink></Bar>
            </li>
          ))}
        </ul>
      </Section>
    </PageFrame>
  );
}
