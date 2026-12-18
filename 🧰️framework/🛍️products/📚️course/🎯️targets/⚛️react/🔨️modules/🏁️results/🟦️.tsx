/** 🏁️ Results of a submitted run: the score, and per task the learner's answer beside the solution — true values
 * with their units, the correct categories, positions and explanations — plus the badges the run newly earned. The
 * summary and every task are cards. Verdicts are spelled out in words and symbols, never by colour alone; the symbol
 * only repeats the word and is not spoken. Every table is named by the task or quantity it belongs to. Unless the
 * learner never wants to see the others, the run is submitted and so they show: beside the score how all runs scored,
 * and below every task's table what all runs answered there and how they scored on it — figures that are there before
 * the crowd is known and keep their size when it arrives or changes, so nothing on the page moves. A table whose card
 * is too narrow for its columns is a list of records instead, and a card wide enough shows a task's tables and its
 * figures side by side.
 *
 * The page is a header, a hero block (the score as the display numeral beside how all runs scored), the actions, the
 * badges the run earned and one disclosure per task, the first with a wrong item open. Every item of a task is a row
 * of a table of five columns where the room allows and a record card where it does not; right, partly right and wrong
 * show a check, a half mark or a cross with their word and a bar at the start of the row, never a fill.
 *
 * The summary names the challenge and the points the run earned of the most it could. Where the keys were hidden a
 * sorting or matching row shows the learner's guess, whether it lies far off or not (a word and a symbol) and by which
 * factor (logarithmic scale) or amount (linear scale) it lies from the true value, below a line that says how far a
 * guess may lie off and still count — the core's reach over the presented true values, which play never shows since it
 * would tell the spread of the hidden keys; an item
 * left without an answer when the time ran out reads "Not answered", and so does every position of a sorting nobody
 * ordered, which has no position of the learner's to judge.
 *
 * A score under 100 % makes Try again the primary action: one click starts the same quiz at the same challenge.
 *
 * @see ../../🎨️.css — `.course-records`, `.course-result`, `.course-summary`, `.course-miss`
 */

