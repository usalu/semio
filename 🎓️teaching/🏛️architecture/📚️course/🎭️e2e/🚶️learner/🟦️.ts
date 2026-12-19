/** 🚶️ The learner the end-to-end specs drive: a device (one browser context, as one person's browser) that fails its test
 * on any console error, page error or failed request it did not announce, the steps of the journey (arrive, read the
 * introduction, identify, start, answer, submit), and the course's own sources, from which every answer is computed by
 * item id — sheets are drawn and shuffled per run, so nothing here ever answers by position.
 *
 * Elements are found by the hooks the client renders for styles, presence and tests (`data-card`, `data-layered-*`,
 * `data-course-item`, `data-overview-card-action`, …) and by role; what is asserted as text comes from the course sources
 * in the learner's language.
 * @see ../🟦️.ts — the gate that boots the stack
 * @see ../../🔣️.json — the course; its quizzes hold the solutions
 * @see ../../../../../🧰️framework/🛍️products/📚️course/🎯️targets/⚛️react/🟦️.tsx — the client under test */
import { readFileSync } from "node:fs";
import { swipeAttemptLimit, swipeNavigationProgress } from "./👆️progress/🟦️.ts";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test as base, type Browser, type BrowserContext, type Locator, type Page } from "@playwright/test";

//#region 🧾️Stack
const here = dirname(fileURLToPath(import.meta.url));
const site = resolve(here, "../..");

/** 🗺️ The topology the specs run in: `dev` (one origin through the dev proxy) or `rehearsal` (static site, proctor on
 * another origin). */
export const TOPOLOGY = (process.env.TEACHING_ARCHITECTURE_COURSE_E2E_TOPOLOGY ?? "dev") as "dev" | "rehearsal";

/** 🛂️ The proctor origin of the stack under test. */
export const PROCTOR_ORIGIN = process.env.TEACHING_ARCHITECTURE_COURSE_E2E_PROCTOR ?? "";

const CONTROL = process.env.TEACHING_ARCHITECTURE_COURSE_E2E_CONTROL ?? "";

/** 🎛️ Takes the stack's proctor away (`stop`) or brings it back and waits until it is ready (`start`), or freezes it (`pause`: it takes requests in and answers none, like a host that starves its processes) and thaws it again (`resume`: every request it took in meanwhile is decided then, in arrival order). */
export async function proctor(action: "stop" | "start" | "pause" | "resume"): Promise<void> {
  const answer = await fetch(`${CONTROL}/proctor/${action}`, { method: "POST" });
  if (answer.status !== 204) throw new Error(`the stack could not ${action} its proctor: ${answer.status} ${await answer.text()}`);
}
//#endregion 🧾️Stack

//#region 📚️Course
/** 🗣️ A language of the site. */
export type Locale = "en" | "de";

/** 🌐️ Both languages, in no order of preference. */
export const LOCALES: readonly Locale[] = ["en", "de"];

/** 🌍️ A text of the course in both languages. */
export type Text = Readonly<Record<Locale, string>>;

/** 📏️ A quantity of a sorting task or a matching dimension. */
export interface SourceQuantity {
  readonly label: Text;
  readonly short?: Text;
  readonly unit: string;
  readonly prefixed: boolean;
  readonly additive: boolean;
}

/** 🧩️ An item of a task as authored, with its solution: the category it belongs to, its value, or its value per
 * dimension. */
export interface SourceItem {
  readonly id: string;
  readonly label: Text;
  readonly short?: Text;
  readonly explanation: Text;
  readonly category?: string;
  readonly value?: number;
  readonly values?: Readonly<Record<string, number>>;
}

/** 📝️ A task as authored. */
export interface SourceTask {
  readonly kind: "classification" | "sorting" | "matching";
  readonly id: string;
  readonly title: Text;
  readonly items: readonly SourceItem[];
  readonly draw?: number;
  readonly pool?: { readonly seconds: number; readonly slots: readonly (readonly string[])[] };
  readonly categories?: readonly { readonly id: string; readonly label: Text; readonly short?: Text; readonly description?: Text; readonly profile?: Readonly<Record<string, number>> }[];
  readonly axes?: readonly { readonly id: string; readonly label: Text; readonly short?: Text; readonly unit?: string }[];
  readonly quantity?: SourceQuantity;
  readonly dimensions?: readonly { readonly id: string; readonly quantity: SourceQuantity }[];
}

/** ❓️ A quiz as authored. */
export interface SourceQuiz {
  readonly id: string;
  readonly title: Text;
  readonly short?: Text;
  readonly description: Text;
  readonly tasks: readonly SourceTask[];
}

/** ⛰️ The challenge a run is played at, from the least to the most demanding. */
export type Challenge = "easy" | "medium" | "hard" | "expert";

/** 🏔️ Every challenge in rising order. */
export const CHALLENGES: readonly Challenge[] = ["easy", "medium", "hard", "expert"];

/** 💰️ The points a perfect run earns at each challenge (design §1 of the challenge levels). */
export const PAR: Readonly<Record<Challenge, number>> = { easy: 100, medium: 200, hard: 300, expert: 400 };

/** 🔑️ Whether a challenge shows the keys — the values to sort by and the cards to match — or asks to guess them. */
export const KEYS_SHOWN: Readonly<Record<Challenge, boolean>> = { easy: true, medium: true, hard: false, expert: false };

/** 🏷️ The name of every challenge as the site writes it. */
export const CHALLENGE_NAMES: Readonly<Record<Challenge, Text>> = {
  easy: { en: "Easy", de: "Leicht" },
  medium: { en: "Medium", de: "Mittel" },
  hard: { en: "Hard", de: "Schwer" },
  expert: { en: "Expert", de: "Experte" },
};

/** 🏅️ A badge as authored. */
export interface SourceBadge {
  readonly id: string;
  readonly label: Text;
  readonly rule: { readonly kind: string; readonly quiz?: string; readonly taskKind?: string; readonly challenge?: Challenge };
}

function json<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

/** 📚️ The course the site offers, as authored. */
export const COURSE = json<{ readonly id: string; readonly title: Text; readonly introduction: { readonly title: Text; readonly paragraphs: readonly Text[] }; readonly quizzes: readonly string[]; readonly topics: readonly { readonly id: string; readonly emoji: string; readonly title: Text; readonly quizzes: readonly string[] }[]; readonly badges: readonly SourceBadge[] }>(resolve(site, "🔣️.json"));

/** 🏠️ The language the site speaks until its learner chooses another, as the deployment names it. */
export const SITE_LOCALE = json<{ readonly site: { readonly language: Locale } }>(resolve(site, "🚀️deploy/🔣️.json")).site.language;

/** 🎓️ The quizzes of the course in course order, with their solutions. */
export const QUIZZES: readonly SourceQuiz[] = COURSE.quizzes.map((path) => json<SourceQuiz>(resolve(site, path)));

/** 🧠️ The quiz `id` of the course. */
export function quizOf(id: string): SourceQuiz {
  const quiz = QUIZZES.find((candidate) => candidate.id === id);
  if (quiz === undefined) throw new Error(`the course has no quiz ${id}`);
  return quiz;
}

/** 🎖️ The badge `id` of the course. */
export function badgeOf(id: string): SourceBadge {
  const badge = COURSE.badges.find((candidate) => candidate.id === id);
  if (badge === undefined) throw new Error(`the course has no badge ${id}`);
  return badge;
}

/** 🎗️ The badges a learner holds who has played exactly `perfect` (quiz ids) once each, without a mistake, at
 * `challenge`: a badge for perfection counts only from the least challenge its rule names. */
export function badgesFor(perfect: readonly string[], challenge: Challenge = "medium"): readonly SourceBadge[] {
  const played = new Set(perfect);
  return COURSE.badges.filter((badge) => {
    if (badge.rule.kind === "completed-quizzes") return QUIZZES.every((quiz) => played.has(quiz.id));
    if (badge.rule.challenge !== undefined && CHALLENGES.indexOf(challenge) < CHALLENGES.indexOf(badge.rule.challenge)) return false;
    if (badge.rule.kind === "perfect-quiz") return played.has(badge.rule.quiz!);
    const asked = QUIZZES.filter((quiz) => badge.rule.quiz === undefined || quiz.id === badge.rule.quiz).flatMap((quiz) => quiz.tasks.filter((task) => badge.rule.taskKind === undefined || task.kind === badge.rule.taskKind).map(() => quiz.id));
    return asked.length > 0 && asked.every((quiz) => played.has(quiz));
  });
}

