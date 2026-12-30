/** 🧰️ Shared driver of the energy browser acceptance test. */
import {execFileSync} from "node:child_process";
import {writeFileSync} from "node:fs";
import {join} from "node:path";
import type {newTimingMetadata} from "./timing-metadata.ts";

export type Check = {scenario: string; id: string; ok: boolean; detail: string; missing?: boolean};
export type Context = {
  page: any; url: string; out: string; downloads: string[];
  candidate?: string;
  errors: string[];
  check(id: string, ok: unknown, detail?: string): boolean;
  pending(id: string, ok: unknown, detail?: string): boolean;
  measure(name: string, value: number, unit?: string): void;
  shot(name: string): Promise<void>;
};
export type Scenario = {id: string; title: string; run(context: Context): Promise<void>};

export const MOD = process.platform === "darwin" ? "Meta" : "Control";
export const INSPECTOR = "energy-model-inspection";
export const ARTIFACT = "panel:framework.panel.artifact/", INSPECTION = "panel:framework.panel.inspection/";
export const MODEL = '[data-surface-id*="energy.model.3d"][data-selection-json]';
export const DENVER = "energy-weather-denver-tmy3";

/** 🏷️ The verdict of one check as the reports print it. */
export const verdict = (check: Check): "pass" | "FAIL" | "missing" => check.ok ? "pass" : check.missing ? "missing" : "FAIL";

/** ⏱️ Polls until the probe returns a truthy value; returns it with the elapsed time, or null after the deadline. */
export async function until<T>(probe: () => Promise<T>, milliseconds: number, step = 50): Promise<{value: T; elapsed: number} | null> {
  const start = performance.now();
  for (;;) {
    const value = await probe().catch(() => undefined as unknown as T);
    if (value) return {value, elapsed: performance.now() - start};
    if (performance.now() - start > milliseconds) return null;
    await new Promise(done => setTimeout(done, step));
  }
}

/** 🚀️ Loads the editor and waits for the shell's ready marker. */
export async function boot(context: Context): Promise<number | null> {
  const start = performance.now();
  await context.page.goto(context.url, {waitUntil: "domcontentloaded"});
  return await ready(context) ? performance.now() - start : null;
}

/** 🟢️ Waits until the shell is ready and at least one surface is mounted. */
export async function ready(context: Context): Promise<boolean> {
  const found = await until(() => context.page.evaluate(() => {
    const root = document.documentElement;
    if (root.getAttribute("data-semio-os-error") !== null) return "error";
    return root.getAttribute("data-semio-os-ready") !== null && document.querySelector("[data-surface-id]") ? "ready" : null;
  }), 180_000, 200);
  return found?.value === "ready";
}

/** 🔦️ The rows of every mounted panel and tree, as id, text and visibility. */
export const rows = (context: Context, prefix = "panel:"): Promise<{id: string; text: string}[]> => context.page.evaluate((prefix: string) =>
  [...document.querySelectorAll(`[id^="${prefix}"]`)].filter(element => element.getClientRects().length)
    .map(element => ({id: element.id, text: (element.textContent ?? "").trim().replace(/\s+/gu, " ").slice(0, 120)})), prefix);

/** 📄️ The visible text of the whole page. */
export const text = (context: Context): Promise<string> => context.page.evaluate(() => document.body.innerText);

/** 🔎️ Whether the visible page holds a text matching the pattern. */
export const shows = async (context: Context, pattern: RegExp, milliseconds = 10_000): Promise<boolean> => Boolean(await until(async () => pattern.test(await text(context)), milliseconds, 200));

/** 🖱️ Clicks the element with the exact DOM id. */
export async function click(context: Context, id: string): Promise<boolean> {
  const element = context.page.locator(`[id="${id}"]`).first();
  if (!await element.count()) return false;
  await element.scrollIntoViewIfNeeded().catch(() => {});
  return element.click({timeout: 8000}).then(() => true, () => false);
}

/** 📑️ Presses each tab of a chain that is mounted and not showing yet. */
export async function tabs(context: Context, ...ids: string[]): Promise<void> {
  for (const id of ids) {
    const tab = context.page.locator(`[data-tab-id="${id}"]`).first();
    if (!await tab.count() || await tab.getAttribute("aria-pressed") === "true" || await tab.getAttribute("aria-selected") === "true") continue;
    await tab.click({timeout: 8000}).catch(() => {});
    await context.page.waitForTimeout(300);
  }
}

/** 🗂️ Opens a panel tab and waits until its rows are mounted. */
export async function panel(context: Context, tab: "artifact" | "inspection"): Promise<{id: string; text: string}[]> {
  const namespace = tab === "artifact" ? ARTIFACT : INSPECTION;
  if (!(await rows(context, namespace)).length) await tabs(context, tab === "artifact" ? "framework.category.workbench" : "framework.category.details", "framework.panel." + tab);
  return (await until(async () => {const found = await rows(context, namespace); return found.length ? found : null;}, 60_000, 200))?.value ?? [];
}

