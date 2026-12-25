/** 🧭️ Browser check of the Trinity rewriting editor: `bun e2e.ts [filter]` against a served playground (`E2E_URL`, default port 6056).
 * @see ./runbook.md */
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";

const workspace = join(import.meta.dirname, "../../../../../../../..");
const output = join(import.meta.dirname, "🗑️generated", "e2e");
const base = process.env.E2E_URL ?? "http://localhost:6056";
const previewBudget = Number(process.env.E2E_PREVIEW_BUDGET_MS ?? 100);
const bootTimeout = Number(process.env.E2E_BOOT_TIMEOUT_MS ?? 240_000);
const timeout = Number(process.env.E2E_TIMEOUT_MS ?? 30_000);
mkdirSync(output, { recursive: true });

const EXAMPLE = { demo: "demo", growing: "growing", oscillating: "oscillating", blank: "blank" };
const NAMES = {
  en: {
    locale: "en-US",
    left: "Rule left side", right: "Rule right side", before: "Graph before rewriting", after: "Graph after rewriting",
    nodes: "Nodes", connections: "Connections",
    addNode: "Add rule node", addConnected: "Add connected node", create: "Create", keep: "Keep",
    keptMark: "kept: matched and kept", createdMark: "created: added by the rule", matchedMark: /part of (a|the selected) match/,
    previousMatch: "Previous match", nextMatch: "Next match", allMatches: "Show all matches",
    previousStep: "Previous step", nextStep: "Next step", latestStep: "Show result",
    apply: "Apply to graph", applyOnce: "Apply once", exhaustive: "Repeat until no match remains", stepLimit: "Step limit",
    match: /^(Match \d+ of \d+|\d+ matches)$/, step: /^Step (\d+) of (\d+)$/,
    finished: /^Finished after \d+ steps\.$/, running: /^Rewriting… step \d+$/, outdated: /^Outdated:/,
    stepLimitHit: (limit: number) => new RegExp(`^Stopped at the step limit of ${limit}\\.`), cycle: /^Cycle: from step \d+/,
  },
  de: {
    locale: "de-DE",
    left: "Regel linke Seite", right: "Regel rechte Seite", before: "Graph vor Umschreibung", after: "Graph nach Umschreibung",
    nodes: "Knoten", connections: "Verbindungen",
    addNode: "Regelknoten hinzufügen", addConnected: "Verbundenen Knoten hinzufügen", create: "Erzeugen", keep: "Behalten",
    keptMark: "behalten: wird gesucht und behalten", createdMark: "erzeugt: wird von der Regel hinzugefügt", matchedMark: /Teil (eines|des ausgewählten) Treffers/,
    previousMatch: "Vorheriger Treffer", nextMatch: "Nächster Treffer", allMatches: "Alle Treffer zeigen",
    previousStep: "Vorheriger Schritt", nextStep: "Nächster Schritt", latestStep: "Ergebnis zeigen",
    apply: "Auf Graph anwenden", applyOnce: "Einmal anwenden", exhaustive: "Wiederholen, bis kein Treffer bleibt", stepLimit: "Schrittlimit",
    match: /^(Treffer \d+ von \d+|\d+ Treffer)$/, step: /^Schritt (\d+) von (\d+)$/,
    finished: /^Nach \d+ Schritten beendet\.$/, running: /^Umschreiben… Schritt \d+$/, outdated: /^Veraltet:/,
    stepLimitHit: (limit: number) => new RegExp(`^Beim Schrittlimit von ${limit} angehalten\\.`), cycle: /^Zyklus: ab Schritt \d+/,
  },
};
const PARAMETER = { name: "label", value: "renamed-core" };
const STEPPED_LIMIT = 5;

type Names = (typeof NAMES)["en"];
type Page = any;
type Locator = any;

const playwright = await loadPlaywrightV1(workspace);
const browser = await playwright.chromium.launch({ headless: process.env.E2E_HEADED !== "1" });
const measurements: Record<string, number> = {};

function check(condition: unknown, message: string): asserts condition {
  if (!condition) throw new Error(message);
}

async function until<T>(read: () => Promise<T>, accept: (value: T) => boolean, message: string, within = timeout): Promise<T> {
  const deadline = Date.now() + within;
  let last: T;
  do {
    last = await read();
    if (accept(last)) return last;
    await new Promise(wake => setTimeout(wake, 50));
  } while (Date.now() < deadline);
  throw new Error(`${message} (last: ${JSON.stringify(last)})`);
}

