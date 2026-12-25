/** 🥞️ Wave A layer reorder controls and site fields in the panels: edit, one undo step, both languages, keyboard. */
import {click, panel, rows, shows, until, value, type Context, type Scenario, ARTIFACT, INSPECTION} from "../lib.ts";
import {german, inspector, load, open, press, undo} from "./90-weather.ts";

const LAYER = '[id$="construction.layer.0.select"]';
const DOWN = /move (layer )?down|layer down|nach unten|\bdown$/iu;
const UP = {en: /move (layer )?up|layer up|\bup\b/iu, de: /nach oben|hoch/iu};
const SITE = ".site.row";
const LATITUDE = "site.latitude.input";
const LABELS = {en: /Latitude[\s\S]*Longitude[\s\S]*North axis/u, de: /Breitengrad[\s\S]*Längengrad[\s\S]*Nordachse/u};

const layers = async (context: Context): Promise<string> => {
  const found: string[] = [];
  for (const select of await context.page.locator('[id*="construction.layer."][id$=".select"]').all()) found.push((await select.innerText().catch(() => "")).trim() || await select.inputValue().catch(() => ""));
  return found.join(" / ");
};
const mover = async (context: Context) => (await rows(context, INSPECTION)).find(row => /construction\.layer\.0\./u.test(row.id) && (DOWN.test(row.text) || /down/iu.test(row.id)))
  ?? (await rows(context, INSPECTION)).find(row => /construction\.layer\.1\./u.test(row.id) && (UP.en.test(row.text) || /\.up/iu.test(row.id)));

const reorder = async (context: Context) => {
  const listed = await open(context, "constructions");
  let found = false;
  for (const row of listed.slice(0, 6)) {
    await panel(context, "artifact");
    await click(context, row.id);
    await panel(context, "inspection");
    if (await until(() => context.page.locator('[id$="construction.layer.1.select"]').count(), 3000, 200)) {found = true; break;}
  }
  if (!context.check("layered construction selected", found && await context.page.locator(LAYER).count(), listed.map(row => row.text).join("; ").slice(0, 200))) return;
  const before = await layers(context);
  const control = await mover(context);
  if (!context.pending("reorder control in the layer rows", control, control?.id ?? "no move up or down row")) return;
  context.pending("keyboard moves the layer", await press(context, `[id="${control!.id}"] :is(button, [role="button"])`) || await press(context, `[id="${control!.id}"]`));
  context.pending("layers reorder", await until(async () => await layers(context) !== before, 10_000, 200), `${before} → ${await layers(context)}`);
  context.pending("reorder labelled in German", await german(context, async () => {await panel(context, "inspection"); return until(async () => UP.de.test(await inspector(context)) || /nach unten/iu.test(await inspector(context)), 5000, 200);}));
  await context.shot("layers");
  const moved = await layers(context);
  await undo(context);
  context.pending("one undo restores the order", moved !== before && await until(async () => await layers(context) === before, 10_000, 200));
};

const site = async (context: Context) => {
  const row = (await panel(context, "artifact")).find(entry => entry.id.endsWith(SITE));
  if (!context.check("site row", row) || !context.check("keyboard opens the site", await press(context, `[id="${row!.id}"]`))) return;
  await panel(context, "inspection");
  context.check("site fields in English", await shows(context, LABELS.en));
  const before = await value(context, LATITUDE);
  if (!context.check("latitude field", before !== null, String(before))) return;
  const field = context.page.locator(`[id$="${LATITUDE}"]`).first();
  await field.fill("12.5");
  await field.press("Enter");
  context.check("site edit reaches the tree", await until(async () => (await rows(context, ARTIFACT)).some(entry => entry.id.endsWith(SITE) && entry.text.includes("12.5")), 15_000, 100));
  context.check("site fields in German", await german(context, async () => {await panel(context, "inspection"); return shows(context, LABELS.de);}));
  await panel(context, "inspection");
  await undo(context);
  context.check("one undo restores the latitude", await until(async () => await value(context, LATITUDE) === before, 15_000, 100), `expected ${before}`);
};

export const scenario: Scenario = {id: "layers-site", title: "Reorder layers and edit the site", async run(context) {
  if (!await load(context)) return;
  await site(context);
  await reorder(context);
}};
