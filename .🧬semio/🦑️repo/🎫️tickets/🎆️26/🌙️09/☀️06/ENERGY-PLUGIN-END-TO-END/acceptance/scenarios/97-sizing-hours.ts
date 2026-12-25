/** 📐️ Wave A rows 5 and 7: the sizing section of the results, and setpoint-deviation hours beside unmet load hours. */
import {until, type Context, type Scenario} from "../lib.ts";
import {german, load} from "./90-weather.ts";
import {section, simulate} from "./95-findings.ts";

const SIZING = {en: /sizing/iu, de: /auslegung|dimensionierung/iu};
const COMFORT = {en: /comfort/iu, de: /behaglichkeit/iu};
const UNMET = {en: /not delivered/iu, de: /nicht geliefert/iu};
const DEVIATION = {en: /set ?point/iu, de: /sollwert/iu};
const PEAK = {en: /peak|design|load/iu, de: /spitze|auslegung|last/iu};

const table = (context: Context): Promise<{head: string; body: string}> => context.page.evaluate(() => {
  const found = [...document.querySelectorAll('table, [role="table"], [role="grid"]')].find(element => element.closest('[id*="energy.results"]') || element.id.includes("energy.results"));
  const cells = (selector: string) => [...found?.querySelectorAll(selector) ?? []].map(element => (element.textContent ?? "").trim()).join(" | ");
  return {head: cells('th, [role="columnheader"]'), body: cells('td, [role="cell"], [role="gridcell"]')};
});
const awaited = async (context: Context, pattern: RegExp) => (await until(async () => {const found = await table(context); return pattern.test(found.head) ? found : null;}, 10_000, 200))?.value;

const hours = async (context: Context, locale: "en" | "de") => {
  if (!await section(context, COMFORT[locale])) return null;
  const found = await awaited(context, UNMET[locale]);
  return found && DEVIATION[locale].test(found.head) ? found : null;
};
const sizing = async (context: Context, locale: "en" | "de") => {
  if (!await section(context, SIZING[locale])) return null;
  const found = await awaited(context, PEAK[locale]);
  return found && /\d/u.test(found.body) ? found : null;
};

export const scenario: Scenario = {id: "sizing-hours", title: "Sizing results and setpoint-deviation hours", async run(context) {
  if (!await load(context) || !await simulate(context)) return;
  const sized = await sizing(context, "en");
  context.pending("sizing section by keyboard with loads per zone", sized, sized?.head ?? "no sizing section");
  await context.shot("sizing");
  const counted = await hours(context, "en");
  context.pending("setpoint-deviation hours beside unmet load hours", counted, counted?.head ?? (await table(context)).head);
  context.pending("deviation hours are numbers", counted && /\d/u.test(counted.body));
  await context.shot("hours");
  context.pending("sizing in German", await german(context, () => sizing(context, "de")));
  context.pending("hour labels in German", await german(context, () => hours(context, "de")));
}};
