/** 🧭️ Wave A row 16: an empty model says so over the 3D window and offers "Draw zone", "Load example", "Import model" and "Choose weather". */
import {click, shows, until, type Context, type Scenario} from "../lib.ts";
import {menuTrigger} from "../files.ts";
import {fresh, german, language} from "./90-weather.ts";

const HINT = {en: /No zones yet\. Draw one/u, de: /Noch keine Zonen\. Zone zeichnen/u};
const STARTS = {en: ["Draw zone", "Load example", "Import model", "Choose weather"], de: ["Zone zeichnen", "Beispiel laden", "Modell importieren", "Wetter wählen"]};
const ENTRY = {en: /Import EPW file…/u, de: /EPW-Datei importieren…/u};
const OVERLAY = "[data-surface-empty-state]";

const start = (context: Context, name: string) => context.page.locator(OVERLAY).getByRole("button", {name, exact: true}).first();
const offers = async (context: Context, names: readonly string[]) => Boolean(await until(async () => (await Promise.all(names.map(name => start(context, name).isVisible()))).every(Boolean), 5000, 200));
const gone = async (context: Context) => Boolean(await until(async () => await context.page.locator(OVERLAY).count() === 0, 10_000, 200));

/** ⌨️ Focuses a start and activates it with Enter. */
async function activate(context: Context, name: string): Promise<boolean> {
  if (!await start(context, name).isVisible()) return false;
  await start(context, name).focus();
  await context.page.keyboard.press("Enter");
  return true;
}

/** 📂️ Activates a start by keyboard and reads the extensions of the file dialog it opens. */
async function offered(context: Context, name: string): Promise<{accept: string} | null> {
  const chooser = context.page.waitForEvent("filechooser", {timeout: 5000}).then(async (opened: any) => ({accept: await opened.element().getAttribute("accept") ?? ""}), () => null);
  return await activate(context, name) ? chooser : null;
}

export const scenario: Scenario = {id: "guidance", title: "Guidance on an empty model", async run(context) {
  await fresh(context, async empty => {
    if (!empty.check("English interface ready", await shows(empty, /\bFile\b/u, 800) || await language(empty, "en"))) return;
    if (!await shows(empty, HINT.en, 800)) {
      if (!empty.check("File menu opens", await menuTrigger(empty, "file"))) return;
      const items = empty.page.getByRole("menuitem"), newDocument = items.filter({hasText: /^New\b/u}).first();
      const offeredNew = await newDocument.waitFor({state: "visible", timeout: 5000}).then(() => true, () => false);
      if (!empty.check("File menu offers New", offeredNew, (await items.allTextContents()).join(" | "))) return;
      const opened = await newDocument.click({timeout: 5000}).then(() => true, () => false);
      if (!empty.check("File menu creates a blank document", opened && await shows(empty, HINT.en, 15_000))) return;
    }
    empty.pending("hint shown", await shows(empty, HINT.en));
    empty.pending("four starts offered", await offers(empty, STARTS.en));
    empty.pending("weather import entry", await shows(empty, ENTRY.en));
    await empty.shot("guidance");
    empty.pending("guidance in German", await german(empty, async () => {
      const shown = await shows(empty, HINT.de) && await shows(empty, ENTRY.de) && await offers(empty, STARTS.de);
      if (!shown) return false;
      empty.pending("German choose weather opens a dialog that takes .epw", (await offered(empty, "Wetter wählen"))?.accept.toLowerCase().includes(".epw"));
      empty.pending("German import model opens a file dialog", await offered(empty, "Modell importieren") !== null);
      return true;
    }));
    empty.pending("choose weather opens a dialog that takes .epw", (await offered(empty, "Choose weather"))?.accept.includes(".epw"));
    empty.pending("import model opens a file dialog", await offered(empty, "Import model") !== null);
    empty.pending("draw zone by keyboard frees the viewport", await activate(empty, "Draw zone") && await gone(empty));
    await empty.page.keyboard.press("v");
    empty.pending("select tool brings the guidance back", await offers(empty, STARTS.en));
    empty.pending("load example by keyboard ends the guidance", await activate(empty, "Load example") && await gone(empty) && !await shows(empty, HINT.en, 500));
  });
}};