/** 📋️ The task `id` of `quiz` as authored. */
export function taskOf(quiz: SourceQuiz, id: string): SourceTask {
  const task = quiz.tasks.find((candidate) => candidate.id === id);
  if (task === undefined) throw new Error(`quiz ${quiz.id} has no task ${id}`);
  return task;
}

/** 🧱️ The item `id` of `task` as authored. */
export function itemOf(task: SourceTask, id: string): SourceItem {
  const item = task.items.find((candidate) => candidate.id === id);
  if (item === undefined) throw new Error(`task ${task.id} has no item ${id}`);
  return item;
}

/** 📶️ `ids` in the true ascending order of a sorting task: by value, ties in the order they were authored. */
export function ascending(task: SourceTask, ids: readonly string[]): readonly string[] {
  const authored = new Map(task.items.map((item, index) => [item.id, index]));
  return [...ids].sort((left, right) => itemOf(task, left).value! - itemOf(task, right).value! || authored.get(left)! - authored.get(right)!);
}
//#endregion 📚️Course

//#region 🖥️Device
/** 🚧️ What a device saw go wrong, as one line each. */
type Problems = string[];

/** 🖥️ One person's browser: its page, its language, and everything that went wrong in it — console errors, page
 * errors, failed requests, and every violation of the document's content security policy. `expectingFailures` runs
 * `body` while failed requests and console errors are expected (the proctor is away) and returns how many it saw; a
 * policy violation is never expected. */
export interface Device {
  readonly context: BrowserContext;
  readonly page: Page;
  readonly locale: Locale;
  readonly problems: Problems;
  expectingFailures(body: () => Promise<void>): Promise<number>;
}

const BROWSER_LOCALES: Readonly<Record<Locale, string>> = { en: "en-GB", de: "de-DE" };

/** 🔎️ Watches `page` for problems. A socket the page leaves while it still connects is closed only once it opened, so
 * Chromium's "WebSocket is closed before the connection is established" is a problem like any other socket error. */
function watch(page: Page, problems: Problems, tolerated: { on: boolean; seen: number }): void {
  const report = (line: string): void => {
    if (tolerated.on) tolerated.seen += 1;
    else problems.push(line);
  };
  page.on("console", (message) => {
    if (message.type() === "error") report(`console error: ${message.text()} (${message.location().url})`);
  });
  page.on("pageerror", (error) => report(`page error: ${error.message}`));
  page.on("requestfailed", (request) => {
    const reason = request.failure()?.errorText ?? "";
    if (reason !== "net::ERR_ABORTED") report(`request failed: ${request.method()} ${request.url()} ${reason}`);
  });
  page.on("response", (response) => {
    if (response.status() >= 400) report(`request answered ${response.status()}: ${response.request().method()} ${response.url()}`);
  });
  page.on("websocket", (socket) => socket.on("socketerror", (error) => report(`socket error: ${socket.url()} ${error}`)));
}

/** 🔋️ Opens a device of the gate as it is: the verdict of the quiz's device-power module follows the memory, cores, link and sustained frame times of the browser, never one slow cold load. */
async function openDevice(browser: Browser, options: Parameters<Browser["newContext"]>[0], locale: Locale, language: string): Promise<Device> {
  const context = await browser.newContext({ ...options, locale: language });
  const problems: Problems = [];
  await context.exposeBinding("courseSecurityViolation", (_source, violation: string) => void problems.push(`content security policy: ${violation}`));
  await context.addInitScript(() =>
    document.addEventListener("securitypolicyviolation", (event) => (window as unknown as { courseSecurityViolation(violation: string): void }).courseSecurityViolation(`${event.effectiveDirective} blocked ${event.blockedURI || "inline code"} in ${event.documentURI}`)),
  );
  const page = await context.newPage();
  const tolerated = { on: false, seen: 0 };
  watch(page, problems, tolerated);
  return {
    context,
    page,
    locale,
    problems,
    expectingFailures: async (body) => {
      tolerated.on = true;
      tolerated.seen = 0;
      try {
        await body();
      } finally {
        tolerated.on = false;
      }
      return tolerated.seen;
    },
  };
}

/** 🧪️ The test of the gate: `device(locale)` opens a fresh device (empty storage) in the window of the running project,
 * whose browser asks for `language` (by default the British or German of `locale`, the language its learner reads and
 * {@link arrive} chooses where the site's own is another), in the window of `window` where a spec holds another kind of device beside it (a phone beside a desktop);
 * when the test ends every device is closed and the test fails if any of them saw a console error, a page error or a
 * failed request outside an announced shortage. */
export const test = base.extend<{ device: (locale?: Locale, language?: string, window?: Pick<NonNullable<Parameters<Browser["newContext"]>[0]>, "viewport" | "isMobile" | "hasTouch">) => Promise<Device> }>({
  device: async ({ browser }, use, info) => {
    const opened: Device[] = [];
    const { viewport, isMobile, hasTouch, baseURL } = info.project.use;
    await use(async (locale = "en", language = BROWSER_LOCALES[locale], window = { viewport, isMobile, hasTouch }) => {
      const device = await openDevice(browser, { ...window, baseURL }, locale, language);
      opened.push(device);
      return device;
    });
    for (const device of opened) await device.expectingFailures(() => device.context.close());
    expect(opened.flatMap((device, index) => device.problems.map((problem) => `device ${index + 1}: ${problem}`))).toEqual([]);
  },
});

export { expect };
//#endregion 🖥️Device

//#region 🔎️Places
/** 🃏️ The card of `id` on the overview (`learner`, a quiz id, `intro`, `board`, `badges`, `prefs`). */
export function card(page: Page, id: string): Locator {
  return activeOverview(page).locator(`[data-layered-card="${id}"]`).and(page.locator(":not([inert] *)"));
}

/** 🔗️ The title link of the overview card of `id`: the way into the page of a card that has no action of its own (`board`, `badges`). */
export function titleLink(page: Page, id: string): Locator {
  return card(page, id).locator(`a[href="#${id}"]`).first();
}

/** 🪆️ The overview accepting input, excluding the live grids inside inert previews. */
export function activeOverview(page: Page): Locator {
  return page.locator('[data-course-grid][data-grid-active] > [data-layered-overview]');
}

/** 🌳️ Opens a grid's containing page through the address before its cards receive input — once the client stands: it mounts
 * after its texts have arrived, and an address set before the mount is read as the arrival address, which a screen other than the overview discards.
 * The active grid then has to sit on the root overview's frame. Both rectangles are read in the page, so a root overview
 * that is already mounted is not waited on through a second attachment check after the test budget has closed the browser. */
export async function openGrid(device: Pick<Device, "page">, id?: string): Promise<void> {
  await expect(device.page.locator("#course-main")).toBeAttached();
  await device.page.evaluate((target) => (window.location.hash = target ?? ""), id);
  await expect(device.page.locator(`[data-course-grid="${id ?? "root"}"][data-grid-active]`)).toBeVisible();
  await expect.poll(() => device.page.evaluate(() => {
    const root = document.querySelector<HTMLElement>('[data-course-grid="root"] > [data-layered-overview]');
    const shown = document.querySelector<HTMLElement>('[data-course-grid][data-grid-active] > [data-layered-overview]');
    if (root === null || shown === null) return Number.POSITIVE_INFINITY;
    const frame = root.getBoundingClientRect();
    const box = shown.getBoundingClientRect();
    if (frame.width <= 0 || frame.height <= 0 || box.width <= 0 || box.height <= 0) return Number.POSITIVE_INFINITY;
    return Math.max(Math.abs(box.x - frame.x), Math.abs(box.y - frame.y), Math.abs(box.width - frame.width), Math.abs(box.height - frame.height));
  })).toBeLessThan(0.5);
}

