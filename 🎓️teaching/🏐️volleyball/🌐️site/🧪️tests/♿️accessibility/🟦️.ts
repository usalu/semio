// @vitest-environment jsdom
/** ♿️ Every page of the site, rendered in a DOM in both languages, is operable and named: no language before the reader chose one, a skip link, landmarks, exactly one `h1`, a name on every control, labelled groups and fields, unique ids, live regions for the score and the stage caption, `lang` on the document and on the gate, and radio groups with one tab stop and arrow keys.
 * The structural checks run at the quick level for every page in English and for four pages in German (the bundles are compared key by key by the i18n case); the simulator cases, which replay rallies with the ball physics, and axe-core run at the long level. axe-core runs on every page when it is installed (it is used by tests only and is never part of the site); without it the structural checks above still apply.
 * @see ./🥒️.feature
 * @see https://www.w3.org/WAI/WCAG22/quickref/ — the success criteria */
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import { atTestLevel, testLevelBudgetMs } from "../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts";
import { mountVolleyball } from "../../🎯️targets/⚛️react/📚️app/🟦️.tsx";
import { memoryStorage, STORAGE_KEY, STORAGE_VERSION, type SiteState } from "../../🎯️targets/⚛️react/🔨️modules/💾️persistence/🟦️.ts";

type AxeLike = { readonly run: (root: Element, options: object) => Promise<{ readonly violations: readonly { readonly id: string; readonly nodes: readonly { readonly target: readonly unknown[] }[] }[] }> };
const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));

beforeAll(() => {
  const media = (query: string) => ({ matches: /min-width: (\d+)px/u.test(query) ? 1440 >= Number(/min-width: (\d+)px/u.exec(query)![1]) : /max-width/u.test(query) ? false : false, media: query, addEventListener: () => undefined, removeEventListener: () => undefined, addListener: () => undefined, removeListener: () => undefined, onchange: null, dispatchEvent: () => false });
  vi.stubGlobal("matchMedia", media);
  Object.defineProperty(window, "matchMedia", { value: media, configurable: true });
  class Observer { observe(): void {} unobserve(): void {} disconnect(): void {} takeRecords(): never[] { return []; } }
  vi.stubGlobal("ResizeObserver", Observer);
  vi.stubGlobal("IntersectionObserver", Observer);
  Element.prototype.scrollIntoView = () => undefined;
  HTMLCanvasElement.prototype.getContext = (() => null) as never;
});

const mounted: (() => void)[] = [];
afterEach(() => {
  while (mounted.length > 0) mounted.pop()!();
  document.body.innerHTML = "";
  document.documentElement.removeAttribute("lang");
  window.location.hash = "";
});

async function open(hash: string, language: "en" | "de" | null, session: SiteState["session"] = null, browser: readonly string[] = []): Promise<HTMLElement> {
  const storage = memoryStorage();
  if (language !== null) storage.setItem(STORAGE_KEY, JSON.stringify({ version: STORAGE_VERSION, state: { preferences: { language, layout: "2d" }, setup: { discipline: "indoor", net: "men", role: "S", rotation: 1, serving: false, bestOf: 1 }, session } }));
  window.location.hash = hash;
  const root = document.createElement("div");
  document.body.append(root);
  mounted.push(mountVolleyball(root, { storage, languages: browser }));
  await sleep(60);
  return root;
}

async function ready(root: HTMLElement): Promise<void> {
  await vi.waitFor(() => {
    if (root.querySelector("[data-volleyball-score]") === null) throw new Error(`the simulator is not ready: ${root.textContent?.replace(/\s+/gu, " ").slice(0, 300)}`);
  }, { timeout: 20_000, interval: 100 });
}

const name = (element: Element): string => (element.getAttribute("aria-label") ?? element.getAttribute("aria-labelledby")?.split(" ").map((id) => document.getElementById(id)?.textContent ?? "").join(" ") ?? element.textContent ?? "").trim();

