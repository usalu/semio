/** 🌲️ Home groups general pages, quiz topics and individual quizzes into nested overviews. Every overview is a title chip and one grid of `OverviewCard`s that touch (no gap; one column on a phone, two on a tablet, three from laptops, rows sized by their content); a tile opens its full page or another grid. A single page address derives every opened ancestor. A page that is open shows its neighbours in reading order as the footer chips of its frame. Only the deepest active grid handles input.
 * @see ./🗺️pages/🟦️.ts — course-derived page hierarchy
 * @see ./🧭️pager/🟦️.tsx — the neighbours of an open page
 * @see ../🚏️navigation/🟦️.tsx — history and parent navigation
 */
import { AssignmentCardView, AssignmentPage, AssignmentsPreview } from "../📝️assignments/🟦️.tsx";
import { ClipCardView, ClipPage, ClipsPreview } from "../🎬️clips/🟦️.tsx";
import { AccessGate, clientAccess, releaseDate, useReleaseClock } from "../🔓️access/🟦️.tsx";
import { createContext, useCallback, useContext, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, type ReactElement, type ReactNode } from "react";
import { courseRelease, type CourseView } from "@semio-tech/course";
import { Icon, LayeredOverview, cn, overviewCardChipClass, useCardInterlock, UI_MOBILE_MAX_WIDTH_PX, UI_TABLET_MAX_WIDTH_PX, useMediaQuery, type IconName, type LayeredCardState, type LayeredCell, type LayeredMode, type LayeredPane } from "@semio-tech/ui-react/chrome";
import { titled, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { failureProblem, thrownProblem } from "../🪪️identity/🟦️.tsx";
import { LEADERBOARD_POLL_MS, LeaderboardCard, LeaderboardPage, usePolling } from "../🏆️leaderboard/🟦️.tsx";
import { BadgesCard, BadgesPage } from "../🏅️badges/🟦️.tsx";
import { challengeOf, textScale, withChallenge, type CoursePreferences } from "../🎛️preferences/🟦️.tsx";
import { PreferencesCard, PreferencesPage } from "../🎛️preferences/🪟️panel/🟦️.tsx";
import { LearnerCard, LearnerPage } from "../📇️profile/🟦️.tsx";
import { QuizCardView, QuizPage, type Act } from "../📖️quiz-page/🟦️.tsx";
import { BodyButton, EmptyState, Glyph, ProgressLine, Notice, PageFrame, PageHeader, PageSiblingsContext, ProblemNote, CourseCard, type Problem } from "../🪟️chrome/🟦️.tsx";
import { containerKey, isHomeGrid, openedChild, pageLabel, pagesWithin, parentPage, previewCamera, type PreviewCamera } from "./🗺️pages/🟦️.ts";
export { addressPages, containerKey, homePages, isHomeGrid, openedChild, pageLabel, pagesWithin, parentPage, previewCamera } from "./🗺️pages/🟦️.ts";
export type { PreviewCamera } from "./🗺️pages/🟦️.ts";
import { CardPresence } from "../👥️presence/🟦️.tsx";
import { PRESENCE_ANCHORS } from "../👥️presence/👁️view/🟦️.ts";
import { usePresenceFollow } from "../👀️follow/🟦️.tsx";
import { HOME_PAGES, type CourseState } from "../🧭️session/🧮️state/🟦️.ts";
import { type CourseSession } from "../🧭️session/🟦️.ts";
import { pageSiblings, pagerNeighbours } from "./🧭️pager/🟦️.tsx";
import { QuizzesPreview, pageEmoji, pageProgress } from "./🪧️previews/🟦️.tsx";

/** 🗺️ The grid of an overview's strip: three columns or two on a tablet. */
export type HomeGrid = "desktop" | "tablet";

/** 🏡️ How the overview is laid out: the grid of its strip, and the mode of its layered overview. The tiles the learner sees are one grid in the page container at every width (a list of tiles on a phone); the strip only places the pages behind them. */
export interface HomeLayout {
  readonly grid: HomeGrid;
  readonly mode: LayeredMode;
}

/** 🔎️ The layout the matched media queries of {@link homeLayoutQueries} give: the tablet grid between the breakpoints, the desktop grid on either side of them; the overview is a `strip` of fixed tiles at every width. */
export function homeLayout(matched: { readonly narrow: boolean; readonly medium: boolean }): HomeLayout {
  const grid: HomeGrid = matched.medium && !matched.narrow ? "tablet" : "desktop";
  return { grid, mode: "strip" };
}

/** 📍️ The cell of every page on the strip, row by row in three columns on desktop or two on tablets. */
export function homeCells(pages: readonly string[], grid: HomeGrid): Readonly<Record<string, LayeredCell>> {
  const columns = grid === "desktop" ? 3 : 2;
  const cells: Record<string, LayeredCell> = {};
  let column = 0;
  let row = 0;
  for (const page of pages) {
    cells[page] = { column, row };
    column += 1;
    if (column === columns) {
      column = 0;
      row += 1;
    }
  }
  return cells;
}

/** 📐️ The media queries that choose the layout at a text `scale`: the design system's breakpoints multiplied by the scale — text 1.5 times as large leaves a viewport two thirds as wide. */
export function homeLayoutQueries(scale: number): { readonly narrow: string; readonly medium: string } {
  const narrow = Math.floor(UI_MOBILE_MAX_WIDTH_PX * scale);
  return { narrow: `(max-width: ${narrow}px)`, medium: `(min-width: ${narrow + 1}px) and (max-width: ${Math.floor(UI_TABLET_MAX_WIDTH_PX * scale)}px)` };
}

/** 🪧️ The tile of a page on the root overview that spans two columns where the layer is wide (`wide`), or both columns of a two-column grid when it stands alone in its row (`last`). */
const SPANS: { readonly [page: string]: "wide" } = { [HOME_PAGES.quizzes]: "wide", [HOME_PAGES.leaderboard]: "wide" };

/** 🫥️ The poster a pane shows while its page is not open: one transparent pixel, so a pane behind the tiles costs no animation. */
const BLANK_POSTER = "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

interface HomeProps {
  readonly introductionPage?: string;
  /** 🪪️ Whether the identity dialog is open above home: what a visitor asked for before signing in runs once it closes with a learner, and is forgotten when it closes without one. */
  readonly identifying?: boolean;
  readonly session: CourseSession;
  readonly state: CourseState;
  readonly text: CourseText;
  readonly locale: CourseLocale;
  readonly preferences: CoursePreferences;
  readonly onPreferences: (preferences: CoursePreferences) => void;
}

interface PreviewPointerBus {
  current: PreviewCamera | undefined;
  publish(camera: PreviewCamera | undefined): void;
  subscribe(listener: (camera: PreviewCamera | undefined) => void): () => void;
}

const PreviewPointerContext = createContext<PreviewPointerBus | null>(null);

/** 🖱️ One pointer shared by every nested overview. The active grid publishes it; the grids behind follow it, once per frame however many pointer events came: each follower renders its whole grid for it. */
function createPreviewPointerBus(): PreviewPointerBus {
  let current: PreviewCamera | undefined;
  let frame = 0;
  const listeners = new Set<(camera: PreviewCamera | undefined) => void>();
  return {
    get current() {
      return current;
    },
    publish(camera) {
      if (camera?.x === current?.x && camera?.y === current?.y) return;
      current = camera;
      if (frame !== 0) return;
      frame = requestAnimationFrame(() => {
        frame = 0;
        for (const listener of listeners) listener(current);
      });
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
  };
}

/** 📺️ The pointer inherited from the active grid. The publisher, and an ancestor that already has a page open, ignore it. */
function useInheritedPreview(ignore: boolean): PreviewCamera | undefined {
  const bus = useContext(PreviewPointerContext);
  const [camera, setCamera] = useState<PreviewCamera | undefined>(undefined);
  useLayoutEffect(() => {
    if (bus === null || ignore) return;
    setCamera(bus.current);
    return bus.subscribe(setCamera);
  }, [bus, ignore]);
  return ignore ? undefined : camera;
}

const ICONS: { readonly [page: string]: IconName } ={ [HOME_PAGES.learner]: "user", [HOME_PAGES.quizzes]: "layout-grid", [HOME_PAGES.assignments]: "file-text", [HOME_PAGES.clips]: "play", [HOME_PAGES.leaderboard]: "list-ordered", [HOME_PAGES.badges]: "award", [HOME_PAGES.preferences]: "settings" };



/** 🎞️ The glyph of a page in a plate: the emoji of a topic, quiz, exercise or clip, else the icon of the general page. */
function pageIcon(page: string, course: CourseView | undefined): IconName | ReactElement {
  const emoji = course === undefined ? undefined : pageEmoji(page, course);
  return emoji === undefined ? ICONS[page] ?? "layout-grid" : <Glyph emoji={emoji} />;
}

/** 🗃️ A container tile, or a topic placeholder with its own full page: the Quizze tile with its topics, the Übungen and Lernclips tiles with a preview from tablets up, a topic with how far the learner is. */
function CollectionCard(props: HomeProps & { readonly page: string; readonly at: number; readonly revealed?: boolean; readonly onOpen?: () => void; readonly open: (page: string) => void }): ReactElement {
  const { page, state, locale, text, revealed, onOpen } = props;
  const id = useId();
  const course = state.course;
  const topic = course?.topics?.find((candidate) => candidate.id === page);
  const label = pageLabel(page, state, locale, text) ?? page;
  const key = containerKey(page);
  const common = { id, card: key, anchor: PRESENCE_ANCHORS.home(key), topic: topic?.id, href: onOpen === undefined ? undefined : `#${page}`, onOpen, revealed, icon: pageIcon(page, course), title: label };
  if (course === undefined) return <CourseCard {...common} />;
  if (page === HOME_PAGES.quizzes) return <CourseCard {...common} summary={text("course.home.quizzesDescription")} preview={<QuizzesPreview state={state} locale={locale} text={text} at={props.at} open={props.open} />} />;
  if (page === HOME_PAGES.assignments) return <CourseCard {...common} summary={text("course.assignments.description")} preview={<AssignmentsPreview assignments={course.assignments ?? []} course={course} locale={locale} text={text} />} />;
  if (page === HOME_PAGES.clips) return <CourseCard {...common} summary={text("course.clips.description")} preview={<ClipsPreview clips={course.clips ?? []} locale={locale} text={text} />} />;
  const progress = pageProgress(page, course, state.learnerView?.best ?? {});
  if (progress.total === 0) return <CourseCard {...common} summary={text("course.home.comingSoon")} />;
  return <CourseCard {...common} summary={text("course.home.topicProgress", { count: progress.total, done: progress.solved })} preview={<ProgressLine value={progress.solved} max={progress.total} label={text("course.home.solvedOf", { done: progress.solved, total: progress.total })} />} />;
}

/** 🔒️ The tile of a page that is not open yet: the same tile, its title and summary at full contrast, the lock and "Locked" in the title chip and the date it opens as its footer chip; no link, no preview. */
function LockedTile(props: { readonly page: string; readonly state: CourseState; readonly locale: CourseLocale; readonly text: CourseText }): ReactElement {
  const { page, state, locale, text } = props;
  const id = useId();
  const date = state.course === undefined ? undefined : releaseDate(courseRelease(state.course, page), locale);
  const key = state.course?.quizzes.some((quiz) => quiz.id === page) ? `quiz:${page}` : containerKey(page);
  return (
    <CourseCard
      locked
      compact
      id={id}
      card={key}
      anchor={PRESENCE_ANCHORS.home(key)}
      icon={pageIcon(page, state.course)}
      title={pageLabel(page, state, locale, text) ?? page}
      status={<><Icon icon="lock" size={16} />{text("course.home.lockedTag")}</>}
      summary={text("course.access.locked")}
      footerRight={date === undefined ? undefined : <span className={cn(overviewCardChipClass, "course-card-status")}>{text("course.home.fromDate", { date })}</span>}
    />
  );
}

interface HomeOverviewProps extends HomeProps {
  readonly at: number;
  readonly container?: string;
  readonly enabled: boolean;
  readonly busy: boolean;
  readonly act: Act;
}

/** 🥪️ Each container uses the same layered overview; only the current grid handles input. */
/** 🍰️ How tall a tile of a phone's list is at least, in pixels: the tiles that start above the fold are the ones a phone shows at once, so no more than that many are mounted with the first screen. */
const PHONE_TILE_PX = 400;

/** 🍰️ How many tiles mount with each frame after the first screen. */
const TILES_PER_FRAME = 2;

/** 🍰️ How many of `count` tiles are mounted: on a phone the first screen's worth, then {@link TILES_PER_FRAME} more with every frame, so the first layout and render touch the tiles the learner sees and the rest follow one slice per frame; everywhere else all of them. */
function useMountedTiles(count: number, sliced: boolean): number {
  const [mounted, setMounted] = useState(() => Math.ceil((typeof window === "undefined" ? 0 : window.innerHeight) / PHONE_TILE_PX));
  const done = !sliced || mounted >= count;
  useEffect(() => {
    if (done) return;
    const frame = requestAnimationFrame(() => setMounted((before) => before + TILES_PER_FRAME));
    return () => cancelAnimationFrame(frame);
  }, [done, mounted]);
  return done ? count : mounted;
}

function HomeOverview(props: HomeOverviewProps): ReactElement | null {
  const { session, state, text, locale, preferences, onPreferences, container, enabled, busy, act } = props;
  const course = state.course;
  const follow = usePresenceFollow();
  const pages = useMemo(() => {
    if (course === undefined) return [];
    const within = pagesWithin(container, course);
    return [...within.filter((page) => clientAccess(course, page, props.at)), ...within.filter((page) => !clientAccess(course, page, props.at))];
  }, [course, container, props.at]);
  const queries = homeLayoutQueries(textScale(preferences.textSize));
  const narrow = useMediaQuery(queries.narrow);
  const medium = useMediaQuery(queries.medium);
  const wanted = state.step.screen === "home" ? state.step.page : undefined;
  const selected = wanted !== undefined && pageLabel(wanted, state, locale, text) !== undefined ? wanted : undefined;
  const activeContainer = course === undefined || isHomeGrid(selected, course) ? selected : selected === undefined ? undefined : parentPage(selected, course);
  const activeGrid = enabled && activeContainer === container;
  const interactive = activeGrid && follow.following === undefined;
  const mounted = useMountedTiles(pages.length, narrow);
  const measuredLayout = homeLayout({ narrow, medium });
  const layout = activeGrid && follow.following !== undefined ? follow.presentation?.layout ?? measuredLayout : measuredLayout;
  useEffect(() => {
    if (interactive) follow.onLayout?.(measuredLayout);
  }, [interactive, measuredLayout.grid, measuredLayout.mode, follow.onLayout]);
  const opened = enabled && course !== undefined ? openedChild(container, selected, course) : null;
  const root = useRef<HTMLDivElement>(null);
  const [overlay, setOverlay] = useState<HTMLElement | null>(null);
  useLayoutEffect(() => setOverlay(root.current?.querySelector<HTMLElement>(":scope > [data-layered-overview] > [data-layered-overlay]") ?? null));
  useCardInterlock(overlay);
  const previous = useRef({ opened, interactive: container === undefined && interactive });
  useLayoutEffect(() => {
    const before = previous.current;
    previous.current = { opened, interactive };
    if (!interactive) return;
    if (opened === null && before.opened !== null) {
      root.current?.querySelector<HTMLElement>(`:scope > [data-layered-overview] > [data-layered-overlay] [data-layered-card="${before.opened}"] a[href]`)?.focus({ preventScroll: true });
    } else if (!before.interactive && opened === null) root.current?.querySelector<HTMLElement>(":scope > [data-layered-overview] > [data-layered-overlay]")?.focus({ preventScroll: true });
  }, [opened, interactive]);
  const introduced = props.introductionPage;
  useEffect(() => {
    if (introduced === undefined || !activeGrid || opened !== null) return;
    root.current?.querySelector<HTMLElement>(`[data-layered-card="${introduced}"] .course-tile`)?.scrollIntoView({ block: "center", behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
  }, [introduced, activeGrid, opened]);
  useEffect(() => {
    if (!interactive || opened !== null || container === undefined || course === undefined) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      event.preventDefault();
      const page = parentPage(container, course);
      session.open(page === undefined ? { screen: "home" } : { screen: "home", page });
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [interactive, opened, container, course, session]);
  const previewPointer = useContext(PreviewPointerContext);
  const followedCamera = activeGrid && follow.following !== undefined ? follow.presentation?.camera : undefined;
  const inheritedCamera = useInheritedPreview(activeGrid || opened !== null);
  const camera = previewCamera(activeGrid, followedCamera, inheritedCamera);
  useLayoutEffect(() => {
    if (previewPointer === null || !activeGrid || follow.following === undefined) return;
    previewPointer.publish(followedCamera);
  }, [previewPointer, activeGrid, follow.following, followedCamera]);
  if (course === undefined) return null;
  const common = { session, state, text, locale };
  const openPage = (page: string): void => session.open({ screen: "home", page });
  const reachable = (page: string): boolean => clientAccess(course, page, props.at);
  const panes: readonly LayeredPane[] = pages.map((page) => {
    const label = pageLabel(page, state, locale, text) ?? page;
    return {
      id: page,
      label,
      shortLabel: pageLabel(page, state, locale, text, true) ?? label,
      icon: ICONS[page],
      poster: BLANK_POSTER,
      render: (pane) => {
        if (!pane.opened) return null;
        const content = (): ReactNode => {
          if (isHomeGrid(page, course)) return <HomeOverview {...props} container={page} enabled={enabled && pane.opened} />;
          const view = { opened: enabled && pane.opened, revealed: pane.revealed };
          const quiz = course.quizzes.find((candidate) => candidate.id === page);
          if (quiz !== undefined) return <QuizPage {...common} quiz={quiz} busy={busy} act={act} view={view} others={preferences.others} challenge={challengeOf(preferences, quiz.id)} onChallenge={(challenge) => onPreferences(withChallenge(preferences, quiz.id, challenge))} />;
          const assignment = course.assignments?.find((candidate) => candidate.id === page);
          if (assignment !== undefined) return <AssignmentPage assignment={assignment} session={session} locale={locale} text={text} opened={view.opened} />;
          const clip = course.clips?.find((candidate) => candidate.id === page);
          if (clip !== undefined) return <ClipPage clip={clip} session={session} locale={locale} text={text} />;
          if (course.topics?.some((topic) => topic.id === page)) return <PageFrame page={page}><PageHeader icon={pageIcon(page, course)} title={label} headingLevel={1} focusable /><EmptyState icon="clock" title={text("course.home.soon")}>{text("course.home.comingSoon")}</EmptyState></PageFrame>;
          switch (page) {
            case HOME_PAGES.learner:
              return <LearnerPage {...common} busy={busy} act={act} view={view} />;
            case HOME_PAGES.leaderboard:
              return <LeaderboardPage {...common} view={view} />;
            case HOME_PAGES.badges:
              return <BadgesPage state={state} text={text} locale={locale} view={view} />;
            default:
              return <PreferencesPage course={course.id} preferences={preferences} locale={locale} text={text} onChange={onPreferences} view={view} />;
          }
        };
        const parent = parentPage(page, course);
        const parentLabel = parent === undefined ? text("course.home.title") : pageLabel(parent, state, locale, text) ?? parent;
        const frame = reachable(page) ? undefined : <PageHeader icon={pageIcon(page, course)} title={label} headingLevel={1} focusable />;
        const back = <BodyButton icon="arrow-left" onClick={() => session.open(parent === undefined ? { screen: "home" } : { screen: "home", page: parent })}>{text("course.access.backTo", { page: parentLabel })}</BodyButton>;
        const siblings = isHomeGrid(page, course) ? null : pageSiblings(pagerNeighbours(pages, page, reachable, (sibling) => pageLabel(sibling, state, locale, text) ?? sibling), openPage, text);
        return <AccessGate course={course} page={page} at={props.at} locale={locale} text={text} frame={frame} back={back}><PageSiblingsContext.Provider value={siblings}>{content()}</PageSiblingsContext.Provider></AccessGate>;
      },
    };
  });
  const cells = homeCells(pages, layout.grid);
  const cardOf = (pane: LayeredPane, card: LayeredCardState): ReactNode => {
    const shown = { revealed: card.revealed, onOpen: card.open };
    if (!reachable(pane.id)) return <LockedTile page={pane.id} state={state} locale={locale} text={text} />;
    const onOpen = card.open;
    const quiz = course.quizzes.find((candidate) => candidate.id === pane.id);
    if (quiz !== undefined) return <QuizCardView {...common} {...shown} onOpen={onOpen} quiz={quiz} busy={busy} act={act} challenge={challengeOf(preferences, quiz.id)} />;
    const assignment = course.assignments?.find((candidate) => candidate.id === pane.id);
    if (assignment !== undefined) return <AssignmentCardView {...shown} onOpen={onOpen} assignment={assignment} locale={locale} text={text} release={releaseDate(courseRelease(course, assignment.id), locale)} />;
    const clip = course.clips?.find((candidate) => candidate.id === pane.id);
    if (clip !== undefined) return <ClipCardView {...shown} onOpen={onOpen} clip={clip} locale={locale} text={text} topic={clip.topic === undefined ? undefined : pageLabel(clip.topic, state, locale, text)} showPoster />;
    if (pane.id === HOME_PAGES.quizzes || pane.id === HOME_PAGES.assignments || pane.id === HOME_PAGES.clips || course.topics?.some((topic) => topic.id === pane.id)) return <CollectionCard {...props} page={pane.id} {...shown} onOpen={onOpen} open={openPage} />;
    switch (pane.id) {
      case HOME_PAGES.learner:
        return <LearnerCard {...common} {...shown} />;
      case HOME_PAGES.leaderboard:
        return <LeaderboardCard {...common} {...shown} />;
      case HOME_PAGES.badges:
        return <BadgesCard state={state} text={text} locale={locale} {...shown} />;
      default:
        return <PreferencesCard text={text} {...shown} />;
    }
  };
  const renderCard = (pane: LayeredPane, card: LayeredCardState): ReactNode => {
    const first = pages.find((page) => !reachable(page));
    const quiz = course.quizzes.some((candidate) => candidate.id === pane.id);
    const collection = isHomeGrid(pane.id, course);
    const key = quiz ? `quiz:${pane.id}` : collection ? containerKey(pane.id) : pane.id === HOME_PAGES.preferences ? "preferences" : pane.id;
    const contained = new Set(collection ? pagesWithin(pane.id, course).flatMap((page) => isHomeGrid(page, course) ? [page, ...pagesWithin(page, course)] : [page]) : []);
    const activity = <CardPresence anchor={PRESENCE_ANCHORS.home(key)} text={text} accepts={(place, presentation) => quiz ? place.quiz === pane.id : collection ? (place.quiz !== undefined && contained.has(place.quiz)) || (place.screen === "home" && presentation?.home !== undefined && (presentation.home === pane.id || contained.has(presentation.home))) : place.screen === (pane.id === HOME_PAGES.leaderboard ? "leaderboard" : pane.id === HOME_PAGES.preferences ? "preferences" : pane.id)} />;
    const alias = container === undefined ? `course.home.${pane.id}` : undefined;
    const label = pane.id === first ? <p className="course-grid-label sr-only">{text("course.home.soon")}</p> : null;
    const pending = pages.indexOf(pane.id) >= mounted && pane.id !== opened && pane.id !== introduced;
    return <>{label}<div data-card-grid-cell="" data-element-alias={alias} data-span={container === undefined ? SPANS[pane.id] : undefined} className="course-home-cell"><div className="course-home-card" data-tile-pending={pending ? "" : undefined}>{pending ? null : cardOf(pane, card)}{pending ? null : activity}</div></div></>;
  };
  const heading = container === undefined ? titled(course, locale).full : pageLabel(container, state, locale, text) ?? container;
  const caption = container === undefined ? text("course.home.caption") : container === HOME_PAGES.quizzes ? text("course.home.quizzesCaption") : container === HOME_PAGES.assignments ? text("course.assignments.description") : container === HOME_PAGES.clips ? text("course.clips.description") : text("course.home.topicQuizzes", { count: pages.length });
  const header = <PageHeader icon={container === undefined ? "landmark" : pageIcon(container, course)} title={heading} caption={caption} headingLevel={1} focusable />;
  return (
    <div ref={root} data-page={container} data-course-grid={container ?? "root"} data-grid-active={activeGrid ? "" : undefined} className="course-dock-host relative h-full min-h-0 w-full">
      <LayeredOverview
        panes={panes}
        cells={cells}
        renderCard={renderCard}
        overlayClassName="course-home-grid ui-scrollbar-hidden"
        header={header}
        headerClassName="course-home-header"
        mode="strip"
        routing="none"
        interactive={interactive}
        openedId={opened}
        camera={camera}
        onCameraChange={interactive ? (point) => { previewPointer?.publish(point); follow.onCamera(point); } : undefined}
        swipeId={activeGrid && follow.following !== undefined ? follow.presentation?.swipe : undefined}
        revealedId={activeGrid && follow.following !== undefined ? follow.presentation?.reveal ?? null : undefined}
        revealedBy={activeGrid && follow.following !== undefined ? follow.presentation?.revealedBy : undefined}
        pressed={activeGrid && follow.following !== undefined ? follow.presentation?.pressed ?? false : undefined}
        onPressedChange={interactive ? follow.onPressed : undefined}
        onRevealedIdChange={interactive ? (page, source) => follow.onRevealed(page ?? undefined, source ?? undefined) : undefined}
        onOpenedIdChange={(page) => (page === null || clientAccess(course, page, props.at)) && session.open(page === null ? container === undefined ? { screen: "home" } : { screen: "home", page: container } : { screen: "home", page })}
        lifecycle={{ budget: 1 }}
        reducedMotion="auto"
        labels={{
          grid: heading,
          waiting: (pane) => text("course.home.pageWaiting", { page: pane.label }),
          failed: (pane) => text("course.home.pageFailed", { page: pane.label }),
          neighbour: (pane) => pane.label,
        }}
      />
    </div>
  );
}

/** 🏠️ The home screen, with a layered grid at every level of the course's topic tree. */
export function HomeScreen(props: HomeProps): ReactElement | null {
  const { session, state, text } = props;
  const at = useReleaseClock(state.course);
  const previewPointer = useRef<PreviewPointerBus | null>(null);
  if (previewPointer.current === null) previewPointer.current = createPreviewPointerBus();
  const [pending, setPending] = useState<AbortController | undefined>(undefined);
  const [problem, setProblem] = useState<Problem | undefined>(undefined);
  const refreshLeaderboard = useCallback(() => session.refreshLeaderboard(), [session, state.learner?.id]);
  usePolling(refreshLeaderboard, LEADERBOARD_POLL_MS, true, session.revived);
  useEffect(() => () => pending?.abort(), [pending]);
  const wanted = useRef<Parameters<Act>[0] | undefined>(undefined);
  const act: Act = (run) => {
    if (state.learner === undefined) { wanted.current = run; session.open({ screen: "identity" }); return; }
    if (pending !== undefined) return;
    const controller = new AbortController();
    setProblem(undefined);
    setPending(controller);
    run(controller.signal)
      .then((failure) => failure !== undefined && setProblem(failureProblem(failure, text)))
      .catch((thrown: unknown) => setProblem(thrownProblem(thrown, controller.signal, text)))
      .finally(() => setPending((current) => (current === controller ? undefined : current)));
  };
  const signedIn = state.learner !== undefined;
  const resume = useRef(act);
  resume.current = act;
  useEffect(() => {
    if (props.identifying || wanted.current === undefined) return;
    const run = wanted.current;
    wanted.current = undefined;
    if (signedIn) resume.current(run);
  }, [props.identifying, signedIn]);
  if (state.course === undefined) return null;
  return (
    <div className="course-home flex min-h-0 flex-1 flex-col">
      {problem === undefined ? null : <ProblemNote problem={problem} text={text} band />}
      {pending === undefined ? null : (
        <div role="status" className="course-container course-home-status">
          <Notice tone="info" icon="loader-2" action={<BodyButton icon="x" onClick={() => pending.abort()}>{text("course.run.cancel")}</BodyButton>}>
            <progress aria-label={text("course.home.starting")} className="course-progress" />
            {text("course.home.starting")}
          </Notice>
        </div>
      )}
      <div data-course-scrollport="" className="relative min-h-0 flex-1">
        <PreviewPointerContext.Provider value={previewPointer.current}>
          <HomeOverview {...props} at={at} enabled busy={pending !== undefined} act={act} />
        </PreviewPointerContext.Provider>
      </div>
    </div>
  );
}
