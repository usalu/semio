/** 🎞️ Subject adapter of the assignment-clip-pages case: the home overview of `@semio-tech/course-react` runs in a jsdom window of its own and is driven through the events a learner causes.
 *
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/🏠️home/🟦️.tsx
 */
import { deepStrictEqual, equal, match, notEqual, ok } from "node:assert/strict";
import { JSDOM } from "jsdom";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { Assignment, Clip, CourseView, LearnerView, Leaderboard, LeaderboardRow } from "@semio-tech/course";

const VECTORS = "shared://🎞️assignment-clip-pages/🔣️.json";

const dom = new JSDOM("<!doctype html><html><body></body></html>", { url: "http://localhost/", pretendToBeVisual: true });
const scope = globalThis as Record<string, unknown>;
for (const key of ["window", "document", "navigator", "Event", "CustomEvent", "KeyboardEvent", "MouseEvent", "FocusEvent", "InputEvent", "EventTarget", "MutationObserver", "getComputedStyle", "requestAnimationFrame", "cancelAnimationFrame", "localStorage", "sessionStorage", "history", "location"]) {
  const value = key === "window" ? dom.window : (dom.window as unknown as Record<string, unknown>)[key];
  if (value !== undefined) Object.defineProperty(scope, key, { value, configurable: true, writable: true });
}
for (const key of Object.getOwnPropertyNames(dom.window)) if (!(key in scope)) Object.defineProperty(scope, key, { get: () => (dom.window as unknown as Record<string, unknown>)[key], configurable: true });
scope.IS_REACT_ACT_ENVIRONMENT = true;
scope.ResizeObserver = class { observe() {} unobserve() {} disconnect() {} };
scope.matchMedia = (query: string) => ({ matches: false, media: query, onchange: null, addEventListener: () => undefined, removeEventListener: () => undefined, addListener: () => undefined, removeListener: () => undefined, dispatchEvent: () => false });
Object.assign(dom.window.Element.prototype, { scrollIntoView: () => undefined, setPointerCapture: () => undefined, hasPointerCapture: () => false, releasePointerCapture: () => undefined });

const { act, createElement: h, useState } = await import("react");
const { createRoot } = await import("react-dom/client");
const { LEADERBOARD_TOP, learnerTag } = await import("@semio-tech/course");
const { ClipPostersProvider, HomeScreen, addressPages, boardKey, containerKey, courseText, homePages, isHomeGrid, loadCourseLocales, pageLabel, pagesWithin, parentPage } = await import("@semio-tech/course-react");
type CoursePreferences = Parameters<typeof HomeScreen>[0]["preferences"];
type CourseState = Parameters<typeof HomeScreen>[0]["state"];
type CourseStep = CourseState["step"];
type CourseLocale = "en" | "de";
await loadCourseLocales();

type Vectors = {
  readonly assignments: readonly Assignment[];
  readonly clips: readonly Clip[];
  readonly posters: Readonly<Record<string, string>>;
  readonly pages: { readonly withBoth: readonly string[]; readonly withAssignmentsOnly: readonly string[]; readonly withClipsOnly: readonly string[]; readonly withNeither: readonly string[]; readonly within: Readonly<Record<string, readonly string[]>>; readonly parents: Readonly<Record<string, string | null>>; readonly labels: Readonly<Record<string, Readonly<Record<CourseLocale, string>>>> };
  readonly viewer: Readonly<Record<string, Readonly<Record<CourseLocale, string>>>>;
  readonly watch: Readonly<Record<string, Readonly<Record<CourseLocale, string | null>>>>;
};

const SNOW_EMOJI = String.fromCodePoint(0x2744, 0xfe0f);

const LEARNER = "a".repeat(32);

const text = (en: string, de: string) => ({ en, de });

const PREFERENCES: CoursePreferences = { theme: "system", textSize: "normal", showCursors: true, others: "submitted", animateIcons: true, iconsChosen: false, pets: "calm", petsLiveliness: "calm", petsChosen: false, petsPlay: true, petsMischief: true, challenges: {} };


function row(rank: number, tag: string, handle: string): LeaderboardRow {
  return { rank, tag, identity: { kind: "pseudonym", handle }, total: 1000 - rank * 10, reachedAt: rank, best: {}, badges: [], runs: 1, lastActivity: rank };
}

function rows(ranks: number, mine: number | null): readonly LeaderboardRow[] {
  return Array.from({ length: ranks }, (_, index) => (index + 1 === mine ? row(index + 1, learnerTag(LEARNER), "Ada") : row(index + 1, String(index + 1).padStart(8, "0"), `Learner ${index + 1}`)));
}