/** 🌿️ The visible tree rows under a prefix with their own label, without section headers. */
export const labels = (context: Context, prefix: string): Promise<{id: string; text: string}[]> => context.page.evaluate((prefix: string) =>
  [...document.querySelectorAll(`[role="treeitem"][id^="${prefix}"]`)].filter(element => element.getClientRects().length)
    .map(element => ({id: element.id, text: (element.querySelector('[data-slot="tree-label"]')?.textContent ?? "").trim()})), prefix);

/** 🌳️ Clicks tree rows whose label matches the pattern until the inspector shows a form of the wanted kind; a row the click folded is unfolded again. */
export async function select(context: Context, kind: string, pattern: RegExp): Promise<string | null> {
  await panel(context, "artifact");
  const matching = async () => (await labels(context, ARTIFACT)).filter(row => pattern.test(row.text));
  const started = performance.now(), found = await until(async () => {const rows = await matching(); return rows.length ? rows : null;}, 30_000, 200);
  if (found && performance.now() - started > 500) context.measure(`rows of the ${kind} after ready`, performance.now() - started);
  for (const candidate of (found?.value ?? []).slice(0, 12)) {
    if (!await click(context, candidate.id)) continue;
    const row = context.page.locator(`[id="${candidate.id}"]`).first();
    if (await row.getAttribute("aria-expanded").catch(() => null) === "false") await row.locator("button[aria-expanded]").first().click({timeout: 3000}).catch(() => {});
    await panel(context, "inspection");
    const form = () => until(async () => await context.page.locator(`[id*="/${INSPECTOR}.${kind}."]`).count(), 5000, 200);
    if (await form()) return candidate.text;
    await context.shot("select-without-form");
    console.log("[select] inspection tabs", JSON.stringify(await context.page.evaluate(() => [...document.querySelectorAll('[id^="framework.panelTab.framework.panel."], [id="framework.category.details"]')].map(element => `${element.id.split(".").pop()} ${element.getAttribute("data-state")} ${element.getAttribute("aria-selected") ?? element.getAttribute("aria-pressed")}`))));
    console.log("[select]", candidate.text, "no form after one click; selected:", await row.getAttribute("aria-selected"), "inspector rows:", (await rows(context, INSPECTION)).slice(0, 4).map(entry => entry.id.split("/").pop()).join());
    await panel(context, "artifact");
    await click(context, candidate.id);
    await panel(context, "inspection");
    if (await form()) {context.pending(`a click on a ${kind} row selects it`, false, "only the second click showed its form"); return candidate.text;}
  }
  return null;
}

/** ✍️ Types a value into an inspector control and commits it. */
export async function fill(context: Context, control: string, value: string): Promise<boolean> {
  const element = context.page.locator(`[id$="${control}"]`).first();
  if (!await element.count()) return false;
  await element.fill(value);
  await element.press("Enter");
  await element.blur({timeout: 3000}).catch(() => {});
  return true;
}

/** 🔤️ The current value of an inspector control. */
export const value = (context: Context, control: string): Promise<string | null> => context.page.locator(`[id$="${control}"]`).first().inputValue({timeout: 3000}).catch(() => null);

/** 📚️ Loads a bundled example through the navbar select and waits until the select names it. */
export async function example(context: Context, name: RegExp): Promise<number | null> {
  if (!await click(context, "playground.navbar.fixture")) return null;
  const option = context.page.getByRole("option", {name}).first();
  const start = performance.now();
  if (!await option.click({timeout: 10_000}).then(() => true, () => false)) return null;
  const trigger = context.page.locator('[role="combobox"][id="playground.navbar.fixture"]').first();
  if (!await until(async () => name.test(await trigger.innerText()), 120_000, 20)) return null;
  const elapsed = performance.now() - start;
  await ready(context);
  return elapsed;
}

export type Entry = {menu: string; label: string};
const MENU_ROWS = '[role="menu"] [role="menuitem"]';

/** 🍔️ Every row of every menu of the menu bar. */
export async function entries(context: Context): Promise<Entry[]> {
  const found: Entry[] = [];
  const menus: string[] = await context.page.evaluate(() => [...document.querySelectorAll('[id^="ui.menuBar."]')].map(element => element.id));
  for (const menu of menus) {
    await click(context, menu);
    await context.page.waitForTimeout(400);
    for (const label of await context.page.locator(MENU_ROWS).allInnerTexts()) found.push({menu, label: label.split("\n")[0]!.trim()});
    await context.page.keyboard.press("Escape");
  }
  return found;
}

