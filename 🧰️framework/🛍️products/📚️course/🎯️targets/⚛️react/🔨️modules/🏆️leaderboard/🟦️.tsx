/** 🏆️ The leaderboards: four of them — today's, this week's, this month's and the all-time one — each of every quiz or
 * of one category (a quiz of the course), one shown at a time. The learner chooses the period and the category with
 * two segmented choices, and the choice holds for the page and the card alike. The page shows the top learners with a
 * submitted run on the chosen leaderboard in a table that sorts by any column on a click on its heading — rank,
 * learner, total, best run per quiz as points with its challenge, badges, runs and last submission —, what the leaderboard counts (the window of
 * its period in the learner's own time zone), how many learners are ranked in all, and the current learner's own row
 * with its real rank, highlighted inside the top and set apart below it otherwise; the card at the centre of the home
 * grid shows its excerpt (the first rows and the own row), sortable the same way. Rows never carry learner ids (an
 * anonymous id is a credential), only their public tags; the own row is the one the proctor returns for the asking
 * learner. The leaderboards are ephemeral shared state: the one looked at is polled while the page is visible — at a
 * jittered interval, backing off while the proctor is busy or away — and never announced to screen readers. They are
 * for fun: names are not verified, and the page says so.
 *
 * @see ../../../../🧬️schema/🔣️.json — `Leaderboard { period, quiz?, window?, rows, learners, submissions, own? }`
 */

