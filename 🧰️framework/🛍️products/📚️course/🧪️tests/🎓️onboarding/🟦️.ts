/** 🎓️ Subject adapter of the onboarding case: the overview, the introduction and the identity question of `@semio-tech/course-react` run in a jsdom window of their own and are driven through the events a learner causes.
 *
 * @see ./🥒️.feature
 * @see ../../🎯️targets/⚛️react/🔨️modules/📚️app/🟦️.tsx
 */
import { deepStrictEqual, equal, notEqual, ok } from "node:assert/strict";
import { JSDOM } from "jsdom";
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import type { CourseView } from "@semio-tech/course";

const VECTORS = "shared://🎓️onboarding/🔣️.json";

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

const { act, createElement: h } = await import("react");
const { createRoot } = await import("react-dom/client");
const { CourseApp, CourseIntroduction, COURSE_LANGUAGE_ANCHOR, HomeScreen, IdentityScreen, ProctorUnavailable, courseIntroduction, courseText, evolveCourseState, homePages, initialCourseState, loadCourseLocales, localStore, memoryStorageOrigin, readPreferences, wholeMaterial } = await import("@semio-tech/course-react");
await loadCourseLocales();

type Vectors = { readonly pages: readonly string[]; readonly visits: readonly { readonly introduced: boolean; readonly identified: boolean; readonly screen: string }[]; readonly anchors: readonly (string | null)[] };

const course: CourseView = {
  id: "onboarding",
  title: { en: "Quizzes", de: "Quizze" },
  introduction: { title: { en: "Welcome", de: "Willkommen" }, paragraphs: [{ en: "Learn by playing.", de: "Spielend lernen." }] },
  quizzes: [],
  badges: [],
};
const initial = (introduced = false) => initialCourseState({ introduced, course, learner: undefined, learnerView: undefined, runs: {} } as never);

/** 🧫️ The committed vectors. */
function vectors(ctx: AdapterContext): Vectors {
  return JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as Vectors;
}

/** 🕵️ A spy: a function that records its calls. */
function spy<A extends unknown[], R>(body: (...args: A) => R = (() => undefined) as () => R) {
  const calls: A[] = [];
  return Object.assign((...args: A): R => (calls.push(args), body(...args)), { calls });
}

/** 🎛️ A session double: the doors a learner opens. */
function session() {
  return { open: spy(), identify: spy(async () => undefined), refreshLeaderboard: spy(async () => ({ answered: true as const })), refreshCrowd: spy(async () => undefined) };
}

/** ⏳️ Settles until the condition holds, within the time given. */
async function waitFor(condition: () => boolean, ms = 20_000): Promise<void> {
  const until = Date.now() + ms;
  while (!condition()) {
    if (Date.now() > until) throw new Error("the page never reached the awaited state");
    await act(async () => new Promise((resolve) => setTimeout(resolve, 25)));
  }
}

const veil = () => document.querySelector('[data-slot="introduction-veil"]');
const dialog = () => document.querySelector('[role="dialog"]');
const buttonNamed = (name: string) => [...document.querySelectorAll("button")].find((button) => (button.textContent ?? "").trim() === name);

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
  await act(async () => {
    (element as HTMLElement).focus();
    (element as HTMLElement).click();
  });
}

