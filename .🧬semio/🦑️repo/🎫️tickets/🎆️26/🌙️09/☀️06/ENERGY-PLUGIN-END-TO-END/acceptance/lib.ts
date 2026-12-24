/** 🧰️ Shared driver of the energy browser acceptance test. */
import {execFileSync} from "node:child_process";
import {writeFileSync} from "node:fs";
import {join} from "node:path";

export type Check = {scenario: string; id: string; ok: boolean; detail: string};
export type Context = {
  page: any; url: string; out: string; downloads: string[];
  errors: string[];
  check(id: string, ok: unknown, detail?: string): boolean;
  measure(name: string, value: number, unit?: string): void;
  shot(name: string): Promise<void>;
};
export type Scenario = {id: string; title: string; run(context: Context): Promise<void>};

export const MOD = process.platform === "darwin" ? "Meta" : "Control";
export const INSPECTOR = "energy-model-inspection";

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

/** 🗂️ Opens a panel tab and waits until its rows are mounted. */
export async function panel(context: Context, tab: "artifact" | "inspection"): Promise<{id: string; text: string}[]> {
  const namespace = tab === "artifact" ? "panel:energy-model-artifact/" : `panel:${INSPECTOR}/`;
  if (!(await rows(context, namespace)).length) await click(context, "framework.panel." + tab);
  return (await until(async () => {const found = await rows(context, namespace); return found.length ? found : null;}, 60_000, 200))?.value ?? [];
}

/** 🌳️ Clicks tree rows matching the pattern until the inspector shows a form of the wanted kind. */
export async function select(context: Context, kind: string, pattern: RegExp): Promise<string | null> {
  const candidates = (await panel(context, "artifact")).filter(row => pattern.test(row.text) || pattern.test(row.id)).slice(0, 12);
  for (const candidate of candidates) {
    await panel(context, "artifact");
    if (!await click(context, candidate.id)) continue;
    await panel(context, "inspection");
    if (await until(async () => (await rows(context, `panel:${INSPECTOR}/`)).some(row => row.id.includes(`.${kind}.`)) || await context.page.locator(`[id*="${INSPECTOR}.${kind}."]`).count(), 5000, 200)) return candidate.text;
  }
  return null;
}

/** ✍️ Types a value into an inspector control and commits it. */
export async function fill(context: Context, control: string, value: string): Promise<boolean> {
  const element = context.page.locator(`[id$="${control}"]`).first();
  if (!await element.count()) return false;
  await element.fill(value);
  await element.press("Enter");
  return true;
}

/** 🔤️ The current value of an inspector control. */
export const value = (context: Context, control: string): Promise<string | null> => context.page.locator(`[id$="${control}"]`).first().inputValue({timeout: 3000}).catch(() => null);

/** 📚️ Loads a bundled example through the navbar select. */
export async function example(context: Context, name: RegExp): Promise<number | null> {
  if (!await click(context, "playground.navbar.fixture")) return null;
  const option = context.page.getByRole("option", {name}).first();
  const start = performance.now();
  if (!await option.click({timeout: 10_000}).then(() => true, () => false)) return null;
  await context.page.waitForLoadState("networkidle").catch(() => {});
  await ready(context);
  return performance.now() - start;
}

/** ▶️ Starts the energy simulation run with its keyboard chord. */
export async function start(context: Context): Promise<void> {
  await click(context, "framework.category.tool");
  await context.page.keyboard.press(MOD + "+Enter");
}

export const COMPLETE = /final result is ready to finalize|Endergebnis ist bereit/iu;
export const ABORTED = /No result was accepted|Kein Ergebnis wurde übernommen/iu;

/** 🧠️ Resident memory of the browser processes and the page's script heap, in MiB. */
export async function memory(context: Context, label: string): Promise<void> {
  const session = await context.page.context().newCDPSession(context.page);
  await session.send("Performance.enable");
  const heap = (await session.send("Performance.getMetrics")).metrics.find((metric: {name: string}) => metric.name === "JSHeapUsedSize")?.value ?? 0;
  context.measure(label + " page script heap", heap / 1048576, "MiB");
  const browser = await context.page.context().browser().newBrowserCDPSession();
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
export function report(out: string, url: string, checks: Check[], measures: {name: string; value: number; unit: string}[], errors: string[]): void {
  writeFileSync(join(out, "report.json"), JSON.stringify({url, checks, measures, errors}, null, 2));
  writeFileSync(join(out, "report.md"), [`# Energy browser acceptance`, ``, `${checks.filter(check => check.ok).length} of ${checks.length} checks passed at ${url}.`, ``, `| scenario | check | result | detail |`, `| --- | --- | --- | --- |`,
    ...checks.map(check => `| ${check.scenario} | ${check.id} | ${check.ok ? "pass" : "FAIL"} | ${check.detail.replace(/\|/gu, "/").slice(0, 300)} |`), ``, `| measure | value |`, `| --- | --- |`,
    ...measures.map(measure => `| ${measure.name} | ${measure.value.toFixed(0)} ${measure.unit} |`), ``, `## Console errors (${errors.length})`, ``, ...errors.slice(0, 50).map(error => `- ${error.slice(0, 500)}`)].join("\n") + "\n");
}