/** 📂️ Opens the overview containing an authored quiz, using the course's topic membership. */
export async function openQuizGrid(device: Pick<Device, "page">, quiz: string): Promise<void> {
  await openGrid(device, COURSE.topics.find((topic) => topic.quizzes.includes(quiz))?.id ?? "quizzes");
}

/** 📄️ The page behind the card of `id`. */
export function pane(page: Page, id: string): Locator {
  return page.locator(`[data-layered-pane="${id}"]`);
}

/** 🎬️ The main action of a card, page or dialog (start, confirm, continue, …): a primary cell of a button group or a primary footer action. */
export function primary(scope: Locator | Page): Locator {
  return scope.locator('[data-overview-card-action="primary"], [data-variant="primary"]');
}

/** 📤️ The submit button of the run screen in front: a primary cell once every task is answered, a secondary one before; disabled in the accessible sense (`aria-disabled`) while the run cannot be submitted. */
export function runSubmit(page: Page): Locator {
  return screen(page, "run").locator('button[data-layout="cell"]');
}

/** ▶️ The action of a quiz's tile on the overview (start, resume or start again): the rightmost of its footer. */
export function tileAction(scope: Locator | Page): Locator {
  return scope.locator("button[data-overview-card-action]").last();
}

/** 🎴️ The other actions of a card. */
export function secondary(scope: Locator | Page): Locator {
  return scope.locator('[data-overview-card-action="secondary"]');
}

/** 🚏️ A way of the navbar (`overview`, `back`, `forward`, `up`); it carries `aria-disabled` where it leads nowhere. */
export function way(page: Page, name: "overview" | "back" | "forward" | "up"): Locator {
  return page.locator(`nav [data-course-nav="${name}"]`);
}

/** 🪧️ A card of the screen in front (`introduction`, `identity`, `run`, `task`, `results`, `task-result`, `dialog`). */
export function screen(page: Page, name: string): Locator {
  if (name === "introduction") return page.locator('[data-slot="introduction-coachmark"]');
  if (name === "identity") return page.getByRole("dialog", { name: /^(?:How do you want to appear\?|Wie möchtest du erscheinen\?)$/u });
  return page.locator(`#course-main [data-card="${name}"]`).and(page.locator(":not([inert] *)"));
}

/** 🤫️ Waits until the page has stopped replacing elements: a change of text size or viewport makes the overview measure its cards again
 * and, when it changes between strip and swipe, mount its pages anew, which drops the focus a test has just set. Resolves after
 * `quietMs` without a removed element outside the pet layer: that layer is decoration over the page that never moves a card, and
 * the sparks of a flame or the puffs of a pet that arrives remove elements all the time. Gives up after `limitMs` and names
 * who kept replacing what. */
