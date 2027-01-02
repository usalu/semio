/** 🧳️ Shell gestures the results, exchange, language, keyboard and appearance scenarios share: settings, commands, menus, files and result tables. */
import {readdirSync, readFileSync} from "node:fs";
import {basename, join, resolve} from "node:path";
import {boot, click, example, shows, start, until, weather, COMPLETE, type Context} from "./lib.ts";

export type Table = {label: string; columns: string[]; rows: string[][]; total: number};
export type Argument = {id: string; label: RegExp; value: string; option?: boolean};
export type Download = {name: string; path: string; text: string};

const root = resolve(import.meta.dirname, "../../../../../../../..");

/** 🧭️ A repository file addressed by its names without their emoji prefixes. */
export function repositoryFile(...names: string[]): string {
  return names.reduce((directory, name) => {
    const entry = readdirSync(directory).find(found => found.replace(/^[^A-Za-z0-9.]+/u, "") === name);
    if (!entry) throw new Error(`no entry ${name} in ${directory}`);
    return join(directory, entry);
  }, root);
}

export const energyModel = (...names: string[]): string => repositoryFile("s", "plugins", "energy", "artifacts", "model", "standards", "1", "subsets", "any", ...names);

/** ⚙️ Picks an option of a select in the general settings, opening them first. */
export async function setting(context: Context, id: string, option: RegExp): Promise<boolean> {
  const trigger = context.page.locator(`button[id="${id}"]`).first(), shown = () => trigger.isVisible().catch(() => false);
  if (!await shown()) await click(context, "framework.settings");
  await context.page.waitForTimeout(800);
  if (!await shown()) await click(context, "framework.settings.general");
  await context.page.waitForTimeout(800);
  return choose(context, `button[id="${id}"]`, option);
}

/** 🔽️ Opens a select and takes the option with the matching name. */
export async function choose(context: Context, selector: string, option: RegExp): Promise<boolean> {
  const trigger = context.page.locator(selector).first();
  if (!await trigger.click({timeout: 8000}).then(() => true, () => false)) return false;
  if (await context.page.getByRole("option", {name: option}).first().click({timeout: 5000}).then(() => true, () => false)) return true;
  await context.page.keyboard.press("Escape");
  return false;
}

/** 📜️ The names a select offers. */
export async function options(context: Context, selector: string): Promise<string[]> {
  if (!await context.page.locator(selector).first().click({timeout: 8000}).then(() => true, () => false)) return [];
  await context.page.getByRole("option").first().waitFor({timeout: 5000}).catch(() => {});
  const found: string[] = await context.page.getByRole("option").allInnerTexts();
  await context.page.keyboard.press("Escape");
  return found.map(name => name.trim());
}

export const language = (context: Context, locale: "en" | "de"): Promise<boolean> => setting(context, "framework.settings.language", locale === "de" ? /^(deutsch|german)$/iu : /^(english|englisch)$/iu);

/** 🧼️ A freshly loaded shell in the given language. */
export async function fresh(context: Context, locale: "en" | "de" = "en"): Promise<boolean> {
  const loaded = await boot(context) !== null;
  return loaded && await language(context, locale);
}

/** 🍔️ Opens an instance-scoped menu-bar trigger. */
export async function menuTrigger(context: Context, id: string): Promise<boolean> {
  const trigger = context.page.locator(`button[id^="ui.menuBar."][id$=".${id}"]`).first();
  return trigger.click({timeout: 8000}).then(() => true, () => false);
}

/** 🍔️ Opens a menu of the menu bar, through the compact menu on narrow windows, and takes the matching entry. */
export async function menu(context: Context, id: string, entry: RegExp): Promise<boolean> {
  if (await context.page.locator('button[id^="ui.menuBar."][id$=".compact"]').count()) {
    if (!await menuTrigger(context, "compact")) return false;
    await context.page.getByRole("menuitem", {name: id === "file" ? /^(File|Datei)/u : new RegExp(id, "iu")}).first().click({timeout: 5000}).catch(() => {});
  } else if (!await menuTrigger(context, id)) return false;
  if (await context.page.getByRole("menuitem", {name: entry}).first().click({timeout: 5000}).then(() => true, () => false)) return true;
  await context.page.keyboard.press("Escape");
  return false;
}