function audit(root: HTMLElement, page: string): void {
  expect(root.querySelectorAll("h1").length, `${page}: one h1`).toBe(1);
  if (root.querySelector('[data-page="settings"]')) {
    for (const label of document.documentElement.lang === "de" ? ["Sprache", "Design"] : ["Language", "Theme"]) {
      expect([...root.querySelectorAll('[role="radiogroup"]')].filter((group) => name(group) === label)).toHaveLength(1);
    }
  }
  expect(document.querySelector("main"), `${page}: main landmark`).not.toBeNull();
  expect(document.querySelector("nav[aria-label]"), `${page}: labelled navigation`).not.toBeNull();
  expect(document.querySelector('a[href="#volleyball-main"]'), `${page}: skip link`).not.toBeNull();
  for (const control of root.querySelectorAll("button, a[href], summary, select")) expect(name(control), `${page}: ${control.outerHTML.slice(0, 90)}`).not.toBe("");
  for (const field of root.querySelectorAll("input:not([type=hidden]), textarea, select")) expect(field.getAttribute("aria-label") !== null || field.id !== "" && root.querySelector(`label[for="${field.id}"]`) !== null || field.closest("label") !== null, `${page}: field ${field.outerHTML.slice(0, 80)}`).toBe(true);
  for (const group of root.querySelectorAll('[role="radiogroup"], [role="group"]')) expect(name(group), `${page}: group ${group.outerHTML.slice(0, 80)}`).not.toBe("");
  for (const image of root.querySelectorAll("img")) expect(image.hasAttribute("alt")).toBe(true);
  const ids = [...root.querySelectorAll("[id]")].map((element) => element.id);
  expect(ids.filter((id, index) => ids.indexOf(id) !== index), `${page}: duplicate ids`).toEqual([]);
  expect(root.querySelectorAll('[role="radio"][tabindex="0"]').length, `${page}: one tab stop per radio group`).toBe(root.querySelectorAll('[role="radiogroup"]').length);
}

const SMOKE = ["#/", "#/simulator", "#/rules", "#/settings"];
const PAGES = ["#/", "#/simulator", "#/systems", "#/systems/beach", "#/techniques", "#/rules", "#/rules/beach", "#/lessons", "#/lessons/role-s", "#/glossary", "#/settings"];

describe("the gate", () => {
  it("shows no page and no language until the reader has confirmed one, with the browser's language only suggested", async () => {
    const root = await open("#/", null, null, ["de-CH", "en"]);
    expect(document.documentElement.hasAttribute("lang")).toBe(false);
    expect(root.querySelector("main")).not.toBeNull();
    expect(root.querySelectorAll("h1")).toHaveLength(1);
    expect([...root.querySelectorAll("h1 [lang]")].map((heading) => heading.getAttribute("lang"))).toEqual(["en", "de"]);
    const buttons = [...root.querySelectorAll("button")];
    expect(buttons.map((button) => button.textContent?.trim())).toEqual(["English", "Deutsch"]);
    expect(root.textContent).toContain("Für deinen Browser vorgeschlagen");
    expect(root.textContent).not.toContain("Suggested for your browser");
    expect(root.querySelector("nav")).toBeNull();
    buttons[1]!.click();
    await sleep(150);
    expect(document.documentElement.lang).toBe("de");
    expect(root.querySelector("nav")).not.toBeNull();
  });
});

describe("navigation continuity", () => {
  it("keeps a deep link and moves focus to the page after the language choice", async () => {
    const root = await open("#/rules/beach", null);
    [...root.querySelectorAll("button")][0]!.click();
    await vi.waitFor(() => expect(root.querySelector('[data-page="rules"]')).not.toBeNull(), { timeout: 4000 });
    expect(window.location.hash).toBe("#/rules/beach");
    expect(document.activeElement).toBe(root.querySelector("main"));
  });

  it("offers a way home in a landscape phone simulator", async () => {
    const original = window.matchMedia;
    const media = (query: string) => ({ matches: /orientation: landscape|pointer: coarse/u.test(query), media: query, addEventListener: () => undefined, removeEventListener: () => undefined, addListener: () => undefined, removeListener: () => undefined, onchange: null, dispatchEvent: () => false });
    Object.defineProperty(window, "matchMedia", { value: media, configurable: true });
    vi.stubGlobal("matchMedia", media);
    try {
      const root = await open("#/simulator", "en");
      await vi.waitFor(() => expect(root.querySelector('nav a[href="#/"]')).not.toBeNull(), { timeout: 4000 });
    } finally {
      Object.defineProperty(window, "matchMedia", { value: original, configurable: true });
      vi.stubGlobal("matchMedia", original);
    }
  });
});

describe("technique demos", () => {
  it.each([["serve-underhand", "Underhand Serve"], ["serve-float", "Float Serve"]])("keeps %s on its own demo", async (id, title) => {
    const root = await open(`#/techniques/${id}`, "en");
    await vi.waitFor(() => expect(root.querySelector("h1")?.textContent).toBe(title), { timeout: 4000 });
    expect(root.querySelector("[data-volleyball-transport]")).not.toBeNull();
    expect([...root.querySelectorAll("a")].some((link) => name(link) === "Show in simulator")).toBe(false);
    expect([...root.querySelectorAll("button")].some((button) => name(button) === "Replay")).toBe(true);
  });
});