export async function layoutQuiet(page: Page, quietMs = 800, limitMs = 60_000): Promise<void> {
  const culprits = await page.evaluate(([quiet, limit]) => new Promise<string[] | null>((resolve) => {
    const seen = new Map<string, number>();
    let timer = window.setTimeout(() => done(null), quiet);
    const place = (node: Node): string => {
      const chain: string[] = [];
      for (let at = node instanceof Element ? node : node.parentElement; at !== null && chain.length < 4; at = at.parentElement) chain.push(`${at.tagName.toLowerCase()}${at.id === "" ? "" : `#${at.id}`}${typeof at.className === "string" && at.className !== "" ? `.${at.className.split(" ")[0]}` : ""}`);
      return chain.join(" < ");
    };
    const observer = new MutationObserver((records) => {
      const removing = records.filter((record) => record.removedNodes.length > 0 && !(record.target instanceof Element ? record.target : record.target.parentElement)?.closest(".pet-layer"));
      if (removing.length === 0) return;
      for (const record of removing) {
        const key = `${place(record.target)} | ${[...record.removedNodes].map((node) => (node instanceof Element ? node.outerHTML.slice(0, 160) : node.nodeName)).join(",")}`;
        seen.set(key, (seen.get(key) ?? 0) + 1);
      }
      window.clearTimeout(timer);
      timer = window.setTimeout(() => done(null), quiet);
    });
    const hopeless = window.setTimeout(() => done([...seen.entries()].sort((one, other) => other[1] - one[1]).slice(0, 6).map(([where, times]) => `${times} x ${where}`)), limit);
    function done(failed: string[] | null): void {
      observer.disconnect();
      window.clearTimeout(timer);
      window.clearTimeout(hopeless);
      resolve(failed);
    }
    observer.observe(document.body, { childList: true, subtree: true });
  }), [quietMs, limitMs] as const);
  if (culprits !== null) throw new Error(`the page kept replacing elements for ${limitMs} ms: ${culprits.join("; ")}`);
}

/** 🎲️ A random handle no other test uses. */
export function handle(prefix: string): string {
  return `${prefix} ${Math.random().toString(36).slice(2, 8)}`;
}
//#endregion 🔎️Places

//#region 🚶️Journey
/** 🪪️ How a learner identifies. */
export type Identity = { readonly kind: "anonymous" } | { readonly kind: "pseudonym" | "name"; readonly handle: string };

/** 🚪️ Opens the site on a device that has never been there: the introduction shows (within `timeout`, which a cold dev
 * server needs more of) in the site's own language, and a device whose learner reads the other one chooses it with the
 * language switch the introduction keeps in reach. */
export async function arrive(device: Pick<Device, "page"> & Partial<Pick<Device, "locale">>, timeout?: number): Promise<void> {
  await device.page.goto("/");
  await expect(screen(device.page, "introduction")).toBeVisible({ timeout });
  await expect(device.page.locator(".course-app")).toHaveAttribute("lang", SITE_LOCALE);
  if (device.locale === undefined || device.locale === SITE_LOCALE) return;
  await chooseLanguage(device.page, device.locale);
  await expect(device.page.locator(".course-app")).toHaveAttribute("lang", device.locale);
}

/** 🔀️ Chooses `locale` with the language switch of the navigation, which a phone keeps in its "More" dialog (closed again afterwards). */
export async function chooseLanguage(page: Page, locale: string): Promise<void> {
  const choice = page.locator(`button[lang="${locale}"][aria-pressed]`).and(page.locator(":not([inert] *)")).first();
  const more = page.getByRole("button", { name: /^(?:More|Mehr)$/u });
  const hidden = (await choice.count()) === 0;
  if (hidden) await more.click();
  await choice.click();
  if (!hidden) return expect(choice).toHaveAttribute("aria-pressed", "true");
  const dialog = page.getByRole("dialog", { name: /^(?:More|Mehr)$/u });
  if ((await dialog.count()) > 0) await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(page.locator(".course-app")).toHaveAttribute("lang", locale);
}

/** 👋️ Dismisses the overview's walkthrough; the sign-in tile of the overview then shows its identity choices. A click that a page busy booting under a crowd's load swallows is made again until the walkthrough is gone. */
export async function readIntroduction(device: Pick<Device, "page">): Promise<void> {
  await expect(async () => {
    if ((await screen(device.page, "introduction").count()) > 0) await screen(device.page, "introduction").locator('[data-slot="introduction-close"]').click({ timeout: 10_000 });
    await expect(screen(device.page, "introduction")).toHaveCount(0, { timeout: 10_000 });
  }).toPass({ timeout: 400_000, intervals: [500, 1_000, 2_000] });
  await expect(card(device.page, "learner").getByRole("radiogroup")).toBeVisible();
}

/** ➡️ The "Continue" or "Sign in" button of the sign-in tile or dialog, in either language. */
function forward(scope: Locator, last = false): Locator {
  return scope.getByRole("button", { name: last ? /^(?:Sign in|Anmelden)$/u : /^(?:Continue|Weiter)$/u });
}

/** 🔏️ Signs in through the tile of the overview and the identity dialog: the kind of identity is chosen on the tile of the overview, or in the dialog that a switch of identity opens at its first step, a pseudonym or name is typed on the second step, the last step confirms. `atRest` leaves the overview at rest instead — the pointer is moved to the corner of the navbar first and the last step is confirmed from the keyboard, so the overview mounts with no card under the pointer and sees no pointer move its camera would follow. */
export async function identify(device: Pick<Device, "page">, identity: Identity, atRest = false): Promise<void> {
  const tile = device.page.getByRole("radiogroup").and(device.page.locator(":not([inert] *)")).locator("xpath=ancestor::*[self::section or @role='dialog'][1]");
  await tile.locator(`input[type="radio"][value="${identity.kind}"]`).locator("xpath=ancestor::label[1]").click();
  await forward(tile).click();
  const dialog = screen(device.page, "identity");
  await expect(dialog).toBeVisible();
  if (identity.kind !== "anonymous") {
    await dialog.getByRole("textbox").fill(identity.handle);
    await forward(dialog).click();
  }
  if (atRest) {
    await device.page.mouse.move(1, 1);
    await forward(dialog, true).press("Enter");
  } else await forward(dialog, true).click();
  await expect(dialog).toHaveCount(0);
  await expect(activeOverview(device.page)).toBeVisible();
  await expect.poll(() => learnerId(device), { message: "the identified learner is kept on the device", timeout: 20_000 }).not.toBe("");
}

/** 🛬️ The whole first visit: arrive, read the introduction, identify — onto an overview `atRest` when asked for. */
export async function enter(device: Device, identity: Identity, atRest = false): Promise<void> {
  await arrive(device);
  await readIntroduction(device);
  await identify(device, identity, atRest);
}

/** 🎚️ Reloads the page under the hidden `show` URL argument: content journeys use `everything`, release-gating journeys `peak` for the locked previews, and the ordinary URL is `normal`. */
export async function showing(device: Device, mode: "normal" | "peak" | "everything"): Promise<void> {
  const url = new URL(device.page.url());
  url.searchParams.set("show", mode);
  await device.page.goto(url.href);
  await expect(activeOverview(device.page)).toBeVisible();
}

/** 🧑‍🎓️ The learner's name as the overview shows it. */
export async function shownName(device: Device): Promise<string> {
  return (await card(device.page, "learner").getByRole("heading").innerText()).trim();
}

/** 🆔️ The id of the learner this device acts as (its only credential), as the client keeps it. */
export async function learnerId(device: Pick<Device, "page">): Promise<string> {
  return device.page.evaluate((key) => (JSON.parse(localStorage.getItem(key) ?? "null") as { id: string } | null)?.id ?? "", `semio.course.${COURSE.id}.learner`);
}

/** 🧷️ The challenge the device remembers for the next run of `quiz`: the one last chosen on its page, at first `medium`. */
export async function rememberedChallenge(device: Device, quiz: string): Promise<Challenge> {
  return device.page.evaluate(([key, id]) => (JSON.parse(localStorage.getItem(key) ?? "null") as { challenges?: Record<string, Challenge> } | null)?.challenges?.[id] ?? "medium", [`semio.course.${COURSE.id}.preferences`, quiz] as const);
}

/** ☑️ Opens the page of `quiz` and chooses `challenge` in its chooser; the device remembers it for the next run. */
export async function chooseChallenge(device: Device, quiz: string, challenge: Challenge): Promise<void> {
  await device.page.evaluate((id) => (window.location.hash = id), quiz);
  const page = pane(device.page, quiz);
  await expect(page).toHaveAttribute("data-opened", "");
  const choice = page.locator(`input[type="radio"][value="${challenge}"]`);
  await choice.locator("xpath=ancestor::label[1]").click();
  await expect(choice).toBeChecked();
  await expect.poll(() => rememberedChallenge(device, quiz)).toBe(challenge);
}

/** ▶️ Plays `quiz` at `challenge` and waits for the run, which names its challenge. At the challenge the device remembers,
 * the main action of the quiz's card (start, resume or start again); at another one, the quiz's page: the challenge
 * chosen there, then its main action — discarding a run still open at another challenge when the page asks. */
export async function playQuiz(device: Device, quiz: string, challenge: Challenge = "medium"): Promise<void> {
  if ((await rememberedChallenge(device, quiz)) === challenge) {
    await openQuizGrid(device, quiz);
    if (await activeOverview(device.page).getAttribute("data-mode") === "swipe") await swipeTo(device, quiz);
    await tileAction(card(device.page, quiz)).click();
  }
  else {
    await chooseChallenge(device, quiz, challenge);
    await primary(pane(device.page, quiz).locator('[data-card="quiz-challenge"]')).click();
    const discard = device.page.getByRole("alertdialog");
    await expect(screen(device.page, "run").or(discard)).toBeVisible();
    if (await discard.isVisible()) await primary(discard).click();
  }
  await expect(screen(device.page, "run")).toBeVisible();
  await expect(screen(device.page, "run")).toContainText(CHALLENGE_NAMES[challenge][device.locale]);
}

/** 👉️ Opens the task at `index` of the run on screen. */
export async function openTask(device: Device, index: number): Promise<void> {
  const step = screen(device.page, "run").locator("nav button").nth(index);
  await step.click();
  await expect(step).toHaveAttribute("aria-current", "step");
}

/** 📬️ Opens the task `task` of the run on screen, wherever this sheet put it. */
export async function openTaskById(device: Device, task: string): Promise<void> {
  const steps = screen(device.page, "run").locator("nav button");
  for (let index = 0; index < (await steps.count()); index++) {
    await openTask(device, index);
    if ((await shownTask(device)) === task) return;
  }
  throw new Error(`the run on screen has no task ${task}`);
}

/** 👁️ The id of the task on screen. */
export async function shownTask(device: Device): Promise<string> {
  return ((await screen(device.page, "task").getAttribute("data-presence-anchor")) ?? "").replace(/^task:/u, "");
}

/** ⏳️ Waits until the task on screen shows all of its items: they arrive in chunks, and a list that waits for more says so with `aria-busy`. */
export async function itemsSettled(device: Device): Promise<void> {
  await expect(screen(device.page, "task").locator('[aria-busy="true"]')).toHaveCount(0);
}

/** 🧺️ The items of the task on screen, by id, in the order they are shown. */
export async function shownItems(device: Device): Promise<readonly string[]> {
  await itemsSettled(device);
  const task = screen(device.page, "task");
  const ids = await task.locator("[data-course-item]").evaluateAll((elements) => elements.map((element) => (element as HTMLElement).dataset.courseItem ?? ""));
  if (ids.length > 0) return ids;
  const slots = await task.locator('.course-slot[data-presence-anchor^="item:"]').evaluateAll((elements) => elements.map((element) => ((element as HTMLElement).dataset.presenceAnchor ?? "").replace(/^item:/u, "")));
  return [...new Set(slots)];
}

/** ⏱️ Starts the clock of the timed task on screen and waits until the task shows; a task without a clock, or whose
 * clock runs already, is left as it is. */
export async function startClock(device: Device): Promise<void> {
  const task = screen(device.page, "task");
  const closed = task.locator('[data-clock="closed"]');
  if ((await closed.count()) === 0) return;
  await closed.getByRole("button").first().click();
  await expect(task.locator('[data-clock]:not([data-clock="closed"])')).toBeVisible();
}

/** 🚦️ The stage of the clock of the task on screen (`closed`, `running`, `thirty`, `ten`, `up`), or `undefined` on a task
 * without one. */
export async function clockOf(device: Device): Promise<string | undefined> {
  const clock = screen(device.page, "task").locator("[data-clock]");
  return (await clock.count()) === 0 ? undefined : ((await clock.first().getAttribute("data-clock")) ?? undefined);
}

/** 🔡️ The text a learner types for `value` in the base `unit`: a whole mantissa with an exponent (`3828e23 W`), which
 * reads the same in every language and needs no SI prefix. */
export function typedValue(value: number, unit: string): string {
  const [mantissa = "", exponent = "0"] = value.toExponential().split("e");
  const [whole = "", fraction = ""] = mantissa.split(".");
  return `${whole}${fraction}e${Number(exponent) - fraction.length} ${unit}`;
}

async function typeGuess(field: Locator, value: number, unit: string): Promise<void> {
  const typed = typedValue(value, unit);
  await field.fill(typed);
  await field.press("Enter");
  await expect(field).not.toHaveValue(typed);
  await expect(field).toHaveAttribute("aria-invalid", "false");
}

/** ⌨️ Types `value` (in the base unit of `quantity`) as the guess for `item` of the sorting on screen that hides its keys,
 * and commits it. */
export async function guessSorting(device: Device, item: string, value: number, quantity: SourceQuantity): Promise<void> {
  await typeGuess(screen(device.page, "task").locator(`[data-course-item="${item}"] input`), value, quantity.unit);
}

/** ✒️ Types `value` (in the base unit of `quantity`) as the guess for `item` in the dimension at `dimension` (its place
 * in the task) of the matching on screen that hides its cards, and commits it. */
export async function guessMatching(device: Device, dimension: number, item: string, value: number, quantity: SourceQuantity): Promise<void> {
  await typeGuess(screen(device.page, "task").locator("section.course-match").nth(dimension).locator(`.course-slot[data-presence-anchor="item:${item}"] input`), value, quantity.unit);
}

/** 🗝️ Whether the task on screen hides its keys: a sorting or matching that asks for typed guesses. */
export async function keysHidden(device: Device): Promise<boolean> {
  await itemsSettled(device);
  const task = screen(device.page, "task");
  return (await task.locator('[data-course-item] input, section[data-keys="hidden"]').count()) > 0;
}

/** 🙋️ A hint as shown: its kind (`compare`, `profile`, `group` or `category`) and the question it asks. */
export interface ShownHint {
  readonly kind: string;
  readonly question: string;
}

/** 💡️ The hints shown in the task on screen, by the item each stands beside (`""` for one beside no item; a matching
 * shows one per item and dimension, so ask it while a single dimension carries hints). */
export async function shownHints(device: Device): Promise<Readonly<Record<string, ShownHint>>> {
  await itemsSettled(device);
  return screen(device.page, "task")
    .locator("[data-hint]")
    .evaluateAll((elements) =>
      Object.fromEntries(
        elements.map((element) => {
          const anchor = element.closest<HTMLElement>("[data-course-item], [data-presence-anchor^='item:']");
          const question = element.querySelector<HTMLElement>(".course-hint-question")?.innerText ?? "";
          return [anchor?.dataset.courseItem ?? (anchor?.dataset.presenceAnchor ?? "").replace(/^item:/u, ""), { kind: (element as HTMLElement).dataset.hint ?? "", question }];
        }),
      ),
    );
}

/** 🤨️ How every hint question opens (design §8.4 of the challenge levels): it asks, never states. */
export const HINT_OPENING: Readonly<Record<Locale, string>> = { en: "Are you sure ", de: "Bist du sicher, dass " };

/** 🚫️ The wording of the general hints the specific questions replaced: a bare direction ("far too", "viel zu") or a
 * count of misplaced items ("wrong category", "Kategorie: 1"). */
export const GENERIC_HINT = /far too|wrong category|viel zu|Kategorie: \d/iu;

/** 🖋️ A label in the quotation marks of `locale`, as the hint questions quote items. */
export function quoted(label: string, locale: Locale): string {
  return locale === "en" ? `“${label}”` : `„${label}“`;
}

/** 📐️ Where every item of the task on screen lies, by item id: its box in whole viewport pixels (x, y, width, height). */
export async function itemBoxes(device: Device): Promise<Readonly<Record<string, readonly number[]>>> {
  await itemsSettled(device);
  return screen(device.page, "task")
    .locator("[data-course-item]")
    .evaluateAll((elements) =>
      Object.fromEntries(
        elements.map((element) => {
          const box = element.getBoundingClientRect();
          return [(element as HTMLElement).dataset.courseItem ?? "", [box.x, box.y, box.width, box.height].map(Math.round)];
        }),
      ),
    );
}

/** 🗂️ Puts `item` of the classification on screen into `category`. */
export async function classify(device: Device, item: string, category: string): Promise<void> {
  const choice = screen(device.page, "task").locator(`[data-course-item="${item}"] select`);
  await choice.selectOption(category);
  await expect(choice).toHaveValue(category);
}

/** 🤏️ Drags `item` of the classification on screen by its grip, with the mouse, into the bin of `category`, the way a
 * hand does it: it takes the grip where it is, carries a ghost that shows what the item shows, and follows the bin
 * until it lights up under the pointer, then lets go. */
export async function dragInto(device: Device, item: string, category: string): Promise<void> {
  const task = screen(device.page, "task");
  const chip = task.locator(`[data-course-item="${item}"]`);
  const bin = task.locator(`[data-course-drop="category:${category}"]`);
  const held = await chip.locator("select").inputValue();
  await chip.locator("[data-course-grip]").hover();
  await device.page.mouse.down();
  await expect(async () => {
    await bin.scrollIntoViewIfNeeded();
    const [target, view] = [await boxOf(bin), await boxOf(device.page.locator("#course-main"))];
    const [top, bottom] = [Math.max(target.y, view.y), Math.min(target.y + target.height, view.y + view.height)];
    expect(bottom).toBeGreaterThan(top);
    await device.page.mouse.move(target.x + target.width / 2, (top + bottom) / 2, { steps: 5 });
    await expect(device.page.locator(".course-drag-ghost select")).toHaveValue(held, { timeout: 1_000 });
    await expect(bin).toHaveClass(/(^| )course-drop-active( |$)/u, { timeout: 1_000 });
  }).toPass({ timeout: 20_000 });
  await device.page.mouse.up();
  await expect(device.page.locator(".course-drag-ghost")).toHaveCount(0);
  await expect(bin.locator(`[data-course-item="${item}"] select`)).toHaveValue(category);
}

/** ↕️ The items of the sorting on screen, by id, from the smallest place to the largest. */
export async function sortedItems(device: Device): Promise<readonly string[]> {
  await itemsSettled(device);
  return screen(device.page, "task")
    .locator("ol > [data-course-item]")
    .evaluateAll((elements) => elements.map((element) => (element as HTMLElement).dataset.courseItem ?? ""));
}

/** 🫴️ The action of a sorting that keeps the order it was dealt. */
const KEEP_ORDER: Text = { en: "Keep this order", de: "Reihenfolge übernehmen" };

/** 🔃️ Brings the sorting on screen into `order` (item ids, smallest first) with the move buttons — on the ladder of
 * keys where the challenge shows them. An order the sheet dealt already is kept with the sorting's own "keep" action,
 * so the task counts as answered either way. */
export async function sortInto(device: Device, order: readonly string[]): Promise<void> {
  const task = screen(device.page, "task");
  let moved = false;
  for (let place = 0; place < order.length; place++) {
    const item = order[place]!;
    for (let at = (await sortedItems(device)).indexOf(item); at > place; at--) {
      await task.locator(`[data-course-item="${item}"] .course-sort-up`).click();
      await expect.poll(async () => (await sortedItems(device)).indexOf(item)).toBe(at - 1);
      moved = true;
    }
  }
  const keep = task.getByRole("button", { name: KEEP_ORDER[device.locale], exact: true });
  if (!moved && (await keep.count()) > 0) await keep.click();
  expect(await sortedItems(device)).toEqual(order);
}

/** ⬇️ Moves `item` of the sorting on screen one place down. */
export async function moveDown(device: Device, item: string): Promise<void> {
  await screen(device.page, "task").locator(`[data-course-item="${item}"] .course-sort-down`).click();
}

/** ⚖️ How the site writes `value` of an unprefixed `quantity` in the device's language. */
export async function shownQuantity(device: Device, value: number, quantity: SourceQuantity): Promise<string> {
  if (quantity.prefixed) throw new Error(`matching by a prefixed quantity (${quantity.unit}) is not driven yet`);
  return device.page.evaluate(([amount, unit, locale]) => `${new Intl.NumberFormat(locale as string, { maximumFractionDigits: 6 }).format(amount as number)} ${unit}`, [value, quantity.unit, device.locale] as const);
}

/** 🪢️ Gives `item` of the matching on screen a card showing `label` in `dimension`: the one it holds already, else one
 * no item uses. */
export async function match(device: Device, dimension: string, item: string, label: string): Promise<void> {
  const choice = screen(device.page, "task").locator(`[data-course-drop="slot:${dimension}:${item}"] select`);
  const card = await choice.evaluate((select, wanted) => {
    const options = [...(select as HTMLSelectElement).options].filter((option) => option.value !== "" && option.text === wanted);
    return (options.find((option) => option.selected) ?? options.find((option) => !option.disabled))?.value;
  }, label);
  if (card === undefined) throw new Error(`no free card shows ${label} for ${item} in ${dimension}`);
  await choice.selectOption(card);
  await expect(choice).toHaveValue(card);
}

/** ✂️ Takes the card of `item` of the matching on screen away again in `dimension`. */
export async function unmatch(device: Device, dimension: string, item: string): Promise<void> {
  const row = screen(device.page, "task").locator(`[data-course-drop="slot:${dimension}:${item}"]`);
  await row.getByRole("button").click();
  await expect(row.locator("select")).toHaveValue("");
}

/** 🎯️ How far off a flawed guess lies: ten thousand times the true value, beyond the reach of every set (a factor of
 * 1000 at most). */
export const FAR_OFF = 1e4;

/** ✍️ Answers the task on screen from the course's solution, as its challenge asks — on a timed task the clock is
 * started first: `perfect` gives every item its true answer (the place of its key, its card, or its true value typed as
 * the guess where the keys are hidden); `flawed` does the same and then gets exactly one thing wrong (one item dragged
 * into another category, two neighbours of different value swapped, the cards of the smallest and the largest item
 * exchanged, or one guess typed far off), which costs some credit but never all. */
export async function answerTask(device: Device, quiz: SourceQuiz, how: "perfect" | "flawed"): Promise<void> {
  await startClock(device);
  const task = taskOf(quiz, await shownTask(device));
  const items = await shownItems(device);
  expect(items.length).toBe(Math.min(task.draw ?? task.items.length, task.items.length));
  if (task.kind === "classification") {
    for (const item of items) await classify(device, item, itemOf(task, item).category!);
    if (how === "flawed") await dragInto(device, items[0]!, task.categories!.find((category) => category.id !== itemOf(task, items[0]!).category)!.id);
    return;
  }
  const hidden = await keysHidden(device);
  if (task.kind === "sorting") {
    const order = ascending(task, items);
    if (hidden) {
      for (const item of items) await guessSorting(device, item, itemOf(task, item).value!, task.quantity!);
      await expect.poll(() => sortedItems(device)).toEqual(order);
      if (how === "flawed") await guessSorting(device, order[0]!, itemOf(task, order[0]!).value! * FAR_OFF, task.quantity!);
      return;
    }
    await sortInto(device, order);
    if (how === "flawed") await moveDown(device, order.find((item, place) => place + 1 < order.length && itemOf(task, item).value !== itemOf(task, order[place + 1]!).value)!);
    return;
  }
  if (hidden) {
    for (const [index, dimension] of task.dimensions!.entries()) for (const item of items) await guessMatching(device, index, item, itemOf(task, item).values![dimension.id]!, dimension.quantity);
    if (how === "flawed") await guessMatching(device, 0, items[0]!, itemOf(task, items[0]!).values![task.dimensions![0]!.id]! * FAR_OFF, task.dimensions![0]!.quantity);
    return;
  }
  for (const dimension of task.dimensions!) {
    for (const item of items) await match(device, dimension.id, item, await shownQuantity(device, itemOf(task, item).values![dimension.id]!, dimension.quantity));
    if (how === "flawed" && dimension === task.dimensions![0]) await swapExtremes(device, task, 0, items);
  }
}

/** 🔀️ Exchanges the cards of the smallest and the largest of `items` in the dimension at `dimension` of the matching on
 * screen, whose every item holds its true card; returns the two, smallest first. */
export async function swapExtremes(device: Device, task: SourceTask, dimension: number, items: readonly string[]): Promise<readonly [string, string]> {
  const { id, quantity } = task.dimensions![dimension]!;
  const value = (item: string): number => itemOf(task, item).values![id]!;
  const ranked = [...items].sort((left, right) => value(left) - value(right));
  const [smallest, largest] = [ranked[0]!, ranked[ranked.length - 1]!];
  expect(value(smallest)).toBeLessThan(value(largest));
  await unmatch(device, id, smallest);
  await unmatch(device, id, largest);
  await match(device, id, smallest, await shownQuantity(device, value(largest), quantity));
  await match(device, id, largest, await shownQuantity(device, value(smallest), quantity));
  return [smallest, largest];
}

/** ✅️ Answers every task of the run on screen. */
export async function answerRun(device: Device, quiz: SourceQuiz, how: "perfect" | "flawed"): Promise<void> {
  const steps = screen(device.page, "run").locator("nav button");
  await expect(steps).toHaveCount(quiz.tasks.length);
  for (let index = 0; index < quiz.tasks.length; index++) {
    await openTask(device, index);
    await answerTask(device, quiz, how);
    await expect(steps.nth(index).locator("[data-complete]")).toBeVisible();
  }
}

/** 🙈️ Checks that the run on screen gives nothing of the solution away: no results, and none of the explanations the
 * course keeps for the items of `quiz`. */
export async function expectNothingRevealed(device: Device, quiz: SourceQuiz): Promise<void> {
  await expect(screen(device.page, "results")).toHaveCount(0);
  await expect(screen(device.page, "task-result")).toHaveCount(0);
  const text = await shownText(device);
  const revealed = quiz.tasks.flatMap((task) => task.items.filter((item) => text.includes(item.explanation[device.locale])).map((item) => `${task.id}/${item.id}`));
  expect(revealed, "explanations shown before the run was submitted").toEqual([]);
}

/** 📨️ Submits the run on screen as a whole — the submit action, then the confirmation — and waits for its results. */
export async function submitRun(device: Device): Promise<void> {
  const submit = runSubmit(device.page);
  await expect(submit).toBeEnabled();
  await submit.click();
  await primary(device.page.getByRole("alertdialog")).click();
  await expect(screen(device.page, "results")).toBeVisible();
}

/** 💯️ A percentage the site wrote (`87.5%`, `87,5 %`) as a number. */
export function percent(text: string): number {
  const found = /(\d+(?:[.,]\d+)?)\s*%/u.exec(text);
  if (found === null) throw new Error(`no percentage in ${JSON.stringify(text)}`);
  return Number(found[1]!.replace(",", "."));
}

/** 🧮️ The amounts the site wrote in `text` (`261`, `87.5`, `87,5`), in order; amounts below 1000 never group. */
export function amounts(text: string): readonly number[] {
  return [...text.matchAll(/\d+(?:[.,]\d+)?/gu)].map((found) => Number(found[0].replace(",", ".")));
}

/** 🔤️ The challenge `text` names in the device's language. */
export function namedChallenge(device: Device, text: string): Challenge {
  const named = CHALLENGES.filter((challenge) => new RegExp(`(^|[^\\p{L}])${CHALLENGE_NAMES[challenge][device.locale]}([^\\p{L}]|$)`, "u").test(text));
  if (named.length !== 1) throw new Error(`no single challenge in ${JSON.stringify(text)}`);
  return named[0]!;
}

/** 🏆️ Points as the site writes them, "Medium · Points: 174.5 of 200": the challenge, the points earned and the most. */
export function scoredPoints(device: Device, text: string): { readonly challenge: Challenge; readonly points: number; readonly par: number } {
  const found = amounts(text);
  if (found.length < 2) throw new Error(`no points in ${JSON.stringify(text)}`);
  return { challenge: namedChallenge(device, text), points: found[found.length - 2]!, par: found[found.length - 1]! };
}

/** 🏁️ What the results on screen say: the score of the run in percent, its challenge with the points it earned of the
 * most, and per task its score and the rows of its result tables (the item and matching dimension a row is about, by stable identity and its label without its icon, everything the
 * row says, and whether it marks a guess as far off) — not those of the figures of what everyone answered, which are
 * tables too. */
export async function shownResults(device: Device): Promise<{ readonly score: number; readonly challenge: Challenge; readonly points: number; readonly par: number; readonly tasks: readonly { readonly task: string; readonly score: number; readonly rows: readonly { readonly item: string; readonly dimension: string | null; readonly label: string; readonly text: string; readonly miss: boolean }[] }[] }> {
  const summary = screen(device.page, "results");
  const score = percent(await summary.innerText());
  const scored = scoredPoints(device, await summary.locator("p").first().innerText());
  const cards = screen(device.page, "task-result");
  const tasks = [];
  for (let index = 0; index < (await cards.count()); index++) {
    const result = cards.nth(index);
    const rows = await result.locator("table:not(.course-plot) tbody tr").evaluateAll((elements) => elements.map((element) => {
      const item = element.getAttribute("data-result-item");
      if (item === null || item.length === 0) throw new Error("Result item identity required");
      return { item, dimension: element.getAttribute("data-result-dimension"), label: (element.querySelector<HTMLElement>("th[scope=row]")?.textContent ?? "").trim(), text: (element.textContent ?? "").replace(/\s+/gu, " ").trim(), miss: element.querySelector("[data-miss]") !== null };
    }));
    tasks.push({ task: ((await result.getAttribute("data-presence-anchor")) ?? "").replace(/^result:/u, ""), score: percent(await result.locator("summary [data-tone]").innerText()), rows: rows.map((row) => ({ ...row, label: row.label.replace(/^[^\p{L}\p{N}]+/u, "") })) });
  }
  return { score, ...scored, tasks };
}

/** 🥇️ The best run of `quiz` its card in the topic's overview shows ("Best result 87.5 % (Medium)"): its challenge, and the points that percentage gives of the most that challenge gives. */
export async function shownBest(device: Device, quiz: string): Promise<{ readonly challenge: Challenge; readonly points: number; readonly par: number }> {
  await openQuizGrid(device, quiz);
  const text = await card(device.page, quiz).locator("ul > li").first().innerText();
  const found = /(\d+(?:[.,]\d+)?)\s*%\s*\(([^)]+)\)/u.exec(text);
  if (found === null) throw new Error(`no best result in ${JSON.stringify(text)}`);
  const challenge = namedChallenge(device, found[2]!);
  return { challenge, points: Math.round(Number(found[1]!.replace(",", ".")) * PAR[challenge]) / 100, par: PAR[challenge] };
}