/** ⌨️ A key pressed with focus where it is. */
async function press(key: string): Promise<void> {
  await act(async () => {
    const target = document.activeElement ?? document.body;
    target.dispatchEvent(new window.KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
    target.dispatchEvent(new window.KeyboardEvent("keyup", { key, bubbles: true, cancelable: true }));
  });
}


export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "first-visit": {
      subject: (ctx) => {
        const committed = vectors(ctx);
        const screens = committed.visits.map((visit) => initialCourseState({ ...initial(visit.introduced), learner: visit.identified ? { id: "a".repeat(32) } : undefined } as never).step.screen);
        deepStrictEqual(screens, committed.visits.map((visit) => visit.screen));
        deepStrictEqual(homePages(), committed.pages);
        const visited = { ...initial(), step: { screen: "home" as const, page: "prefs" } };
        const dismissed = evolveCourseState(visited as never, { type: "introduction-read" } as never);
        equal(dismissed.introduced, true);
        deepStrictEqual(dismissed.step, visited.step);
        return { projection: { screens, pages: homePages(), dismissedStep: dismissed.step } };
      },
    },
    "introduction-chrome": {
      subject: async (ctx) => {
        const committed = vectors(ctx);
        const seen: Record<string, unknown> = {};
        for (const locale of ["en", "de"] as const) {
          const steps = courseIntroduction(course, locale).steps;
          deepStrictEqual(steps.map((step) => step.introduce), committed.anchors);
          deepStrictEqual(steps.map((step) => step.show), committed.anchors.map((anchor) => (anchor === null ? [COURSE_LANGUAGE_ANCHOR] : [])));
          const dismiss = spy();
          await mount(h(CourseIntroduction, { course, locale, onDismiss: dismiss } as never));
          await waitFor(() => veil() !== null);
          equal(document.querySelector('[data-slot="introduction-info-box-title"]')?.textContent, course.introduction.title[locale]);
          await press("Escape");
          equal(dismiss.calls.length, 1);
          seen[locale] = steps.length;
          await cleanup();
        }
        return { projection: seen };
      },
    },
    "guest-overview": {
      subject: async () => {
        const client = session();
        const preferences = readPreferences(localStore(memoryStorageOrigin().tab(), course.id));
        await mount(h(HomeScreen, { session: client as never, state: initial(true), text: courseText("en"), locale: "en", preferences, onPreferences: () => undefined } as never));
        notEqual(document.querySelector('[data-course-grid="root"]'), null);
        equal(document.querySelector('[data-layered-card="intro"]'), null);
        await waitFor(() => buttonNamed(courseText("en")("course.identity.submit")) !== undefined);
        await click(buttonNamed(courseText("en")("course.identity.submit"))!);
        deepStrictEqual(client.open.calls.at(-1), [{ screen: "identity" }]);
        await cleanup();
        return { projection: { opened: client.open.calls.at(-1) } };
      },
    },
    "identity-dialog": {
      subject: async () => {
        const client = session();
        await mount(h(IdentityScreen, { session: client as never, text: courseText("en") } as never));
        await waitFor(() => dialog()?.getAttribute("aria-modal") === "true");
        await press("Escape");
        deepStrictEqual(client.open.calls.at(-1), [{ screen: "home" }, true]);
        await cleanup();
        return { projection: { closed: client.open.calls.at(-1) } };
      },
    },
    "introduction-is-remembered": {
      subject: async () => {
        const storage = memoryStorageOrigin().tab();
        const store = localStore(storage, course.id);
        await mount(h(CourseApp, { proctor: "", tenant: course.id, languages: ["en"], storage, transport: () => ({ send: async () => { throw new ProctorUnavailable("test outage"); } }), material: wholeMaterial({ schema: "semio.course/v1", ...course, quizzes: [], badges: [] } as never, []), timing: { minMs: 60_000, maxMs: 60_000 } } as never));
        await waitFor(() => [...document.querySelectorAll("h1")].some((heading) => heading.textContent === "Course"));
        const overview = [...document.querySelectorAll("h1")].find((heading) => heading.textContent === "Course")!;
        await waitFor(() => veil() !== null);
        equal(dialog(), null);
        await press("Escape");
        equal(store.read("introduced"), true);
        await waitFor(() => buttonNamed("Continue") !== undefined);
        const signIn = buttonNamed("Continue")!;
        await click(signIn);
        await waitFor(() => dialog() !== null);
        equal(dialog()!.getAttribute("aria-modal"), "true");
        ok(overview.isConnected);
        await press("Escape");
        await waitFor(() => dialog() === null);
        equal(document.activeElement, signIn);
        const navigation = document.querySelector('nav[aria-label="Main navigation"]')!;
        await click([...navigation.querySelectorAll("button")].find((button) => (button.textContent ?? "").trim() === "Introduction")!);
        await waitFor(() => veil() !== null);
        await cleanup();
        return { projection: { introduced: store.read("introduced"), mounted: true } };
      },
    },
  },
});
