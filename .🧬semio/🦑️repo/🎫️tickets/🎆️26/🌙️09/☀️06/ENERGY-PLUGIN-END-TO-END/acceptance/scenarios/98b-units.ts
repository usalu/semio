/** 📏️ Wave B row 15: values are shown and typed in SI or IP, the model stays SI. */
import {example, fill, panel, select, shows, until, value, INSPECTOR, type Context, type Scenario} from "../lib.ts";
import {annual, choose, download, fresh, language, results, section, table, control, csv} from "../files.ts";

const UNITS = `[id$="${INSPECTOR}.results.units.select"]`;
const VOLUME = `${INSPECTOR}.zone.volume.input`;
const FOOT = 0.3048, CUBIC_FOOT = FOOT ** 3, KBTU_PER_KWH = 3_600_000 / 1_055_055.85262;

const near = (shown: number, expected: number, relative = 1e-6): boolean => Math.abs(shown - expected) <= Math.abs(expected) * relative;
const figure = (text: string | undefined): number => Number((text ?? "").replace(",", "."));

/** 📐️ Picks the unit system in the inspector's results section. */
async function units(context: Context, system: RegExp): Promise<boolean> {
  await panel(context, "inspection");
  return await context.page.locator(UNITS).count() > 0 && choose(context, UNITS, system);
}

/** 🔁️ Waits until the control shows a value the predicate accepts and returns it. */
const shown = async (context: Context, accepts: (value: number) => boolean): Promise<string | null> => (await until(async () => {
  const text = await value(context, VOLUME);
  return text !== null && accepts(Number(text)) ? text : null;
}, 10_000, 200))?.value ?? null;

const labelled = (context: Context, unit: string): Promise<boolean> => shows(context, new RegExp(`\\(${unit}\\)`, "u"), 10_000);

const siteEnergy = async (context: Context): Promise<{header: string; energy: number}> => {
  await results(context);
  await section(context, /^(Annual summary|Jahresübersicht)$/u);
  const summary = await table(context);
  return {header: summary?.columns[1] ?? "", energy: figure(summary?.rows.find(cells => /^(Site energy consumption|Endenergieverbrauch)/u.test(cells[0] ?? ""))?.[1])};
};

export const scenario: Scenario = {id: "units", title: "Display units SI and IP", async run(context) {
  await fresh(context);
  context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null);
  if (!context.check("zone selected", await select(context, "zone", /zone/iu))) return;
  const metric = Number(await value(context, VOLUME));
  if (!context.check("SI volume shown", metric > 0 && await labelled(context, "m³"), String(metric))) return;

  if (!context.pending("unit system offered", await units(context, /^IP \(inch-pound\)$/u))) return;
  await select(context, "zone", /zone/iu);
  const imperial = await shown(context, shownValue => near(shownValue, metric / CUBIC_FOOT));
  context.pending("IP volume converted and labelled", imperial && await labelled(context, "ft³"), `${imperial} ft³ from ${metric} m³`);

  if (imperial) await fill(context, "zone.volume.input", imperial);
  await units(context, /^SI \(metric\)$/u);
  await select(context, "zone", /zone/iu);
  context.pending("committing an untouched IP value does not drift", await shown(context, shownValue => shownValue === metric), String(await value(context, VOLUME)));

  await units(context, /^IP \(inch-pound\)$/u);
  await select(context, "zone", /zone/iu);
  await fill(context, "zone.volume.input", "5000");
  context.pending("typed IP value shown again", await shown(context, shownValue => near(shownValue, 5000)));
  await units(context, /^SI \(metric\)$/u);
  await select(context, "zone", /zone/iu);
  context.pending("typed IP value stored in SI", await shown(context, shownValue => near(shownValue, 5000 * CUBIC_FOOT, 1e-12)), String(await value(context, VOLUME)));

  if (!context.check("annual run", await annual(context))) return;
  const before = await siteEnergy(context);
  await units(context, /^IP \(inch-pound\)$/u);
  const after = await siteEnergy(context);
  context.pending("report in kBtu", /kBtu/u.test(after.header) && near(after.energy, before.energy * KBTU_PER_KWH, 2e-3), `${before.energy} → ${after.energy} under ${after.header}`);
  const summary = await download(context, () => context.page.locator(control("export.summaryCsv")).first().click({timeout: 8000}).then(() => true, () => false));
  const exported = summary ? csv(summary.text).find(record => /^Site energy consumption/u.test(record[0] ?? "")) : undefined;
  context.pending("summary CSV in IP", summary && /kBtu/u.test(summary.text) && near(figure(exported?.[1]), after.energy, 1e-3), exported?.join(" ; ") ?? "no export");
  await context.shot("ip-report");

  await language(context, "de");
  await panel(context, "inspection");
  context.pending("units named in German", await shows(context, /Einheiten/u) && await shows(context, /IP \(Zoll-Pfund\)/u));
  await units(context, /^SI \(metrisch\)$/u);
  await language(context, "en");
}};