import { AccessGate, useReleaseClock } from "../🔓️access/🟦️.tsx";
import { useEffect, useId, useState, type ReactElement, type ReactNode } from "react";
import { reach, type Answer, type CrowdView, type Icon, type Id, type MatchingTaskResult, type Quantity, type SheetClassificationTask, type SheetMatchingTask, type SheetSortingTask, type SheetTask, type Slug, type SortingTaskResult, type TaskResult, type Text, type Challenge, type ClassificationTaskResult } from "@semio-tech/course";
import { TASK_KIND_LABELS, localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { ceilSignificant, floorSignificant, formatFactor, formatQuantity, formatScore } from "../📏️quantity/🟦️.ts";
import { Progress, SharedBorderRow, SharedBorderRowCell, StatCell, useSharedBorderFrameRef } from "@semio-tech/ui-react/chrome";
import { Block, BodyButton, CELL, CardIcon, FRAME, Glyph, IconLabel, Mark, PageHeader, ProblemNote, Records, Rows, TABLE, Tag, TaskGlyph, cn, type Problem } from "../🪟️chrome/🟦️.tsx";
import { failureProblem, thrownProblem } from "../🪪️identity/🟦️.tsx";
import { HOME_PAGES, runAwards, type CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import { type CourseSession } from "../🧭️session/🟦️.ts";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { ScoreFigure, TaskFigures, crowdGate, crowdShown, type OthersChoice } from "../🗳️crowd/🟦️.tsx";
import { challengeScored } from "../⛰️challenge/🟦️.tsx";
import { PetTopic, petProp, usePetTopic } from "../🐾️pets/🟦️.tsx";

const NUMBER = "course-num";
const ANSWER = "course-answer";

export type Standing = "right" | "partial" | "wrong";

/** 🚦️ How a credit stands: right at 1, partly right above 0, wrong at 0. */
export function standingOf(credit: number): Standing {
  return credit >= 1 ? "right" : credit > 0 ? "partial" : "wrong";
}

/** ⚖️ A verdict as its symbol (shown only) and its word: correct, partly correct or not correct. */
function Verdict(props: { readonly credit: number; readonly text: CourseText }): ReactElement {
  const { credit, text } = props;
  const standing = standingOf(credit);
  return (
    <span data-standing={standing} className="course-verdict">
      <Mark symbol={standing === "right" ? "✓" : standing === "partial" ? "◐" : "✗"} />
      {text(standing === "right" ? "course.results.correct" : standing === "partial" ? "course.results.partial" : "course.results.wrong")}
    </span>
  );
}

/** 🎯️ A guess where the keys were hidden: the guessed value and whether it lies far off or not, each a word after its
 * symbol, and below them how far it lies from the true value; "Not answered" without a guess. */
function Guessed(props: { readonly guess: number | undefined; readonly truth: number; readonly miss: boolean; readonly quantity: Pick<Quantity, "unit" | "prefixed" | "scale">; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { guess, truth, miss, quantity, text, locale } = props;
  if (guess === undefined) return <>{text("course.results.unanswered")}</>;
  return (
    <>
      {formatQuantity(guess, quantity, locale)}{" "}
      <span className={miss ? "course-miss" : undefined} data-miss={miss ? "" : undefined}>
        <Mark symbol={miss ? "≉" : "≈"} />
        {text(miss ? "course.results.miss" : "course.results.near")}
      </span>
      <span className="block" data-off="">
        {text("course.results.offBy", { off: deviation(guess, truth, miss, quantity, locale) })}
      </span>
    </>
  );
}

/** 📐️ How far `guess` lies from `truth`: the factor between them on a logarithmic scale, the difference on a linear one,
 * at two significant digits rounded up where the guess misses and down where it does not, so it never contradicts the
 * tolerance shown beside it. */
export function deviation(guess: number, truth: number, miss: boolean, quantity: Pick<Quantity, "unit" | "prefixed" | "scale">, locale: CourseLocale): string {
  const round = miss ? ceilSignificant : floorSignificant;
  if (quantity.scale === "logarithmic") return `×${formatFactor(guess > truth ? guess / truth : truth / guess, locale, round)}`;
  return formatQuantity(round(Math.abs(guess - truth), 2), quantity, locale);
}

/** 🎚️ How far a guess may lie from the true value and still count: the core's reach over the presented true `values`,
 * "×N" on a logarithmic scale and "±d" on a linear one, cut down so it never claims more than the rule; none where
 * every guess counts. */
export function tolerance(values: readonly number[], quantity: Pick<Quantity, "unit" | "prefixed" | "scale">, locale: CourseLocale): string | undefined {
  const within = reach(values, quantity.scale);
  if (!Number.isFinite(within)) return undefined;
  return quantity.scale === "logarithmic" ? `×${formatFactor(within, locale)}` : `±${formatQuantity(floorSignificant(within, 2), quantity, locale)}`;
}

/** 📏️ The line above the results of guesses that says how far a guess may lie off, `id` for the table it describes. */
function ToleranceNote(props: { readonly id: string; readonly within: string | undefined; readonly text: CourseText }): ReactElement | null {
  if (props.within === undefined) return null;
  return (
    <p id={props.id} className="course-note-line" data-tolerance="">
      {props.text("course.results.tolerance", { within: props.within })}
    </p>
  );
}

function labelOf(items: readonly { readonly id: Slug; readonly label: Text }[], id: Slug, locale: CourseLocale): string {
  return localized(items.find((item) => item.id === id)?.label ?? { en: id, de: id }, locale);
}

/** 🏷️ The label of the item or category `id` with its icon before it. */
function Labelled(props: { readonly items: readonly { readonly id: Slug; readonly label: Text; readonly icon?: Icon }[]; readonly id: Slug; readonly locale: CourseLocale }): ReactElement {
  const { items, id } = props;
  return (
    <IconLabel icon={items.find((item) => item.id === id)?.icon}>
      {labelOf(items, id, props.locale)}
    </IconLabel>
  );
}

function Explanation(props: { readonly explanation: Text | undefined; readonly locale: CourseLocale }): ReactElement {
  return <>{props.explanation === undefined ? "" : localized(props.explanation, props.locale)}</>;
}

/** 🗃️ A result table named by the heading `name`: a table where its card has the room for its columns, and below
 * `fold` rem a list of records — the item, then what was answered and what is true side by side, then the explanation;
 * `note`, when given, the id of what describes it. */
function ResultTable(props: { readonly name: string; readonly fold: number; readonly head: readonly string[]; readonly note?: string; readonly children: ReactNode }): ReactElement {
  return (
    <Records fold={props.fold}>
      <table {...TABLE.table} className="course-fold" aria-labelledby={props.name} aria-describedby={props.note}>
        <thead {...TABLE.group}>
          <tr {...TABLE.row}>
            {props.head.map((label) => (
              <th key={label} {...TABLE.column}>
                {label}
              </th>
            ))}
          </tr>
        </thead>
        <tbody {...TABLE.group}>{props.children}</tbody>
      </table>
    </Records>
  );
}

function ClassificationResult(props: { readonly name: string; readonly task: SheetClassificationTask; readonly result: ClassificationTaskResult; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { task, result, text, locale } = props;
  return (
    <ResultTable name={props.name} fold={56} head={[text("course.results.item"), text("course.results.yourAnswer"), text("course.results.solution"), text("course.results.credit"), text("course.results.explanation")]}>
      {result.items.map((item) => (
        <tr key={item.item} {...TABLE.row} data-result-item={item.item} data-verdict={standingOf(item.credit)} data-icon-host="">
          <th {...TABLE.name} data-cell="name">
            <Labelled items={task.items} id={item.item} locale={locale} />
          </th>
          <td {...TABLE.cell} data-label={text("course.results.yourAnswer")} className={ANSWER}>
            {item.assigned === undefined ? text("course.results.unanswered") : <Labelled items={task.categories} id={item.assigned} locale={locale} />}
          </td>
          <td {...TABLE.cell} data-label={text("course.results.solution")} className={ANSWER}>
            <Labelled items={task.categories} id={item.correct} locale={locale} />
          </td>
          <td {...TABLE.cell} data-cell="lead" className={ANSWER}>
            <Verdict credit={item.credit} text={text} /> ({formatScore(item.credit, locale)})
          </td>
          <td {...TABLE.cell} data-cell="note">
            <Explanation explanation={item.explanation} locale={locale} />
          </td>
        </tr>
      ))}
    </ResultTable>
  );
}

function SortingResult(props: { readonly name: string; readonly task: SheetSortingTask; readonly result: SortingTaskResult; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { task, result, text, locale } = props;
  const topic = usePetTopic();
  const value = (amount: number): string => formatQuantity(amount, task.quantity, locale);
  const guessed = result.items.some((item) => item.miss !== undefined);
  const unanswered = guessed && result.items.every((item) => item.guess === undefined);
  const within = guessed ? tolerance(result.items.map((item) => item.value), task.quantity, locale) : undefined;
  const order = `${props.name}-order`;
  return (
    <>
      <ToleranceNote id={`${props.name}-tolerance`} within={within} text={text} />
      <ResultTable name={props.name} note={within === undefined ? undefined : `${props.name}-tolerance`} fold={58} head={[text("course.results.position"), text("course.results.item"), ...(guessed ? [text("course.results.yourGuess")] : []), text("course.results.value"), text("course.results.rank"), text("course.results.explanation")]}>
        {result.items.map((item) => (
          <tr key={item.item} {...TABLE.row} data-result-item={item.item} data-verdict={unanswered ? undefined : item.rank === item.position ? "right" : "wrong"} data-icon-host="">
            <td {...TABLE.cell} data-label={text("course.results.position")} className={unanswered ? ANSWER : NUMBER}>
              {unanswered ? text("course.results.unanswered") : item.position + 1}
            </td>
            <th {...TABLE.name} data-cell="name">
              <Labelled items={task.items} id={item.item} locale={locale} />
            </th>
            {guessed ? (
              <td {...TABLE.cell} data-label={text("course.results.yourGuess")} className={NUMBER}>
                <Guessed guess={item.guess} truth={item.value} miss={item.miss === true} quantity={task.quantity} text={text} locale={locale} />
              </td>
            ) : null}
            <td {...TABLE.cell} data-label={text("course.results.value")} className={NUMBER}>
              {value(item.value)}
            </td>
            <td {...TABLE.cell} data-label={text("course.results.rank")} className={ANSWER}>
              {item.rank + 1}
              {unanswered ? null : (
                <>
                  {" "}
                  <Verdict credit={item.rank === item.position ? 1 : 0} text={text} />
                </>
              )}
            </td>
            <td {...TABLE.cell} data-cell="note">
              <Explanation explanation={item.explanation} locale={locale} />
            </td>
          </tr>
        ))}
      </ResultTable>
      <h4 id={order} className="course-result-sub">{text("course.results.trueOrder")}</h4>
      <Rows as="ol" aria-labelledby={order}>
        {[...result.items]
          .sort((left, right) => left.rank - right.rank)
          .map((item) => (
            <li key={item.item} data-icon-host="" className="course-row" data-pet-prop={petProp(topic, item.item)}>
              <Labelled items={task.items} id={item.item} locale={locale} /> — <span className={NUMBER}>{value(item.value)}</span>
            </li>
          ))}
      </Rows>
    </>
  );
}

function MatchingResult(props: { readonly name: string; readonly task: SheetMatchingTask; readonly result: MatchingTaskResult; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { task, result, text, locale } = props;
  return (
    <>
      {result.dimensions.map((dimension) => {
        const sheet = task.dimensions.find((candidate) => candidate.id === dimension.dimension);
        const quantity = sheet === undefined ? dimension.dimension : localized(sheet.quantity.label, locale);
        const value = (amount: number): string => (sheet === undefined ? String(amount) : formatQuantity(amount, sheet.quantity, locale));
        const guessed = dimension.items.some((item) => item.miss !== undefined);
        const answered = text(guessed ? "course.results.yourGuess" : "course.results.yourAnswer");
        const within = guessed && sheet !== undefined ? tolerance(dimension.items.map((item) => item.correct), sheet.quantity, locale) : undefined;
        const note = `${props.name}-${dimension.dimension}-tolerance`;
        return (
          <section key={dimension.dimension} className="course-result-part">
            <h4 data-icon-host="" id={`${props.name}-${dimension.dimension}`} className="course-result-sub">
              <IconLabel icon={sheet?.icon}>{text("course.results.dimension", { quantity, score: formatScore(dimension.score, locale) })}</IconLabel>
            </h4>
            <ToleranceNote id={note} within={within} text={text} />
            <ResultTable name={`${props.name}-${dimension.dimension}`} note={within === undefined ? undefined : note} fold={52} head={[text("course.results.item"), answered, text("course.results.solution"), text("course.results.explanation")]}>
              {dimension.items.map((item) => (
                <tr key={item.item} {...TABLE.row} data-result-item={item.item} data-result-dimension={dimension.dimension} data-verdict={item.assigned === undefined ? undefined : guessed ? (item.miss === true ? "wrong" : "right") : item.assigned === item.correct ? "right" : "wrong"} data-icon-host="">
                  <th {...TABLE.name} data-cell="name">
                    <Labelled items={task.items} id={item.item} locale={locale} />
                  </th>
                  <td {...TABLE.cell} data-label={answered} className={NUMBER}>
                    {guessed && sheet !== undefined ? (
                      <Guessed guess={item.assigned} truth={item.correct} miss={item.miss === true} quantity={sheet.quantity} text={text} locale={locale} />
                    ) : item.assigned === undefined ? (
                      text("course.results.unanswered")
                    ) : (
                      <>
                        {value(item.assigned)} <Verdict credit={item.assigned === item.correct ? 1 : 0} text={text} />
                      </>
                    )}
                  </td>
                  <td {...TABLE.cell} data-label={text("course.results.solution")} className={NUMBER}>
                    {value(item.correct)}
                  </td>
                  <td {...TABLE.cell} data-cell="note">
                    <Explanation explanation={item.explanation} locale={locale} />
                  </td>
                </tr>
              ))}
            </ResultTable>
          </section>
        );
      })}
    </>
  );
}

function ResultTables(props: { readonly name: string; readonly task: SheetTask; readonly result: TaskResult; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement | null {
  const { name, task, result, text, locale } = props;
  if (task.kind === "classification" && result.kind === "classification") return <ClassificationResult name={name} task={task} result={result} text={text} locale={locale} />;
  if (task.kind === "sorting" && result.kind === "sorting") return <SortingResult name={name} task={task} result={result} text={text} locale={locale} />;
  if (task.kind === "matching" && result.kind === "matching") return <MatchingResult name={name} task={task} result={result} text={text} locale={locale} />;
  return null;
}

/** 🧾️ The result of one task beside its presented form and — with `crowd` (`null` until the crowd is known) — below it
 * what all runs answered there and how they scored on it. `name` is the id of the heading that names its tables (a
 * matching names each by its quantity's own heading), `title` what the task is called. */
export function TaskResultView(props: { readonly name: string; readonly title: string; readonly task: SheetTask; readonly result: TaskResult; readonly answer?: Answer; readonly crowd?: CrowdView | null; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement | null {
  const { task, result, answer, crowd, text, locale } = props;
  if (task.kind !== result.kind) return null;
  return (
    <div className="course-result" data-crowd={crowd === undefined ? undefined : ""}>
      <div className="course-result-tables">
        <ResultTables name={props.name} task={task} result={result} text={text} locale={locale} />
      </div>
      {crowd === undefined ? null : <TaskFigures task={task} title={props.title} crowd={crowd ?? undefined} answer={answer} result={result} text={text} locale={locale} />}
    </div>
  );
}

/** 🗂️ A task of the results as a native disclosure that is one frame of the compositor: its summary and content are cells divided by one hairline. */
function Disclosure(props: { readonly open: boolean; readonly className?: string; readonly children: ReactNode; readonly "data-card": string; readonly "data-presence-anchor": string; readonly "data-flush": string }): ReactElement {
  const { children, open, ...rest } = props;
  const ref = useSharedBorderFrameRef<HTMLDetailsElement>();
  return (
    <details {...rest} ref={ref} open={open} {...FRAME} data-shared-border-edges="top right bottom left" data-orientation="vertical">
      {children}
    </details>
  );
}

/** 🔄️ Whether a submitted score is under a perfect 1, so the results can start that quiz again in one click. */
export function offersDirectRetry(score: number): boolean {
  return score < 1;
}


/** 🔁 Starts `quiz` again at `challenge`. Without a learner it asks who they are first. */
function RetryAction(props: {
  readonly session: CourseSession;
  readonly state: CourseState;
  readonly quiz: Slug;
  readonly challenge: Challenge;
  readonly pending: AbortController | undefined;
  readonly setPending: (update: AbortController | undefined | ((current: AbortController | undefined) => AbortController | undefined)) => void;
  readonly setProblem: (problem: Problem | undefined) => void;
  readonly text: CourseText;
}): ReactElement {
  const { session, state, quiz, challenge, pending, setPending, setProblem, text } = props;
  return (
    <BodyButton
      
      icon="rotate-ccw"
      primary
      disabled={pending !== undefined}
      onClick={() => {
        if (state.learner === undefined) {
          session.open({ screen: "identity" });
          return;
        }
        if (pending !== undefined) return;
        const controller = new AbortController();
        setProblem(undefined);
        setPending(controller);
        session
          .startRun(quiz, challenge, controller.signal)
          .then((failure) => {
            if (failure !== undefined) setProblem(failureProblem(failure, text));
          })
          .catch((thrown: unknown) => setProblem(thrownProblem(thrown, controller.signal, text)))
          .finally(() => setPending((current) => (current === controller ? undefined : current)));
      }}
    >
      {text("course.results.again")}
    </BodyButton>
  );
}

/** 🏆️ The results screen of `run` for a learner who chose when the `others` show (once submitted, unless said
 * otherwise). Every task's results lie in the pets' topic of the task (`<quiz>/<task>`): the true order of a sorting
 * marks its items for the pets of their topic, a table row never. Under 100 % the primary action is Try again, which starts this quiz at this run's challenge; a perfect score has no such action and the way back to the quizzes is the primary one. */
export function ResultsScreen(props: { readonly session: CourseSession; readonly state: CourseState; readonly run: Id; readonly text: CourseText; readonly locale: CourseLocale; readonly others?: OthersChoice }): ReactElement | null {
  const { session, state, run, text, locale } = props;
  const scope = useId();
  const at = useReleaseClock(state.course);
  const [pending, setPending] = useState<AbortController | undefined>(undefined);
  const [problem, setProblem] = useState<Problem | undefined>(undefined);
  useEffect(() => () => pending?.abort(), [pending]);
  const view = state.runs[run];
  const result = view?.status === "submitted" ? view.result : undefined;
  if (view === undefined) return null;
  const quiz = localized(view.sheet.title, locale);
  const title = text("course.results.title", { quiz });
  const home = (
    <BodyButton icon="home" primary={result !== undefined && !offersDirectRetry(result.score)} onClick={() => session.open({ screen: "home" })}>
      {text("course.results.home")}
    </BodyButton>
  );
  if (result === undefined) {
    return (
      <div className="course-container course-stack course-results" data-card="results" data-presence-anchor={PRESENCE_ANCHORS.results}>
        <PageHeader icon="bar-chart-3" headingLevel={1} focusable title={title} />
        <p role="status" className="course-block-caption">
          {text("course.results.missing")}
        </p>
        <SharedBorderRow framed wrap orientation="horizontal" className="course-results-actions">{home}</SharedBorderRow>
      </div>
    );
  }
  const badges = runAwards(state, run).flatMap((id) => state.course?.badges.filter((badge) => badge.id === id) ?? []);
  const shown = crowdShown(crowdGate(props.others ?? "submitted", "results", { asked: false, submitted: true, hidden: false }));
  const crowd = state.crowds[view.quiz];
  const retry = offersDirectRetry(result.score);
  const firstMissed = result.tasks.findIndex((entry) => entry.score < 1);
  return (
    <div className="course-container course-stack course-results" data-card="results" data-presence-anchor={PRESENCE_ANCHORS.results}>
      <PageHeader icon="bar-chart-3" headingLevel={1} focusable title={title} caption={challengeScored(result.challenge, result.points, text, locale)} />
        {problem === undefined ? null : <ProblemNote problem={problem} text={text} />}
        {pending === undefined ? null : (
          <SharedBorderRow framed wrap orientation="horizontal" role="status" className="course-pending">
            <Progress label={text("course.home.starting")} valueText={text("course.home.starting")} />
            <BodyButton icon="x" onClick={() => pending.abort()}>{text("course.run.cancel")}</BodyButton>
          </SharedBorderRow>
        )}
        <SharedBorderRow as="section" framed wrap orientation="horizontal" aria-labelledby={`${scope}-score`} className="course-hero" data-block="hero">
          <StatCell className="course-hero-score" label={<span id={`${scope}-score`}>{text("course.results.score")}</span>} value={<span className="course-display" data-score="">{formatScore(result.score, locale)}</span>} />
          <Progress className="course-hero-progress" label={text("course.results.score")} value={Math.round(result.score * 100)} max={100} valueText={formatScore(result.score, locale)} />
          {shown ? (
            <SharedBorderRowCell className="course-hero-crowd">
              <ScoreFigure name={text("course.crowd.scoresFigure", { subject: quiz })} bins={crowd?.scores} own={result.score} text={text} locale={locale} />
            </SharedBorderRowCell>
          ) : null}
        </SharedBorderRow>
        <SharedBorderRow framed wrap orientation="horizontal" className="course-results-actions">
          {retry ? <RetryAction session={session} state={state} quiz={view.quiz} challenge={result.challenge} pending={pending} setPending={setPending} setProblem={setProblem} text={text} /> : null}
          {home}
          <BodyButton icon="list-ordered" onClick={() => session.open({ screen: "home", page: HOME_PAGES.leaderboard })}>{text("course.results.leaderboard")}</BodyButton>
        </SharedBorderRow>
        {badges.length === 0 ? null : (
          <Block id={`${scope}-badges`} title={text("course.results.newBadges")} icon="award" data-block="new-badges" flush>
            <Rows>
              {badges.map((badge) => (
                <li key={badge.id} data-earned="" className="course-row course-badge-row">
                  <Glyph emoji={badge.emoji} className="course-badge-glyph" />
                  <div className="course-row-text">
                    <h3 className="course-row-title">{localized(badge.label, locale)}</h3>
                    <p className="course-row-meta">{localized(badge.description, locale)}</p>
                  </div>
                </li>
              ))}
            </Rows>
          </Block>
        )}
        {result.tasks.map((taskResult, index) => {
          const task = view.sheet.tasks.find((candidate) => candidate.id === taskResult.task);
          if (task === undefined) return null;
          const name = `${scope}-${taskResult.task}`;
          return (
            <AccessGate key={taskResult.task} course={state.course} page={view.quiz} task={taskResult.task} at={at} locale={locale} text={text}>
              <Disclosure open={index === firstMissed} className="course-block course-result-task" data-card="task-result" data-presence-anchor={PRESENCE_ANCHORS.result(taskResult.task)} data-flush="">
                <summary {...CELL} className="course-result-summary" data-icon-host="">
                  <TaskGlyph task={task} />
                  <h2 id={name} className="course-result-title">{`${index + 1}. ${localized(task.title, locale)}`}</h2>
                  <Tag tone={standingOf(taskResult.score) === "right" ? "success" : standingOf(taskResult.score) === "wrong" ? "danger" : "warning"}>{text("course.results.taskScore", { score: formatScore(taskResult.score, locale) })}</Tag>
                  <span aria-hidden="true" className="course-chevron"><CardIcon icon="chevron-down" /></span>
                </summary>
                <p {...CELL} className="course-block-caption course-result-kind">{text(TASK_KIND_LABELS[task.kind])}</p>
                <PetTopic topic={petProp(view.quiz, taskResult.task)}>
                  <TaskResultView name={name} title={localized(task.title, locale)} task={task} result={taskResult} answer={view.answers[taskResult.task]} crowd={shown ? (crowd ?? null) : undefined} text={text} locale={locale} />
                </PetTopic>
              </Disclosure>
            </AccessGate>
          );
        })}
    </div>
  );
}
