/** 📖️ A quiz on home: its card on the overview and its read-only page behind it — title, description, its tasks with
 * their kinds, the best run as points with its challenge, the last result and the one action that fits the learner's
 * runs (start, resume or start again, each naming its challenge), on the page the challenge chooser — and, once the learner has submitted the quiz or asks for it, what everyone answered: how all runs scored and
 * a figure per task, labelled from a sheet of the learner's own runs of the quiz. Both are pure views over session state:
 * showing, hovering or revealing a quiz never starts a run; only its action, pressed, does.
 *
 * @see ../🏠️home/🟦️.tsx — the overview the card sits on and the pane the page fills
 */

import { AccessGate, clientAccess, taskListed, useReleaseClock } from "../🔓️access/🟦️.tsx";
import { useEffect, useId, useRef, useState, type ReactElement, type ReactNode } from "react";
import { challengeRules, thinkingScope, type CourseQuizView, type Challenge, type RunView, type ThinkingState } from "@semio-tech/course";
import { TASK_KIND_LABELS, localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { formatPoints } from "../📏️quantity/🟦️.ts";
import { CHALLENGE_LABELS, ChallengeChooser } from "../⛰️challenge/🟦️.tsx";
import { badgesEarnedIn } from "../🏅️badges/🟦️.tsx";
import { Badge, CardGrid, CardGridCell, Icon, OverviewCardAction, SharedBorderRow, SharedBorderRowCell, type IconName } from "@semio-tech/ui-react/chrome";
import { Block, BodyButton, CELL, CardIcon, CourseCard, Dialog, Glyph, IconLabel, PageFrame, PageHeader, ROW, TaskGlyph, textPresentation, type PaneView } from "../🪟️chrome/🟦️.tsx";
import { usePresenceView } from "../👥️presence/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { CrowdDoor, ScoreFigure, TaskFigures, crowdGate, crowdShown, type CrowdGate, type OthersChoice } from "../🗳️crowd/🟦️.tsx";
import { lastSubmittedRunOf, openChallengeOf, openRunOf, type CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import { type CourseSession } from "../🧭️session/🟦️.ts";
import { type SessionFailure } from "../🧭️session/📋️session-model/🟦️.ts";

/** 🎬️ Runs one interactive command of home (starting or resuming a run) with progress, cancellation and its message. */
export type Act = (run: (signal: AbortSignal) => Promise<SessionFailure | undefined>) => void;

interface QuizProps {
  readonly quiz: CourseQuizView;
  readonly session: CourseSession;
  readonly state: CourseState;
  readonly text: CourseText;
  readonly locale: CourseLocale;
  readonly busy: boolean;
  readonly act: Act;
  readonly challenge: Challenge;
}

/** 🕹️ The actions of a quiz: the last result once there is one; without an open run the start at the chosen challenge
 * (again, once submitted); with one the way back into it at its own challenge — unless `ask` is given (the page) and
 * another challenge is chosen: then the start asks through `ask` before the open run is discarded, and the way back
 * stays beside it. On the page the one primary action is the start or the way back; on a tile every action is secondary. */
function actionsOf(props: QuizProps, ask?: () => void): { readonly primary: ReactElement; readonly secondary: readonly ReactElement[] } {
  const { quiz, session, state, text, busy, act, challenge } = props;
  const page = ask !== undefined;
  const locked = !clientAccess(state.course, quiz.id, Date.now());
  const open = openRunOf(state, quiz.id);
  const opened = openChallengeOf(state, quiz.id) ?? challenge;
  const last = lastSubmittedRunOf(state, quiz.id);
  const action = (key: string, icon: IconName, label: string, onClick: () => void, primary: boolean, disabled: boolean): ReactElement =>
    page ? (
      <BodyButton key={key} icon={icon} primary={primary} disabled={disabled} className={primary ? "course-start" : undefined} onClick={onClick}>{label}</BodyButton>
    ) : (
      <OverviewCardAction key={key} disabled={disabled} onClick={onClick}><Icon icon={icon} size="small" />{label}</OverviewCardAction>
    );
  const shown = last === undefined ? [] : [action("last", "bar-chart-3", text("course.home.lastResult"), () => session.open({ screen: "results", run: last }), false, false)];
  const start = action("start", "play", text(state.learnerView?.best[quiz.id] === undefined ? "course.home.start" : "course.home.again", { challenge: text(CHALLENGE_LABELS[challenge]) }), open === undefined || ask === undefined ? () => act((signal) => session.startRun(quiz.id, challenge, signal)) : ask, page, busy || locked);
  if (open === undefined) return { primary: start, secondary: shown };
  const resume = action("resume", "skip-forward", text("course.home.resume", { challenge: text(CHALLENGE_LABELS[opened]) }), () => act((signal) => session.resumeRun(open, signal)), page && opened === challenge, busy || locked);
  return !page || opened === challenge ? { primary: resume, secondary: shown } : { primary: start, secondary: [...shown, resume] };
}

/** 📋️ The facts of a quiz: how many tasks it has with the learner's standing — the best run as a percentage with its
 * challenge, or that it was not tried yet —, an open run, and how many are learning it now — a fact that keeps its
 * place, invisible and unspoken, while nobody is, so the card does not move when the first learner starts and the last
 * one leaves. */
function facts(props: QuizProps, learning: number): readonly ReactNode[] {
  const { quiz, state, text } = props;
  return [
    standing(props),
    ...(openRunOf(state, quiz.id) === undefined ? [] : [text("course.home.open")]),
    <span data-learning={learning} aria-hidden={learning === 0 ? true : undefined} className={learning === 0 ? "invisible" : undefined}>
      {text("course.presence.learningNow", { count: learning })}
    </span>,
  ];
}

/** 🎖️ How the learner stands in a quiz: its best run as a percentage with the challenge, or that it was not tried yet. */
function standing(props: QuizProps): string {
  const { quiz, state, text } = props;
  const best = state.learnerView?.best[quiz.id];
  return best === undefined ? text("course.home.notYet") : text("course.quiz.best", { percent: Math.round(best.score * 100), challenge: text(CHALLENGE_LABELS[best.challenge]) });
}

function Earned(props: QuizProps): ReactElement | null {
  const { quiz, state, text, locale } = props;
  const earned = badgesEarnedIn(state, quiz.id);
  if (earned.length === 0) return null;
  return <p {...CELL} className="course-block-caption course-pad-cell m-0">{text("course.home.earnedHere", { badges: earned.map((badge) => `${textPresentation(badge.emoji)} ${localized(badge.label, locale)}`).join(", ") })}</p>;
}

/** 📋️ Short facts as the cells of one shared-border column, each at the card's padding. */
function FactCells(props: { readonly items: readonly ReactNode[] }): ReactElement {
  return (
    <ul role="list" {...ROW} className="course-fact-list">
      {props.items.map((item, index) => (
        <li key={index} {...CELL} className="course-fact-item">{item}</li>
      ))}
    </ul>
  );
}

/** 🃏️ The tile of a quiz in its topic: its title opens the quiz's page (`#<quiz>`), its description (three lines at most), how many tasks it has and where the learner stands in it, and the start at the last chosen challenge as a secondary action. */
export function QuizCardView(props: QuizProps & { readonly revealed: boolean; readonly onOpen?: () => void }): ReactElement {
  const { quiz, locale, text, revealed, onOpen } = props;
  const id = useId();
  const learning = usePresenceView().roster?.quizzes[quiz.id] ?? 0;
  const { primary, secondary } = actionsOf(props);
  return (
    <CourseCard
      id={id}
      card={`quiz:${quiz.id}`}
      anchor={PRESENCE_ANCHORS.home(`quiz:${quiz.id}`)}
      href={onOpen === undefined ? undefined : `#${quiz.id}`}
      onOpen={onOpen}
      revealed={revealed}
      icon={<Glyph emoji={quiz.emoji} className="text-xl" />}
      title={localized(quiz.title, locale)}
      summary={localized(quiz.description, locale)}
      footerRight={<>{secondary}{primary}</>}
    >
      <FactCells items={[text("course.quiz.summaryCounts", { tasks: quiz.tasks.length, state: standing(props) }), ...facts(props, learning).slice(1)]} />
      <Earned {...props} />
    </CourseCard>
  );
}

/** 📄️ The newest run of `quiz` the session holds with its sheet, whose items label what everyone answered. */
export function sheetOfQuiz(state: CourseState, quiz: string): RunView | undefined {
  return Object.values(state.runs)
    .filter((view) => view.quiz === quiz)
    .sort((left, right) => right.startedAt - left.startedAt)[0];
}

/** 👥️ What everyone answered in the quiz. Behind a locked gate only the door that an ask opens; else how all runs
 * scored — the learner's best marked — and a figure per task of the learner's own sheet with the learner's newest
 * answers marked (only the scores while the learner has no sheet of the quiz yet), or that nobody answered while nobody
 * did. Nothing for a learner who never wants to see the others. */
function QuizCrowd(props: QuizProps & { readonly gate: CrowdGate; readonly thinking: readonly ThinkingState[] }): ReactElement | null {
  const { quiz, session, state, text, locale, gate, thinking } = props;
  const id = useId();
  const sheet = sheetOfQuiz(state, quiz.id);
  const crowd = state.crowds[quiz.id];
  if (gate === "off") return null;
  const title = localized(quiz.title, locale);
  return (
    <div data-card="course-crowd">
    <Block id={`${id}-crowd`} title={text("course.crowd.title")} icon="users" data-block="course-crowd">
      <CrowdDoor gate={gate} onAsk={() => session.askCrowd(quiz.id)} onUnask={() => session.unaskCrowd(quiz.id)} text={text} />
      {!crowdShown(gate) ? null : (crowd?.runs ?? 0) === 0 && thinking.length === 0 ? (
        <p data-crowd-empty="" className="course-block-caption">
          {text("course.crowd.nobody")}
        </p>
      ) : (
        <>
          <ScoreFigure name={text("course.crowd.scoresFigure", { subject: title })} bins={crowd?.scores} own={state.learnerView?.best[quiz.id]?.score} text={text} locale={locale} />
          {(sheet?.sheet.tasks ?? []).filter((task) => taskListed(state.course, quiz.id, task.id, Date.now())).map((task) => (
            <section key={task.id} aria-labelledby={`${id}-${task.id}`} className="course-crowd-task">
              <h3 data-icon-host="" id={`${id}-${task.id}`} className="course-row-title">
                <IconLabel icon={task.icon}>{localized(task.title, locale)}</IconLabel>
              </h3>
              <TaskFigures task={task} title={localized(task.title, locale)} crowd={crowd} thinking={thinking} answer={sheet?.answers[task.id]} text={text} locale={locale} />
            </section>
          ))}
        </>
      )}
    </Block>
    </div>
  );
}

/** 📃️ The page of a quiz: what it asks, how the learner stands, the challenge of the next run — the one chosen last,
 * remembered on the device — with the action that fits, the tasks of the quiz and what everyone answered — for a learner
 * who chose when the `others` show (once submitted, unless said otherwise; never while a run that hides the keys is open) —
 * and the others on this page. From laptops on the chooser stands left and the tasks right. With an open run at another
 * challenge than the chosen one, the start asks before the open run is discarded, and the way back into it stays offered.
 */
export function QuizPage(props: QuizProps & { readonly view: PaneView; readonly others?: OthersChoice; readonly onChallenge: (challenge: Challenge) => void }): ReactElement {
  const { quiz, session, state, text, locale, view, challenge, act, onChallenge } = props;
  const id = useId();
  const at = useReleaseClock(state.course);
  const [asking, setAsking] = useState(false);
  const { roster, thinking } = usePresenceView();
  const learning = roster?.quizzes[quiz.id] ?? 0;
  const { primary, secondary } = actionsOf(props, () => setAsking(true));
  const opened = openChallengeOf(state, quiz.id);
  const course = state.course?.id;
  const latest = state.learnerView?.runs.filter((run) => run.quiz === quiz.id).sort((left, right) => right.startedAt - left.startedAt)[0]?.run;
  const held = sheetOfQuiz(state, quiz.id) !== undefined;
  useEffect(() => {
    if (view.opened && !held && latest !== undefined) void session.loadRun(latest);
  }, [view.opened, held, latest, session]);
  const crowdRevision = useRef<number | undefined>(undefined);
  const submissions = state.submissions ?? 0;
  useEffect(() => {
    if (!view.opened) {
      crowdRevision.current = undefined;
      return;
    }
    if (crowdRevision.current === submissions) return;
    crowdRevision.current = submissions;
    void session.refreshCrowd(quiz.id);
  }, [view.opened, quiz.id, session, submissions]);
  const gate = crowdGate(props.others ?? "submitted", "quiz", { asked: state.asked.includes(quiz.id), submitted: lastSubmittedRunOf(state, quiz.id) !== undefined, hidden: opened !== undefined && !challengeRules(opened).keys });
  const close = (): void => setAsking(false);
  const learningCell = (
    <SharedBorderRowCell data-learning={learning} aria-hidden={learning === 0 ? true : undefined} className={learning === 0 ? "hidden" : undefined}>{text("course.presence.learningNow", { count: learning })}</SharedBorderRowCell>
  );
  return (
    <PageFrame page={`quiz:${quiz.id}`}>
      <PageHeader icon={<Glyph emoji={quiz.emoji} />} title={localized(quiz.title, locale)} caption={localized(quiz.description, locale)} />
      <SharedBorderRow wrap data-card="quiz" data-presence-anchor={PRESENCE_ANCHORS.quiz(quiz.id)} className="course-quiz-facts">
        <SharedBorderRowCell>{text("course.home.tasks", { amount: quiz.tasks.length })}</SharedBorderRowCell>
        <SharedBorderRowCell>{standing(props)}</SharedBorderRowCell>
        {opened === undefined ? null : <SharedBorderRowCell><Icon icon="play" size={16} className="shrink-0" />{text("course.home.open")}</SharedBorderRowCell>}
        {learningCell}
      </SharedBorderRow>
      <CardGrid rows="auto" columns="var(--course-quiz-columns, minmax(0, 1fr))" className="course-quiz-grid">
        <CardGridCell>
          <CourseCard id={`${id}-challenge`} card="quiz-challenge" headingLevel={2} icon="target" title={text("course.challenge.legend")}>
            <div {...CELL} className="course-pad-cell">
              <ChallengeChooser challenge={challenge} labelledBy={`${id}-challenge`} onChange={onChallenge} text={text} locale={locale} />
            </div>
            {opened === undefined ? null : <p {...CELL} className="course-block-caption course-pad-cell m-0">{text("course.challenge.openRun", { challenge: text(CHALLENGE_LABELS[opened]) })}</p>}
            <p {...CELL} className="course-block-caption course-pad-cell m-0">{text("course.quizPage.hint")}</p>
            <Earned {...props} />
            <SharedBorderRow framed={false} {...CELL} orientation="vertical" data-slot="quiz-actions">
              {primary}
              {secondary.length === 0 ? null : <SharedBorderRow framed={false} wrap {...CELL}>{secondary}</SharedBorderRow>}
            </SharedBorderRow>
          </CourseCard>
        </CardGridCell>
        <CardGridCell>
          <CourseCard id={`${id}-tasks`} card="course-tasks" headingLevel={2} icon="list" title={text("course.quizPage.tasks")}>
            <ol {...ROW} aria-labelledby={`${id}-tasks`} className="course-quiz-task-list">
              {quiz.tasks.map((task, index) => (
                <li key={task.id} {...CELL} className="course-quiz-task-item">
                  <AccessGate course={state.course} page={quiz.id} task={task.id} at={at} locale={locale} text={text}>
                    <div data-icon-host="" className="course-quiz-task-line">
                      <span className="course-quiz-task-number">{index + 1}</span>
                      <TaskGlyph task={task} />
                      <span className="course-quiz-task-title">{localized(task.title, locale)}</span>
                      <Badge text={text(TASK_KIND_LABELS[task.kind])} />
                    </div>
                  </AccessGate>
                </li>
              ))}
            </ol>
          </CourseCard>
        </CardGridCell>
        {gate === "off" ? null : (
          <CardGridCell className="course-quiz-wide">
            <QuizCrowd {...props} gate={gate} thinking={course === undefined ? [] : (thinking.get(thinkingScope(course, quiz.id)) ?? [])} />
          </CardGridCell>
        )}
      </CardGrid>
      {asking && opened !== undefined ? (
        <Dialog
          id={`${id}-discard`}
          role="alertdialog"
          icon={<CardIcon icon="triangle-alert" />}
          title={text("course.challenge.discardTitle")}
          describedBy={`${id}-discard-body`}
          onEscape={close}
          footerLeft={
            <BodyButton icon="x" autofocus onClick={close}>
              {text("course.challenge.keep")}
            </BodyButton>
          }
          footerRight={
            <BodyButton
              icon="trash-2"
              primary
              onClick={() => {
                close();
                act((signal) => session.startRun(quiz.id, challenge, signal));
              }}
            >
              {text("course.challenge.discard")}
            </BodyButton>
          }
        >
          <p id={`${id}-discard-body`} className="course-block-caption">
            {text("course.challenge.discardBody", { open: text(CHALLENGE_LABELS[opened]), chosen: text(CHALLENGE_LABELS[challenge]) })}
          </p>
        </Dialog>
      ) : null}
    </PageFrame>
  );
}
