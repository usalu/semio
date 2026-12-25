/** ▶️ The run player: the sheet's tasks in order, one at a time, with overall progress, per-task completeness and a
 * submission that asks for confirmation, shows its progress and can be cancelled at any time. Tasks left open score as missed
 * and the points are those of the tasks already answered. Results are never shown here — they exist only after submission; the way out of a run is the navbar's
 * (answers are saved as they are given). The run and its current task are two
 * cards; the confirmation is a modal dialog over the client. What the others answered stays out of a run until it is
 * submitted, so nobody is led by the crowd — unless the learner asks to see it now (or chose to always see it): then
 * the task's figures show below its interaction, where nothing above them moves, until the learner hides them again or
 * the run ends. The submit button stays focusable while tasks are open, so its explanation can be reached and heard
 * from it. The head of the run and the task lay themselves out for the width of their cards: the tasks as a list, as
 * chips, or as chips beside the progress; the interaction in the tiers of its kind.
 *
 * The run card names the challenge. During an open run that hides the keys the others' answers are not offered, since
 * they would show the keys. On an easy run the task views show the run's hints. On a timed run (expert) a task shows
 * only its title, the time it allows and a button that starts its clock until it is opened; then its time left as
 * `m:ss` text that ticks every second — ticking digits are no motion, so they tick whatever the device says about
 * motion, and only the decorative bar under them follows it. The clock is a timer, no live region, whose text says the
 * time left in words, so it can be read at any moment; a separate polite status speaks when the clock starts, at 30 s,
 * at 10 s and when the time is up. Then the task turns read-only and says so — and whether an entry typed but not yet
 * committed was lost —, and focus stays where it was. Only the clock ticks: the task itself renders again once, when
 * its time is up. The time left is measured from the instant the task was opened by the session's clock, so a hidden
 * page loses nothing. Every timed task's step says whether its clock has not started, runs (with the time left) or is
 * up, and when the time of a task runs out while another is shown, the run's polite status says so once. A timed run
 * can be submitted at any time; the confirmation names the tasks still open and where their clocks stand.
 *
 * @see ../../🎨️.css — `.course-task`, `.course-clock`
 * @see https://www.w3.org/WAI/WCAG22/Understanding/timing-adjustable.html
 */

