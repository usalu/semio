/** 🎮️ The simulator: setup, then the stage with its transport, the decision bar, "your task now", the score and the event log.
 *
 * The match is event-sourced: the reader's decisions are the log, the match is replayed from the setup and the log, and undo is the log without its last decision. The session is persisted locally and mirrored into the address, so a link replays the same match. The rally on the stage is a deterministic timeline of the match's next rally, scripted by the draft choices of the decision bar.
 * Layouts: a wide window shows the stage with a side panel; a narrow one stacks the stage over tabbed panels in a bottom sheet within thumb reach; a phone held sideways shows the stage full-bleed with the panels as a drawer on the thumb side.
 *
 * @see ./🛠️setup/🟦️.tsx — the setup
 * @see ./🎬️stage/🟦️.tsx — the stage
 * @see ../🔌️library/🎬️match/🟦️.ts — the match
 * @see ../🔌️library/🎬️choreography/🟦️.ts — the rally on the stage
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { useMediaQuery } from "@semio-tech/ui-react/chrome";
import { logOf, replayMatch, viewOf, type MatchLog } from "../🔌️library/🎬️match/🟦️.ts";
import { previewRally, resultRally, type Draft, type StagedRally } from "../🔌️library/🎬️rally/🟦️.ts";
import { RIGS, contactTimes } from "../🔌️library/🎞️timeline/🟦️.ts";
import type { RallyChoices, Setup } from "../🔌️library/🟦️.ts";
import { Button, Notice, ProgressNotice, Segmented, SharedBorderRow, cn } from "../🪟️chrome/🟦️.tsx";
import { useSession, useSite } from "../🧭️context/🟦️.tsx";
import { VIEWS, type Layout, type ViewId } from "../💾️persistence/🟦️.ts";
import { parseSimulatorQuery, routePath, simulatorHash, useAddress } from "../🗺️routing/🟦️.ts";
import { DecisionBar } from "./🗳️decisions/🟦️.tsx";
import { captionText, useTechniqueName } from "./💬️captions/🟦️.ts";
import { EventLog, Scoreboard, TaskCard, describeLine } from "./📋️panels/🟦️.tsx";
import { Stage, ViewSwitcher } from "./🎬️stage/🟦️.tsx";
import { SetupPanel } from "./🛠️setup/🟦️.tsx";
import { Transport, usePlayback } from "./⏯️transport/🟦️.tsx";

type Tab = "play" | "task" | "log";
type Progress = { readonly fraction: number; readonly label: string };
type Staged = StagedRally & ({ readonly kind: "preview" } | { readonly kind: "result"; readonly startS: number });

const LAYOUT_ICONS = { auto: "layout", "3d": "box", "2d": "layout-grid", split: "columns" } as const;

const sameCommands = (a: readonly RallyChoices[], b: readonly RallyChoices[]): boolean => a.length === b.length && a.every((command, index) => JSON.stringify(command) === JSON.stringify(b[index]));
const sameSetup = (a: Setup, b: Setup): boolean => JSON.stringify(a) === JSON.stringify(b);

/** 🎮️ The simulator page. */
export function SimulatorPage(): ReactElement {
  const { t, language, store, preferences, reducedMotion } = useSite();
  const { setup, session } = useSession();
  const { params, hash, navigate } = useAddress();
  const query = useMemo(() => parseSimulatorQuery(params), [params]);
  const phone = useMediaQuery("(max-width: 767px)");
  const landscape = useMediaQuery("(orientation: landscape) and (max-height: 500px)");
  const wide = useMediaQuery("(min-width: 1100px)");
  const immersive = landscape && !wide;
  const left = preferences.hand === "left";
  const techniqueName = useTechniqueName();
  const [draft, setDraft] = useState<Draft>({});
  const [tab, setTab] = useState<Tab>("play");
  const [drawer, setDrawer] = useState(false);
  const [shareResult, setShareResult] = useState<{ readonly link: string; readonly copied: boolean } | null>(null);
  const appliedHash = useRef<string | null>(null);
  const [last, setLast] = useState<string | null>(null);
  const [log, setLogState] = useState<MatchLog | null>(null);
  const logRef = useRef<MatchLog | null>(null);
  const [replaying, setReplaying] = useState<Progress | null>(null);
  const [cancelled, setCancelled] = useState(false);
  const [failed, setFailed] = useState<string | null>(null);
  const [staged, setStaged] = useState<Staged | null>(null);
  const [preparing, setPreparing] = useState<Progress | null>(null);
  const [attempt, setAttempt] = useState(0);
  const replayAbort = useRef<AbortController | null>(null);
  const previewAbort = useRef<AbortController | null>(null);
  const [previewCancelled, setPreviewCancelled] = useState(false);
  const setLog = useCallback((next: MatchLog | null): void => {
    logRef.current = next;
    setLogState(next);
  }, []);

  useEffect(() => {
    if (appliedHash.current !== hash) {
      appliedHash.current = hash;
      let changed = false;
      if (query.view !== undefined && query.view !== preferences.view) { store.dispatch({ type: "preferences-changed", patch: { view: query.view } }); changed = true; }
      if (query.layout !== undefined && query.layout !== preferences.layout) { store.dispatch({ type: "preferences-changed", patch: { layout: query.layout } }); changed = true; }
      if (query.setup !== null) {
        if (query.setup.net === null) {
          if (!sameSetup(setup, query.setup)) { store.dispatch({ type: "setup-changed", setup: query.setup }); changed = true; }
        } else if (session === null || !sameSetup(session.setup, query.setup) || !sameCommands(session.commands, query.commands)) {
          store.dispatch({ type: "session-started", session: { setup: query.setup, commands: query.commands } });
          changed = true;
        }
      }
      if (changed) return;
    }
    if (session === null) return;
    const desired = simulatorHash({ setup: session.setup, view: preferences.view, layout: preferences.layout, commands: session.commands });
    if (desired !== hash) navigate(desired, true);
  }, [hash, query, setup, session, preferences.view, preferences.layout, store, navigate]);

  useEffect(() => setShareResult(null), [session, preferences.view, preferences.layout]);

  useEffect(() => {
    if (session === null) return void setLog(null);
    const held = logRef.current;
    if (held !== null && sameSetup(held.setup, session.setup) && sameCommands(held.commands, session.commands)) return;
    const abort = new AbortController();
    replayAbort.current = abort;
    setCancelled(false);
    setFailed(null);
    setReplaying({ fraction: 0, label: "" });
    replayMatch(session.setup, session.commands, { signal: abort.signal, onProgress: (fraction, label) => setReplaying({ fraction, label }) }, held ?? undefined).then(
      (replayed) => {
        setLog(replayed);
        setReplaying(null);
      },
      (error: unknown) => {
        if (abort.signal.aborted) return void (replayAbort.current === abort && setCancelled(true));
        setFailed(error instanceof Error ? error.message : String(error));
        setReplaying(null);
      },
    );
    return () => abort.abort();
  }, [session, attempt, setLog]);

  const match = useMemo(() => (log === null ? null : viewOf(log)), [log]);
  const [phase, setPhase] = useState<"preview" | "result">("preview");

  useEffect(() => {
    if (match === null || phase !== "preview" || match.winner !== null) return;
    const abort = new AbortController();
    previewAbort.current = abort;
    setPreviewCancelled(false);
    setPreparing({ fraction: 0, label: "" });
    previewRally(match, draft, { signal: abort.signal, onProgress: (fraction, label) => setPreparing({ fraction, label }) }).then(
      (ready) => {
        setStaged({ ...ready, kind: "preview" });
        setPreparing(null);
      },
      () => void (abort.signal.aborted || setPreparing(null)),
    );
    return () => abort.abort();
  }, [match, draft, phase, attempt]);

  const timeline = staged === null ? null : preferences.overlap ? staged.timeline : { ...staged.timeline, guides: [] };
  const startS = staged?.kind === "result" ? staged.startS : 0;
  const duration = timeline?.durationS ?? 1;
  const resetKey = `${staged?.kind ?? "none"}:${log?.commands.length ?? -1}:${JSON.stringify(draft)}:${staged?.timeline.durationS ?? 0}`;
  const playback = usePlayback(duration, preferences.speed, { autoplay: !reducedMotion, resetKey, startS });
  const contacts = useMemo(() => (timeline === null ? [] : contactTimes(timeline).filter((time) => time >= startS)), [timeline, startS]);
  const caption = useMemo(() => {
    if (timeline === null) return undefined;
    const current = [...(timeline.events ?? [])].reverse().find((event) => event.timeS <= playback.clock.timeS + 0.001);
    return current === undefined ? undefined : captionText(current, t, techniqueName, match?.system ?? null);
  }, [timeline, playback.clock.timeS, t, techniqueName, match]);

  useEffect(() => {
    if (phase === "result" && !playback.clock.playing && playback.clock.timeS >= duration - 0.01) setPhase("preview");
  }, [phase, playback.clock, duration]);

  const setView = useCallback((view: ViewId): void => store.dispatch({ type: "preferences-changed", patch: { view } }), [store]);
  const setLayout = useCallback((layout: Layout): void => store.dispatch({ type: "preferences-changed", patch: { layout } }), [store]);
  const decide = useCallback(async (choices: RallyChoices): Promise<void> => {
    if (match === null || session === null || staged?.kind !== "preview") return;
    const startS = staged.timeline.durationS;
    const abort = new AbortController();
    replayAbort.current = abort;
    setFailed(null);
    setPreparing({ fraction: 0, label: "" });
    try {
      const next = await replayMatch(session.setup, [...session.commands, choices], { signal: abort.signal }, logRef.current ?? undefined);
      const started = next.events[next.events.length - 1]!.find((event) => event.type === "RallyStarted");
      if (started === undefined || started.type !== "RallyStarted") throw new Error("no rally");
      const result = await resultRally(match, started.payload.plan, { signal: abort.signal, onProgress: (fraction, label) => setPreparing({ fraction, label }) });
      setLog(next);
      store.dispatch({ type: "decided", command: choices });
      setDraft({});
      setStaged({ ...result, kind: "result", startS });
      setPhase("result");
      const after = viewOf(next);
      const lines = logOf(after.events, after.system).filter((line) => line.rally === after.state.rally && line.kind !== "rally" && line.kind !== "landed");
      setLast(lines.map((line) => describeLine(line, t, techniqueName)).join(" "));
    } catch (error) {
      if (!abort.signal.aborted) setFailed(error instanceof Error ? error.message : String(error));
    } finally {
      setPreparing(null);
    }
  }, [match, session, staged, store, t, techniqueName, setLog]);
  const undo = useCallback((): void => {
    if (session === null || session.commands.length === 0) return;
    store.dispatch({ type: "undone" });
    setPhase("preview");
    setLast(t("log.undone"));
  }, [session, store, t]);
  const end = useCallback((): void => {
    navigate(routePath({ page: "simulator" }), true);
    store.dispatch({ type: "session-ended" });
    setDraft({});
    setLast(null);
    setStaged(null);
    setPhase("preview");
  }, [navigate, store]);
  const restart = useCallback((): void => {
    if (session === null) return;
    store.dispatch({ type: "session-started", session: { setup: session.setup, commands: [] } });
    setDraft({});
    setPhase("preview");
    setLast(t("log.restarted"));
  }, [session, store, t]);
  const share = useCallback(async (): Promise<void> => {
    if (session === null) return;
    const url = new URL(window.location.href);
    url.hash = simulatorHash({ setup: session.setup, view: preferences.view, layout: preferences.layout, commands: session.commands });
    const link = url.href;
    try {
      if (navigator.clipboard === undefined) throw new Error("Clipboard unavailable");
      await navigator.clipboard.writeText(link);
      setShareResult({ link, copied: true });
    } catch {
      setShareResult({ link, copied: false });
    }
  }, [session, preferences.view, preferences.layout]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent): void => {
      if (match === null || event.altKey) return;
      const target = event.target instanceof Element ? event.target : null;
      const typing = target?.closest("input, textarea, select, [contenteditable]") !== null && target?.closest("input[type=range]") === null;
      if (typing) return;
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "z") {
        event.preventDefault();
        return undo();
      }
      if (event.ctrlKey || event.metaKey) return;
      const index = Number(event.key) - 1;
      if (Number.isInteger(index) && index >= 0 && index < VIEWS.length) return setView(RIGS[index] ?? VIEWS[index]!);
      const onControl = target?.closest("button, a, summary, [role=radio], canvas") !== null;
      if (event.key === " " && !onControl) {
        event.preventDefault();
        return playback.toggle();
      }
      if (event.key.toLowerCase() === "r" && !onControl) return playback.replay();
      if (event.key.toLowerCase() === "o") return store.dispatch({ type: "preferences-changed", patch: { overlap: !preferences.overlap } });
      if (event.key.toLowerCase() === "t") return store.dispatch({ type: "preferences-changed", patch: { ballTrail: !preferences.ballTrail } });
      if (event.key === "," || event.key === ".") {
        const times = contacts;
        const target = event.key === "." ? times.find((time) => time > playback.clock.timeS + 0.02) : [...times].reverse().find((time) => time < playback.clock.timeS - 0.02);
        if (target !== undefined) playback.seek(target);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [match, undo, setView, playback, contacts, store, preferences.overlap, preferences.ballTrail]);

  if (session === null) {
    return (
      <SetupPanel
        setup={setup}
        onChange={(next) => store.dispatch({ type: "setup-changed", setup: next })}
        onStart={(next) => {
          store.dispatch({ type: "setup-changed", setup: next });
          store.dispatch({ type: "session-started", session: { setup: next, commands: [] } });
        }}
      />
    );
  }
  if (match === null) {
    return (
      <div data-volleyball-sim="" data-mode="loading" className="flex flex-col gap-double p-double">
        {replaying !== null ? <ProgressNotice label={t("sim.replaying")} done={Math.round(replaying.fraction * 100)} total={100} cancelLabel={t("action.cancel")} onCancel={() => replayAbort.current?.abort()} /> : null}
        {cancelled ? <Notice kind="info" title={t("sim.replayCancelled")} actions={<><Button variant="primary" icon="rotate-ccw" onClick={() => setAttempt(attempt + 1)}>{t("action.retry")}</Button><Button icon="x" onClick={end}>{t("sim.startOver")}</Button></>}>{t("sim.replayCancelledBody")}</Notice> : null}
        {failed !== null ? <Notice kind="error" title={t("sim.replayFailed")} actions={<Button icon="x" onClick={end}>{t("sim.startOver")}</Button>}>{failed}</Notice> : null}
      </div>
    );
  }
  if (timeline === null) {
    return (
      <div data-volleyball-sim="" data-mode="loading" className="flex flex-col gap-double p-double">
        {preparing !== null ? <ProgressNotice label={t("sim.preparing")} done={Math.round(preparing.fraction * 100)} total={100} cancelLabel={t("action.cancel")} onCancel={() => { previewAbort.current?.abort(); setPreparing(null); setPreviewCancelled(true); }} /> : null}
        {previewCancelled ? <Notice kind="info" title={t("sim.prepareCancelled")} actions={<><Button variant="primary" icon="rotate-ccw" onClick={() => setAttempt(attempt + 1)}>{t("action.retry")}</Button><Button icon="x" onClick={end}>{t("sim.startOver")}</Button></>} /> : null}
        {failed !== null ? <Notice kind="error" title={t("sim.replayFailed")} actions={<Button icon="x" onClick={end}>{t("sim.startOver")}</Button>}>{failed}</Notice> : null}
      </div>
    );
  }

  const roleName = match.system.roles.find((role) => role.id === match.setup.role)?.name[language] ?? match.setup.role;
  const title = t("stage.boardTitle", { role: roleName, rotation: match.system.rotations.find((entry) => entry.id === match.rotation)?.name ?? "" });
  const description = t("stage.description", { score: t("score.value", { us: match.points.us, them: match.points.them }), phase: t(`phase.${match.phase}`) });
  const heading = <h1 className="sr-only">{t("sim.title", { role: roleName, rotation: match.system.rotations.find((entry) => entry.id === match.rotation)?.name ?? "" })}</h1>;
  const tools = (
    <SharedBorderRow wrap className="w-full shrink-0">
      <Segmented hideLabel label={t("layout.label")} value={preferences.layout} onChange={setLayout} options={(["auto", "3d", "2d", "split"] as const).map((value) => ({ value, icon: LAYOUT_ICONS[value], label: <span className="sr-only 2xl:not-sr-only">{t(`layout.${value}`)}</span>, title: t(`layout.${value}`), name: t(`layout.${value}`) }))} />
      <Button grouped icon="scan-line" aria-pressed={preferences.overlap} aria-keyshortcuts="O" title={t("overlap.title")} onClick={() => store.dispatch({ type: "preferences-changed", patch: { overlap: !preferences.overlap } })}><span className={phone ? "" : "hidden xl:inline"}>{t("overlap.toggle")}</span></Button>
      <Button grouped icon="sequence" aria-pressed={preferences.ballTrail} aria-keyshortcuts="T" title={t("trail.title")} onClick={() => store.dispatch({ type: "preferences-changed", patch: { ballTrail: !preferences.ballTrail } })}><span className={phone ? "" : "hidden xl:inline"}>{t("trail.toggle")}</span></Button>
      <Button grouped icon="settings-2" aria-label={t("setup.change")} title={t("setup.change")} onClick={end}><span className={phone ? "" : "hidden xl:inline"}>{t("setup.change")}</span></Button>
    </SharedBorderRow>
  );
  const toolbar = phone || immersive ? <ViewSwitcher view={preferences.view} onChange={setView} compact /> : (
    <SharedBorderRow wrap className="w-full shrink-0">
      <ViewSwitcher view={preferences.view} onChange={setView} />
      {tools}
    </SharedBorderRow>
  );
  const transport = <Transport clock={playback.clock} durationS={duration} startS={startS} contacts={contacts} speed={preferences.speed} onToggle={playback.toggle} onSeek={playback.seek} onReplay={playback.replay} onSpeed={(speed) => store.dispatch({ type: "preferences-changed", patch: { speed } })} compact={phone || immersive} />;
  const decisions = <DecisionBar match={match} draft={draft} onDraft={setDraft} onDecide={(choices) => void decide(choices)} busy={preparing !== null} ready={phase === "preview" && !playback.clock.playing && playback.clock.timeS >= duration - 0.001} />;
  const score = <Scoreboard match={match} last={last} />;
  const task = <TaskCard match={match} />;
  const logPanel = <EventLog match={match} techniqueName={techniqueName} onUndo={undo} onRestart={restart} onShare={() => void share()} shareResult={shareResult} />;
  const scoreOverlay = <div className={cn("pointer-events-none absolute top-0 flex p-single", left ? "left-0" : "right-0")}><div className="pointer-events-auto bg-background/90">{score}</div></div>;
  const stage = <Stage timeline={timeline} net={match.net} timeS={playback.clock.timeS} view={preferences.view} onView={setView} layout={preferences.layout} selectedId={`home-${match.setup.role.toLowerCase()}`} title={title} description={description} {...(caption === undefined ? {} : { caption })} header={immersive ? null : toolbar} overlay={immersive ? undefined : phone || !wide ? scoreOverlay : undefined} />;

  if (immersive) {
    return (
      <div data-volleyball-sim="" data-mode="immersive" className="relative flex h-full min-h-0 w-full flex-col overflow-hidden">
        {heading}
        <div className="relative min-h-0 flex-1">
          {stage}
          <div className={cn("pointer-events-none absolute inset-x-0 top-0 flex items-start gap-double p-single", left ? "flex-row-reverse" : "")}>
            <div className="pointer-events-auto bg-background/90"><ViewSwitcher view={preferences.view} onChange={setView} compact /></div>
            <div className={cn("pointer-events-auto flex items-start gap-single", left ? "me-auto" : "ms-auto")}>
              <div className="bg-background/90">{score}</div>
              <Button variant="primary" icon="panel-right" className="min-h-11" aria-expanded={drawer} onClick={() => setDrawer(!drawer)}>{t("sim.panels")}</Button>
            </div>
          </div>
        </div>
        <div className="shrink-0 border-t border-border" style={{ paddingBottom: "env(safe-area-inset-bottom)" }}>{<Transport clock={playback.clock} durationS={duration} startS={startS} contacts={contacts} speed={preferences.speed} onToggle={playback.toggle} onSeek={playback.seek} onReplay={playback.replay} onSpeed={(speed) => store.dispatch({ type: "preferences-changed", patch: { speed } })} compact bar />}</div>
        {drawer ? (
          <aside aria-label={t("sim.panels")} className={cn("absolute inset-y-0 z-20 w-[min(24rem,70vw)] overflow-auto bg-background shadow-lg", left ? "left-0" : "right-0")} style={{ paddingBottom: "env(safe-area-inset-bottom)" }}>
            <Button icon="x" className="m-single min-h-11" onClick={() => setDrawer(false)}>{t("action.close")}</Button>
            {tools}{decisions}{task}{logPanel}
          </aside>
        ) : null}
      </div>
    );
  }

  if (wide) {
    return (
      <div data-volleyball-sim="" data-mode="side" className={cn("grid h-full min-h-0 w-full grid-cols-[minmax(0,1fr)_26rem]", left && "[&>*:nth-child(2)]:order-2")}>
        {heading}
        <div className="flex min-h-0 min-w-0 flex-col">
          <div className="min-h-0 flex-1">{stage}</div>
          <div className="shrink-0 border-t border-border">{transport}</div>
        </div>
        <aside aria-label={t("sim.panels")} className="flex min-h-0 flex-col overflow-auto border-s border-border">
          <SharedBorderRow orientation="vertical" framed={false}>{score}{decisions}{task}{logPanel}</SharedBorderRow>
        </aside>
      </div>
    );
  }

  if (!phone) {
    return (
      <div data-volleyball-sim="" data-mode="tablet" className="flex h-full min-h-0 w-full flex-col">
        {heading}
        <div className="relative min-h-0 shrink-0 basis-[52%]">{stage}</div>
        <section aria-label={t("sim.panels")} data-volleyball-sheet="" className="grid min-h-0 flex-1 grid-cols-2 overflow-auto border-t border-border bg-background" style={{ paddingBottom: "env(safe-area-inset-bottom)" }}>
          <div className={cn("flex min-w-0 flex-col", left && "order-2")}>{transport}{decisions}</div>
          <div className="flex min-w-0 flex-col border-s border-border">{task}{logPanel}</div>
        </section>
      </div>
    );
  }
  const tabs = <Segmented hideLabel label={t("sim.tabs")} value={tab} onChange={setTab} options={[{ value: "play", label: t("sim.tab.play") }, { value: "task", label: t("sim.tab.task") }, { value: "log", label: t("sim.tab.log") }]} />;
  return (
    <div data-volleyball-sim="" data-mode="phone" className="flex h-full min-h-0 w-full flex-col">
      {heading}
      <div className="relative min-h-0 shrink-0 basis-[46%]">
        {stage}
      </div>
      <section aria-label={t("sim.panels")} data-volleyball-sheet="" className="flex min-h-0 flex-1 flex-col border-t border-border bg-background">
        {tabs}
        <div className="min-h-0 flex-1 overflow-auto" style={{ paddingBottom: "env(safe-area-inset-bottom)" }}>
          {tab === "play" ? <>{transport}{decisions}{tools}</> : tab === "task" ? <>{task}{score}</> : logPanel}
        </div>
      </section>
    </div>
  );
}