/** 🏆️ The all-time leaderboard as the proctor answers a learner of rank `mine` among `ranks` ranked learners: the top
 * rows, the counts, and the own row when ranked. */
function boardOf(ranks: number, mine: number | null): Leaderboard {
  const all = rows(ranks, mine);
  const own = mine === null ? undefined : all[mine - 1];
  return { period: "all-time", rows: all.slice(0, LEADERBOARD_TOP), learners: ranks, submissions: ranks, ...(own === undefined ? {} : { own }) };
}

/** 🗃️ The leaderboards a client holds once the proctor answered `board`. */
function held(board: Leaderboard, at: number): CourseState["leaderboards"] {
  return { [boardKey(board)]: { board, at } };
}

const QUIZZES = ["physics", "heating", "cooling", "demand"] as const;

const COURSE: CourseView = {
  id: "grid",
  title: text("Grid course", "Rasterkatalog"),
  introduction: { title: text("How the quizzes work", "So funktionieren die Quizze"), paragraphs: [text("Classify, sort and match.", "Klassifiziere, sortiere und ordne zu.")] },
  quizzes: QUIZZES.map((id, index) => ({
    id,
    emoji: ["🧲", "🔥", SNOW_EMOJI, "📊"][index]!,
    title: text(`Quiz ${id}`, `Quiz ${id}`),
    description: text(`About ${id}.`, `Über ${id}.`),
    tasks: [{ id: `${id}-task`, kind: "sorting", title: text("Task", "Aufgabe") }],
  })),
  badges: [
    { id: "heating-expert", emoji: "🔥", label: text("Heating expert", "Heizprofi"), description: text("All right in heating.", "Alles richtig beim Heizen.") },
    { id: "all-done", emoji: "🏁", label: text("All done", "Alles erledigt"), description: text("Every quiz once.", "Jedes Quiz einmal.") },
  ],
};

const LEARNER_VIEW: LearnerView = {
  learner: LEARNER,
  identity: { kind: "pseudonym", handle: "Ada" },
  runs: [
    { run: "1".repeat(32), quiz: "heating", challenge: "medium", status: "open", startedAt: 10 },
    { run: "2".repeat(32), quiz: "cooling", challenge: "hard", status: "submitted", score: 0.997, points: 299.1, startedAt: 20, submittedAt: 30 },
    { run: "3".repeat(32), quiz: "demand", challenge: "easy", status: "submitted", score: 0.5, points: 50, startedAt: 40, submittedAt: 50 },
    { run: "4".repeat(32), quiz: "demand", challenge: "expert", status: "open", startedAt: 60 },
  ],
  badges: [{ badge: "heating-expert", run: "2".repeat(32), at: 30 }],
  best: { cooling: { challenge: "hard", score: 0.997, points: 299.1 }, demand: { challenge: "easy", score: 0.5, points: 50 } },
  total: 349.1,
};

const STATE: CourseState = {
  step: { screen: "home" },
  trail: { back: [], forward: [] },
  introduced: true,
  learner: { id: LEARNER, identity: { kind: "pseudonym", handle: "Ada" } },
  course: COURSE,
  learnerView: LEARNER_VIEW,
  runs: {},
  awards: {},
  crowds: {},
  asked: [],
  board: { period: "all-time" },
  leaderboards: held(boardOf(8, 7), Date.UTC(2026, 8, 29, 12, 0)),
  submissions: 8,
};


/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🕵️ A spy: a function that records its calls. */
function spy<A extends unknown[], R>(body: (...args: A) => R = (() => undefined) as () => R) {
  const calls: A[] = [];
  const call = Object.assign((...args: A): R => (calls.push(args), body(...args)), { calls });
  return call;
}

/** 🎛️ A session double: the doors a learner opens. */
function stubSession() {
  return { open: spy<[CourseStep, boolean?], void>(), chooseBoard: spy(), startRun: spy(async () => undefined), resumeRun: spy(async () => undefined), forgetLearner: spy(), refreshLeaderboard: spy(async () => ({ answered: true as const })), refreshCrowd: spy(async (quiz: string) => void quiz), loadRun: spy(async () => undefined) };
}

const mounted: { unmount: () => Promise<void> }[] = [];

/** 🖥️ Mounts an element in the window and settles it. */
async function mount(element: unknown): Promise<void> {
  const container = document.createElement("div");
  document.body.append(container);
  const root = createRoot(container);
  await act(async () => root.render(element as never));
  mounted.push({ unmount: async () => act(async () => root.unmount()).then(() => container.remove()) });
}