const application = (scope: Page | Locator, name: string | RegExp): Locator => scope.getByRole("application", { name, exact: true });
const windowOf = (page: Page, marker: Locator): Locator => page.locator("[data-window-id]").filter({ has: marker }).last();
const surfaceWindow = (page: Page, name: string): Locator => windowOf(page, application(page, name));
const parametersWindow = (page: Page, names: Names): Locator => windowOf(page, page.getByRole("button", { name: names.applyOnce, exact: true }));
const button = (scope: Locator, name: string): Locator => scope.getByRole("button", { name, exact: true });
const input = (scope: Locator, name: string): Locator => scope.getByRole("textbox", { name, exact: true }).or(scope.getByRole("spinbutton", { name, exact: true }));
const graph = (page: Page, names: Names, surface: string): Locator => application(application(page, surface), new RegExp(` — \\d+ ${names.nodes}, \\d+ ${names.connections}$`));
const elements = (page: Page, surface: string, text: string | RegExp): Locator => application(page, surface).getByRole("listitem").filter({ hasText: text });
const statusLine = (page: Page, names: Names, pattern: RegExp): Locator => surfaceWindow(page, names.after).getByText(pattern);

async function counts(page: Page, names: Names, surface: string): Promise<[number, number]> {
  const label: string = (await graph(page, names, surface).getAttribute("aria-label")) ?? "";
  const [, nodes, connections] = / — (\d+) \D+, (\d+) /.exec(label) ?? [];
  return [Number(nodes), Number(connections)];
}

const expectCounts = (page: Page, names: Names, surface: string, nodes: number, connections: number) =>
  until(() => counts(page, names, surface), ([n, c]) => n === nodes && c === connections, `${surface}: expected ${nodes} nodes and ${connections} connections`);

const visible = (locator: Locator, message: string, within = timeout) =>
  locator.first().waitFor({ state: "visible", timeout: within }).catch(() => { throw new Error(message); });
const present = (locator: Locator, message: string) =>
  locator.first().waitFor({ state: "attached", timeout }).catch(() => { throw new Error(message); });

async function open(names: Names, example: string): Promise<Page> {
  const context = await browser.newContext({ locale: names.locale, viewport: { width: 1600, height: 1000 } });
  const page = await context.newPage();
  page.setDefaultTimeout(timeout);
  const errors: string[] = [];
  page.on("pageerror", (error: Error) => errors.push(error.message));
  page.errors = errors;
  await page.goto(`${base}/?example=${example}`, { waitUntil: "domcontentloaded" });
  await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]", { state: "attached", timeout: bootTimeout });
  const failure = await page.evaluate(() => document.querySelector("[data-semio-os-error]")?.getAttribute("data-semio-os-error"));
  check(!failure, `shell boot failed: ${failure}`);
  await visible(application(page, names.left), "editor did not open: no left rule canvas", bootTimeout);
  return page;
}

async function selectFirstNode(page: Page, names: Names, surface: string): Promise<void> {
  await graph(page, names, surface).focus();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Enter");
}

async function tabTo(page: Page, target: Locator, message: string): Promise<void> {
  for (let presses = 0; presses < 300; presses++) {
    if (await target.first().evaluate((node: Element) => node === document.activeElement).catch(() => false)) return;
    await page.keyboard.press("Tab");
  }
  throw new Error(`${message}: not reachable with Tab`);
}

/** ⏱️ Runs `edit` and returns milliseconds from its last input event to the first change and to the first current result of the After window. */
async function measurePreview(page: Page, names: Names, edit: () => Promise<void>): Promise<{ feedback: number; preview: number }> {
  await surfaceWindow(page, names.after).evaluate((root: Element, patterns: { current: string[]; outdated: string }) => {
    const probe = { start: 0, feedback: 0, preview: 0 };
    const current = patterns.current.map(source => new RegExp(source, "m"));
    const outdated = new RegExp(patterns.outdated, "m");
    const text = () => (root as HTMLElement).innerText;
    const before = text();
    for (const type of ["keydown", "pointerup"]) window.addEventListener(type, () => { probe.start = performance.now(); probe.feedback = 0; probe.preview = 0; }, { capture: true });
    new MutationObserver(() => {
      if (!probe.start) return;
      const now = text();
      if (!probe.feedback && now !== before) probe.feedback = performance.now() - probe.start;
      if (probe.feedback && !probe.preview && !outdated.test(now) && current.some(pattern => pattern.test(now))) probe.preview = performance.now() - probe.start;
    }).observe(root, { subtree: true, childList: true, characterData: true, attributes: true });
    (window as any).__previewProbe = probe;
  }, { current: [names.finished.source, names.running.source], outdated: names.outdated.source });
  await edit();
  return until(() => page.evaluate(() => (window as any).__previewProbe), (probe: any) => probe.preview > 0, "no preview followed the edit");
}