/** 🧾️ Checks the per-item feedback of the results on screen against the course: the run was played at `challenge` and
 * earned its score times the points of that challenge, every task of the quiz has its card, every drawn item its row
 * (per dimension for a matching) with its label and its sourced explanation, and — where the answer was `perfect` — a
 * score of 100 % and every point of the challenge. Returns what the results say. */
export async function expectFeedback(device: Device, quiz: SourceQuiz, how: "perfect" | "flawed", challenge: Challenge = "medium"): Promise<Awaited<ReturnType<typeof shownResults>>> {
  const results = await shownResults(device);
  expect(results.challenge).toBe(challenge);
  expect(results.par).toBe(PAR[challenge]);
  expect(results.points, "points are the score times the most points of the challenge").toBeCloseTo((results.score / 100) * PAR[challenge], 0);
  if (how === "perfect") expect(results.points).toBe(PAR[challenge]);
  expect(results.tasks.map((entry) => entry.task).sort()).toEqual(quiz.tasks.map((task) => task.id).sort());
  for (const entry of results.tasks) {
    const task = taskOf(quiz, entry.task);
    const drawn = Math.min(task.draw ?? task.items.length, task.items.length);
    expect(entry.rows.length, `${task.id}: one row per drawn item${task.kind === "matching" ? " and dimension" : ""}`).toBe(drawn * (task.dimensions?.length ?? 1));
    const dimensions: readonly (string | null)[] = task.kind === "matching" ? task.dimensions!.map((dimension) => dimension.id) : [null];
    const identities = dimensions.map((dimension) => entry.rows.filter((row) => row.dimension === dimension).map((row) => row.item).sort());
    for (const items of identities) {
      expect(items, task.id + ": every dimension has the drawn items").toHaveLength(drawn);
      expect(new Set(items).size, task.id + ": each item occurs once per dimension").toBe(drawn);
      expect(items, task.id + ": every dimension describes the same drawn items").toEqual(identities[0]);
    }
    for (const row of entry.rows) {
      expect(dimensions, task.id + ": the row has a declared result dimension").toContain(row.dimension);
      const item = task.items.find((candidate) => candidate.id === row.item);
      expect(item, task.id + ": result item " + JSON.stringify(row.item) + " belongs to the task").toBeDefined();
      expect(row.label, task.id + ": the row labels its exact item").toBe(item!.label[device.locale]);
      expect(row.text, task.id + ": the row of " + item!.id + " explains it").toContain(item!.explanation[device.locale].replace(/\s+/gu, " "));
    }
    if (how === "perfect") expect(entry.score, `${task.id}: a perfect answer scores 100 %`).toBe(100);
    else expect(entry.score, `${task.id}: one mistake costs some credit, not all`).toBeGreaterThan(0);
  }
  return results;
}