/** 👇️ Chooses the first menu row matching the pattern. */
export async function choose(context: Context, pattern: RegExp): Promise<boolean> {
  const entry = (await entries(context)).find(entry => pattern.test(entry.label));
  if (!entry || !await click(context, entry.menu)) return false;
  return context.page.locator(MENU_ROWS).filter({hasText: pattern}).first().click({timeout: 5000}).then(() => true, () => false);
}

/** 🆗️ Executes the staged form of a command. */
export const execute = (context: Context, command: string): Promise<boolean> => context.page.locator(`[id$=".${command}-execute"]`).or(context.page.getByRole("button", {name: /^(Execute|Ausführen)$/u})).first().click({timeout: 8000}).then(() => true, () => false);

/** 🌦️ Binds the built-in Denver weather, which a run requires: by the simulation window's row, else by the artifact's command. */
export async function weather(context: Context): Promise<boolean> {
  const chosen = /(Weather|Wetter): Denver TMY3|Denver TMY3 \([^)]*\) \((selected|gewählt)\)/u;
  if (chosen.test(await text(context))) return true;
  const row = context.page.locator(`[id$="/${DENVER}"]`).first();
  if (await row.count()) await row.click({timeout: 8000}).catch(() => {});
  else if (await choose(context, /Select weather artifact|Wetterartefakt auswählen/u)) {
    await fill(context, ".select-weather-file.arg.value.input", DENVER + "!s.stdio.epw@energyplus/*");
    await execute(context, "select-weather-file");
  }
  return shows(context, chosen, 30_000);
}

/** ▶️ Binds a weather source and starts the energy simulation run with its keyboard chord. */
export async function start(context: Context): Promise<void> {
  await weather(context);
  await context.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await context.page.keyboard.press(MOD + "+Enter");
}

export const COMPLETE = /Finalized|Abgeschlossen/u;
export const ABORTED = /Aborted, nothing was changed|Abgebrochen, nichts wurde geändert/u;
export const RUNNING = /(Running|Läuft|Wird ausgeführt) · |Run timesteps: [1-9]|Finalized|Abgeschlossen/u;

/** 🧠️ Measures Chromium's resident memory and the page's script heap in MiB. */
export async function memory(context: Context, label: string): Promise<void> {
  const profile = context.page.context(), chromium = profile.browser();
  if (chromium?.browserType().name() !== "chromium") return;
  const session = await profile.newCDPSession(context.page);
  await session.send("Performance.enable");
  const heap = (await session.send("Performance.getMetrics")).metrics.find((metric: {name: string}) => metric.name === "JSHeapUsedSize")?.value ?? 0;
  context.measure(label + " page script heap", heap / 1048576, "MiB");
  const browser = await chromium.newBrowserCDPSession();
  const {processInfo} = await browser.send("SystemInfo.getProcessInfo");
  if (process.platform !== "win32") {
    const pids = processInfo.map((info: {id: number}) => info.id).join(",");
    const sizes = execFileSync("ps", ["-o", "rss=", "-p", pids], {encoding: "utf8"}).split("\n").filter(Boolean).map(Number);
    context.measure(label + " browser resident", sizes.reduce((sum, size) => sum + size, 0) / 1024, "MiB");
    context.measure(label + " largest browser process", Math.max(...sizes) / 1024, "MiB");
  }
  await browser.detach();
  await session.detach();
}

/** 🧾️ Writes the report pair of one run. */
export function report(out: string, url: string, checks: Check[], measures: {name: string; value: number; unit: string}[], errors: string[], execution: ReturnType<typeof newTimingMetadata>): void {
  const count = (result: string) => checks.filter(check => verdict(check) === result).length;
  writeFileSync(join(out, "report.json"), JSON.stringify({url, execution, passed: count("pass"), failed: count("FAIL"), missing: count("missing"), checks: checks.map(check => ({...check, result: verdict(check)})), measures, errors}, null, 2));
  writeFileSync(join(out, "report.md"), [`# Energy browser acceptance`, ``, `${count("pass")} of ${checks.length} checks passed, ${count("FAIL")} failed, ${count("missing")} missing at ${url}.`, ``, `| scenario | check | result | detail |`, `| --- | --- | --- | --- |`,
    ...checks.map(check => `| ${check.scenario} | ${check.id} | ${verdict(check)} | ${check.detail.replace(/\|/gu, "/").slice(0, 300)} |`), ``, `| measure | value |`, `| --- | --- |`,
    ...measures.map(measure => `| ${measure.name} | ${measure.value.toFixed(0)} ${measure.unit} |`), ``, `## Console errors (${errors.length})`, ``, ...errors.slice(0, 50).map(error => `- ${error.slice(0, 500)}`)].join("\n") + "\n");
}