/** 🗃️ Runs a command from the command panel and answers its form. */
export async function command(context: Context, id: string, args: Argument[] = []): Promise<boolean> {
  const row = context.page.locator(`[id^="command."][id$=".${id}"]:not([id^="command.category."])`).first();
  if (!await row.isVisible().catch(() => false)) {
    await click(context, "framework.category.command");
    const categories = context.page.locator('[id^="command.category."]:not([id$=".form"]):not([id$=".list"])');
    await categories.first().waitFor({timeout: 10_000}).catch(() => {});
    for (let index = 0; index < await categories.count() && !await row.isVisible().catch(() => false); index++) await categories.nth(index).click({timeout: 3000}).catch(() => {});
  }
  if (!await row.click({timeout: 8000}).then(() => true, () => false)) return false;
  for (const argument of args) {
    const byId = `[id$=".${id}.arg.${argument.id}.input"], [id$=".${id}.arg.${argument.id}"], [id$=".${id}-${argument.id}"]`;
    const field = await context.page.locator(byId).count() ? context.page.locator(byId).first() : context.page.getByLabel(argument.label).first();
    if (argument.option) {
      await field.click({timeout: 8000}).catch(() => {});
      if (!await context.page.getByRole("option", {name: argument.value, exact: true}).first().click({timeout: 5000}).then(() => true, () => false)) return false;
    } else if (!await field.fill(argument.value, {timeout: 8000}).then(() => true, () => false)) return false;
    else await field.press("Tab");
  }
  const execute = context.page.locator(`[id$=".${id}.execute"], [id$=".${id}-execute"]`).or(context.page.getByRole("button", {name: /^(Execute|Ausführen)$/u})).first();
  if (args.length || await execute.isVisible().catch(() => false)) return execute.click({timeout: 8000}).then(() => true, () => false);
  return true;
}

/** 📂️ Opens a file through File → Open File and picks the energy editor when several editors claim it. */
export async function openFile(context: Context, path: string): Promise<string | null> {
  const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
  if (!await menu(context, "file", /Open File|Datei öffnen/u)) return "no Open File entry";
  const picked = await chooser;
  if (!picked) return "no file dialog";
  const accept = await picked.element().getAttribute("accept");
  const extension = "." + basename(path).split(".").pop()!.toLowerCase();
  await picked.setFiles(path);
  const offer = context.page.getByRole("dialog").getByRole("button", {name: /energ/iu}).or(context.page.getByRole("option", {name: /energ/iu})).first();
  await offer.click({timeout: 3000}).catch(() => {});
  return accept && !accept.toLowerCase().split(",").includes(extension) ? `file dialog accepts only ${accept}` : null;
}

/** 📥️ Saves the download an action produces under the report folder. */
export async function download(context: Context, action: () => Promise<unknown>): Promise<Download | null> {
  const waiting = context.page.waitForEvent("download", {timeout: 120_000}).catch(() => null);
  if (await action() === false) return null;
  const file = await waiting;
  if (!file) return null;
  const name: string = file.suggestedFilename();
  const path = join(context.out, name);
  await file.saveAs(path);
  context.downloads.push(name);
  return {name, path, text: readFileSync(path, "utf8")};
}

/** 🧮️ RFC 4180 records of a CSV text. */
export function csv(text: string): string[][] {
  const records: string[][] = [];
  let record: string[] = [], field = "", quoted = false;
  for (let index = 0; index < text.length; index++) {
    const letter = text[index]!;
    if (quoted) {
      if (letter !== '"') field += letter;
      else if (text[index + 1] === '"') {field += '"'; index++;}
      else quoted = false;
    } else if (letter === '"') quoted = true;
    else if (letter === ",") {record.push(field); field = "";}
    else if (letter === "\n") {record.push(field.replace(/\r$/u, "")); records.push(record); record = []; field = "";}
    else field += letter;
  }
  if (field || record.length) records.push([...record, field]);
  return records;
}

