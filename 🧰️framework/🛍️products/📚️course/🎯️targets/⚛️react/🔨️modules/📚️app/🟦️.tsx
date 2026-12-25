/** 📚️ The course application shell, without the package's task and view reexports. */
import { usePreload } from "../💤️idle-preload/🟦️.ts";
import { AccessGate, useReleaseClock, useShownCourse } from "../🔓️access/🟦️.tsx";
import { bindIntrinsicScrollport, watchScrollEdges } from "../🪟️chrome/📏️scrollport/🟦️.ts";
import { bindBars, type BarsBinding } from "./🫥️bars/🟦️.ts";
import { Component, StrictMode, Suspense, cloneElement, lazy, useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore, type ComponentProps, type ReactElement, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { presenceProfile, type PresencePreferences, type PresencePresentation } from "@semio-tech/course";
import {
  DEFAULT_UI_DRIVER,
  Navbar,
  Scrollable,
  SharedBorderRow,
  SharedBorderRowCell,
  StatusChip,
  Surface,
  UI_AVAILABLE_HEIGHT,
  UI_MOBILE_MEDIA_QUERY,
  CardStack,
  Icon,
  bootstrapElementsSurfaceChromeDocument,
  elementsSurfaceDeviceForLayout,
  navbarFillItem,
  useElementsSurfaceChrome,
  useMediaQuery,
  type IconName, type NavbarItem, sharedBorderlessBoxProps } from "@semio-tech/ui-react/chrome";
import { COURSE_LOCALES, applyLocale, courseLocaleLoaded, initialLocale, loadCourseLocales, localized, courseText, titled, type CourseLabelKey, type CourseLocale, type CourseText } from "../🌐️i18n/🟦️.ts";
import { browserStorageArea, localStore, type LocalStore, type StorageArea } from "../💾️persistence/🟦️.ts";
import { ProctorClient, proctorTransport, type ProctorConnect, type RetryTiming } from "../🛂️proctor/🟦️.ts";
import type { CourseMaterial, CourseMaterialSource } from "../🫡️deputy/🟦️.ts";
import { CourseSession } from "../🧭️session/🟦️.ts";
import { DEFAULT_BOARD, HOME_PAGES, boardKey, runAwards, shownLeaderboard, type CourseNotice, type CourseState, type CourseStep } from "../🧭️session/🧮️state/🟦️.ts";
import { type CourseConnection } from "../🧭️session/📋️session-model/🟦️.ts";
import { LOCALE_AUTONYMS, LOCALE_NAMES, LanguageChoice, effectiveIconMotion, everyLanguage, readPreferences, textScale, withPets, writePreferences, type CoursePreferences } from "../🎛️preferences/🟦️.tsx";
import { releaseFirstView } from "../🌅️first-view/🟦️.ts";
import { COURSE_LANGUAGE_ANCHOR, CourseIntroduction, loadIntroduction } from "../👋️introduction/🟦️.tsx";
import { learnerName, noticeProblem } from "../🪪️identity/🟦️.tsx";
import type { HomeScreen } from "../🏠️home/🟦️.tsx";
import { pageLabel } from "../🏠️home/🗺️pages/🟦️.ts";
import { NavigationControls, placeName, useAddress } from "../🚏️navigation/🟦️.tsx";
import type { RunScreen } from "../▶️run/🟦️.tsx";
import type { ResultsScreen } from "../🏁️results/🟦️.tsx";
import { LegalFooter, type CourseLegal } from "../⚖️legal/🟦️.tsx";
import { ClipPostersProvider, type ClipPosters } from "../🎬️clips/🖼️posters/🟦️.tsx";
import { BodyButton, CELL, CardIcon, ProblemNote, CourseCard, cn, playTappedIcons, useCourseClass, useMeasuredDevice } from "../🪟️chrome/🟦️.tsx";
import { PresenceFooter, PresenceOverlay, PresenceProvider, useDocumentVisible, usePresencePointer } from "../👥️presence/🟦️.tsx";
import { presencePlace, presenceDrafts, sheetItemLabels, type PresenceChannel } from "../👥️presence/🧭️places/🟦️.ts";
import { LazyPresence } from "../👥️presence/🧳️lazy/🟦️.ts";
import { presenceSelf, presenceView } from "../👥️presence/👁️view/🟦️.ts";
import { type PresenceConnect } from "../👥️presence/🔌️socket/🟦️.ts";
import { FollowProvider, followedPreferences, followedCourseState, observerSession, publicPresenceRun, useFollow, usePresenceCapture, CameraRelay, usePresenceViewport } from "../👀️follow/🟦️.tsx";
import { PetsSwitch, usePetsLane, CoursePets, CoursePetsProvider, effectivePetMode, switchedPets, type CoursePetsSource } from "../🐾️pets/🟦️.tsx";
import { currentDevicePower, subscribeDevicePower, watchDevicePower } from "../🔋️power/🟦️.ts";
import { loadBounded, useBoundedLoad } from "./📥️bounded-load/🟦️.ts";
import { LoadFallback } from "./🛟️load-fallback/🟦️.tsx";
import { BarCell } from "./🔘️cells/🟦️.tsx";
import "../../🎨️.css";

//#region 📚️App
/** ⚙️ What a course site passes in: the proctor base URL (`""` is the site's own origin), the course id as tenant, the
 * site's material (the course and its quizzes: with it the course shows at once and the device decides by itself
 * while the proctor is away; handed in as a {@link CourseMaterialSource} it is fetched while the client already shows,
 * and the device decides by itself from the moment it has arrived), the site's logo URL for the navbar, the site's legal pages for the footer
 * and the site's pets (where its menagerie comes from; fetched only for a learner who wants pets) and the site's posters (the
 * built URLs or a loader for the posters shown on clip pages) and the site's own language (a BCP 47 tag: what the client speaks
 * until its learner chooses another; without one the browser's list preselects). The optional seams
 * replace the network, the presence sockets, the storage, the browser's language list and the retry timing. */
export interface CourseOptions {
  readonly proctor: string;
  readonly tenant: string;
  readonly material?: CourseMaterial | CourseMaterialSource;
  readonly logo?: string;
  readonly legal?: CourseLegal;
  readonly pets?: CoursePetsSource;
  readonly posters?: ClipPosters | (() => Promise<ClipPosters>);
  readonly language?: string;
  readonly transport?: ProctorConnect;
  readonly presence?: PresenceConnect;
  readonly storage?: StorageArea;
  readonly languages?: readonly string[];
  readonly timing?: RetryTiming;
}

function browserLanguages(): readonly string[] {
  if (typeof navigator === "undefined") return [];
  return navigator.languages !== undefined && navigator.languages.length > 0 ? navigator.languages : [navigator.language];
}

/** 🚥️ How urgent the state of the connection is: all saved, something under way, or answers cannot leave the device. */
export type ConnectionTone = "calm" | "busy" | "alert";

/** 📶️ One sentence about the connection before it is put into a language: its key and the values it carries. */
interface ConnectionSentence {
  readonly key: CourseLabelKey;
  readonly values?: Readonly<Record<string, number>>;
}

/** 🚧️ Whether the proctor cannot take anything from this client: it does not answer, or it speaks another contract. */
function away(connection: CourseConnection): boolean {
  return connection.reachability === "unreachable" || connection.reachability === "incompatible";
}

/** 🔌️ The state of the connection as the indicator shows it: connecting until the proctor first answers, then saved,
 * saving, a busy proctor (it answers, but asks to slow down), a page older than the proctor's contract (kept on the
 * device until it is reloaded), or answers held on the device while the proctor does not answer or speaks an older or
 * foreign contract — where a deputy decides meanwhile, everything is saved there. */
export function connectionState(connection: CourseConnection): ConnectionSentence & { readonly tone: ConnectionTone } {
  if (!connection.online) return { key: "course.connection.offline", tone: "alert" };
  if (connection.reachability === "incompatible" && connection.contract === "newer") return { key: "course.connection.outdated", tone: "alert" };
  if (away(connection) && connection.deputy) return connection.pending > 0 ? { key: "course.connection.localWaiting", values: { waiting: connection.pending }, tone: "alert" } : { key: "course.connection.local", tone: "alert" };
  if (away(connection)) return connection.pending > 0 ? { key: "course.connection.reconnectingWaiting", values: { waiting: connection.pending }, tone: "alert" } : { key: "course.connection.reconnecting", tone: "alert" };
  if (connection.reachability === "throttled") return { key: "course.connection.throttled", tone: "busy" };
  if (connection.pending > 0) return { key: "course.connection.saving", values: { waiting: connection.pending }, tone: "busy" };
  if (connection.reachability === "unknown") return { key: "course.connection.connecting", tone: "busy" };
  return { key: "course.connection.saved", tone: "calm" };
}

/** 📨️ What the connection indicator says and how urgently. */
export function connectionMessage(connection: CourseConnection, text: CourseText): { readonly message: string; readonly tone: ConnectionTone } {
  const state = connectionState(connection);
  return { message: text(state.key, state.values), tone: state.tone };
}

/** ⏳️ What a screen whose data has not arrived yet says: connecting, unreachable (with a retry), out of date (with a
 * reload), busy (the client retries by itself and offers no button to ask a busy proctor even more often), refused, or
 * loading. A screen whose code could not be fetched after several tries — a redeploy replaced it — says a new version is
 * available and offers the reload, whatever the connection says. */
export function waitingMessage(connection: CourseConnection, notice: CourseNotice | undefined, text: CourseText, screenFailed = false): { readonly message: string; readonly retry: boolean; readonly reload?: true } {
  if (screenFailed) return { message: text("course.app.updated"), retry: false, reload: true };
  if (!connection.online) return { message: text("course.connection.offline"), retry: true };
  if (connection.reachability === "incompatible" && connection.contract === "newer") return { message: text("course.app.outdated"), retry: false, reload: true };
  if (away(connection)) return { message: text("course.app.unreachable"), retry: true };
  if (connection.reachability === "throttled") return { message: text("course.app.busy"), retry: false };
  if (connection.reachability === "unknown") return { message: text("course.connection.connecting"), retry: false };
  if (notice?.kind === "refused") return { message: text("course.app.failed"), retry: true };
  return { message: text("course.app.fetching"), retry: false };
}

/** ⏳️ The screen while the course has not arrived: an empty state inside its own container, with the sentence of what is happening, a primary button to try again or to reload where that helps and, while a deputy decides on this device, the note that answers are kept here and sent once the server is back. */
function Waiting(props: { readonly connection: CourseConnection; readonly notice: CourseNotice | undefined; readonly text: CourseText; readonly screenFailed: boolean; readonly onRetry: () => void }): ReactElement {
  const { connection, notice, text, screenFailed, onRetry } = props;
  const waiting = waitingMessage(connection, notice, text, screenFailed);
  return (
    <div aria-busy="true" className="course-waiting min-w-0">
      <CourseCard flush id="course-waiting" card="waiting" headingLevel={1} focusableHeading icon={<CardIcon icon="info" />} title={text("course.app.loading")}>
        <SharedBorderRow as="div" framed={false} orientation="vertical" className="course-waiting-body">
          <SharedBorderRowCell role="status" className="gap-single py-double"><Icon icon={connection.online ? "clock" : "link-2-off"} size="large" />{waiting.message}</SharedBorderRowCell>
          {connection.deputy ? <SharedBorderRowCell className="py-double text-muted-foreground">{text("course.connection.local")}</SharedBorderRowCell> : null}
          {waiting.retry ? <BodyButton icon="rotate-cw" primary onClick={onRetry}>{text("course.app.retry")}</BodyButton> : null}
          {waiting.reload ? <BodyButton icon="rotate-cw" primary onClick={reloadPage}>{text("course.app.reload")}</BodyButton> : null}
        </SharedBorderRow>
      </CourseCard>
    </div>
  );
}

/** 🔄️ Loads the page anew: a page older than the proctor's contract gets the current one. */
function reloadPage(): void {
  window.location.reload();
}

/** 🧯️ One screen that may fail to render: a screen that throws shows what happened instead — the rest of the client
 * stays — with a way to show it again and a reload. Everything the learner did lives in the session, so nothing is lost;
 * the next screen starts afresh. */
export class ScreenBoundary extends Component<{ readonly text: CourseText; readonly children: ReactNode }, { readonly error: Error | undefined }> {
  override state: { readonly error: Error | undefined } = { error: undefined };

  static getDerivedStateFromError(error: unknown): { readonly error: Error } {
    return { error: error instanceof Error ? error : new Error(String(error)) };
  }

  override render(): ReactNode {
    const { text, children } = this.props;
    const { error } = this.state;
    if (error === undefined) return children;
    return (
      <Page>
        <ProblemNote problem={{ message: text("course.app.crashed"), detail: error.message }} text={text} id="course-crashed">
          <BodyButton icon="rotate-cw" onClick={() => this.setState({ error: undefined })}>{text("course.app.retry")}</BodyButton>
          <BodyButton icon="rotate-cw" onClick={reloadPage}>{text("course.app.reload")}</BodyButton>
        </ProblemNote>
      </Page>
    );
  }
}

function stepKey(step: CourseStep): string {
  return step.screen === "run" || step.screen === "results" ? `${step.screen}:${step.run}` : "home";
}

function screenTitle(state: CourseState, locale: CourseLocale, text: CourseText): string {
  const { step, course } = state;
  if (step.screen === "introduction") return course === undefined ? text("course.app.loading") : localized(course.introduction.title, locale);
  if (step.screen === "identity") return text("course.identity.title");
  if (step.screen !== "home") return placeName(step, state, locale, text) ?? text("course.app.loading");
  if (course === undefined) return text("course.app.loading");
  return (step.page === undefined ? undefined : pageLabel(step.page, state, locale, text)) ?? text("course.home.title");
}

/** 🏷️ The title of the document: what the screen shows, then the course's title, in `locale` — the loading text
 * until the course arrived; without a locale the word for language in every offered language, as the chooser shows. */
export function documentTitle(state: CourseState, locale: CourseLocale | undefined): string {
  if (locale === undefined) return everyLanguage("course.preferences.language");
  const screen = screenTitle(state, locale, courseText(locale));
  const site = state.course === undefined ? undefined : titled(state.course, locale).full;
  return site === undefined || site === screen ? screen : `${screen} · ${site}`;
}

let bandObserver: ResizeObserver | null = null;

/** 📏️ Ref of the client's root: publishes the heights of its navbar and its footer as `--course-band-top` and `--course-band-bottom` and keeps them current, so the main area runs beneath both glass bands and its scrollers keep their content clear of them at rest. */
function publishBandHeights(root: HTMLDivElement | null): void {
  bandObserver?.disconnect();
  bandObserver = null;
  if (root === null || typeof ResizeObserver === "undefined") return;
  const bands = [["--course-band-top", root.querySelector<HTMLElement>(":scope > header")], ["--course-band-bottom", root.querySelector<HTMLElement>(":scope > footer")]] as const;
  const publish = (): void => { for (const [name, band] of bands) root.style.setProperty(name, `${band?.getBoundingClientRect().height ?? 0}px`); };
  bandObserver = new ResizeObserver(publish);
  for (const [, band] of bands) if (band) bandObserver.observe(band);
  publish();
}

/** 🖼️ A screen other than home: it scrolls on its own and its cards are as wide as the client, so their edges are the client's; running text keeps its reading width inside its card. */
function Page(props: { readonly children: ReactNode }): ReactElement {
  return (
    <Scrollable className="flex-1 overscroll-contain" viewportClassName="course-page-scroll">
      <CardStack className="course-page">
        {props.children}
      </CardStack>
    </Scrollable>
  );
}

/** 💤️ Independently loaded home, run and results screens. */
interface CourseScreens {
  readonly HomeScreen?: typeof HomeScreen;
  readonly RunScreen?: typeof RunScreen;
  readonly ResultsScreen?: typeof ResultsScreen;
}

/** 🗺️ The independently loaded module needed for the current screen. */
export function courseScreen(screen: CourseStep["screen"]): keyof CourseScreens {
  return screen === "run" ? "RunScreen" : screen === "results" ? "ResultsScreen" : "HomeScreen";
}

const loadIdentityScreen = () => import("../🪪️identity/🧾️screen/🟦️.tsx");
const IdentityScreen = lazy(() => loadIdentityScreen().then(({ IdentityScreen }) => ({ default: IdentityScreen })));

function loadCourseScreen(screen: keyof CourseScreens): Promise<CourseScreens> {
  switch (screen) {
    case "HomeScreen": return import("../🏠️home/🟦️.tsx").then(module => ({ HomeScreen: module.HomeScreen }));
    case "RunScreen": return import("../▶️run/🟦️.tsx").then(module => ({ RunScreen: module.RunScreen }));
    case "ResultsScreen": return import("../🏁️results/🟦️.tsx").then(module => ({ ResultsScreen: module.ResultsScreen }));
  }
}

/** 📦️ What the home screen wishes to have loaded while it rests: the screens a quiz leads to, so that starting one does not compile them. A load that fails is of no concern here; opening the screen tries again. */
const PRELOADED_SCREENS: readonly (() => void)[] = (["RunScreen", "ResultsScreen"] as const).map((screen) => () => void loadCourseScreen(screen).catch(() => undefined)).concat(() => void loadIdentityScreen().catch(() => undefined));

/** 📥️ Loads the current screen with cancellation and retry during brief connection shortages; a chunk that stays missing
 * (a redeploy replaced it) is given up on, and `failed` says so. */
function useCourseScreens(screen: keyof CourseScreens, timing: RetryTiming | undefined): { readonly screens: CourseScreens; readonly failed: boolean } {
  const [screens, setScreens] = useState<CourseScreens>({});
  const { failed } = useBoundedLoad(screens[screen] === undefined, screen, () => loadCourseScreen(screen), (loaded) => setScreens((current) => ({ ...current, ...loaded })), timing);
  return { screens, failed };
}

function Screen(props: {
  readonly session: CourseSession;
  readonly state: CourseState;
  readonly connection: CourseConnection;
  readonly text: CourseText;
  readonly locale: CourseLocale;
  readonly preferences: CoursePreferences;
  readonly onPreferences: (preferences: CoursePreferences) => void;
  readonly readOnly?: boolean;
  readonly timing?: RetryTiming;
  readonly logo?: string;
}): ReactElement {
  const { session, state, connection, text, locale, preferences, onPreferences } = props;
  const step = state.step;
  const at = useReleaseClock(state.course);
  const { screens, failed: screenFailed } = useCourseScreens(courseScreen(step.screen), props.timing);
  const portable = useMediaQuery(`${UI_MOBILE_MEDIA_QUERY}, (pointer: coarse)`);
  usePreload(!portable && step.screen === "home" && screens.HomeScreen !== undefined, PRELOADED_SCREENS);
  const [introductionPage, setIntroductionPage] = useState<string | undefined>(undefined);
  const waiting = (
    <Page>
      <Waiting connection={connection} notice={state.notice} text={text} screenFailed={screenFailed} onRetry={() => session.reconnect()} />
    </Page>
  );
  if (step.screen === "home" || step.screen === "identity" || step.screen === "introduction") {
    if (state.course === undefined || screens.HomeScreen === undefined) return waiting;
    const homeState = step.screen === "home" ? state : { ...state, step: step.screen === "identity" ? state.trail.back.findLast(previous => previous.screen === "home") ?? { screen: "home" as const } : { screen: "home" as const } };
    return (
      <>
        <screens.HomeScreen session={session} state={homeState} text={text} locale={locale} preferences={preferences} onPreferences={onPreferences} introductionPage={introductionPage} identifying={step.screen === "identity"} />
        {step.screen === "identity" ? <Suspense fallback={null}><IdentityScreen session={session} text={text} observed={props.readOnly} onDismiss={() => session.open(homeState.step, true)} /></Suspense> : !props.readOnly && ((!state.introduced && homeState.step.screen === "home" && homeState.step.page === undefined) || step.screen === "introduction") ? <CourseIntroduction course={state.course} locale={locale} logo={props.logo} onDismiss={() => session.readIntroduction()} onPageChange={setIntroductionPage} /> : null}
      </>
    );
  }
  switch (step.screen) {
    case "run":
      return state.runs[step.run] === undefined || screens.RunScreen === undefined ? (
        waiting
      ) : (
        <Page>
          <screens.RunScreen key={step.run} session={session} state={state} run={step.run} text={text} locale={locale} others={preferences.others} readOnly={props.readOnly} />
        </Page>
      );
    case "results":
      return state.runs[step.run] === undefined || screens.ResultsScreen === undefined ? (
        waiting
      ) : (
        <Page>
          <AccessGate course={state.course} page={state.runs[step.run]!.quiz} at={at} locale={locale} text={text}>
          <screens.ResultsScreen session={session} state={state} run={step.run} text={text} locale={locale} others={preferences.others} />
          </AccessGate>
        </Page>
      );
  }
}

function useRootTextScale(scale: number): void {
  useLayoutEffect(() => {
    const root = document.documentElement;
    root.style.setProperty("--course-text-scale", String(scale));
    return () => {
      root.style.removeProperty("--course-text-scale");
    };
  }, [scale]);
}

/** 🏷️ The five states the status chip names, each with its words (`course.connection.chip.*`) and the chip status it shows as. */
export type ConnectionChipKind = "saved" | "saving" | "connecting" | "offline" | "local";

const loadPopoverMenu = (): Promise<{ default: typeof import("./🫧️popover-menu/🟦️.tsx").PopoverMenu }> => import("./🫧️popover-menu/🟦️.tsx").then(({ PopoverMenu }) => ({ default: PopoverMenu }));
const LazyPopoverMenu = lazy(loadPopoverMenu);
const loadMoreItems = () => import("./🫧️popover-menu/📋️more/🟦️.tsx").then(({ MoreItems }) => ({ default: MoreItems }));
const LazyMoreItems = lazy(loadMoreItems);

/** 🫧️ `PopoverMenu` once its chunk is in; until then the `trigger`, so the bar never waits for the popover: a press on it meanwhile opens the menu the moment it has arrived. */
function Menu(props: ComponentProps<typeof LazyPopoverMenu>): ReactElement {
  const { trigger, onOpenChange } = props;
  return (
    <Suspense fallback={cloneElement(trigger as ReactElement<{ readonly onClick?: () => void }>, { onClick: () => onOpenChange(true) })}>
      <LazyPopoverMenu {...props} />
    </Suspense>
  );
}

const CHIP_KEYS: { readonly [K in ConnectionChipKind]: CourseLabelKey } = { saved: "course.connection.chip.saved", saving: "course.connection.chip.saving", connecting: "course.connection.chip.connecting", offline: "course.connection.chip.offline", local: "course.connection.chip.local" };

const CHIP_STATUS: { readonly [K in ConnectionChipKind]: ComponentProps<typeof StatusChip>["status"] } = { saved: "ok", saving: "busy", connecting: "busy", offline: "offline", local: "error" };

/** 💊️ Which of the five chip states a connection is in: offline when the device has no network; saved locally while a deputy decides for the proctor or the page is older than the proctor; connecting while the proctor does not answer or has not yet; saving while answers wait or the proctor asks to slow down; else saved. */
export function connectionChip(connection: CourseConnection): ConnectionChipKind {
  if (!connection.online) return "offline";
  if (connection.reachability === "incompatible" && connection.contract === "newer") return "local";
  if (away(connection)) return connection.deputy ? "local" : "connecting";
  if (connection.reachability === "throttled" || connection.pending > 0) return "saving";
  if (connection.reachability === "unknown") return "connecting";
  return "saved";
}

/** 🔗️ The connection indicator, a `StatusChip` cell of the bar (a square dot and at most two words: Gespeichert, Speichert …, Verbinde …, Offline, Lokal gesichert) that opens a popover with the whole sentence, the answers still to send, the time of the last sync and, in an alert state, a cell to reconnect. The chip carries the sentence for assistive technology and as its tooltip — it is never a live region, because saving and saved alternate with every answer — and beside it one polite status speaks only when the connection enters an alert state (once, however the waiting count or the kind of outage changes meanwhile) and when it has recovered.
 * @see https://www.w3.org/WAI/WCAG22/Understanding/status-messages.html */
export function ConnectionStatus(props: { readonly connection: CourseConnection; readonly text: CourseText; readonly locale?: CourseLocale; readonly onRetry?: () => void }): ReactElement {
  const { text, connection, locale, onRetry } = props;
  const shown = connectionState(connection);
  const sentence = text(shown.key, shown.values);
  const alert = shown.tone === "alert";
  const kind = connectionChip(connection);
  const [open, setOpen] = useState(false);
  const [spoken, setSpoken] = useState<{ readonly alert: boolean; readonly said?: ConnectionSentence }>({ alert: false });
  const [synced, setSynced] = useState<number | undefined>(undefined);
  if (alert !== spoken.alert) setSpoken({ alert, said: alert ? { key: shown.key, values: shown.values } : { key: "course.connection.restored" } });
  useEffect(() => {
    if (shown.tone === "calm") setSynced(Date.now());
  }, [shown.tone]);
  return (
    <>
      <Menu open={open} onOpenChange={setOpen} label={text("course.connection.details")} trigger={
    <button type="button" data-shared-border-cell="" data-tone={shown.tone} data-pill={kind} aria-label={`${text("course.connection.label")}: ${text(CHIP_KEYS[kind])}. ${sentence}`} title={sentence} className="course-cell course-status">
      <StatusChip status={CHIP_STATUS[kind]} label={text(CHIP_KEYS[kind])} />
    </button>
      }>
        <SharedBorderRowCell className="course-popover-title">{text("course.connection.details")}</SharedBorderRowCell>
        <SharedBorderRowCell data-tone={shown.tone}>{sentence}</SharedBorderRowCell>
        {connection.pending > 0 ? <SharedBorderRowCell className="text-muted-foreground">{text("course.connection.waiting", { waiting: connection.pending })}</SharedBorderRowCell> : null}
        {synced === undefined ? null : <SharedBorderRowCell className="text-muted-foreground">{text("course.connection.lastSync", { time: new Date(synced).toLocaleTimeString(locale, { hour: "2-digit", minute: "2-digit" }) })}</SharedBorderRowCell>}
        {alert && onRetry !== undefined ? <BarCell icon="rotate-cw" label={text("course.connection.retry")} word="always" className="course-popover-action" onClick={() => { onRetry(); setOpen(false); }} /> : null}
      </Menu>
      <p role="status" data-connection-announcer="" className="sr-only">
        {spoken.said === undefined ? "" : text(spoken.said.key, spoken.said.values)}
      </p>
    </>
  );
}

/** 🔀️ The language switch of the bar: one cell per offered language (EN, DE) sharing a hairline, each named for assistive technology in its own language; the shown one is pressed (the active border and a tint, never an accent fill). The learner can switch at any time; the settings page offers the same choice. */
function LanguageCells(props: { readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (locale: CourseLocale) => void; readonly bare?: boolean }): ReactElement {
  const { locale, text, onChange } = props;
  const cells = COURSE_LOCALES.map((option) => (
    <BarCell key={option} lang={option} aria-pressed={option === locale} label={LOCALE_AUTONYMS[option]} word="always" onClick={() => onChange(option)}>
      {option.toUpperCase()}
    </BarCell>
  ));
  return props.bare ? <>{cells}</> : <div role="group" data-element-alias={COURSE_LANGUAGE_ANCHOR} aria-label={text("course.preferences.language")} className="flex h-full">{cells}</div>;
}

/** ⋯ The menu of a phone: the introduction and the language in one popover of cells, so the bar keeps its other cells at 320 px. */
function MoreMenu(props: { readonly session: CourseSession; readonly state: CourseState; readonly legal?: CourseLegal; readonly locale: CourseLocale; readonly text: CourseText; readonly onChange: (locale: CourseLocale) => void; readonly onInfo: () => void }): ReactElement {
  const { session, state, legal, locale, text, onChange, onInfo } = props;
  const [open, setOpen] = useState(false);
  return (
    <Menu open={open} onOpenChange={setOpen} label={text("course.nav.more")} trigger={
    <button type="button" data-shared-border-cell="" data-element-alias={COURSE_LANGUAGE_ANCHOR} title={text("course.nav.more")} aria-label={text("course.nav.more")} className="course-cell">
      <Icon icon="more-horizontal" size="small" />
    </button>
    }>
        <Suspense fallback={null}>
          <LazyMoreItems session={session} state={state} legal={legal} locale={locale} text={text} onInfo={onInfo} onGone={() => setOpen(false)} language={<LanguageCells locale={locale} text={text} bare onChange={(chosen) => { onChange(chosen); setOpen(false); }} />} />
        </Suspense>
    </Menu>
  );
}

interface ObservedScene { readonly state: CourseState; readonly locale: CourseLocale; }

interface ClientProps {
  readonly options: CourseOptions;
  readonly session: CourseSession;
  readonly presence: PresenceChannel;
  readonly state: CourseState;
  readonly connection: CourseConnection;
  readonly locale: CourseLocale;
  readonly preferences: CoursePreferences;
  readonly onPreferences: (preferences: CoursePreferences) => void;
  readonly unavailable: CourseLocale | undefined;
  readonly onRetryLocale: () => void;
  readonly onDismissLocale: () => void;
  readonly onObservedPreferences: (preferences: PresencePreferences | undefined) => void;
  readonly onObservedScene: (scene: ObservedScene | undefined) => void;
}

/** 🖥️ The client once a language is known: the navbar — navigation on its left (overview, back,
 * forward, up), what the quizzes are about with the site's logo in its middle, the connection, who is online and the
 * language on its right — the screen of the step, the footer, the others' cursors and the pets. */
function Client(props: ClientProps): ReactElement {
  const { options, session, presence, state, connection, locale, preferences, onPreferences, unavailable, onRetryLocale, onDismissLocale, onObservedPreferences, onObservedScene } = props;
  const text = useMemo(() => courseText(locale), [locale]);
  const [task, setTask] = useState<string | undefined>(undefined);
  const ownScope = stepKey(state.step);
  const [swipe, setSwipe] = useState<{ readonly scope: string; readonly page: string }>();
  const [layout, setLayout] = useState<{ readonly scope: string; readonly value: PresencePresentation["layout"] }>();
  const captureSwipe = useCallback((page: string) => setSwipe((previous) => previous?.scope === ownScope && previous.page === page ? previous : { scope: ownScope, page }), [ownScope]);
  const captureLayout = useCallback((value: PresencePresentation["layout"]) => setLayout({ scope: ownScope, value }), [ownScope]);
  const [reveal, setReveal] = useState<string | undefined>();
  const [revealedBy, setRevealedBy] = useState<"focus" | "pointer" | undefined>();
  const [submission, setSubmission] = useState<PresencePresentation["submission"]>();
  const [sort, setSort] = useState<PresencePresentation["sort"]>();
  const [taskPage, setTaskPage] = useState<number | undefined>();
  const [pressed, setPressed] = useState<boolean | undefined>();
  const capturePressed = useCallback((next: boolean) => setPressed(next ? true : undefined), []);
  const captureReveal = useCallback((next: string | undefined, source?: "focus" | "pointer") => { setReveal(next); setRevealedBy(source); }, []);
  const [viewport, setViewport] = useState<PresencePresentation["viewport"]>();
  const shared = useSyncExternalStore(presence.subscribe, presence.getSnapshot, presence.getSnapshot);
  const follow = useFollow(shared);
  const remote = follow.peer;
  const relay = useMemo(() => new CameraRelay(presence), [presence]);
  const captureCamera = usePresenceCapture(relay.publish, stepKey(state.step), remote === undefined);
  const observed = useMemo(() => remote === undefined ? undefined : followedCourseState(state, remote), [state, remote]);
  const observedRef = useRef(observed);
  observedRef.current = observed;
  const observer = useMemo(() => observerSession(session, () => observedRef.current ?? state), [session]);
  const remoteLocale = useLoadedLocale(remote?.view?.locale ?? locale, locale, options.timing);
  const remoteText = useMemo(() => courseText(remoteLocale), [remoteLocale]);
  const remotePreferences = { ...followedPreferences(preferences, remote?.view?.preferences), locale: remoteLocale };
  const observedScene = useMemo(() => observed === undefined ? undefined : { state: observed, locale: remoteLocale }, [observed, remoteLocale]);
  useEffect(() => onObservedScene(observedScene), [onObservedScene, observedScene]);
  useEffect(() => onObservedPreferences(remote?.view?.preferences === undefined ? undefined : { ...remote.view.preferences, device: remote.view.preferences.device }), [onObservedPreferences, remote?.view?.preferences]);
  const visible = useDocumentVisible();
  const pets = effectivePetMode(remote === undefined ? preferences.pets : remotePreferences.pets);
  const icons = effectiveIconMotion(remote === undefined ? preferences.animateIcons : remotePreferences.animateIcons, remote === undefined ? preferences.iconsChosen : remotePreferences.iconsChosen);
  const identified = state.learner !== undefined;
  const self = useMemo(() => presenceSelf(identified ? state.learner : undefined), [identified, state.learner]);
  const at = remote === undefined ? presencePlace(state.step, state, task) : { place: remote.place, room: remote.place.screen !== "identity" };
  const onScreen = state.step.screen === "run" || state.step.screen === "results" ? state.runs[state.step.run] : undefined;
  const drafts = useMemo(() => presenceDrafts(onScreen), [onScreen]);
  const remoteRun = observed?.runs["presence-run"];
  const itemLabel = useMemo(() => sheetItemLabels(remoteRun ?? onScreen, remoteRun === undefined ? locale : remoteLocale), [onScreen, locale, remoteRun, remoteLocale]);
  const quizzes = useMemo(() => state.course?.quizzes.map((quiz) => quiz.id) ?? [], [state.course]);
  const leaderboard = shownLeaderboard(state);
  const chosen = boardKey(state.board) !== boardKey(DEFAULT_BOARD);
  const presentation = useMemo<PresencePresentation>(() => ({ locale, home: state.step.screen === "home" ? state.step.page : undefined, camera: undefined, swipe: state.step.screen === "home" && swipe?.scope === ownScope ? swipe.page : undefined, layout: state.step.screen === "home" && layout?.scope === ownScope ? layout.value : undefined, reveal, revealedBy, pressed, viewport, taskPage: state.step.screen === "run" ? taskPage : undefined, submission: state.step.screen === "run" ? submission : undefined, sort, run: publicPresenceRun(onScreen), profile: state.learnerView === undefined ? undefined : presenceProfile(state.learnerView), asked: state.asked, board: state.board, leaderboard: chosen ? leaderboard?.board : undefined, leaderboardAt: chosen ? leaderboard?.at : undefined, crowd: onScreen === undefined ? undefined : state.crowds[onScreen.quiz], awards: onScreen === undefined ? undefined : runAwards(state, onScreen.run), preferences: { theme: preferences.theme, textSize: preferences.textSize, device: preferences.device, showCursors: preferences.showCursors, others: preferences.others, animateIcons: preferences.animateIcons, iconsChosen: preferences.iconsChosen, pets: preferences.pets, petsLiveliness: preferences.petsLiveliness, petsChosen: preferences.petsChosen, petsPlay: preferences.petsPlay, challenges: preferences.challenges } }), [state, locale, ownScope, swipe, layout, reveal, revealedBy, pressed, viewport, taskPage, submission, sort, onScreen, preferences, leaderboard, chosen]);
  useEffect(() => relay.adopt({ course: state.course?.id, quizzes, self, at, home: remote === undefined ? state.step.screen === "home" : observed?.step.screen === "home", homeRoute: remote === undefined ? presentation.home : remote.view?.home, drafts: remote === undefined ? drafts : undefined, active: visible, view: remote === undefined ? presentation : undefined }), [relay, state.course?.id, quizzes, self, at?.place.screen, at?.place.quiz, at?.place.task, at?.room, state.step.screen, observed?.step.screen, remote === undefined, remote?.view?.home, drafts, visible, presentation]);
  usePresencePointer(presence, remote === undefined);
  useAddress(session, state);
  const view = useMemo(() => presenceView(shared, text), [shared, text]);
  const main = useRef<HTMLElement>(null);
  useLayoutEffect(() => main.current === null ? undefined : bindIntrinsicScrollport(main.current), []);
  const bars = useRef<BarsBinding | null>(null);
  useLayoutEffect(() => {
    const app = main.current?.parentElement;
    if (!app) return;
    const edges = watchScrollEdges(app);
    bars.current = bindBars(app);
    return () => {
      edges();
      bars.current?.close();
    };
  }, []);
  const screenShown = `${state.step.screen}:${state.step.screen === "home" ? state.step.page ?? "" : stepKey(state.step)}`;
  const connectionAlert = connectionState(connection).tone === "alert";
  const shown = useRef<string | undefined>(undefined);
  const key = stepKey(state.step);
  const observedKey = remote === undefined ? key : `${remote.tag}:${remote.place.screen}:${remote.view?.home ?? ""}:${remote.place.task ?? ""}`;
  useLayoutEffect(() => bars.current?.reveal(), [screenShown, observedKey, connectionAlert]);
  const shownTitle = documentTitle(observed ?? state, remote === undefined ? locale : remoteLocale);
  useEffect(() => { document.title = shownTitle; }, [shownTitle]);
  usePresenceViewport(main, observedKey, remote?.view?.viewport, setViewport, remote !== undefined, remote === undefined ? presentation.swipe : remote.view?.swipe);
  useEffect(() => {
    const active = document.activeElement;
    const gridFocus = active instanceof HTMLElement && main.current?.contains(active) && active.closest("[data-course-grid][data-grid-active]") !== null && active.closest('[inert], [aria-hidden="true"]') === null;
    if (shown.current !== undefined && shown.current !== key && !gridFocus) main.current?.querySelector<HTMLElement>("h1")?.focus();
    shown.current = key;
  }, [key]);

  const courseTitle = state.course === undefined ? undefined : titled(state.course, locale);
  const brand = (
    <span data-course-brand="" data-shared-border-cell="" className="course-brand">
      {options.logo === undefined ? null : <img src={options.logo} alt="" aria-hidden="true" className="course-brand-logo" />}
      {courseTitle === undefined ? null : (
        <span className="course-brand-title" data-short={text("course.brand.short")}><span className="course-brand-full">{courseTitle.full}</span></span>
      )}
    </span>
  );
  const editingPreferences = remote === undefined && state.step.screen === "home" && state.step.page === HOME_PAGES.preferences;
  const narrow = useMediaQuery("(max-width: 599px)");
  const courseClass = useCourseClass();
  const petsLane = usePetsLane();
  const language = (chosen: CourseLocale): void => onPreferences({ ...preferences, locale: chosen });
  const introduce = (): void => session.open({ screen: "introduction" });
  const info = <BarCell data-course-info="" icon="info" label={text("course.introduction.replay")} onClick={introduce} />;
  const items: NavbarItem[] = [
    { key: "brand", className: "min-w-0 shrink", content: brand },
    { key: "ways", content: <NavigationControls session={session} state={state} locale={locale} text={text} /> },
    ...(narrow ? [] : [{ key: "introduction", content: info }]),
    ...(narrow ? [] : [navbarFillItem("fill")]),
    { key: "connection", className: narrow ? "min-w-0 grow" : "min-w-0 shrink", content: <ConnectionStatus connection={connection} text={text} locale={locale} onRetry={() => session.reconnect()} /> },
    ...(narrow ? [{ key: "more", content: <MoreMenu session={session} state={state} legal={options.legal} locale={locale} text={text} onChange={language} onInfo={introduce} /> }] : editingPreferences ? [] : [{ key: "language", content: <LanguageCells locale={locale} text={text} onChange={language} /> }]),
  ];
  return (
    <PresenceProvider view={view} showCursors={preferences.showCursors} setTask={setTask}>
      <Surface level="base" ref={publishBandHeights} className="course-app relative flex min-h-0 flex-col overflow-hidden text-foreground" style={{ height: UI_AVAILABLE_HEIGHT }} lang={locale} data-course-class={courseClass} data-bars="shown" data-pets-lane={petsLane ? "" : undefined} data-icon-motion={icons ? "on" : "off"} onPointerDownCapture={(event) => {
        if (remote !== undefined && event.target instanceof Element && event.target.closest("[data-presence-footer], [data-presence-menu]") === null) { event.preventDefault(); event.stopPropagation(); follow.stop("interaction"); return; }
        playTappedIcons(event.target, event.pointerType);
      }} onKeyDownCapture={(event) => {
        if (remote === undefined) return;
        if (event.key === "Escape") { event.preventDefault(); event.stopPropagation(); follow.stop("escape"); }
        else if (event.key !== "Tab" && !event.altKey && !event.ctrlKey && !event.metaKey && event.target instanceof Element && event.target.closest("[data-presence-footer], [data-presence-menu]") === null) { event.preventDefault(); event.stopPropagation(); follow.stop("interaction"); }
      }} onWheelCapture={(event) => { if (remote !== undefined) { event.stopPropagation(); follow.stop("interaction"); } }} data-pets={pets}>
        <a
          href="#course-main"
          {...sharedBorderlessBoxProps} className="course-skip-link sr-only focus:not-sr-only focus:absolute focus:inline-flex focus:items-center focus:gap-single focus:start-double focus:top-double focus:z-50 focus:bg-background focus:p-double focus:text-sm focus:text-foreground"
          onClick={(event) => {
            event.preventDefault();
            main.current?.focus();
          }}
        >
          <CardIcon icon="arrow-down" />
          {text("course.app.skip")}
        </a>
        <header data-course-bar="" className="shrink-0">
          <Navbar label={text("course.nav.label")} items={items} showFullscreenToggle={false} />
        </header>
        <main id="course-main" ref={main} tabIndex={-1} className="flex min-h-0 flex-1 flex-col outline-none">
          {connection.contract === "newer" ? (
            <ProblemNote problem={{ message: text("course.app.outdated") }} text={text} band id="course-outdated">
              <BodyButton icon="rotate-cw" onClick={reloadPage}>{text("course.app.reload")}</BodyButton>
            </ProblemNote>
          ) : null}
          {unavailable === undefined ? null : (
            <ProblemNote problem={{ message: text("course.app.languageUnavailable", { language: text(LOCALE_NAMES[unavailable]), current: text(LOCALE_NAMES[locale]) }) }} text={text} band id="course-language-unavailable">
              <BodyButton icon="rotate-cw" onClick={onRetryLocale}>{text("course.app.retry")}</BodyButton>
              <BodyButton icon="x" onClick={onDismissLocale}>{text("course.app.dismiss")}</BodyButton>
            </ProblemNote>
          )}
          {state.notice === undefined ? null : (
            <ProblemNote problem={noticeProblem(state.notice, text)} text={text} band>
              <BodyButton icon="x" onClick={() => session.dismissNotice()}>{text("course.app.dismiss")}</BodyButton>
            </ProblemNote>
          )}
          <div inert={remote !== undefined} hidden={remote !== undefined} className={remote === undefined ? "contents" : "hidden"}>
            <FollowProvider onCamera={captureCamera} onRevealed={captureReveal} onPressed={capturePressed} onSubmission={setSubmission} onSort={setSort} onTaskPage={setTaskPage} onSwipe={captureSwipe} onLayout={captureLayout}>
              <ScreenBoundary key={key} text={text}>
                <Screen session={session} state={state} connection={connection} text={text} locale={locale} preferences={preferences} onPreferences={onPreferences} timing={options.timing} logo={options.logo} />
              </ScreenBoundary>
            </FollowProvider>
          </div>
          {remote === undefined || observed === undefined ? null : (
            <div data-follow-screen={remote.place.screen} lang={remoteLocale} className="flex min-h-0 flex-1 flex-col">
              <FollowProvider following={remote.tag} presentation={remote.view} task={remote.place.task} onCamera={() => undefined} onRevealed={() => undefined} onSubmission={() => undefined} onSort={() => undefined} onTaskPage={() => undefined}>
                <PresenceProvider view={view} showCursors={remotePreferences.showCursors} setTask={() => undefined}>
                  <ScreenBoundary key={`${remote.tag}:${remote.place.screen}`} text={remoteText}>
                    <Screen session={observer} state={observed} connection={connection} text={remoteText} locale={remoteLocale} preferences={remotePreferences} onPreferences={() => undefined} readOnly timing={options.timing} logo={options.logo} />
                  </ScreenBoundary>
                </PresenceProvider>
              </FollowProvider>
            </div>
          )}
        </main>
        <LegalFooter legal={options.legal} locale={locale} text={text}>
          <PresenceFooter course={state.course} text={text} locale={locale} following={follow.tag} waiting={follow.waiting} followingName={remote === undefined ? undefined : learnerName(remote.identity, remote.tag, text)} onFollow={follow.start} onStop={() => follow.stop()} />
          <PetsSwitch shown={preferences.pets !== "off"} label={text("course.preferences.petsShown")} short={text("course.preferences.pets")} onChange={(shown) => onPreferences(withPets(preferences, switchedPets(shown, preferences.petsLiveliness)))} />
        </LegalFooter>
        <PresenceOverlay view={view} show={remote === undefined ? preferences.showCursors : remotePreferences.showCursors} itemLabel={itemLabel} />
        <CoursePets />
      </Surface>
    </PresenceProvider>
  );
}

function useSetup(options: CourseOptions): { readonly store: LocalStore; readonly presence: PresenceChannel; readonly session: CourseSession; readonly arriving: Promise<CourseMaterial | undefined> | undefined } {
  const [setup] = useState(() => {
    const store = localStore(options.storage ?? browserStorageArea(), options.tenant);
    const proctor = new ProctorClient(options.transport ?? proctorTransport(options.proctor), options.tenant);
    const presence = new LazyPresence({ proctor: options.proctor, connect: options.presence, timing: options.timing });
    const { material } = options;
    const arriving = material === undefined ? undefined : typeof material === "function" ? loadBounded(material, undefined, options.timing).catch(() => undefined) : Promise.resolve(material);
    return { store, presence, arriving, session: new CourseSession({ proctor, store, timing: options.timing }) };
  });
  return setup;
}

/** 🌐️ The language the client shows in, once its texts have arrived: `wanted` — every offered language while none is
 * chosen — is fetched as chunks of its own, retried a few times; until they are here the language shown stays the one before,
 * and at the very start nothing is ready. Texts that never arrive are `failed`, which `retry` tries again; once a language is shown, a switch whose texts fail leaves it shown and the client raises the notice. */
function useCourseLocale(wanted: CourseLocale | undefined, timing: RetryTiming | undefined): { readonly ready: boolean; readonly locale: CourseLocale | undefined; readonly failed: boolean; readonly retry: () => void } {
  const needed = wanted === undefined ? COURSE_LOCALES : [wanted];
  const arrived = needed.every(courseLocaleLoaded);
  const [, rerender] = useState(0);
  const shown = useRef<{ readonly locale: CourseLocale | undefined } | undefined>(undefined);
  if (arrived) shown.current = { locale: wanted };
  const { failed, retry } = useBoundedLoad(!arrived, needed.join(), () => loadCourseLocales(needed), () => rerender((count) => count + 1), timing);
  return shown.current === undefined ? { ready: false, locale: undefined, failed, retry } : { ready: true, locale: shown.current.locale, failed, retry };
}

/** 📖️ The language of another learner's screen, once its texts have arrived; the client's own language until then. */
function useLoadedLocale(wanted: CourseLocale, fallback: CourseLocale, timing: RetryTiming | undefined): CourseLocale {
  const arrived = courseLocaleLoaded(wanted);
  const [, rerender] = useState(0);
  useBoundedLoad(!arrived, wanted, () => loadCourseLocales([wanted]), () => rerender((count) => count + 1), timing);
  return arrived ? wanted : fallback;
}

/** ❓️ The whole course client for one proctor tenant. It speaks the language the learner stored, else the site's own,
 * else the one the browser's list preselects among the offered ones; while none exists it shows only the language chooser. */
export function CourseApp(options: CourseOptions): ReactElement {
  const { session, store, presence, arriving } = useSetup(options);
  const spoken = useRef<CourseLocale | undefined>(undefined);
  useLayoutEffect(() => {
    session.start();
    return () => session.stop();
  }, [session]);
  useEffect(() => {
    void Promise.all([loadPopoverMenu(), loadMoreItems()]).catch(() => undefined);
  }, []);
  useEffect(() => {
    const leaving = new AbortController();
    void arriving
      ?.then(async (material) => {
        if (material === undefined) return;
        const { Deputy } = await loadBounded(() => import("../🫡️deputy/🟦️.ts"), leaving.signal, options.timing);
        if (!leaving.signal.aborted) session.attachDeputy(new Deputy(material, undefined, spoken.current === undefined ? [] : [spoken.current]));
      })
      .catch(() => undefined);
    return () => leaving.abort();
  }, [arriving, session]);
  useEffect(() => () => presence.stop(), [presence]);
  const { state: held, connection } = useSyncExternalStore(session.subscribe, session.getSnapshot, session.getSnapshot);
  const shownCourse = useShownCourse(held.course, useReleaseClock(held.course));
  const state = useMemo(() => (shownCourse === held.course ? held : { ...held, course: shownCourse }), [held, shownCourse]);
  const [chosenPreferences, setPreferences] = useState<CoursePreferences>(() => readPreferences(store));
  const power = useSyncExternalStore(subscribeDevicePower, currentDevicePower, currentDevicePower);
  const heldPets = power === "low" && !chosenPreferences.petsChosen && chosenPreferences.pets !== "off";
  const preferences = useMemo<CoursePreferences>(() => (heldPets ? { ...chosenPreferences, pets: "off" } : chosenPreferences), [heldPets, chosenPreferences]);
  const [observedPreferences, setObservedPreferences] = useState<PresencePreferences | undefined>();
  const [observedScene, setObservedScene] = useState<ObservedScene | undefined>();
  const shownState = observedScene?.state ?? state;
  const shownPage = shownState.step.screen === "home" ? shownState.step.page : undefined;
  const wantsPosters = shownPage === HOME_PAGES.clips || shownState.course?.clips?.some((clip) => clip.id === shownPage) === true;
  const posterSource = options.posters;
  const [loadedPosters, setLoadedPosters] = useState<ClipPosters>();
  const loadPosters = typeof posterSource === "function" ? posterSource : undefined;
  useBoundedLoad(wantsPosters && loadPosters !== undefined && loadedPosters === undefined, "clip-posters", () => loadPosters!(), setLoadedPosters, options.timing);
  const posters = typeof posterSource === "function" ? loadedPosters : posterSource;
  const shownPreferences = followedPreferences(preferences, observedPreferences);
  const [requested, setRequested] = useState<CourseLocale | undefined>();
  const [unavailable, setUnavailable] = useState<CourseLocale | undefined>();
  const wanted = requested ?? preferences.locale ?? initialLocale(options.language, options.languages ?? browserLanguages());
  const { ready, locale, failed: localeFailed, retry: retryLocale } = useCourseLocale(wanted, options.timing);
  spoken.current = locale;
  useEffect(() => {
    if (locale !== undefined) void session.speak(locale);
  }, [locale, session]);
  const step = state.step;
  const lookedAt = step.screen === "home" && state.course?.quizzes.some((quiz) => quiz.id === step.page) ? step.page : undefined;
  useEffect(() => {
    if (lookedAt === undefined) return;
    const leaving = new AbortController();
    void session.prepare(lookedAt, leaving.signal);
    return () => leaving.abort();
  }, [lookedAt, locale, session]);
  const measured = useMeasuredDevice();
  useElementsSurfaceChrome({ appearance: shownPreferences.theme, device: elementsSurfaceDeviceForLayout(measured, shownPreferences.device), driver: DEFAULT_UI_DRIVER, browserDefaults: "native" });
  useRootTextScale(textScale(shownPreferences.textSize));
  useLayoutEffect(() => {
    void applyLocale(locale ?? wanted);
  }, [locale, wanted]);
  const title = ready ? documentTitle(state, locale) : "";
  useEffect(() => {
    if (ready) requestAnimationFrame(() => releaseFirstView(document));
  }, [ready]);
  useEffect(() => {
    if (ready && locale === undefined) document.title = title;
  }, [ready, locale, title]);
  useEffect(() => store.watch((change) => (change.kind === "cleared" || (change.kind === "slice" && change.slice === "preferences")) && setPreferences(readPreferences(store))), [store]);

  const keep = (shown: CoursePreferences): void => {
    const next = heldPets && !shown.petsChosen ? { ...shown, pets: chosenPreferences.pets, petsLiveliness: chosenPreferences.petsLiveliness } : shown;
    setPreferences(next);
    writePreferences(store, next);
  };
  const change = (next: CoursePreferences): void => {
    if (next.locale === preferences.locale) return keep(next);
    setUnavailable(undefined);
    const switching = ready && locale !== undefined && next.locale !== undefined && !courseLocaleLoaded(next.locale);
    setRequested(switching ? next.locale : undefined);
    keep(switching ? { ...next, locale: preferences.locale } : next);
  };
  useEffect(() => {
    if (requested === undefined || locale !== requested) return;
    setRequested(undefined);
    keep({ ...preferences, locale: requested });
  }, [requested, locale]);
  useEffect(() => {
    if (!ready || !localeFailed || locale === undefined) return;
    setUnavailable((wanted === undefined ? COURSE_LOCALES : [wanted]).find((candidate) => !courseLocaleLoaded(candidate)));
    setRequested(undefined);
    if (preferences.locale !== undefined && preferences.locale !== locale) keep({ ...preferences, locale });
  }, [ready, localeFailed, locale, wanted]);
  const retryLanguage = (): void => {
    if (unavailable !== undefined) change({ ...preferences, locale: unavailable });
  };
  if (!ready) return <LoadFallback failed={localeFailed} onRetry={retryLocale} onReload={reloadPage} />;
  if (locale !== undefined)
    return (
      <CoursePetsProvider source={options.pets} choice={shownPreferences.pets} chosen={shownPreferences.petsChosen} play={shownPreferences.petsPlay} state={shownState} locale={observedScene?.locale ?? locale}>
        <ClipPostersProvider posters={posters}>
          <Client options={options} session={session} presence={presence} state={state} connection={connection} locale={locale} preferences={preferences} onPreferences={change} unavailable={unavailable} onRetryLocale={retryLanguage} onDismissLocale={() => setUnavailable(undefined)} onObservedPreferences={setObservedPreferences} onObservedScene={setObservedScene} />
        </ClipPostersProvider>
      </CoursePetsProvider>
    );
  return (
    <Surface level="base" className="course-app relative flex min-h-0 flex-col overflow-hidden text-foreground" style={{ height: UI_AVAILABLE_HEIGHT }}>
      <main id="course-main" className="relative flex min-h-0 flex-1 flex-col">
        <Scrollable className="flex-1"><LanguageChoice onChoose={(chosen) => change({ ...preferences, locale: chosen })} /></Scrollable>
      </main>
      <LegalFooter legal={options.legal} locale={undefined} text={undefined} />
    </Surface>
  );
}

/** 🚀️ Mounts the course client into `root` — with the stored theme and the known language applied to the document
 * before the first paint, the page's own loading text standing until the texts of that language (every offered one while
 * none is known) have arrived — and returns the function that unmounts it again. The home screen, which nearly every start opens, and
 * the introduction a first visit shows above it are fetched beside those texts, so none waits for another. */
export function mountCourse(root: HTMLElement, options: CourseOptions): () => void {
  const stopPower = watchDevicePower();
  const store = localStore(options.storage ?? browserStorageArea(), options.tenant);
  const preferences = readPreferences(store);
  bootstrapElementsSurfaceChromeDocument(preferences.theme);
  const wanted = preferences.locale ?? initialLocale(options.language, options.languages ?? browserLanguages());
  void applyLocale(wanted);
  let reactRoot: Root | undefined;
  let live = true;
  const render = (): void => {
    if (!live) return;
    reactRoot = createRoot(root);
    reactRoot.render(
      <StrictMode>
        <CourseApp {...options} />
      </StrictMode>,
    );
  };
  const needed = wanted === undefined ? COURSE_LOCALES : [wanted];
  void loadCourseScreen("HomeScreen").catch(() => undefined);
  void Promise.all([loadPopoverMenu(), loadMoreItems()]).catch(() => undefined);
  if (store.read("introduced") !== true) void loadIntroduction().catch(() => undefined);
  if (needed.every(courseLocaleLoaded)) render();
  else void loadCourseLocales(needed).then(render, render);
  return () => {
    live = false;
    stopPower();
    reactRoot?.unmount();
  };
}
//#endregion 📚️App