import { useEffect, useId, useState, type ReactElement } from "react";
import { Icon, Scrollable, SharedBorderRow, SharedBorderRowCell, ToggleGroup, type IconName } from "@semio-tech/ui-react/chrome";
import { LEADERBOARD_PERIODS, learnerTag, type CourseView, type Leaderboard, type LeaderboardPeriod, type LeaderboardRow, type Slug } from "@semio-tech/course";
import { localized, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { formatClock, formatInstant, formatPoints } from "../📏️quantity/🟦️.ts";
import { CHALLENGE_LABELS } from "../⛰️challenge/🏷️labels/🟦️.ts";
import { learnerName } from "../🪪️identity/🟦️.tsx";
import { Block, BodyButton, CELL, CourseCard, EmptyState, Missing, PageFrame, PageHeader, Records, TABLE, Tag, cn, textPresentation, useMeasuredDevice, type PaneView } from "../🪟️chrome/🟦️.tsx";
import { HOME_PAGES, shownLeaderboard, type HeldLeaderboard, type CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import { type CourseSession } from "../🧭️session/🟦️.ts";
import { type RefreshOutcome } from "../🧭️session/📋️session-model/🟦️.ts";
import { OnlineMark, usePresenceView } from "../👥️presence/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { usePresenceFollow } from "../👀️follow/🟦️.tsx";

/** ⏱️ How often the leaderboard is asked for while visible and the proctor answers. */
export const LEADERBOARD_POLL_MS = 10_000;

/** ⌛️ The longest pause between two polls while the proctor does not answer. */
export const POLL_BACKOFF_MAX_MS = 300_000;

/** 🔢️ How many rows the leaderboard card shows before the own row. */
export const BOARD_EXCERPT_SIZE = 5;

/** 🔑️ A sortable column: a fixed one or the best run of one quiz, by its points. */
export type LeaderboardKey = "rank" | "learner" | "total" | "badges" | "runs" | "last-activity" | `best:${string}`;

/** ↕️ The order of the table. */
export interface LeaderboardSort {
  readonly key: LeaderboardKey;
  readonly direction: "ascending" | "descending";
}

/** 🥇️ The order every table starts in: by rank, the best first. */
export const RANK_ORDER: LeaderboardSort = { key: "rank", direction: "ascending" };

/** ⏭️ The order once the heading of column `key` is chosen: the other way round when the table is in that column's
 * order already; else rank and learner ascending and every other column — where more is better — descending. */
export function nextSort(present: LeaderboardSort, key: LeaderboardKey): LeaderboardSort {
  if (present.key === key) return { key, direction: present.direction === "ascending" ? "descending" : "ascending" };
  return { key, direction: key === "rank" || key === "learner" ? "ascending" : "descending" };
}

function sortValue(row: LeaderboardRow, key: LeaderboardKey, name: (row: LeaderboardRow) => string): number | string {
  switch (key) {
    case "rank":
      return row.rank;
    case "learner":
      return name(row);
    case "total":
      return row.total;
    case "badges":
      return row.badges.length;
    case "runs":
      return row.runs;
    case "last-activity":
      return row.lastActivity;
    default:
      return row.best[key.slice("best:".length)]?.points ?? -1;
  }
}

/** 🔃️ `rows` in the order of `sort`, ties by rank; learner names compare in `locale`. */
export function sortLeaderboard(rows: readonly LeaderboardRow[], sort: LeaderboardSort, name: (row: LeaderboardRow) => string, locale: CourseLocale): readonly LeaderboardRow[] {
  const collator = new Intl.Collator(locale);
  return [...rows].sort((left, right) => {
    const a = sortValue(left, sort.key, name);
    const b = sortValue(right, sort.key, name);
    const order = typeof a === "number" && typeof b === "number" ? a - b : collator.compare(String(a), String(b));
    return (sort.direction === "ascending" ? order : -order) || left.rank - right.rank;
  });
}

/** 🙋️ The learner's own row of a leaderboard: the one the proctor returned for the asker, else the row of the top that
 * carries the tag `mine`. */
export function ownRow(board: Pick<Leaderboard, "rows" | "own">, mine: string | undefined): LeaderboardRow | undefined {
  return board.own ?? (mine === undefined ? undefined : board.rows.find((row) => row.tag === mine));
}

/** ✂️ The rows the leaderboard card shows: the first `size` by rank, and the own row apart when it ranks lower —
 * wherever it ranks, also far below the rows the proctor sends. */
export function boardExcerpt(board: Pick<Leaderboard, "rows" | "own">, mine: string | undefined, size = BOARD_EXCERPT_SIZE): { readonly top: readonly LeaderboardRow[]; readonly own: LeaderboardRow | undefined } {
  const top = [...board.rows].sort((left, right) => left.rank - right.rank).slice(0, size);
  const own = ownRow(board, mine);
  return { top, own: own === undefined || top.some((row) => row.tag === own.tag) ? undefined : own };
}

/** ⏳️ How long to wait before the next poll: the interval ± 10 % while the proctor answers (`random` in [0, 1] spreads
 * the clients of one room); after `failures` unanswered polls in a row at least the interval and at least what the
 * proctor asked for, plus a random share of an exponentially growing ceiling capped at {@link POLL_BACKOFF_MAX_MS}. */
export function pollDelay(intervalMs: number, failures: number, retryAfterMs: number | undefined, random: number): number {
  if (failures <= 0) return intervalMs + ((2 * random - 1) * intervalMs) / 10;
  const ceiling = Math.min(POLL_BACKOFF_MAX_MS, intervalMs * 2 ** failures);
  return Math.max(retryAfterMs ?? 0, intervalMs) + random * (ceiling - intervalMs);
}

/** 🔁️ While `enabled`: calls `refresh` now, again {@link pollDelay} after each answer while the document is visible,
 * and at once when it becomes visible again — unless it is backing off, which a look at the tab never cuts short. A
 * backoff ends at once when `revived` (a subscription) says the proctor answers again: a poll that backed off for minutes
 * while the proctor was away does not keep the board stale after it is back. */
export function usePolling(refresh: () => Promise<RefreshOutcome>, intervalMs: number, enabled = true, revived?: (listener: () => void) => () => void): void {
  useEffect(() => {
    if (!enabled) return;
    let stopped = false;
    let asking = false;
    let failures = 0;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const hidden = (): boolean => typeof document !== "undefined" && document.visibilityState === "hidden";
    const settle = (outcome: RefreshOutcome): void => {
      asking = false;
      if (stopped) return;
      failures = outcome.answered ? 0 : failures + 1;
      timer = setTimeout(ask, pollDelay(intervalMs, failures, outcome.answered ? undefined : outcome.retryAfterMs, Math.random()));
    };
    const ask = (): void => {
      timer = undefined;
      if (stopped || asking || hidden()) return;
      asking = true;
      refresh().then(settle, () => settle({ answered: false }));
    };
    const seen = (): void => {
      if (hidden() || asking || (timer !== undefined && failures > 0)) return;
      clearTimeout(timer);
      ask();
    };
    const back = revived?.(() => {
      if (stopped || asking || failures === 0) return;
      clearTimeout(timer);
      failures = 0;
      ask();
    });
    ask();
    document.addEventListener("visibilitychange", seen);
    return () => {
      stopped = true;
      clearTimeout(timer);
      back?.();
      document.removeEventListener("visibilitychange", seen);
    };
  }, [refresh, intervalMs, enabled, revived]);
}

/** 🏷️ One column of a leaderboard table. */
export interface LeaderboardColumn {
  readonly key: LeaderboardKey;
  readonly label: string;
}

/** 🏛️ The columns of the leaderboard page: rank, learner, total, the best run of every quiz (its points with its challenge), badges, runs and last
 * submission — or, on the leaderboard of the one quiz `only`, its points in place of the total and the bests, which
 * would say the same. */
export function leaderboardColumns(course: CourseView | undefined, text: CourseText, locale: CourseLocale, only?: Slug): readonly LeaderboardColumn[] {
  return [
    { key: "rank", label: text("course.leaderboard.rank") },
    { key: "learner", label: text("course.leaderboard.learner") },
    ...(only === undefined ? [{ key: "total" as const, label: text("course.leaderboard.total") }, ...(course?.quizzes ?? []).map((quiz) => ({ key: `best:${quiz.id}` as const, label: localized(quiz.title, locale) }))] : [{ key: "total" as const, label: text("course.leaderboard.points") }]),
    { key: "badges", label: text("course.leaderboard.badges") },
    { key: "runs", label: text("course.leaderboard.runs") },
    { key: "last-activity", label: text("course.leaderboard.lastActivity") },
  ];
}

/** 📐️ What a column holds, which decides how it is set: the rank and a number are compact, end-aligned and tabular, the name wraps. */
export type LeaderboardColumnKind = "rank" | "name" | "number" | "text";

/** 🧭️ The kind of column `key`. */
export function columnKind(key: LeaderboardKey): LeaderboardColumnKind {
  if (key === "rank") return "rank";
  if (key === "learner") return "name";
  return key === "last-activity" || key.startsWith("best:") ? "text" : "number";
}

/** 📲️ The columns a phone's table has, which fit its width without scrolling sideways; the rest of a row is its disclosure. */
export function phoneColumns(columns: readonly LeaderboardColumn[]): readonly LeaderboardColumn[] {
  return columns.filter((column) => column.key === "rank" || column.key === "learner" || column.key === "total" || column.key === "badges");
}

const PERIOD_TEXT = { daily: "course.leaderboard.daily", weekly: "course.leaderboard.weekly", monthly: "course.leaderboard.monthly", "all-time": "course.leaderboard.allTime" } as const satisfies Record<LeaderboardPeriod, string>;

const PERIOD_ICONS = { daily: "sun", weekly: "calendar-days", monthly: "calendar", "all-time": "clock" } as const satisfies Record<LeaderboardPeriod, IconName>;

/** 🗂️ The choice of every quiz among the categories; no quiz id can be it. */
const EVERY_QUIZ = "*";

const NUMBER = "course-num";

/** 🔖️ The name of a category: the emoji and title of its quiz. */
function categoryLabel(quiz: CourseView["quizzes"][number], locale: CourseLocale): string {
  return `${textPresentation(quiz.emoji)} ${localized(quiz.title, locale)}`;
}

/** 👀️ The choice of the leaderboard to look at, one row of cells on shared hairlines: its period as a segmented choice, then its category — every quiz or one — as a select cell below tablet width and as a segmented choice in a horizontal `Scrollable` from there. */
function BoardChoices(props: { readonly session: CourseSession; readonly state: CourseState; readonly text: CourseText; readonly locale: CourseLocale; readonly updated?: ReactElement | null }): ReactElement {
  const { session, state, text, locale } = props;
  const { board } = state;
  const topic = useId();
  const mobile = useMeasuredDevice() === "mobile";
  const periods = LEADERBOARD_PERIODS.map((period) => ({ value: period, text: text(PERIOD_TEXT[period]), icon: PERIOD_ICONS[period] }));
  const topics = [{ value: EVERY_QUIZ, text: text("course.leaderboard.everyQuiz"), icon: "layers" as const }, ...(state.course?.quizzes ?? []).map((quiz) => ({ value: quiz.id as string, text: categoryLabel(quiz, locale), icon: "book-open" as const }))];
  const choose = (quiz: string): void => session.chooseBoard(quiz === EVERY_QUIZ ? { period: board.period } : { period: board.period, quiz });
  return (
    <SharedBorderRow framed wrap orientation="horizontal" className="course-board-choices">
      <ToggleGroup kind="single" semantics="radio" wrap aria-label={text("course.leaderboard.period")} items={periods} value={board.period} onValueChange={(period) => session.chooseBoard({ ...board, period: period as LeaderboardPeriod })} />
      {mobile ? (
        <SharedBorderRowCell className="course-board-topic gap-single">
          <label htmlFor={topic} className="shrink-0">{text("course.board.topic")}</label>
          <select id={topic} className="course-select min-w-0 flex-1" value={board.quiz ?? EVERY_QUIZ} onChange={(event) => choose(event.target.value)}>
            {topics.map((entry) => (
              <option key={entry.value} value={entry.value}>{entry.text}</option>
            ))}
          </select>
        </SharedBorderRowCell>
      ) : (
        <Scrollable orientation="horizontal" data-shared-border-cell="" data-course-scroll-fade="" className="course-board-topics w-auto min-w-0 flex-1" viewportClassName="w-max min-w-full">
          <ToggleGroup kind="single" semantics="radio" aria-label={text("course.board.topic")} items={topics} value={board.quiz ?? EVERY_QUIZ} onValueChange={choose} />
        </Scrollable>
      )}
      {props.updated === null || props.updated === undefined ? null : <SharedBorderRowCell className="course-board-updated">{props.updated}</SharedBorderRowCell>}
    </SharedBorderRow>
  );
}

/** 🔘️ The heading of a column: a button that puts the table in its order, and the other way round when chosen again. */
function SortHeading(props: { readonly column: LeaderboardColumn; readonly sort: LeaderboardSort; readonly onSort: (key: LeaderboardKey) => void; readonly text: CourseText; readonly className?: string }): ReactElement {
  const { column, sort } = props;
  const chosen = sort.key === column.key;
  return (
    <th {...TABLE.column} data-kind={columnKind(column.key)} aria-sort={chosen ? sort.direction : undefined} className={props.className}>
      <button type="button" className="course-sort-heading" onClick={() => props.onSort(column.key)} title={props.text("course.leaderboard.sort", { column: column.label })}>
        {column.label}
        <Icon icon={!chosen ? "chevrons-up-down" : sort.direction === "ascending" ? "chevron-up" : "chevron-down"} size="small" className={cn("shrink-0", !chosen && "text-muted-foreground")} />
      </button>
    </th>
  );
}

/** 🕰️ Where the standings shown come from: the time the proctor's answer last changed here — or, for a leaderboard the
 * device made up by itself while the proctor was away, that it holds this device alone. */
function Updated(props: { readonly board: HeldLeaderboard; readonly text: CourseText; readonly locale: CourseLocale; readonly long?: boolean }): ReactElement {
  const { board, text } = props;
  const time = props.long ? formatInstant(board.at, props.locale) : formatClock(board.at, props.locale);
  return (
    <span data-board-local={board.local ? "" : undefined} className="course-updated">
      {board.local ? text("course.leaderboard.local") : text("course.leaderboard.updated", { time })}
    </span>
  );
}

function Gap(props: { readonly span: number }): ReactElement {
  return (
    <tr aria-hidden="true">
      <td colSpan={props.span} data-cell="note" className="course-gap-cell">
        ⋯
      </td>
    </tr>
  );
}

/** 🙋️ The mark of the learner's own row: the tag "You". */
function You(props: { readonly text: CourseText }): ReactElement {
  return <Tag className="course-you">{props.text("course.results.you")}</Tag>;
}

/** 🏅️ The best 3 rows and the own row of the chosen leaderboard as the rows of the overview's tile: rank, name and points; the own row is a fourth line in the accent tint. */
function TopRows(props: { readonly top: readonly LeaderboardRow[]; readonly own: LeaderboardRow | undefined; readonly mine: string | undefined; readonly total: number; readonly name: (row: LeaderboardRow) => string; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { top, own, mine, name, text, locale } = props;
  return (
    <SharedBorderRow as="ol" orientation="vertical" framed={false} aria-label={text("course.leaderboard.topCaption")} className="course-board-top">
      {top.map((row) => (
        <SharedBorderRowCell as="li" key={row.tag} data-active={row.tag === mine ? "true" : undefined} data-me={row.tag === mine ? "" : undefined} className="course-board-line">
          <span className="course-num course-board-rank">{row.rank}</span>
          <span className="course-board-name">{name(row)}</span>
          <span className="course-num">{formatPoints(row.total, locale)}</span>
        </SharedBorderRowCell>
      ))}
      {own === undefined ? null : (
        <SharedBorderRowCell as="li" data-active="true" data-me="" className="course-board-line course-board-own">
          <span className="course-board-name">{text("course.results.you")}: {text("course.home.rank", { rank: own.rank, total: props.total })}</span>
          <span className="course-num">{formatPoints(own.total, locale)}</span>
        </SharedBorderRowCell>
      )}
    </SharedBorderRow>
  );
}

/** 💳️ The leaderboard tile of the overview: the best three of the chosen leaderboard with their points and, for a
 * signed-in learner ranked lower, a fourth line with the own rank; its title opens the leaderboard page (`#board`). */
export function LeaderboardCard(props: { readonly session: CourseSession; readonly state: CourseState; readonly text: CourseText; readonly locale: CourseLocale; readonly revealed: boolean; readonly onOpen: () => void }): ReactElement {
  const { state, text, locale, revealed, onOpen } = props;
  const id = useId();
  const board = shownLeaderboard(state);
  const mine = usePresenceFollow().following ?? (state.learner === undefined ? undefined : learnerTag(state.learner.id));
  const { top, own } = boardExcerpt(board?.board ?? { rows: [] }, mine, 3);
  const named = ownRow(board?.board ?? { rows: [] }, mine);
  const name = (row: LeaderboardRow): string => learnerName(row.identity, row.tag, text);
  return (
    <CourseCard
      id={id}
      card="board"
      anchor={PRESENCE_ANCHORS.home("board")}
      href={`#${HOME_PAGES.leaderboard}`}
      onOpen={onOpen}
      revealed={revealed}
      icon="list-ordered"
      title={text("course.leaderboard.title")}
      status={board === undefined ? undefined : <Updated board={board} text={text} locale={locale} />}
      span="wide"
    >
      {board === undefined ? (
        <p {...CELL} className="course-block-caption course-pad-cell m-0">{text("course.app.fetching")}</p>
      ) : top.length === 0 ? (
        <p {...CELL} className="course-block-caption course-pad-cell m-0">{text(state.board.period === "all-time" && state.board.quiz === undefined ? "course.leaderboard.empty" : "course.leaderboard.emptyScope")}</p>
      ) : (
        <TopRows top={top} own={own ?? (named !== undefined && !top.some((row) => row.tag === named.tag) ? named : undefined)} mine={mine} total={board.board.learners} name={name} text={text} locale={locale} />
      )}
    </CourseCard>
  );
}

function PageRow(props: { readonly row: LeaderboardRow; readonly mine: boolean; readonly state: CourseState; readonly bests: boolean; readonly compact: boolean; readonly span: number; readonly online: number | undefined; readonly text: CourseText; readonly locale: CourseLocale }): ReactElement {
  const { row, mine, state, online, compact, text, locale } = props;
  const detail = useId();
  const [open, setOpen] = useState(false);
  const badgeLabel = (id: string): string => {
    const badge = state.course?.badges.find((candidate) => candidate.id === id);
    return badge === undefined ? id : `${textPresentation(badge.emoji)} ${localized(badge.label, locale)}`;
  };
  const quizzes = props.bests ? (state.course?.quizzes ?? []) : [];
  const name = (
    <span className="course-board-learner">
      {learnerName(row.identity, row.tag, text)}
      {mine ? <> <You text={text} /></> : null}
      {online === undefined ? null : <OnlineMark colour={online} text={text} />}
    </span>
  );
  if (compact)
    return (
      <>
        <tr {...TABLE.row} className={mine ? "course-me" : undefined} aria-current={mine ? "true" : undefined}>
          <td {...TABLE.cell} data-cell="lead" data-kind="rank" className={NUMBER}>{row.rank}</td>
          <th {...TABLE.name} data-cell="name" data-kind="name" className="course-name">
            <button type="button" className="course-board-toggle" title={text("course.board.details")} aria-expanded={open} aria-controls={detail} onClick={() => setOpen(!open)}>
              {name}
              <Icon icon={open ? "chevron-up" : "chevron-down"} size="small" />
            </button>
          </th>
          <td {...TABLE.cell} data-cell="lead" data-kind="number" className={cn(NUMBER, "course-board-total")}>{formatPoints(row.total, locale)}</td>
          <td {...TABLE.cell} data-label={text("course.leaderboard.badges")} data-kind="number" className={NUMBER}>{row.badges.length}</td>
        </tr>
        <tr {...TABLE.row} id={detail} hidden={!open} className={mine ? "course-me course-detail-row" : "course-detail-row"}>
          <td {...TABLE.cell} colSpan={props.span}>
              <dl className="course-detail-list">
                {quizzes.map((quiz) => {
                  const best = row.best[quiz.id];
                  return (
                    <div key={quiz.id}>
                      <dt>{localized(quiz.title, locale)}</dt>
                      <dd>{best === undefined ? <Missing label={text("course.leaderboard.noBest")} /> : text("course.leaderboard.best", { points: formatPoints(best.points, locale), challenge: text(CHALLENGE_LABELS[best.challenge]) })}</dd>
                    </div>
                  );
                })}
                <div><dt>{text("course.leaderboard.badges")}</dt><dd>{row.badges.length === 0 ? <Missing label={text("course.leaderboard.noBest")} /> : row.badges.map(badgeLabel).join(", ")}</dd></div>
                <div><dt>{text("course.leaderboard.runs")}</dt><dd className={NUMBER}>{row.runs}</dd></div>
                <div><dt>{text("course.leaderboard.lastActivity")}</dt><dd>{formatInstant(row.lastActivity, locale)}</dd></div>
              </dl>
          </td>
        </tr>
      </>
    );
  return (
    <tr {...TABLE.row} className={mine ? "course-me" : undefined} aria-current={mine ? "true" : undefined}>
      <td {...TABLE.cell} data-cell="lead" className={NUMBER}>
        {row.rank}
      </td>
      <th {...TABLE.name} data-cell="name" className="course-name">
        {name}
      </th>
      <td {...TABLE.cell} data-cell="lead" className={cn(NUMBER, "course-board-total")}>
        {formatPoints(row.total, locale)}
      </td>
      {quizzes.map((quiz) => {
        const best = row.best[quiz.id];
        return (
          <td key={quiz.id} {...TABLE.cell} data-label={localized(quiz.title, locale)} className={NUMBER}>
            {best === undefined ? <Missing label={text("course.leaderboard.noBest")} /> : text("course.leaderboard.best", { points: formatPoints(best.points, locale), challenge: text(CHALLENGE_LABELS[best.challenge]) })}
          </td>
        );
      })}
      <td {...TABLE.cell} data-label={text("course.leaderboard.badges")}>
        <span className="course-nowrap tabular-nums">{row.badges.length}</span>
        {row.badges.length === 0 ? null : <span className="course-badge-names"> {row.badges.map(badgeLabel).join(", ")}</span>}
      </td>
      <td {...TABLE.cell} data-label={text("course.leaderboard.runs")} className={NUMBER}>
        {row.runs}
      </td>
      <td {...TABLE.cell} data-label={text("course.leaderboard.lastActivity")} className="course-nowrap">
        {formatInstant(row.lastActivity, locale)}
      </td>
    </tr>
  );
}

/** 📃️ The leaderboard page behind the tile: the choice of the period and the category, then the chosen leaderboard —
 * what it counts, the number of ranked learners, the top learners in one table that sorts by the column heading chosen
 * last, the own row below it when it ranks lower — kept up to date by home's polling, with the others on this page
 * inside it. Where the room is a phone's the table has four columns that fit its width, its headings stay under the page's
 * chrome as the page scrolls, and the rest of a learner's row is a disclosure under it. A column the chosen leaderboard does not show orders nothing: the table is by rank then. */
export function LeaderboardPage(props: { readonly session: CourseSession; readonly state: CourseState; readonly text: CourseText; readonly locale: CourseLocale; readonly view: PaneView }): ReactElement {
  const { session, state, text, locale, view } = props;
  const scope = useId();
  const compact = useMeasuredDevice() === "mobile";
  const [chosen, setSort] = useState<LeaderboardSort>(RANK_ORDER);
  const follow = usePresenceFollow();
  const presented = (follow.following === undefined ? chosen : follow.presentation?.sort ?? RANK_ORDER) as LeaderboardSort;
  const mine = usePresenceFollow().following ?? (state.learner === undefined ? undefined : learnerTag(state.learner.id));
  const name = (row: LeaderboardRow): string => learnerName(row.identity, row.tag, text);
  const board = shownLeaderboard(state);
  const all = leaderboardColumns(state.course, text, locale, state.board.quiz);
  const shown = compact ? phoneColumns(all) : all;
  const sort = shown.some((column) => column.key === presented.key) ? presented : RANK_ORDER;
  const { colours } = usePresenceView();
  const rows = board?.board.rows ?? [];
  const own = board === undefined ? undefined : ownRow(board.board, mine);
  const apart = own !== undefined && !rows.some((row) => row.tag === own.tag) ? own : undefined;
  const counted = board?.board.window;
  const bests = state.board.quiz === undefined;
  const onSort = (key: LeaderboardKey): void => {
    const next = nextSort(sort, key);
    setSort(next);
    follow.onSort(next);
  };

  return (
    <PageFrame page={HOME_PAGES.leaderboard}>
      <div data-card="leaderboard" data-presence-anchor={PRESENCE_ANCHORS.leaderboard}>
        <PageHeader id={`${scope}-title`} icon="list-ordered" title={text("course.leaderboard.title")} caption={text("course.leaderboard.caption")} />
      </div>
      <BoardChoices session={session} state={state} text={text} locale={locale} updated={board === undefined ? null : <Updated board={board} text={text} locale={locale} long />} />
      {counted === undefined ? null : (
        <p data-board-window="" className="course-block-caption">
          {text("course.leaderboard.window", { from: formatInstant(counted.from, locale), until: formatInstant(counted.until, locale) })}
        </p>
      )}
      {board === undefined ? (
        <p role={view.opened ? "status" : undefined} className="course-block-caption">
          {text("course.app.fetching")}
        </p>
      ) : rows.length === 0 ? (
        <div data-board-empty="">
          <EmptyState icon="list-ordered" title={text(state.board.period === "all-time" && bests ? "course.leaderboard.empty" : "course.leaderboard.emptyScope")} action={<BodyButton icon="list" onClick={() => session.open({ screen: "home", page: HOME_PAGES.quizzes })}>{text("course.board.toQuizzes")}</BodyButton>} />
        </div>
      ) : (
        <Block id={`${scope}-table`} title={<span data-board-count=""><span>{text("course.leaderboard.learners", { count: board.board.learners })}</span>{board.board.learners > rows.length ? <span className="course-block-caption">{text("course.leaderboard.shown", { count: rows.length })}</span> : null}</span>} icon="users" flush data-block="board">
          <p id={`${scope}-description`} className="sr-only">{text("course.leaderboard.caption")}</p>
          <Scrollable orientation="both" data-board-table="" role="region" aria-labelledby={`${scope}-title`} aria-describedby={`${scope}-description`} tabIndex={compact ? undefined : 0} data-compact={compact ? "" : undefined} data-course-scroll-fade={compact ? undefined : ""} className="course-table-scroll" viewportClassName={compact ? "w-full" : "w-max min-w-full"}>
            <table {...TABLE.table} data-head="sort" data-compact={compact ? "" : undefined} className="course-table" aria-labelledby={`${scope}-title`} aria-describedby={`${scope}-description`}>
              <thead {...TABLE.group}>
                <tr {...TABLE.row}>
                  {shown.map((column) => (
                    <SortHeading key={column.key} column={column} sort={sort} onSort={onSort} text={text} className="course-nowrap" />
                  ))}
                </tr>
              </thead>
              <tbody {...TABLE.group}>
                {sortLeaderboard(rows, sort, name, locale).map((row) => (
                  <PageRow key={row.tag} row={row} mine={row.tag === mine} state={state} bests={bests} compact={compact} span={shown.length} online={colours.get(row.tag)} text={text} locale={locale} />
                ))}
              </tbody>
              {apart === undefined ? null : (
                <tbody {...TABLE.group} data-board-own="">
                  <Gap span={shown.length} />
                  <tr {...TABLE.row}>
                    <th role="rowheader" scope="rowgroup" colSpan={shown.length} data-cell="note" className="course-own-head">
                      {text("course.leaderboard.own")}
                    </th>
                  </tr>
                  <PageRow row={apart} mine state={state} bests={bests} compact={compact} span={shown.length} online={colours.get(apart.tag)} text={text} locale={locale} />
                </tbody>
              )}
            </table>
          </Scrollable>
        </Block>
      )}
      {rows.length === 0 ? null : <p className="course-block-caption">{text("course.leaderboard.forFun")}</p>}
    </PageFrame>
  );
}