/** 🧹️ Unmounts everything mounted so far. */
async function cleanup(): Promise<void> {
  for (const entry of mounted.splice(0)) await entry.unmount();
  document.body.innerHTML = "";
}

/** 👆️ A click as a learner causes it. */
async function click(element: Element): Promise<void> {
  await act(async () => (element as HTMLElement).click());
}

/** ⌨️ A key pressed with focus where it is. */
async function press(key: string): Promise<void> {
  await act(async () => {
    const target = document.activeElement ?? document.body;
    target.dispatchEvent(new window.KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    target.dispatchEvent(new window.KeyboardEvent("keyup", { key, bubbles: true, cancelable: true }));
  });
}

/** 🏠️ The overview, as a learner of the course sees it at one page. */
function overview(session: ReturnType<typeof stubSession>, course: CourseView, page: string | undefined, locale: CourseLocale, posters: Readonly<Record<string, string>>) {
  const step = (page === undefined ? { screen: "home" } : { screen: "home", page }) as CourseStep;
  return h(ClipPostersProvider, { posters }, h(HomeScreen, { session: session as never, state: { ...STATE, step, course }, text: courseText(locale), locale, preferences: PREFERENCES, onPreferences: () => undefined }));
}

/** 🥞️ The overview over a session double whose `open` really moves the step. */
function Home(props: { readonly session: ReturnType<typeof stubSession>; readonly course?: CourseView }) {
  const [step, setStep] = useState<CourseStep>({ screen: "home" } as CourseStep);
  const [session] = useState(() => ({ ...props.session, open: (next: CourseStep) => (props.session.open(next), setStep(next)) }));
  return h(HomeScreen, { session: session as never, state: { ...STATE, step, course: props.course ?? COURSE }, text: courseText("en"), locale: "en", preferences: PREFERENCES, onPreferences: () => undefined });
}

const pane = (page: string) => document.querySelector<HTMLElement>(`[data-layered-pane="${page}"]`)!;
const cardHost = (page: string) => document.querySelector<HTMLElement>(`[data-layered-card="${page}"]`);

/** 📚️ The course of the vectors: the grid course with a topic that holds the assignments and the clips. */
function courseOf(committed: Vectors): CourseView {
  return { ...COURSE, topics: [{ id: "sample-topic", emoji: "📐", title: { en: "Sample Topic", de: "Beispielthema" }, quizzes: ["physics", "heating", "cooling", "demand"] }], assignments: committed.assignments, clips: committed.clips } as CourseView;
}

const LOCALES = ["en", "de"] as const;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "general-pages": {
      subject: async (ctx) => {
        const committed = vectors(ctx);
        const course = courseOf(committed);
        const { assignments, clips } = committed;
        deepStrictEqual(homePages(course), committed.pages.withBoth);
        deepStrictEqual(homePages({ assignments } as never), committed.pages.withAssignmentsOnly);
        deepStrictEqual(homePages({ clips } as never), committed.pages.withClipsOnly);
        deepStrictEqual(homePages({} as never), committed.pages.withNeither);
        deepStrictEqual(homePages(), committed.pages.withNeither);
        deepStrictEqual(homePages({ assignments: [], clips: [] } as never), committed.pages.withNeither);
        await mount(overview(stubSession(), course, undefined, "en", committed.posters));
        for (const page of committed.pages.withBoth) notEqual(cardHost(page), null, page);
        equal(cardHost("assignments")!.querySelector("a[href='#assignments']")?.textContent, "Assignments");
        equal(cardHost("clips")!.querySelector("a[href='#clips']")?.textContent, "Learning Clips");
        const home = document.querySelector(".course-home")!;
        equal(home.querySelector("section[aria-label='Assignments']"), null);
        const children = [...home.children];
        const above = children.slice(0, children.findIndex((element) => element.hasAttribute("data-course-scrollport")));
        deepStrictEqual(above.filter((element) => element.tagName === "SECTION" || element.querySelector("a[download]") !== null), []);
        deepStrictEqual([...home.querySelectorAll("*")].filter((element) => /· PDF/u.test(element.textContent ?? "") && element.children.length === 0), []);
        await cleanup();
        await mount(h(Home, { session: stubSession() }));
        equal(cardHost("assignments"), null);
        equal(cardHost("clips"), null);
        await cleanup();
        return { projection: { pages: homePages(course), without: homePages() } };
      },
    },
    "page-hierarchy": {
      subject: (ctx) => {
        const committed = vectors(ctx);
        const course = courseOf(committed);
        for (const [page, ids] of Object.entries(committed.pages.within)) deepStrictEqual(pagesWithin(page, course), ids, page);
        for (const [page, parent] of Object.entries(committed.pages.parents)) equal(parentPage(page, course), parent ?? undefined, page);
        for (const page of ["assignments", "clips"]) ok(isHomeGrid(page, course), page);
        const addresses = addressPages(course);
        for (const page of [...committed.pages.withBoth, ...committed.pages.within.assignments!, ...committed.pages.within.clips!]) ok(addresses.includes(page), page);
        equal(new Set(addresses).size, addresses.length);
        const labels: Record<string, string> = {};
        for (const [page, names] of Object.entries(committed.pages.labels)) for (const locale of LOCALES) {
          labels[`${page}/${locale}`] = pageLabel(page, { course, learner: STATE.learner } as never, locale, courseText(locale));
          equal(labels[`${page}/${locale}`], names[locale], `${page}/${locale}`);
        }
        deepStrictEqual(["quizzes", "assignments", "clips", "sample-topic"].map(containerKey), ["quizzes", "assignments", "clips", "topic:sample-topic"]);
        return { projection: { addresses: addresses.length, labels } };
      },
    },
    "assignment-pdf": {
      subject: async (ctx) => {
        const committed = vectors(ctx);
        const course = courseOf(committed);
        const viewer = committed.viewer["sample-exercise"]!;
        const seen: Record<string, unknown> = {};
        for (const locale of LOCALES) {
          const session = stubSession();
          await mount(overview(session, course, "assignments", locale, committed.posters));
          equal(document.querySelectorAll("iframe").length, 0);
          notEqual(pane("sample-exercise").querySelector("[data-assignment-viewer='waiting']"), null);
          await cleanup();
          await mount(overview(session, course, "sample-exercise", locale, committed.posters));
          const page = pane("sample-exercise");
          ok(!page.hasAttribute("inert"));
          const frame = page.querySelector<HTMLIFrameElement>("iframe")!;
          const url = new URL(frame.getAttribute("src")!, "http://site.test");
          equal(url.pathname, viewer[locale]);
          equal(url.origin, "http://site.test");
          equal(frame.getAttribute("title"), locale === "en" ? "Finger Exercise (PDF)" : "Fingerübung (PDF)");
          equal(frame.getAttribute("lang"), locale);
          const links = [...page.querySelectorAll<HTMLAnchorElement>("a")];
          const download = links.find((link) => link.textContent?.includes(locale === "en" ? "Download PDF" : "PDF herunterladen"))!;
          equal(download.getAttribute("download"), `sample-exercise-${locale}.pdf`);
          equal(new URL(download.href).pathname, viewer[locale]);
          const tab = links.find((link) => link.textContent?.includes(locale === "en" ? "Open in new tab" : "In neuem Tab öffnen"))!;
          equal(tab.getAttribute("target"), "_blank");
          equal(tab.getAttribute("rel"), "noopener noreferrer");
          equal(new URL(tab.href).pathname, viewer[locale]);
          const order = [...page.querySelectorAll("a[href], button, iframe")].map((element) => element.tagName);
          ok(order.indexOf("IFRAME") > order.lastIndexOf("BUTTON"));
          ok(order.indexOf("IFRAME") > order.indexOf("A"));
          const back = [...page.querySelectorAll("button")].find((button) => button.textContent?.includes(locale === "en" ? "Back to assignments" : "Zurück zu den Übungen"))!;
          await click(back);
          deepStrictEqual(session.open.calls.at(-1), [{ screen: "home", page: "assignments" }]);
          seen[locale] = { frame: url.pathname, download: download.getAttribute("download") };
          await cleanup();
        }
        const session = stubSession();
        await mount(overview(session, course, "sample-task", "en", committed.posters));
        await act(async () => undefined);
        await press("Escape");
        deepStrictEqual(session.open.calls.at(-1), [{ screen: "home", page: "assignments" }]);
        await cleanup();
        return { projection: seen };
      },
    },
    "assignment-cards": {
      subject: async (ctx) => {
        const committed = vectors(ctx);
        const course = courseOf(committed);
        const seen: Record<string, unknown> = {};
        for (const locale of LOCALES) {
          await mount(overview(stubSession(), course, "assignments", locale, committed.posters));
          for (const assignment of committed.assignments) {
            const card = document.querySelector<HTMLElement>(`[data-card="assignment:${assignment.id}"]`)!;
            const title = [...card.querySelectorAll("a")].find((link) => link.textContent?.includes(assignment.title[locale]))!;
            equal(title.getAttribute("href"), `#${assignment.id}`);
            ok(card.textContent!.includes(assignment.description[locale]));
            const download = card.querySelector<HTMLAnchorElement>("a[download]")!;
            equal(new URL(download.href, "http://site.test").pathname, committed.viewer[assignment.id]![locale]);
            equal(download.getAttribute("download"), assignment.documents[locale].file);
            seen[`${assignment.id}/${locale}`] = download.getAttribute("download");
          }
          await cleanup();
        }
        return { projection: seen };
      },
    },
    "clip-cards": {
      subject: async (ctx) => {
        const committed = vectors(ctx);
        const course = courseOf(committed);
        const seen: Record<string, unknown> = {};
        await mount(overview(stubSession(), course, "clips", "en", committed.posters));
        for (const clip of committed.clips) {
          const card = document.querySelector<HTMLElement>(`[data-card="clip:${clip.id}"]`)!;
          equal([...card.querySelectorAll("a")].find((link) => link.textContent?.includes(clip.title.en))?.getAttribute("href"), `#${clip.id}`);
          const poster = card.querySelector<HTMLImageElement>("[data-clip-poster] img");
          const built = committed.posters[clip.poster.file];
          if (built === undefined) equal(poster, null);
          else {
            equal(poster!.getAttribute("src"), built);
            equal(poster!.getAttribute("alt"), "");
            equal(poster!.getAttribute("loading"), "lazy");
          }
          ok(!card.textContent!.includes(clip.description.en));
          equal(card.querySelector("[data-clip-poster]")!.hasAttribute("data-unavailable"), clip.urls?.en === undefined);
        }
        const soon = document.querySelector<HTMLElement>('[data-card="clip:clip-soon"]')!;
        equal(soon.querySelector("[data-clip-state='soon']")?.textContent?.trim(), "Coming soon");
        equal(soon.querySelector("a[target]"), null);
        notEqual(soon.querySelector("[data-clip-poster][data-unavailable] [data-course-unavailable-tint]"), null);
        const placeholder = document.querySelector<HTMLElement>('[data-card="clip:clip-german"]')!;
        equal(placeholder.querySelector("[data-clip-poster] img"), null);
        match(placeholder.querySelector("[data-clip-poster]")!.textContent ?? "", /🎬/u);
        await cleanup();
        for (const locale of LOCALES) {
          await mount(overview(stubSession(), course, "clips", locale, committed.posters));
          for (const clip of committed.clips) {
            const card = document.querySelector<HTMLElement>(`[data-card="clip:${clip.id}"]`)!;
            const expected = committed.watch[clip.id]![locale];
            const link = card.querySelector<HTMLAnchorElement>("a[target='_blank']");
            if (expected === null) {
              equal(link, null, `${clip.id}/${locale}`);
              equal(card.querySelector("[data-clip-state='soon']")?.textContent?.trim(), locale === "en" ? "Coming soon" : "Folgt bald");
            } else {
              equal(link!.href, new URL(expected).href, `${clip.id}/${locale}`);
              equal(link!.getAttribute("rel"), "noopener noreferrer");
              ok(link!.getAttribute("aria-label")!.includes(clip.title[locale]));
              equal(link!.textContent?.trim(), locale === "en" ? "Watch clip" : "Clip ansehen");
              equal(card.querySelector("[data-clip-state='soon']"), null);
            }
            seen[`${clip.id}/${locale}`] = expected;
          }
          await cleanup();
        }
        return { projection: seen };
      },
    },
    "clip-page": {
      subject: async (ctx) => {
        const committed = vectors(ctx);
        const session = stubSession();
        await mount(overview(session, courseOf(committed), "clip-hosted", "en", committed.posters));
        const page = pane("clip-hosted");
        equal(page.querySelector("[data-clip-poster] img")?.getAttribute("src"), "/assets/Sample_02_Hosted-AbCd1234.png");
        equal([...page.querySelectorAll("a")].find((link) => /Watch clip/u.test(link.textContent ?? ""))?.getAttribute("href"), "https://videos.example.org/en/hosted");
        await click([...page.querySelectorAll("button")].find((button) => button.textContent?.includes("Back to learning clips"))!);
        deepStrictEqual(session.open.calls.at(-1), [{ screen: "home", page: "clips" }]);
        await cleanup();
        return { projection: { back: session.open.calls.at(-1) } };
      },
    },
  },
});