/** 🎖️ Opens the badges page and expects exactly `count` earned badges on it, then goes back to the overview: the badges tile itself only links to the page. */
export async function expectEarnedBadges(device: Device, count: number): Promise<void> {
  await openGrid(device);
  await titleLink(device.page, "badges").click();
  const badges = pane(device.page, "badges");
  await expect(badges).toHaveAttribute("data-opened", "");
  await expect(badges.locator('li[data-state="earned"]')).toHaveCount(count);
  await goHome(device);
}

/** 🏠️ Goes back to the overview from a run or its results, by the navbar. */
export async function goHome(device: Device): Promise<void> {
  await way(device.page, "overview").click();
  await expect(activeOverview(device.page)).toBeVisible();
  await expect(device.page.locator("[data-layered-pane][data-opened]")).toHaveCount(0);
}

/** 🔌️ The connection indicator of the navigation; its `data-tone` is `calm` (saved), `busy` (saving) or `alert`
 * (the proctor does not answer). */
export function connection(device: Device): Locator {
  return device.page.locator("nav [data-tone]");
}

/** 💾️ Waits until the connection indicator says every answer is saved with the proctor. */
export async function expectSaved(device: Device): Promise<void> {
  await expect(connection(device)).toHaveAttribute("data-tone", "calm");
}