/** 🔍️ Reads the run identity and live status within one browser turn. */
export async function observeSimulationRun({page}: Pick<Context, "page">): Promise<{id: string; state: string}> {
  return page.locator('[id$="energy-run"]').first().evaluate((identity: HTMLElement) => {
    const text = (node: HTMLElement | null) => (node?.innerText ?? node?.textContent ?? "").trim();
    const region = identity.ownerDocument.querySelector<HTMLElement>('[id$="energy-simulation-live-region"]');
    return {id: text(identity), state: text(region)};
  }, undefined, {timeout: 500}).catch(() => ({id: "", state: ""}));
}

type SimulationMeters = {heating: number; cooling: number};

/** ♨️ Reads only the completed simulation's presented meters in one browser turn. */
export function readCompletedSimulationMeters(identity: HTMLElement, {id, completion}: {id: string; completion: string}): SimulationMeters | null {
  const text = (node: HTMLElement) => (node.innerText ?? node.textContent ?? "").trim();
  if (!id || text(identity) !== id) return null;
  const regionSelector = '[id$="/energy-simulation-live-region"], [id="energy-simulation-live-region"]';
  const region = identity.closest<HTMLElement>(regionSelector);
  const scope = identity.closest<HTMLElement>('[role="tree"]') ?? region;
  if (!scope) return null;
  const unique = (selector: string) => {
    const matches = scope.querySelectorAll<HTMLElement>(selector);
    return matches.length === 1 ? matches[0] : null;
  };
  if (unique('[id$="/energy-run"], [id="energy-run"]') !== identity) return null;
  const status = scope === region ? region : unique(regionSelector);
  const label = status?.querySelector<HTMLElement>('[data-slot="tree-label"]');
  if (!label || !new RegExp("^(?:" + completion + ")$", "u").test(text(label))) return null;
  const meter = (suffix: string, label: string) => {
    const element = unique('[id$="/' + suffix + '"], [id="' + suffix + '"]');
    if (!element) return NaN;
    const value = new RegExp("^(?:" + label + "):\\s*(\\d+(?:[.,]\\d+)?)\\s+kWh$", "u").exec(text(element));
    return value ? Number(value[1].replace(",", ".")) : NaN;
  };
  const heating = meter("energy-meter-heating", "Heating|Heizen");
  const cooling = meter("energy-meter-cooling", "Cooling|Kühlen");
  return Number.isFinite(heating) && Number.isFinite(cooling) && (heating > 0 || cooling > 0) ? {heating, cooling} : null;
}

/** 🌡️ Locates the visible run identity before checking the two meter rows. */
export async function observeCompletedSimulationMeters({page}: Pick<Context, "page">, id: string): Promise<SimulationMeters | null> {
  return page.locator('[id$="energy-run"]:visible').first().evaluate(readCompletedSimulationMeters, {id, completion: COMPLETE.source}, {timeout: 500}).catch(() => null);
}

/** 🏃️ Runs the annual simulation of the open document to completion. */
export async function annualRunIdentity(context: Context, startRun: (context: Context) => Promise<boolean | void> = start): Promise<string | null> {
  const previous = (await observeSimulationRun(context)).id;
  if (await startRun(context) === false) return null;
  const began = await until(async () => {
    const {id} = await observeSimulationRun(context);
    return id && id !== previous ? id : null;
  }, 30_000, 100);
  const complete = began !== null && Boolean(await until(async () => {
    const {id, state} = await observeSimulationRun(context);
    return id === began.value && COMPLETE.test(state);
  }, 90_000, 100));
  if (!complete) {await context.shot("annual-run-failed"); console.log("[annual]", (await context.page.locator("body").innerText()).replace(/\s+/gu, " ").slice(-700));}
  return complete ? began?.value ?? null : null;
}

/** 🗓️ Reports whether a new annual run completed. */
export async function annual(context: Context, startRun?: (context: Context) => Promise<boolean | void>): Promise<boolean> {
  return (await annualRunIdentity(context, startRun)) !== null;
}

