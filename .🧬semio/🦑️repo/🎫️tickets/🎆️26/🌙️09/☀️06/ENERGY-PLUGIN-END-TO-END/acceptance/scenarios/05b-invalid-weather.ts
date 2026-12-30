/** 🌦️ A refused EPW does not replace the selected source or the edited model. */
import {join} from "node:path";
import {boot, choose, execute, fill, panel, select, shows, text, until, weather, type Context, type Scenario} from "../lib.ts";
import {download, menu} from "../files.ts";
import {load} from "./90-weather.ts";

const SOURCE = /(?:Weather|Wetter): Denver TMY3|Denver TMY3 \([^)]*\) \((?:selected|gewählt)\)/u;
const REFUSAL = /stdio\.epw\.header-lines|“invalid-weather\.epw” could not be opened; the current document is unchanged\./u;
const MARK = "Weather refusal acceptance zone";
const fixture = join(import.meta.dirname, "../fixtures/invalid-weather.epw");
const entry = (context: Context) => context.page.getByRole("button", {name: /^(Import EPW file…|EPW-Datei importieren…)$/u}).or(context.page.getByRole("treeitem", {name: /^(Import EPW file…|EPW-Datei importieren…)$/u})).first();

async function currentDocumentId(context: Context): Promise<string | null> {
  if (!await menu(context, "file", /^Recent Documents/u)) return null;
  const dialog = context.page.locator('[data-semio-documents][role="dialog"]');
  const current = dialog.locator('[data-document-open][aria-current="true"]').first();
  const found = await until(() => current.getAttribute("data-document-open").catch(() => null), 30_000, 200);
  await context.page.keyboard.press("Escape");
  return found?.value ?? null;
}

async function snapshot(context: Context): Promise<{model: string; weather: string} | null> {
  const file = await download(context, async () => {
    if (!await choose(context, /Export model|Modell exportieren/u)) return false;
    await context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first().click({timeout: 10_000}).catch(() => {});
    if (!await context.page.getByRole("option", {name: /^JSON$/u}).first().click({timeout: 5000}).then(() => true, () => false)) return false;
    return execute(context, "export-model");
  });
  if (!file) return null;
  try {
    const value = JSON.parse(file.text);
    return value && typeof value.model === "object" && value.model !== null && value.weatherLink && typeof value.weatherLink === "object"
      ? {model: JSON.stringify(value.model), weather: JSON.stringify(value.weatherLink)} : null;
  } catch { return null; }
}

export const scenario: Scenario = {id: "invalid-weather", title: "Refusing an invalid EPW keeps the model and selected weather", async run(outer) {
  const profile = await outer.page.context().browser()!.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true});
  const page = await profile.newPage();
  page.on("pageerror", (error: Error) => outer.errors.push("pageerror " + String(error)));
  const context: Context = {...outer, page, async shot(name) {await page.screenshot({path: join(outer.out, `invalid-weather-${name}.png`)}).catch(() => {});}};
  try {
    if (!context.check("editor boots", await boot(context) !== null) || !await load(context)) return;
    await page.getByText(/^(Energy simulation|Energiesimulation)$/u, {exact: true}).first().click({timeout: 10_000}).catch(() => {});
    if (!context.check("Denver is selected", await weather(context))) return;
    if (!context.check("model zone selected", await select(context, "zone", /zone|back|sun/iu))) return;
    if (!context.check("model edit applied", await fill(context, "zone.name.input", MARK) && await until(async () => (await panel(context, "artifact")).some(row => row.text.includes(MARK)), 30_000, 200))) return;
    if (!context.check("model save requested", await menu(context, "file", /^Save\b/u))) return;
    const originalId = await currentDocumentId(context);
    if (!context.check("model has a kept identity", originalId)) return;
    const before = await snapshot(context);
    if (!context.check("selected weather and model are exportable", before)) return;
    await page.getByText(/^(Energy simulation|Energiesimulation)$/u, {exact: true}).first().click({timeout: 10_000}).catch(() => {});
    const chooser = page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
    const clicked = await entry(context).click({timeout: 10_000}).then(() => true, () => false);
    const picked = await chooser;
    if (!context.check("weather import asks for a file", clicked && picked)) return;
    await picked!.setFiles(fixture);
    if (!context.check("malformed weather is refused", await shows(context, REFUSAL, 60_000), (await text(context)).slice(-600))) return;
    await context.shot("refused");
    context.check("previous weather remains selected", await shows(context, SOURCE, 30_000));
    context.check("edited model remains visible", await until(async () => (await panel(context, "artifact")).some(row => row.text.includes(MARK)), 30_000, 200));
    const afterId = await currentDocumentId(context);
    context.check("same model remains active", afterId !== null && afterId === originalId);
    const after = await snapshot(context);
    context.check("model and weather reference are unchanged", after && after.model === before!.model && after.weather === before!.weather);
  } finally {await profile.close();}
}};