/** 🔢️ The first whole number in `text`. */
export function count(text: string): number {
  const found = /\d+/u.exec(text);
  if (found === null) throw new Error(`no number in ${JSON.stringify(text)}`);
  return Number(found[0]);
}

/** 📦️ The box of the one element `target` matches, in viewport pixels. */
export async function boxOf(target: Locator): Promise<{ readonly x: number; readonly y: number; readonly width: number; readonly height: number }> {
  const box = await target.boundingBox();
  if (box === null) throw new Error("the element has no box");
  return box;
}

/** 📍️ The page whose cell the swiped overview rests on — its cell lies exactly over the overview — or `null` while it moves. */
export async function restingPage(page: Page): Promise<string | null> {
  return activeOverview(page).evaluate((overview) => {
    const root = overview.getBoundingClientRect();
    if (root === undefined) return null;
    const resting = [...overview.querySelectorAll<HTMLElement>(":scope > [data-layered-overlay] > [data-layered-cell]")].find((cell) => {
      const box = cell.getBoundingClientRect();
      return Math.abs(box.left - root.left) < 1 && Math.abs(box.top - root.top) < 1;
    });
    return resting?.dataset.layeredCell ?? null;
  });
}

/** 👆️ One finger drawn across the overview by `dx`, `dy` px in `steps` moves over about `ms`, as a touch screen sends it: around the middle of the part of the overview the window shows, since a window lower than the page shows only a part of it. */
export async function touchSwipe(page: Page, dx: number, dy: number, ms = 160, steps = 12): Promise<void> {
  const box = await boxOf(activeOverview(page));
  const window = page.viewportSize() ?? { width: box.x + box.width, height: box.y + box.height };
  const [left, top, right, bottom] = [Math.max(box.x, 0), Math.max(box.y, 0), Math.min(box.x + box.width, window.width), Math.min(box.y + box.height, window.height)];
  const [x, y] = [(left + right) / 2 - dx / 2, (top + bottom) / 2 - dy / 2];
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
  for (let step = 1; step <= steps; step += 1) {
    await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: x + (dx * step) / steps, y: y + (dy * step) / steps }] });
    await page.waitForTimeout(ms / steps);
  }
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  await cdp.detach();
}