/** 🖱️ Runs from the visible simulation controls so the editor acknowledges the active model. */
export async function annualFromWindow(context: Context): Promise<boolean> {
  const tab = context.page.locator('[data-slot="mode-dock-tab"][data-window-id="energy.simulation"] [role="tab"]').or(context.page.getByRole("tab", {name: /^(Energy simulation|Simulation|Energiesimulation)$/u})).first();
  if (!await tab.click({timeout: 10_000}).then(() => true, () => false) || !await weather(context)) return false;
  const button = context.page.locator('[id$="energy-run-start"], [id$="energy-results-rerun"]').first();
  return annual(context, () => button.click({timeout: 8000}).then(() => true, () => false));
}

/** 🏠️ Waits for the model name in the editor after selecting its BESTEST example. */
export const resultsExample = async (context: Context, id: "600" | "900") => await example(context, new RegExp(`bestest[ -]?${id}\\b`, "iu")) !== null && await shows(context, new RegExp(`\\bName: BESTEST ${id}\\b`, "u"), 30_000);

export const RESULTS = "energy.results";
export const node = (context: Context, key: string) => context.page.locator(`[data-ui-node-key="${RESULTS}.${key}"], [id$="/${RESULTS}.${key}"]`).first();
export const control = (key: string): string => `[id$="${RESULTS}.${key}"]`;

/** 🪟️ Fronts the results window. */
export async function results(context: Context): Promise<boolean> {
  const tab = context.page.locator('[data-slot="mode-dock-tab"][data-window-id="energy.results"] [role="tab"]').or(context.page.getByRole("tab", {name: /^(Results|Ergebnisse)$/u})).first();
  if (!await tab.click({timeout: 10_000}).then(() => true, () => false)) return false;
  return Boolean(await until(() => context.page.locator(control("section.select")).count(), 20_000, 200));
}

export async function section(context: Context, label: RegExp): Promise<boolean> {
  const chosen = await choose(context, control("section.select"), label);
  await context.page.waitForTimeout(500);
  return chosen;
}

/** 📊️ The shown result table. */
export const table = (context: Context): Promise<Table | null> => context.page.evaluate(() => {
  const grid = document.querySelector('[data-ui-node-key="energy.results.table"]');
  if (!grid) return null;
  const texts = (element: Element, role: string) => [...element.querySelectorAll(`[role="${role}"]`)].map(cell => (cell.textContent ?? "").trim());
  return {label: grid.getAttribute("aria-label") ?? "", columns: texts(grid, "columnheader"), rows: [...grid.querySelectorAll('[role="row"][data-ui-node-key^="energy.results.table."]')].map(row => texts(row, "gridcell")), total: Number(grid.getAttribute("aria-rowcount") ?? 1) - 1};
});

/** ⌨️ The focused element with its accessible name. */
export const focused = (context: Context): Promise<{id: string; tag: string; role: string; label: string; text: string} | null> => context.page.evaluate(() => {
  const held = document.activeElement as HTMLElement | null, active = held?.getAttribute("aria-activedescendant");
  const element = (active ? document.getElementById(active) : null) ?? held;
  if (!element || element === document.body) return null;
  const referenced = (element.getAttribute("aria-labelledby") ?? "").split(" ").map(id => document.getElementById(id)?.textContent ?? "").join(" ").trim();
  const text = (element.textContent ?? "").trim().replace(/\s+/gu, " ").slice(0, 120);
  const label = element.getAttribute("aria-label") || referenced || (element as HTMLInputElement).labels?.[0]?.textContent || text || element.getAttribute("title") || "";
  const ring = element.closest("[data-ui-node-key]")?.getAttribute("data-ui-node-key") ?? "";
  return {id: element.id || ring, tag: element.tagName, role: element.getAttribute("role") ?? "", label: label.trim().slice(0, 120), text};
});

/** ➡️ Presses Tab, or another key, until the focused element matches. */
export async function reach(context: Context, matches: (at: NonNullable<Awaited<ReturnType<typeof focused>>>) => boolean, key = "Tab", limit = 200): Promise<boolean> {
  for (let step = 0; step <= limit; step++) {
    const at = await focused(context);
    if (at && matches(at)) return true;
    await context.page.keyboard.press(key);
  }
  return false;
}