import { AccessGate, clientAccess, taskListed, useReleaseClock } from "../🔓️access/🟦️.tsx";
import { memo, useCallback, useEffect, useId, useRef, useState, type CSSProperties, type ReactElement, type ReactNode } from "react";
import { answerComplete, challengeRules, thinkingScope, type Answer, type Hint, type Id, type RunView, type SheetTask, type Slug } from "@semio-tech/course";
import { TASK_KIND_LABELS, localized, type CourseLabelKey, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { ClassificationTaskView } from "../🗂️classification/🟦️.tsx";
import { SortingTaskView } from "../↕️sorting/🟦️.tsx";
import { MatchingTaskView } from "../🃏️matching/🟦️.tsx";
import { Progress, Scrollable, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react/chrome";
import { failureProblem, thrownProblem } from "../🪪️identity/🟦️.tsx";
import { BodyButton, CELL, CardIcon, Dialog, GROUP, Glyph, IconLabel, LiveRegion, Mark, Notice, ProblemNote, Rows, Tag, TaskGlyph, useAnnouncement, type Problem } from "../🪟️chrome/🟦️.tsx";
import type { CourseSession } from "../🧭️session/🟦️.ts";
import type { CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import type { SessionFailure, SubmissionPhase } from "../🧭️session/📋️session-model/🟦️.ts";
import { usePresenceTask, usePresenceView } from "../👥️presence/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { usePresenceFollow } from "../👀️follow/🟦️.tsx";
import { CrowdDoor, TaskFigures, crowdGate, crowdShown, keysHidden, type OthersChoice } from "../🗳️crowd/🟦️.tsx";
import { CHALLENGE_LABELS } from "../⛰️challenge/🏷️labels/🟦️.ts";
import { revealDelta } from "../🧩️task/🧮️reveal/🟦️.ts";
import { formatCountdown, formatDuration } from "../📏️quantity/🟦️.ts";
import { usePetQuestion } from "../🐾️pets/🟦️.tsx";

/** 🧩️ The interaction of one presented task, whatever its kind, with the `hints` of its recorded answer, `locked` once
 * its time is up and `onDropped` told when an entry not yet committed is lost to the lock. */
export function TaskView(props: {
  readonly task: SheetTask;
  readonly answer: Answer | undefined;
  readonly onAnswer: (answer: Answer) => void;
  readonly onDropped?: () => void;
  readonly hints?: readonly Hint[];
  readonly locked?: boolean;
  readonly text: CourseText;
  readonly locale: CourseLocale;
}): ReactElement {
  const { task, answer, onAnswer, onDropped, hints, locked, text, locale } = props;
  switch (task.kind) {
    case "classification":
      return <ClassificationTaskView task={task} answer={answer?.kind === "classification" ? answer : undefined} onAnswer={onAnswer} onDropped={onDropped} hints={hints} locked={locked} text={text} locale={locale} />;
    case "sorting":
      return <SortingTaskView task={task} answer={answer?.kind === "sorting" ? answer : undefined} onAnswer={onAnswer} onDropped={onDropped} hints={hints} locked={locked} text={text} locale={locale} />;
    case "matching":
      return <MatchingTaskView task={task} answer={answer?.kind === "matching" ? answer : undefined} onAnswer={onAnswer} onDropped={onDropped} hints={hints} locked={locked} text={text} locale={locale} />;
  }
}

/** 🪨️ {@link TaskView} rendered again only when its props change — not when the status beside its clock speaks. */
const SteadyTaskView = /* @__PURE__ */ memo(TaskView);

/** ⏳️ The milliseconds left until `deadline` by `now`, never below zero, rendered anew whenever the whole seconds left
 * change and when the page shows again; `undefined` without a deadline. Every timer ends with the component. */
export function useRemaining(deadline: number | undefined, now: () => number): number | undefined {
  const [, setTicks] = useState(0);
  useEffect(() => {
    if (deadline === undefined) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const schedule = (): void => {
      clearTimeout(timer);
      const left = deadline - now();
      timer = left > 0 ? setTimeout(tick, left % 1000 || 1000) : undefined;
    };
    const tick = (): void => {
      setTicks((ticks) => ticks + 1);
      schedule();
    };
    schedule();
    document.addEventListener("visibilitychange", tick);
    return () => {
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", tick);
    };
  }, [deadline, now]);
  return deadline === undefined ? undefined : Math.max(0, deadline - now());
}

/** ⌚️ Whether `deadline` has passed by `now` — rendered anew once, when it passes, and when the page shows again;
 * `false` without a deadline. Every timer ends with the component. */
export function usePassed(deadline: number | undefined, now: () => number): boolean {
  const [, setChecks] = useState(0);
  useEffect(() => {
    if (deadline === undefined) return undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const check = (): void => {
      clearTimeout(timer);
      const left = deadline - now();
      timer = left > 0 ? setTimeout(check, left) : undefined;
      if (left <= 0) setChecks((checks) => checks + 1);
    };
    check();
    document.addEventListener("visibilitychange", check);
    return () => {
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", check);
    };
  }, [deadline, now]);
  return deadline !== undefined && now() >= deadline;
}

/** 🚥️ Where a task's clock stands: not started, running, in its last 30 s, in its last 10 s, or up. */
export type ClockStage = "closed" | "running" | "thirty" | "ten" | "up";

/** 🚦️ The stage of a clock with `left` milliseconds (`undefined`: not started). */
export function clockStage(left: number | undefined): ClockStage {
  if (left === undefined) return "closed";
  return left <= 0 ? "up" : left <= 10_000 ? "ten" : left <= 30_000 ? "thirty" : "running";
}

/** 🔔️ What the clock's status says on entering a running stage: the start with the time left in words, the last 30 s
 * and the last 10 s. The task says itself when its time is up. */
const CLOCK_SPOKEN: { readonly [S in Exclude<ClockStage, "closed" | "up">]: CourseLabelKey } = { running: "course.run.clockStarted", thirty: "course.run.clockThirty", ten: "course.run.clockTen" };

/** ⌛️ The symbol of each stage, before the time left or what the stage says. */
const CLOCK_SYMBOLS: { readonly [S in ClockStage]: string } = { closed: "⏸", running: "⏱", thirty: "⏳", ten: "⚠", up: "⌛" };

/** ⏱️ The clock of a timed task allowing `seconds`: until it has a `deadline` (the task is not opened) what the task
 * asks, the time it allows and the button that starts it — with progress and a way to cancel while it starts — and
 * from then on the time left, ticking by `now` on its own. It is a timer whose text says the time left in words; it has
 * the task's polite status `announce` the start, the last 30 s and the last 10 s on entering them while it is shown. */
export function TaskClock(props: {
  readonly seconds: number;
  readonly deadline: number | undefined;
  readonly now: () => number;
  readonly onStart: (signal: AbortSignal) => Promise<SessionFailure | undefined>;
  readonly onStarted: () => void;
  readonly announce: (message: string) => void;
  readonly text: CourseText;
  readonly locale: CourseLocale;
}): ReactElement {
  const { seconds, deadline, now, onStart, onStarted, announce, text, locale } = props;
  const left = useRemaining(deadline, now);
  const stage = clockStage(left);
  const [starting, setStarting] = useState<AbortController | undefined>(undefined);
  const [problem, setProblem] = useState<Problem | undefined>(undefined);
  const previous = useRef<ClockStage | undefined>(undefined);
  useEffect(() => () => starting?.abort(), [starting]);
  useEffect(() => {
    const before = previous.current;
    previous.current = stage;
    if (before === undefined || before === stage || stage === "closed" || stage === "up") return;
    announce(text(CLOCK_SPOKEN[stage], { time: formatDuration(left ?? 0, locale) }));
  });

  const start = (): void => {
    if (starting !== undefined) return;
    const controller = new AbortController();
    setProblem(undefined);
    setStarting(controller);
    onStart(controller.signal)
      .then((failure) => {
        setStarting(undefined);
        if (failure === undefined) onStarted();
        else setProblem(failureProblem(failure, text));
      })
      .catch((thrown: unknown) => {
        setStarting(undefined);
        setProblem(thrownProblem(thrown, controller.signal, text));
      });
  };

  return (
    <>
      {stage === "closed" ? (
        <SharedBorderRow as="div" orientation="vertical" framed={false} {...CELL} className="course-clock" data-clock={stage}>
          <SharedBorderRowCell as="div" className="course-prose course-task-prompt">{text("course.run.clockIntro")}</SharedBorderRowCell>
          <SharedBorderRowCell as="div" className="course-clock-allowed">{text("course.run.clockAllowed", { time: formatCountdown(seconds * 1000) })}</SharedBorderRowCell>
          <SharedBorderRow framed={false} wrap orientation="horizontal" className="course-actions">
            <BodyButton icon="play" primary onClick={start}>
              {text("course.run.clockStart")}
            </BodyButton>
            {starting === undefined ? null : (
              <BodyButton icon="x" onClick={() => starting.abort()}>{text("course.run.cancel")}</BodyButton>
            )}
          </SharedBorderRow>
          {starting === undefined ? null : (
            <SharedBorderRow framed={false} orientation="horizontal" className="course-pending">
              <Progress label={text("course.run.clockStarting")} valueText={text("course.run.clockStarting")} />
            </SharedBorderRow>
          )}
          {problem === undefined ? null : <ProblemNote problem={problem} text={text} cell />}
        </SharedBorderRow>
      ) : (
        <p {...CELL} className="course-clock" data-clock={stage} role="timer">
          <span className="course-clock-time">
            <Mark symbol={CLOCK_SYMBOLS[stage]} />
            {stage === "up" ? (
              text("course.run.clockUp")
            ) : (
              <>
                <span aria-hidden="true">{text("course.run.clockLeft", { time: formatCountdown(left ?? 0) })}</span>
                <span className="sr-only">{text("course.run.clockLeft", { time: formatDuration(left ?? 0, locale) })}</span>
              </>
            )}
          </span>
          <span className="course-clock-bar" aria-hidden="true" style={{ "--course-clock-share": String(Math.min(1, (left ?? 0) / (seconds * 1000))) } as CSSProperties} />
          {stage === "up" ? <span className="course-block-caption">{text("course.task.locked")}</span> : null}
        </p>
      )}
    </>
  );
}

/** ⏰️ Where the clock of a timed task allowing `seconds` and `opened` at an instant stands, in words after its symbol:
 * not started, the time left (`m:ss` shown, words read) or up — ticking on its own by `now`. */
function ClockState(props: { readonly seconds: number; readonly opened: number | undefined; readonly now: () => number; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { seconds, opened, now, text, locale } = props;
  const left = useRemaining(opened === undefined ? undefined : opened + seconds * 1000, now);
  const stage = clockStage(left);
  return (
    <span className="course-clock-state" data-clock-state={stage}>
      <Mark symbol={CLOCK_SYMBOLS[stage]} />
      {stage === "closed" ? (
        text("course.run.clockClosed")
      ) : stage === "up" ? (
        text("course.run.clockUp")
      ) : (
        <>
          <span aria-hidden="true">{text("course.run.clockLeft", { time: formatCountdown(left ?? 0) })}</span>
          <span className="sr-only">{text("course.run.clockLeft", { time: formatDuration(left ?? 0, locale) })}</span>
        </>
      )}
    </span>
  );
}

/** 🛎️ The polite status of a timed run that says once when the time of a task runs out while another one is shown;
 * the time of the `shown` task is said by its own clock, and tasks whose time ran out before this status was shown say
 * nothing. One timer waits for the next deadline; it ends with the component. */
function ClockWatch(props: { readonly tasks: readonly SheetTask[]; readonly opened: Readonly<Record<Slug, number>> | undefined; readonly shown: Slug | undefined; readonly now: () => number; readonly text: CourseText }): ReactElement {
  const { tasks, opened, now } = props;
  const { announcement, announce } = useAnnouncement();
  const told = useRef<Set<Slug> | undefined>(undefined);
  const deadlines = tasks.flatMap((task, index) => (task.seconds === undefined || opened?.[task.id] === undefined ? [] : [{ task: task.id, index, deadline: opened[task.id]! + task.seconds * 1000 }]));
  const latest = useRef({ deadlines, shown: props.shown, text: props.text });
  latest.current = { deadlines, shown: props.shown, text: props.text };
  const signature = deadlines.map((entry) => `${entry.task}@${entry.deadline}`).join("|");
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const check = (): void => {
      clearTimeout(timer);
      const at = now();
      const { deadlines: current, shown, text } = latest.current;
      const quiet = told.current === undefined;
      const seen = told.current ?? new Set<Slug>();
      told.current = seen;
      const ended = current.filter((entry) => entry.deadline <= at && !seen.has(entry.task));
      for (const entry of ended) seen.add(entry.task);
      const spoken = ended.filter((entry) => entry.task !== shown).map((entry) => text("course.run.taskUp", { index: entry.index + 1 }));
      if (!quiet && spoken.length > 0) announce(spoken.join(" "));
      const next = Math.min(...current.filter((entry) => entry.deadline > at).map((entry) => entry.deadline));
      timer = Number.isFinite(next) ? setTimeout(check, next - at) : undefined;
    };
    check();
    document.addEventListener("visibilitychange", check);
    return () => {
      clearTimeout(timer);
      document.removeEventListener("visibilitychange", check);
    };
  }, [signature, now, announce]);
  return <LiveRegion announcement={announcement} />;
}

function phaseText(phase: SubmissionPhase, text: CourseText): string {
  switch (phase.phase) {
    case "saving":
      return text("course.run.saving", { done: phase.done, total: phase.total });
    case "submitting":
      return text("course.run.submitting");
    case "results":
      return text("course.run.loadingResults");
  }
}

/** 📣️ What a phase of the submission is called when it begins — without the counts that change while it lasts. */
const PHASE_SPOKEN: { readonly [P in SubmissionPhase["phase"]]: CourseLabelKey } = { saving: "course.run.savingAnswers", submitting: "course.run.submitting", results: "course.run.loadingResults" };

type Submission = { readonly stage: "confirming" } | { readonly stage: "working"; readonly controller: AbortController; readonly phase: SubmissionPhase };

/** 📋️ The body of the task `task` of `view`: its prompt and its interaction with the run's hints — on a timed run behind
 * its clock, and locked once its time is up or the run is closed. It renders again only when the time is up, not with
 * every tick of its clock. An answer after the deadline by `now` is not sent but lost, like an entry that does not read
 * as an answer when the lock comes; the polite status says that the time is up — after the clock's own announcements —
 * and whether something was lost, and the loss also shows under the clock. */
function TaskBody(props: { readonly session: CourseSession; readonly view: RunView; readonly task: SheetTask; readonly now: () => number; readonly onStarted: () => void; readonly text: CourseText; readonly locale: CourseLocale; readonly readOnly?: boolean }): ReactElement {
  const { session, view, task, now, text, locale } = props;
  const opened = view.opened?.[task.id];
  const deadline = task.seconds === undefined || opened === undefined ? undefined : opened + task.seconds * 1000;
  const up = usePassed(deadline, now);
  const locked = view.status !== "open" || up;
  const { announcement, announce } = useAnnouncement();
  const lost = useRef(false);
  const [dropped, setDropped] = useState(false);
  const drop = useCallback(() => {
    lost.current = true;
    setDropped(true);
  }, []);
  const { status, run } = view;
  const answer = useCallback(
    (given: Answer): void => {
      if (status !== "open" || props.readOnly) return;
      if (deadline === undefined || now() < deadline) session.answer(run, task.id, given);
      else drop();
    },
    [status, run, deadline, now, session, task.id, drop, props.readOnly],
  );
  const wasUp = useRef(up);
  useEffect(() => {
    const before = wasUp.current;
    wasUp.current = up;
    if (up && !before) announce(lost.current ? `${text("course.task.locked")} ${text("course.task.dropped")}` : text("course.task.locked"));
  }, [up, announce, text]);
  return (
    <>
      {task.seconds === undefined ? null : (
        <>
          <TaskClock seconds={task.seconds} deadline={deadline} now={now} onStart={(signal) => session.openTask(view.run, task.id, signal)} onStarted={props.onStarted} announce={announce} text={text} locale={locale} />
          {dropped ? <Notice cell tone="warning">{text("course.task.dropped")}</Notice> : null}
          <LiveRegion announcement={announcement} />
        </>
      )}
      {task.seconds !== undefined && opened === undefined ? null : (
        <>
          <p {...CELL} className="course-prose course-task-prompt">{localized(task.prompt, locale)}</p>
          <div {...GROUP} {...CELL} className="course-task">
            <SteadyTaskView task={task} answer={view.answers[task.id]} onAnswer={answer} onDropped={drop} hints={view.hints?.[task.id]} locked={locked} text={text} locale={locale} />
          </div>
        </>
      )}
    </>
  );
}

/** 🎬️ The run screen of `run` for a learner who chose when the `others` show (once submitted, unless said otherwise). */
export function RunScreen(props: { readonly session: CourseSession; readonly state: CourseState; readonly run: Id; readonly text: CourseText; readonly locale: CourseLocale; readonly others?: OthersChoice; readonly readOnly?: boolean }): ReactElement | null {
  const { session, state, run, text, locale } = props;
  const scope = useId();
    const at = useReleaseClock(state.course);
  const now = useCallback(() => session.now(), [session]);
  const [current, setCurrent] = useState(0);
  const followed = usePresenceFollow();
  const [localSubmission, setSubmission] = useState<Submission | undefined>(undefined);
  const remoteController = useRef(new AbortController());
  const remoteSubmission = followed.presentation?.submission;
  const submission: Submission | undefined = props.readOnly ? remoteSubmission === undefined ? undefined : remoteSubmission.phase === "confirming" ? { stage: "confirming" } : { stage: "working", controller: remoteController.current, phase: remoteSubmission.phase === "saving" ? { phase: "saving", done: remoteSubmission.done ?? 0, total: remoteSubmission.total ?? 0 } : { phase: remoteSubmission.phase } } : localSubmission;
  useEffect(() => {
    if (props.readOnly) return;
    followed.onSubmission(localSubmission === undefined ? undefined : localSubmission.stage === "confirming" ? { phase: "confirming" } : localSubmission.phase);
  }, [followed.onSubmission, localSubmission, props.readOnly]);
  useEffect(() => { if (!props.readOnly) followed.onTaskPage(current); }, [followed.onTaskPage, current, props.readOnly]);
  const [problem, setProblem] = useState<Problem | undefined>(undefined);
  const taskHeading = useRef<HTMLHeadingElement>(null);
  const moved = useRef(false);
  const working = submission?.stage === "working" ? submission.controller : undefined;
  useEffect(() => () => working?.abort(), [working]);
  useEffect(() => {
    if (moved.current) taskHeading.current?.focus();
    moved.current = false;
  }, [current]);

  const steps = useRef<HTMLElement>(null);
  const view = state.runs[run];
  const listed = view === undefined ? [] : view.sheet.tasks.filter((entry) => taskListed(state.course, view.quiz, entry.id, at));
  const remote = props.readOnly ? listed.findIndex((task) => task.id === followed.task) : undefined;
  const shownCurrent = remote === undefined || remote < 0 ? props.readOnly ? followed.presentation?.taskPage ?? current : current : remote;
  useEffect(() => {
    const step = steps.current?.querySelector<HTMLElement>('[aria-current="step"]');
    let port = step?.parentElement ?? null;
    while (port !== null && port.scrollWidth <= port.clientWidth) port = port.parentElement;
    if (step === null || step === undefined || port === null) return;
    const box = step.getBoundingClientRect();
    const seen = port.getBoundingClientRect();
    port.scrollLeft += revealDelta(box.left, box.right, seen.left, seen.right);
  }, [shownCurrent, view?.sheet]);
  usePetQuestion(run, listed[Math.min(shownCurrent, listed.length - 1)]?.id);
  usePresenceTask(props.readOnly ? undefined : listed[Math.min(shownCurrent, listed.length - 1)]?.id);
  const { thinking } = usePresenceView();
  if (view === undefined) return null;
  const gate = crowdGate(props.others ?? "submitted", "run", { asked: state.asked.includes(view.quiz), submitted: false, hidden: keysHidden(view) });
  const tasks = listed;
  const complete = tasks.map((task) => answerComplete(task, view.answers[task.id]));
  const done = complete.filter(Boolean).length;
  const timed = challengeRules(view.sheet.challenge).timed;
  const ready = view.status === "open";
  const clockOf = (entry: SheetTask): ReactElement | null => (entry.seconds === undefined ? null : <ClockState seconds={entry.seconds} opened={view.opened?.[entry.id]} now={now} text={text} locale={locale} />);
  const open = tasks.flatMap((task, position) => (complete[position] ? [] : [{ task, position }]));
  const index = Math.min(shownCurrent, tasks.length - 1);
  const task = tasks[index];
  const go = (target: number): void => {
    const direction = target < index ? -1 : 1;
    let next = target;
    while (next >= 0 && next < tasks.length && !clientAccess(state.course, view.quiz, at, tasks[next]!.id)) next += direction;
    if (next < 0 || next >= tasks.length) return;
    moved.current = true;
    setCurrent(next);
  };
  const close = (): void => setSubmission(undefined);
  const submit = (): void => {
    const controller = new AbortController();
    setProblem(undefined);
    setSubmission({ stage: "working", controller, phase: { phase: "saving", done: 0, total: 0 } });
    session
      .submit(run, controller.signal, (phase) => setSubmission((present) => (present?.stage === "working" && present.controller === controller ? { ...present, phase } : present)))
      .then((failure) => {
        if (failure === undefined) return;
        setProblem(failureProblem(failure, text));
        close();
      })
      .catch((thrown: unknown) => {
        setProblem(thrownProblem(thrown, controller.signal, text));
        close();
      });
  };
  const emoji = state.course?.quizzes.find((quiz) => quiz.id === view.quiz)?.emoji;
  const allDone = done === tasks.length;
  const submitButton = (
    <button type="button" {...CELL} className="course-action course-target" data-layout="cell" data-variant={allDone && ready ? "primary" : "secondary"} aria-disabled={!ready} aria-describedby={ready ? undefined : `${scope}-hint`} onClick={() => (ready ? setSubmission({ stage: "confirming" }) : undefined)}>
      <CardIcon icon="check-circle-2" />
      <span className="course-action-label">{text("course.run.submit")}</span>
    </button>
  );
  const taskName = (entry: SheetTask): string => localized(entry.title, locale);

  return (
    <AccessGate course={state.course} page={view.quiz} at={at} locale={locale} text={text}>
      <SharedBorderRow as="section" orientation="vertical" aria-labelledby={`${scope}-title`} className="course-run" data-card="run" data-presence-anchor={PRESENCE_ANCHORS.run}>
        <SharedBorderRow framed={false} orientation="vertical" className="course-run-top">
          <SharedBorderRow framed={false} wrap orientation="horizontal" className="course-run-head">
            <SharedBorderRowCell className="course-run-title gap-single">
              {emoji === undefined ? <CardIcon icon="list" /> : <Glyph emoji={emoji} className="course-run-glyph" />}
              <h1 id={`${scope}-title`} className="course-run-name">{localized(view.sheet.title, locale)}</h1>
              <Tag>{text("course.run.challenge", { challenge: text(CHALLENGE_LABELS[view.sheet.challenge]) })}</Tag>
            </SharedBorderRowCell>
            <Progress className="course-run-progress" label={text("course.run.progress", { done, total: tasks.length })} value={done} max={Math.max(1, tasks.length)} valueText={text("course.run.progress", { done, total: tasks.length })} />
            {timed && view.status === "open" ? <ClockWatch tasks={tasks} opened={view.opened} shown={task?.id} now={now} text={text} /> : null}
          </SharedBorderRow>
          <Scrollable orientation="horizontal" {...CELL} data-course-scroll-fade="" className="course-steps-scroll" viewportClassName="w-max min-w-full">
            <SharedBorderRow ref={steps} as="nav" framed={false} orientation="horizontal" aria-label={text("course.run.tasks")} className="course-steps">
              {tasks.map((entry, position) => (
                <AccessGate key={entry.id} course={state.course} page={view.quiz} task={entry.id} at={at} locale={locale} text={text}>
                  <button
                    type="button"
                    {...CELL}
                    data-run-step=""
                    data-icon-host=""
                    data-active={position === index ? "true" : undefined}
                    aria-current={position === index ? "step" : undefined}
                    disabled={!clientAccess(state.course, view.quiz, at, entry.id)}
                    onClick={() => go(position)}
                    title={taskName(entry)}
                    className="course-step"
                  >
                    <span className="course-step-mark" data-complete={complete[position] ? "" : undefined}>
                      <Mark symbol={complete[position] ? "✓" : "□"} />
                    </span>
                    <span className="course-step-text">
                      <span className="course-step-title">
                        <IconLabel icon={entry.icon}>
                          {position + 1}. {taskName(entry)}
                        </IconLabel>
                      </span>
                      <span className="course-step-state">
                        {complete[position] ? text("course.run.complete") : text("course.run.incomplete")}
                        {entry.seconds === undefined ? null : <> · {clockOf(entry)}</>}
                      </span>
                    </span>
                  </button>
                </AccessGate>
              ))}
            </SharedBorderRow>
          </Scrollable>
        </SharedBorderRow>
        {ready ? null : <SharedBorderRowCell as="div" id={`${scope}-hint`} className="course-block-caption course-run-hint">{text("course.run.submitHint")}</SharedBorderRowCell>}
        {problem === undefined ? null : <ProblemNote problem={problem} text={text} cell />}
        {task === undefined ? null : (
          <AccessGate course={state.course} page={view.quiz} task={task.id} at={at} locale={locale} text={text}>
            <SharedBorderRow as="section" orientation="vertical" framed={false} {...CELL} data-card="task" data-presence-anchor={PRESENCE_ANCHORS.task(task.id)} aria-labelledby={`${scope}-task`} className="course-task-card">
              <SharedBorderRowCell as="header" className="course-task-header" data-slot="course-card-title-chip" data-icon-host="">
                <TaskGlyph task={task} />
                <div className="course-task-heading">
                  <h2 id={`${scope}-task`} ref={taskHeading} tabIndex={-1} className="course-task-title">{taskName(task)}</h2>
                  <p className="course-task-caption">{`${text("course.run.task", { index: index + 1, total: tasks.length })} · ${text(TASK_KIND_LABELS[task.kind])} · ${complete[index] ? text("course.run.complete") : text("course.run.incomplete")}`}</p>
                </div>
              </SharedBorderRowCell>
              <TaskBody key={task.id} session={session} view={view} task={task} now={now} onStarted={() => taskHeading.current?.focus()} text={text} locale={locale} readOnly={props.readOnly} />
              <CrowdDoor gate={gate} onAsk={() => session.askCrowd(view.quiz)} onUnask={() => session.unaskCrowd(view.quiz)} text={text} />
              {crowdShown(gate) ? (
                <SharedBorderRowCell className="course-task-crowd">
                  <TaskFigures task={task} title={taskName(task)} crowd={state.crowds[view.quiz]} thinking={state.course === undefined ? [] : thinking.get(thinkingScope(state.course.id, view.quiz))} answer={view.answers[task.id]} text={text} locale={locale} />
                </SharedBorderRowCell>
              ) : null}
            </SharedBorderRow>
          </AccessGate>
        )}
        <SharedBorderRow framed={false} wrap orientation="horizontal" className="course-task-nav">
          <BodyButton icon="arrow-left" disabled={index === 0} onClick={() => go(index - 1)}>
            {text("course.run.previousTask")}
          </BodyButton>
          <BodyButton icon="arrow-right" disabled={index === tasks.length - 1} onClick={() => go(index + 1)}>
            {text("course.run.nextTask")}
          </BodyButton>
          {submitButton}
        </SharedBorderRow>
        {submission === undefined ? null : (
          <Dialog
            id={`${scope}-dialog`}
            role="alertdialog"
            flush
            observed={props.readOnly}
            locale={locale}
            icon={<CardIcon icon="info" />}
            title={text(submission.stage === "confirming" ? "course.run.confirmTitle" : "course.run.submitting")}
            describedBy={`${scope}-dialog-body`}
            focusKey={submission.stage}
            onEscape={() => (submission.stage === "working" ? submission.controller.abort() : close())}
            footerLeft={
              submission.stage === "confirming" ? (
                <BodyButton icon="pencil" disabled={props.readOnly} onClick={close}>{text("course.run.keepWorking")}</BodyButton>
              ) : (
                <BodyButton icon="x" autofocus disabled={props.readOnly} onClick={() => submission.controller.abort()}>
                  {text("course.run.cancel")}
                </BodyButton>
              )
            }
            footerRight={
              submission.stage === "confirming" ? (
                <BodyButton icon="check" primary autofocus disabled={props.readOnly} onClick={submit}>
                  {text("course.run.confirm")}
                </BodyButton>
              ) : undefined
            }
          >
            {submission.stage === "confirming" ? (
              <SharedBorderRow framed={false} orientation="vertical" id={`${scope}-dialog-body`} className="course-confirm">
                <SharedBorderRowCell as="div" className="course-block-caption">{text("course.run.confirmBody")}</SharedBorderRowCell>
                {open.length === 0 ? null : (
                  <>
                    <SharedBorderRowCell as="div" className="course-row-title">{text("course.run.confirmOpen")}</SharedBorderRowCell>
                    <Rows>
                      {open.map(({ task: entry, position }) => (
                        <li key={entry.id} className="course-row">
                          <Mark symbol="○" />
                          {position + 1}. {localized(entry.title, locale)}
                          {entry.seconds === undefined ? null : <> · {clockOf(entry)}</>}
                        </li>
                      ))}
                    </Rows>
                  </>
                )}
              </SharedBorderRow>
            ) : (
              <>
                <SharedBorderRow framed={false} orientation="horizontal" id={`${scope}-dialog-body`} aria-live="off" className="course-pending">
                  {submission.phase.phase === "saving" && submission.phase.total > 0 ? (
                    <Progress max={submission.phase.total} value={submission.phase.done} label={text("course.run.progressLabel")} valueText={phaseText(submission.phase, text)} />
                  ) : (
                    <Progress label={text("course.run.progressLabel")} valueText={phaseText(submission.phase, text)} />
                  )}
                </SharedBorderRow>
                <p role="status" className="sr-only">
                  {text(PHASE_SPOKEN[submission.phase.phase])}
                </p>
              </>
            )}
          </Dialog>
        )}
      </SharedBorderRow>
    </AccessGate>
  );
}