describe.each(["en", "de"] as const)("the pages in %s", (language) => {
  it.each(language === "en" ? PAGES : SMOKE)("%s is operable and named", async (hash) => {
    const root = await open(hash, language);
    await vi.waitFor(() => expect(root.querySelector("h1")).not.toBeNull(), { timeout: 4000 });
    await sleep(100);
    expect(document.documentElement.lang).toBe(language);
    expect(root.querySelector(`[lang="${language}"]`)).not.toBeNull();
    audit(root, `${language} ${hash}`);
  });
});

describe("the simulator", () => {
  const session: SiteState["session"] = { setup: { discipline: "indoor", net: "men", role: "S", rotation: 1, serving: false, bestOf: 1 }, commands: [{ winner: "us", attackOutcome: "kill" }, { winner: "them", attackOutcome: "kill" }] };
  atTestLevel(it, "long")("announces the score and the stage caption politely, lists the log and names every control", async () => {
    const root = await open("#/simulator", "en", session);
    await ready(root);
    await sleep(300);
    const live = [...root.querySelectorAll('[role="status"][aria-live="polite"]')];
    expect(live.length).toBeGreaterThanOrEqual(2);
    expect(root.querySelector("[data-volleyball-score]")).not.toBeNull();
    expect(root.querySelector('[aria-label="Match log"] li, [data-volleyball-log] li')).not.toBeNull();
    expect(root.querySelector('[role="radiogroup"][aria-label="Camera view"]')?.querySelectorAll('[role="radio"]').length).toBe(7);
    expect(root.querySelector("figure, [data-volleyball-board2d]")).not.toBeNull();
    expect(root.querySelector("[data-volleyball-board2d] svg")?.getAttribute("role")).toBe("img");
    for (const text of ["We win the rally", "They win the rally", "Undo", "Replay"]) expect([...root.querySelectorAll("button")].some((button) => name(button).includes(text)), text).toBe(true);
    expect([...root.querySelectorAll("button")].some((button) => /^(Play|Pause)$/u.test(name(button)))).toBe(true);
    audit(root, "simulator session");
  }, testLevelBudgetMs("long"));
  atTestLevel(it, "long")("moves the view with the arrow keys of its radio group and with the digits 1 to 7", async () => {
    const root = await open("#/simulator", "en", session);
    await ready(root);
    const group = root.querySelector('[role="radiogroup"][aria-label="Camera view"]')!;
    const radios = () => [...group.querySelectorAll<HTMLElement>('[role="radio"]')];
    const checked = () => radios().findIndex((radio) => radio.getAttribute("aria-checked") === "true");
    const before = checked();
    radios()[before]!.dispatchEvent(new KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }));
    await sleep(50);
    expect(checked()).toBe((before + 1) % 7);
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "3" }));
    await sleep(50);
    expect(checked()).toBe(2);
  }, testLevelBudgetMs("long"));
  atTestLevel(it, "long")("undoes the last decision with the keyboard", async () => {
    const root = await open("#/simulator", "en", session);
    await ready(root);
    expect(root.querySelector("[data-volleyball-score]")?.textContent).toContain("1");
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "z", ctrlKey: true }));
    await sleep(100);
    expect(root.querySelector("[data-volleyball-score]")?.textContent).not.toBe("");
    expect(window.location.hash).toContain("log=u....k");
    expect(window.location.hash).not.toContain("~");
  }, testLevelBudgetMs("long"));
});

describe("axe-core", () => {
  atTestLevel(it, "long")("finds no violation on any page when it is installed", async () => {
    const specifier = "axe-core";
    const axe = await import(/* @vite-ignore */ specifier).then((module: { default?: AxeLike } & AxeLike) => module.default ?? module, () => null);
    if (axe === null) return void console.warn("axe-core is not installed: structural checks only");
    for (const hash of PAGES) {
      const root = await open(hash, "en");
      await vi.waitFor(() => expect(root.querySelector("h1")).not.toBeNull(), { timeout: 4000 });
      await sleep(200);
      const result = await axe.run(root, { rules: { "color-contrast": { enabled: false }, region: { enabled: false } } });
      expect(result.violations.map((violation) => `${hash} ${violation.id}: ${violation.nodes.map((node) => node.target.join(" ")).slice(0, 3).join(", ")}`)).toEqual([]);
      mounted.pop()!();
      document.body.innerHTML = "";
    }
  }, testLevelBudgetMs("long"));
});
