/** 🌦️ Wave A row 1: an imported EPW is bound to the weather link and its station is summarised. Also holds the helpers the wave A scenarios 90–97 share. */
import {join, resolve} from "node:path";
import {boot, click, example, panel, rows, shows, tabs, until, MOD, type Context, type Scenario, ARTIFACT, INSPECTION} from "../lib.ts";

const EPW = resolve(import.meta.dirname, "../../../../../../../../..", "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
const IMPORT = '[id$="energy-weather-import"]';
const NONE = /No weather source selected|Keine Wetterquelle gewählt/u;
const STATION = {en: /Location: [^\n]*Denver/iu, de: /Standort: [^\n]*Denver/iu};

export const ZONE = /zone|back|sun/iu;
export const EXAMPLE = /bestest[ -]?600\b/iu;

/** 🗣️ Switches the interface language through the settings panel. */
export async function language(context: Context, locale: "en" | "de"): Promise<boolean> {
  const select = context.page.locator('[role="combobox"][id="framework.settings.language"]').first();
  if (!await select.count()) await tabs(context, "framework.category.settings", "framework.settings", "framework.settings.general");
  if (!await select.click({timeout: 8000}).then(() => true, () => false)) return false;
  const chosen = await context.page.getByRole("option", {name: locale === "de" ? /deutsch|german/iu : /english|englisch/iu}).first().click({timeout: 5000}).then(() => true, () => false);
  await context.page.keyboard.press("Escape");
  return chosen;
}

/** 🇩🇪️ Runs a probe with the German interface and restores English. */
export async function german<T>(context: Context, probe: () => Promise<T>): Promise<T | false> {
  if (!await language(context, "de")) return false;
  try {return await probe();}
  finally {await language(context, "en");}
}

/** 📦️ A booted page on a bundled example with the English interface. */
export async function load(context: Context, name = EXAMPLE): Promise<boolean> {
  if (!context.page.url().startsWith("http")) await boot(context);
  await language(context, "en");
  return context.check("example loaded", await example(context, name) !== null);
}

/** 🆕️ Runs a probe in a fresh English browser profile without saved documents. */
export async function fresh(context: Context, probe: (context: Context) => Promise<void>): Promise<void> {
  const profile = await context.page.context().browser().newContext({locale: "en-GB", viewport: {width: 1600, height: 1000}});
  const page = await profile.newPage();
  page.on("console", (message: any) => {if (message.type() === "error") context.errors.push(message.text());});
  page.on("pageerror", (error: Error) => context.errors.push("pageerror " + String(error)));
  const inner: Context = {...context, page, async shot(name) {await page.screenshot({path: join(context.out, `empty-${name}.png`)}).catch(() => {});}};
  try {if (context.check("fresh editor boots", await boot(inner) !== null)) await probe(inner);}
  finally {await profile.close();}
}

/** ⌨️ Runs the command whose localized label matches, using only the keyboard and the search palette. */
export async function command(context: Context, label: RegExp): Promise<string | null> {
  await context.page.keyboard.press(MOD + "+p");
  const options = context.page.getByRole("option");
  await options.first().waitFor({timeout: 5000}).catch(() => {});
  const found = (await options.allInnerTexts()).map((entry: string) => entry.split("\n")[0]!.trim()).find((entry: string) => label.test(entry));
  if (!found) {await context.page.keyboard.press("Escape"); return null;}
  await context.page.keyboard.type(found);
  await context.page.keyboard.press("Enter");
  return found;
}

/** 🎹️ Focuses the first match and activates it with Enter. */
export async function press(context: Context, selector: string): Promise<boolean> {
  const element = context.page.locator(selector).first();
  if (!await element.count()) return false;
  await element.focus();
  await context.page.keyboard.press("Enter");
  return true;
}

/** ↩️ One document undo, with no text field holding the chord. */
export async function undo(context: Context): Promise<void> {
  await context.page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await context.page.keyboard.press(MOD + "+z");
}

/** 📂️ Expands a collapsed section of the model tree and returns the rows that appeared. */
export async function open(context: Context, section: string): Promise<{id: string; text: string}[]> {
  const before = new Set((await panel(context, "artifact")).map(row => row.id));
  const header = context.page.locator(`[id^="${ARTIFACT}"][id$=".${section}"]`).first();
  if (!await header.count()) return [];
  if (await header.getAttribute("aria-expanded") !== "true") {await header.focus(); await context.page.keyboard.press("ArrowRight");}
  return (await until(async () => {const added = (await rows(context, ARTIFACT)).filter(row => !before.has(row.id)); return added.length ? added : null;}, 5000, 200))?.value ?? [];
}

/** 🧊️ One data attribute of the 3d window's host. */
export const scene = (context: Context, attribute: string): Promise<string> => context.page.evaluate((attribute: string) => document.querySelector('[data-surface-id*="energy.model.3d"]')?.getAttribute(attribute) ?? "", attribute);

/** 🔁️ Whether a probed string leaves its earlier value. */
export const changes = async (probe: () => Promise<string>, before: string, milliseconds = 10_000): Promise<boolean> => Boolean(await until(async () => await probe() !== before, milliseconds, 200));

/** 📋️ The joined text of the inspector. */
export const inspector = async (context: Context): Promise<string> => (await rows(context, INSPECTION)).map(row => row.text).join("\n");

export const scenario: Scenario = {id: "epw-import", title: "Import an EPW and use it", async run(context) {
  await fresh(context, async empty => {
    await language(empty, "en");
    if (!empty.check("no weather bound yet", await shows(empty, NONE))) return;
    const chooser = empty.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
    const pressed = await press(empty, IMPORT);
    const picked = pressed ? await chooser : null;
    if (!empty.pending("keyboard opens the EPW chooser", picked)) return;
    await picked.setFiles(EPW);
    empty.pending("imported EPW is bound", await until(async () => !NONE.test(await empty.page.locator("body").innerText()), 60_000, 200), "weather source set without pasting an address");
    empty.pending("station summary shown", await shows(empty, STATION.en, 30_000));
    empty.pending("station summary in German", await german(empty, () => shows(empty, STATION.de)));
    await empty.shot("weather-bound");
    await undo(empty);
    empty.pending("one undo unbinds the weather", await shows(empty, NONE, 15_000));
  });
}};