const scenarios: Record<string, () => Promise<void>> = {
  async opens() {
    const page = await open(NAMES.en, EXAMPLE.demo);
    for (const surface of [NAMES.en.left, NAMES.en.right, NAMES.en.before, NAMES.en.after]) await visible(graph(page, NAMES.en, surface), `missing canvas ${surface}`);
    await expectCounts(page, NAMES.en, NAMES.en.left, 2, 1);
    await expectCounts(page, NAMES.en, NAMES.en.right, 2, 1);
    await page.screenshot({ path: join(output, "opens.png") });
    check(page.errors.length === 0, `page errors: ${page.errors.join("; ")}`);
  },
  async drawsRuleWithRoles() {
    const names = NAMES.en, page = await open(names, EXAMPLE.blank), left = surfaceWindow(page, names.left);
    const [nodes, connections] = await counts(page, names, names.left);
    await button(left, names.addNode).click();
    await expectCounts(page, names, names.left, nodes + 1, connections);
    await selectFirstNode(page, names, names.left);
    await button(left, names.addConnected).click();
    await expectCounts(page, names, names.left, nodes + 2, connections + 1);
    await expectCounts(page, names, names.right, nodes + 2, connections + 1);
    for (const surface of [names.left, names.right]) await present(elements(page, surface, names.keptMark), `${surface}: kept role not exposed`);
    await selectFirstNode(page, names, names.right);
    await button(surfaceWindow(page, names.right), names.create).click();
    await present(elements(page, names.right, names.createdMark), "right canvas: created role not exposed");
    await expectCounts(page, names, names.left, nodes + 1, connections);
    await expectCounts(page, names, names.right, nodes + 2, connections + 1);
    await page.screenshot({ path: join(output, "roles.png") });
  },
  async marksMatchesAndShowsResult() {
    const names = NAMES.en, page = await open(names, EXAMPLE.demo);
    await present(elements(page, names.before, names.matchedMark), "Before marks no match");
    await visible(surfaceWindow(page, names.before).getByText(names.match), "Before shows no match count");
    await button(surfaceWindow(page, names.before), names.nextMatch).click();
    await visible(statusLine(page, names, names.finished), "After did not finish");
    await present(elements(page, names.after, PARAMETER.name), "After has no result");
    await page.screenshot({ path: join(output, "preview.png") });
  },
  async stepsThrough() {
    const names = NAMES.en, page = await open(names, EXAMPLE.growing), after = surfaceWindow(page, names.after);
    const limit = input(parametersWindow(page, names), names.stepLimit);
    await limit.fill(String(STEPPED_LIMIT));
    await limit.press("Enter");
    await visible(statusLine(page, names, names.stepLimitHit(STEPPED_LIMIT)), "step limit outcome missing");
    const [final] = await counts(page, names, names.after);
    await button(after, names.previousStep).click();
    await visible(after.getByText(`Step ${STEPPED_LIMIT - 1} of ${STEPPED_LIMIT}`, { exact: true }), "scrubber did not step back");
    await until(() => counts(page, names, names.after), ([n]) => n === final - 1, "scrubbed graph did not change");
    await button(after, names.latestStep).click();
    await until(() => counts(page, names, names.after), ([n]) => n === final, "result did not return");
  },
  async parameterEditUpdatesPreview() {
    const names = NAMES.en, page = await open(names, EXAMPLE.demo);
    await visible(statusLine(page, names, names.finished), "no initial preview");
    const field = input(parametersWindow(page, names), PARAMETER.name);
    await field.fill(PARAMETER.value);
    const timing = await measurePreview(page, names, () => field.press("Enter"));
    measurements.editToFeedbackMs = timing.feedback;
    measurements.editToPreviewMs = timing.preview;
    await present(elements(page, names.after, PARAMETER.value), "After does not show the new parameter value");
    check(timing.preview <= previewBudget, `first preview after ${timing.preview.toFixed(1)} ms, budget ${previewBudget} ms`);
  },
  async nonTerminatingStopsWhileEditing() {
    const names = NAMES.en, page = await open(names, EXAMPLE.growing);
    const limit = input(parametersWindow(page, names), names.stepLimit);
    await limit.fill("400");
    const started = Date.now();
    await limit.press("Enter");
    const [nodes, connections] = await counts(page, names, names.left);
    await button(surfaceWindow(page, names.left), names.addNode).click();
    await expectCounts(page, names, names.left, nodes + 1, connections);
    measurements.editDuringRunMs = Date.now() - started;
    await visible(statusLine(page, names, names.stepLimitHit(400)), "growing rule did not stop at its step limit", 120_000);
    await page.screenshot({ path: join(output, "step-limit.png") });
  },
  async oscillationStopsAsCycle() {
    const page = await open(NAMES.en, EXAMPLE.oscillating);
    await visible(statusLine(page, NAMES.en, NAMES.en.cycle), "oscillating rule did not report a cycle", 120_000);
  },
  async appliesAndUndoes() {
    const names = NAMES.en, page = await open(names, EXAMPLE.demo);
    const field = input(parametersWindow(page, names), PARAMETER.name);
    await field.fill(PARAMETER.value);
    await field.press("Enter");
    await present(elements(page, names.after, PARAMETER.value), "no preview to apply");
    check((await elements(page, names.before, PARAMETER.value).count()) === 0, "working graph changed before apply");
    await button(surfaceWindow(page, names.after), names.apply).click();
    await present(elements(page, names.before, PARAMETER.value), "apply did not change the working graph");
    await page.keyboard.press("ControlOrMeta+z");
    await until(() => elements(page, names.before, PARAMETER.value).count(), count => count === 0, "undo did not restore the working graph");
  },
  async german() {
    const names = NAMES.de, page = await open(names, EXAMPLE.demo);
    for (const surface of [names.left, names.right, names.before, names.after]) await visible(graph(page, names, surface), `missing canvas ${surface}`);
    await visible(statusLine(page, names, names.finished), "German outcome missing");
    for (const name of [names.addNode, names.keep, names.nextMatch, names.apply, names.applyOnce]) await visible(page.getByRole("button", { name, exact: true }), `missing German button ${name}`);
    for (const name of [NAMES.en.addNode, NAMES.en.apply, NAMES.en.nextMatch, NAMES.en.applyOnce]) check((await page.getByRole("button", { name, exact: true }).count()) === 0, `English button in German UI: ${name}`);
    await page.screenshot({ path: join(output, "german.png") });
  },
  async keyboardOnly() {
    const names = NAMES.en, page = await open(names, EXAMPLE.blank);
    const canvas = graph(page, names, names.left);
    const [nodes, connections] = await counts(page, names, names.left);
    await tabTo(page, canvas, "left canvas");
    await page.keyboard.press("Shift+N");
    await expectCounts(page, names, names.left, nodes + 1, connections);
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("Enter");
    await page.keyboard.press("Shift+E");
    await expectCounts(page, names, names.left, nodes + 2, connections + 1);
    await page.keyboard.press("Shift+C");
    await present(elements(page, names.right, names.createdMark), "keyboard role change not exposed");
    await page.keyboard.press("ControlOrMeta+z");
    await until(() => elements(page, names.right, names.createdMark).count(), count => count === 0, "keyboard undo of the role failed");
    await tabTo(page, button(surfaceWindow(page, names.left), names.addNode), "add rule node button");
    await page.keyboard.press("Enter");
    await expectCounts(page, names, names.left, nodes + 3, connections + 1);
    const demo = await open(names, EXAMPLE.demo);
    const field = input(parametersWindow(demo, names), PARAMETER.name);
    await tabTo(demo, field, "parameter field");
    await demo.keyboard.press("ControlOrMeta+a");
    await demo.keyboard.type(PARAMETER.value);
    await demo.keyboard.press("Enter");
    await present(elements(demo, names.after, PARAMETER.value), "keyboard parameter edit did not preview");
    await tabTo(demo, button(surfaceWindow(demo, names.after), names.apply), "apply button");
    await demo.keyboard.press("Enter");
    await present(elements(demo, names.before, PARAMETER.value), "keyboard apply failed");
    await demo.keyboard.press("ControlOrMeta+z");
    await until(() => elements(demo, names.before, PARAMETER.value).count(), count => count === 0, "keyboard undo of apply failed");
  },
};

const failures: string[] = [];
for (const [name, scenario] of Object.entries(scenarios)) {
  if (process.argv[2] && !name.includes(process.argv[2])) continue;
  const started = Date.now();
  try {
    await scenario();
    console.log(`ok   ${name} ${Date.now() - started} ms`);
  } catch (error) {
    failures.push(name);
    console.log(`FAIL ${name}: ${(error as Error).message.split("\n")[0]}`);
    for (const [index, context] of browser.contexts().entries()) for (const page of context.pages()) await page.screenshot({ path: join(output, `${name}-${index}.png`) }).catch(() => undefined);
  }
  for (const context of browser.contexts()) await context.close();
}
await browser.close();
console.log(JSON.stringify({ measurements, failures }));
process.exit(failures.length ? 1 : 0);