/** 🤏️ Holds an item at the phone's scroll edge, then assigns it to a newly reachable category. */
export async function touchAssignClassification(page: Page): Promise<void> {
  const task = screen(page, "task");
  const grip = task.locator(".course-chip [data-course-grip]").first();
  const itemId = await grip.locator("..").getAttribute("data-course-item");
  expect(itemId).not.toBeNull();
  const answer = task.locator(`[data-course-item="${itemId}"] select`);
  await expect(answer).toHaveValue("");
  await grip.scrollIntoViewIfNeeded();
  await grip.evaluate((element) => {
    let node: HTMLElement | null = element.parentElement;
    while (node !== null && !(/auto|scroll/u.test(getComputedStyle(node).overflowY) && node.scrollHeight > node.clientHeight + 2)) node = node.parentElement;
    node?.setAttribute("data-drag-scroller", "");
  });
  const scroll = page.locator("[data-drag-scroller]");
  const item = await boxOf(grip);
  const viewport = await boxOf(scroll);
  const from = await scroll.evaluate((element) => element.scrollTop);
  const x = Math.round(item.x + item.width / 2);
  const y = Math.round(item.y + item.height / 2);
  const bottom = Math.floor(viewport.y + viewport.height) - 4;
  const cdp = await page.context().newCDPSession(page);
  let touching = false;
  try {
    await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
    touching = true;
    await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x, y: bottom }] });
    await expect(page.locator(".course-drag-ghost")).toBeVisible();
    await expect.poll(() => scroll.evaluate((element) => element.scrollTop)).toBeGreaterThan(from + 80);
    const visible = await page.waitForFunction(([top, bottom]) => {
      const x = Math.round(window.innerWidth / 2);
      const edge = Math.min(76, (bottom - top) / 4 + 4);
      for (let y = Math.ceil(Math.max(0, top) + edge); y < Math.min(window.innerHeight, bottom) - edge; y += 12) {
        const target = document.elementFromPoint(x, y)?.closest<HTMLElement>('[data-course-drop^="category:"]');
        if (target) return { x, y, category: target.dataset.courseDrop!.slice("category:".length) };
      }
      return null;
    }, [viewport.y, viewport.y + viewport.height] as const);
    const target = (await visible.jsonValue())!;
    await visible.dispose();
    await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x: target.x, y: target.y }] });
    await expect(task.locator(`[data-course-drop="category:${target.category}"].course-drop-active`)).toBeVisible();
    await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    touching = false;
    await expect(answer).toHaveValue(target.category);
  } finally {
    if (touching) await cdp.send("Input.dispatchTouchEvent", { type: "touchCancel", touchPoints: [] });
    await cdp.detach();
  }
  await expect(page.locator(".course-drag-ghost")).toHaveCount(0);
}

/** 📜️ Measures the actual remaining scroll range inside the page the next gesture starts on. */
async function swipeScrollProgress(page: Page, id: string, axis: "x" | "y", direction: number): Promise<{ readonly position: number; readonly remaining: number }> {
  return activeOverview(page).evaluate((overview, [id, axis, direction]) => {
    const cell = overview.querySelector<HTMLElement>(':scope > [data-layered-overlay] > [data-layered-cell="' + id + '"]');
    if (cell === null) throw new Error("Actual swipe source cell required");
    let position = 0, remaining = 0;
    for (const node of [cell, ...cell.querySelectorAll<HTMLElement>("*")]) {
      if (!(node instanceof HTMLElement) || node.getClientRects().length === 0 || node.closest("[inert],[hidden]") !== null) continue;
      const style = getComputedStyle(node);
      if (!/auto|scroll/u.test(axis === "x" ? style.overflowX : style.overflowY)) continue;
      const maximum = Math.max(0, axis === "x" ? node.scrollWidth - node.clientWidth : node.scrollHeight - node.clientHeight);
      const raw = axis === "x" ? node.scrollLeft : node.scrollTop;
      const directed = direction > 0 ? raw : maximum - raw;
      if (!Number.isFinite(directed) || directed < 0 || directed > maximum) throw new Error("Bounded native swipe scroll required");
      position += directed;
      remaining += maximum - directed;
    }
    return { position, remaining };
  }, [id, axis, direction] as const);
}

/** 📱️ Reaches a neighbouring page with real gestures, allowing proved inner-card scroll progress before the next gesture;
 * checks each neighbour landing and the requested card, along rows first and then columns. */
export async function swipeTo(device: Pick<Device,"page">, id: string): Promise<void> {
  const page = device.page;
  if (await card(page, id).count() === 0 && QUIZZES.some((quiz) => quiz.id === id)) await openQuizGrid(device, id);
  await expect(activeOverview(page)).toHaveAttribute("data-mode", "swipe");
  const cells = await activeOverview(page).locator(":scope > [data-layered-overlay] > [data-layered-cell]").evaluateAll((all) => all.map((cell) => ({ id: (cell as HTMLElement).dataset.layeredCell!, column: Number((cell as HTMLElement).style.gridColumn) - 1, row: Number((cell as HTMLElement).style.gridRow) - 1 })));
  const target = cells.find((cell) => cell.id === id)!;
  const box = await boxOf(activeOverview(page));
  for (let swipes = 0; swipes < cells.length * 2; swipes += 1) {
    await expect.poll(() => restingPage(page)).not.toBeNull();
    const still = await restingPage(page);
    const from = cells.find((cell) => cell.id === still)!;
    if (from.id === id) break;
    const across = Math.sign(target.column - from.column);
    const [dx, dy] = across !== 0 && cells.some((cell) => cell.column === from.column + across && cell.row === from.row) ? [across, 0] : [0, Math.sign(target.row - from.row)];
    const next = cells.find((cell) => cell.column === from.column + dx && cell.row === from.row + dy)!;
    const axis = dx !== 0 ? "x" : "y", direction = dx !== 0 ? dx : dy;
    const quoted = await swipeScrollProgress(page, from.id, axis, direction);
    const limit = swipeAttemptLimit(quoted.remaining);
    for (let attempt = 0; attempt < limit; attempt += 1) {
      const before = await swipeScrollProgress(page, from.id, axis, direction);
      await touchSwipe(page, -dx * box.width * 0.6, -dy * box.height * 0.4);
      await expect.poll(async () => {
        const observed = await restingPage(page);
        const after = await swipeScrollProgress(page, from.id, axis, direction);
        return swipeNavigationProgress({ from: from.id, next: next.id, observed, before, after });
      }, { message: "a swipe from " + from.id + " reaches " + next.id + " or makes actual content progress" }).not.toBe("pending");
      if (await restingPage(page) === next.id) break;
    }
    await expect.poll(() => restingPage(page), { message: "a swipe from " + from.id + " lands on " + next.id }).toBe(next.id);
  }
  await expect(card(page, id).locator("[data-card]").first()).toBeInViewport();
}

/** 🙅️ The text of the screen in front. */
export async function shownText(device: Device): Promise<string> {
  return device.page.locator("#course-main").innerText();
}

/** 🕳️ Every label the client failed to resolve on the screen in front: a raw key (`course.run.submit`) or an unfilled
 * placeholder (`{{count}}`). */
export async function unresolvedLabels(device: Device): Promise<readonly string[]> {
  const text = await device.page.locator("body").evaluate((body) => [(body as HTMLElement).innerText, ...[...body.querySelectorAll("[aria-label], [title]")].flatMap((element) => [element.getAttribute("aria-label") ?? "", element.getAttribute("title") ?? ""])].join("\n"));
  return [...text.matchAll(/\bcourse\.[a-z][A-Za-z]*\.[a-z][A-Za-z.]*|\{\{[^}]*\}\}/gu)].map((found) => found[0]);
}
//#endregion 🚶️Journey
