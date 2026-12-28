/** 📐️ Wave A rows 5 and 7: the sizing section of the results, and setpoint-deviation hours beside unmet load hours. */
import {until, type Context, type Scenario} from "../lib.ts";
import {table} from "../files.ts";
import {german, load} from "./90-weather.ts";
import {section, simulate} from "./95-findings.ts";

const SIZING = {en: /sizing/iu, de: /auslegung|dimensionierung/iu};
const COMFORT = {en: /comfort/iu, de: /behaglichkeit/iu};
const HOURS = {
  en: ["Below heating setpoint [h]", "Heating load not delivered [h]", "Above cooling setpoint [h]", "Cooling load not delivered [h]"],
  de: ["Unter Heizsollwert [h]", "Heizlast nicht geliefert [h]", "Über Kühlsollwert [h]", "Kühllast nicht geliefert [h]"],
};
const DESIGN = {
  en: [/^Heating design load \[/u, /^Simulated heating peak \[/u, /^Cooling design load \[/u, /^Simulated cooling peak \[/u],
  de: [/^Heizlast \[/u, /^Simulierte Heizlastspitze \[/u, /^Kühllast \[/u, /^Simulierte Kühllastspitze \[/u],
};
const GRID_TIMEOUT_MS = 10_000;

const hours = async (context: Context, locale: "en" | "de") => {
  if (!await section(context, COMFORT[locale])) return null;
  return (await until(async () => {
    const found = await table(context);
    if (!found?.rows.length) return null;
    const indexes = HOURS[locale].map(title => found.columns.indexOf(title));
    if (indexes.some(index => index < 0)) return null;
    return found.rows.every(row => indexes.every(index => /^\d{1,4}$/u.test(row[index] ?? "") && Number(row[index]) <= 8760)) ? found : null;
  }, GRID_TIMEOUT_MS, 200))?.value;
};

const sizing = async (context: Context, locale: "en" | "de") => {
  if (!await section(context, SIZING[locale])) return null;
  return (await until(async () => {
    const found = await table(context);
    if (!found?.rows.length) return null;
    const indexes = DESIGN[locale].map(label => found.columns.findIndex(column => label.test(column)));
    if (indexes.some(index => index < 0)) return null;
    return found.rows.some(row => indexes.every(index => /\d/u.test(row[index] ?? ""))) ? found : null;
  }, GRID_TIMEOUT_MS, 200))?.value;
};

export const scenario: Scenario = {id: "sizing-hours", title: "Sizing results and setpoint-deviation hours", async run(context) {
  if (!await load(context) || !await simulate(context)) return;
  const sized = await sizing(context, "en");
  context.pending("zone sizing shows design loads and simulated peaks", sized, sized?.columns.join(" | ") ?? "no sizing grid with both loads and peaks");
  await context.shot("sizing");
  const counted = await hours(context, "en");
  context.pending("setpoint-deviation and unmet load columns show valid annual hours", counted, (await table(context))?.columns.join(" | "));
  await context.shot("hours");
  context.pending("sizing in German", await german(context, () => sizing(context, "de")));
  context.pending("hour labels in German", await german(context, () => hours(context, "de")));
}};
