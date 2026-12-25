/** 🔁️ Wave B row 12: parametric runs vary inputs, rank the results and apply one variant in one undo step. */
import {click, example, fill, select, shows, until, weather, MOD, type Context, type Scenario} from "../lib.ts";
import {annual, choose, command, control, download, fresh, language, options, reach, results, section, table} from "../files.ts";

type Grid = {columns: string[]; rows: string[][]};

/** 📊️ One table of the parametric section by its node key. */
const grid = (context: Context, key: string): Promise<Grid | null> => context.page.evaluate((key: string) => {
  const table = document.querySelector(`[data-ui-node-key="energy.results.${key}"]`);
  if (!table) return null;
  const texts = (element: Element, role: string) => [...element.querySelectorAll(`[role="${role}"]`)].map(cell => (cell.textContent ?? "").trim());
  return {columns: texts(table, "columnheader"), rows: [...table.querySelectorAll(`[role="row"][data-ui-node-key^="energy.results.${key}."]`)].map(row => texts(row, "gridcell"))};
}, key);

const press = (context: Context, key: string): Promise<boolean> => context.page.locator(control(key)).first().click({timeout: 8000}).then(() => true, () => false);

async function enter(context: Context, field: string, value: string): Promise<boolean> {
  const input = context.page.locator(control(field + ".input")).first();
  if (!await input.fill(value, {timeout: 8000}).then(() => true, () => false)) return false;
  await input.press("Tab");
  await context.page.waitForTimeout(800);
  return true;
}

async function vary(context: Context, slot: number, parameter: RegExp, values: string): Promise<boolean> {
  if (!await choose(context, control(`parametric.${slot}.parameter.select`), parameter)) return false;
  await context.page.waitForTimeout(800);
  return enter(context, `parametric.${slot}.values`, values);
}

const states = async (context: Context): Promise<string[]> => (await grid(context, "parametric-status"))?.rows.map(row => row[1] ?? "") ?? [];

const settled = async (context: Context, accepts: (states: string[]) => boolean, milliseconds: number): Promise<boolean> => Boolean(await until(async () => accepts(await states(context)), milliseconds, 500));

const north = async (context: Context): Promise<number | null> => {
  const file = await download(context, () => command(context, "export-model", [{id: "format", label: /File format|Dateiformat/u, value: "JSON", option: true}]));
  const found = file?.text.match(/north_?[Aa]xis_?[Dd]eg"\s*:\s*(-?[\d.]+)/u);
  return found ? Number(found[1]) : null;
};

/** ⚡️ The site energy the annual summary shows, that of the last normal run; null while the window shows none. */
const siteEnergy = async (context: Context): Promise<string | null> => {
  await results(context);
  await section(context, /^Annual summary$/u);
  return (await table(context))?.rows.find(cells => /^Site energy consumption/u.test(cells[0] ?? ""))?.[1] ?? null;
};

const parametric = async (context: Context): Promise<boolean> => {
  await results(context);
  return section(context, /^Parametric runs$/u);
};

const simulationTab = (context: Context): Promise<boolean> => context.page.getByRole("tab", {name: /^(Energy simulation|Simulation|Energiesimulation)$/u}).first().click({timeout: 5000}).then(() => true, () => false);

async function rename(context: Context, name: string): Promise<boolean> {
  if (!await select(context, "zone", /zone/iu)) return false;
  return fill(context, "zone.name.input", name);
}

export const scenario: Scenario = {id: "parametric", title: "Parametric runs: inputs, queue, cancel, ranking, apply and undo", async run(context) {
  await fresh(context);
  context.check("600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null);
  context.check("weather bound", await weather(context));
  const original = await north(context);
  if (!context.check("results tab", await results(context))) return;
  context.check("normal run before the queue", await annual(context));
  const normal = await siteEnergy(context);
  context.check("normal result shown", normal !== null, String(normal));
  if (!context.pending("parametric section offered", await section(context, /^Parametric runs$/u))) return;

  context.pending("first input chosen", await vary(context, 0, /^Building rotation$/u, "1;2;3;4;5;6;7;8"));
  context.pending("second input chosen", await vary(context, 1, /^Infiltration rate$/u, "0.2;1"));
  context.pending("too many runs refused with a reason", await shows(context, /These combinations exceed 16 runs\./u) && await shows(context, /: 17/u));
  await choose(context, control("parametric.1.parameter.select"), /^Not varied$/u);
  await context.page.waitForTimeout(800);
  context.pending("number of runs shown before starting", await enter(context, "parametric.0.values", "90;180;270") && await shows(context, /Runs to start, the baseline included: 4/u));

  const started = await reach(context, at => /parametric\.start$/u.test(at.id));
  context.pending("start reachable by keyboard", started);
  if (started) await context.page.keyboard.press("Enter");
  else await press(context, "parametric.start");
  context.pending("four runs listed", await settled(context, all => all.length === 4, 20_000), (await states(context)).join(" | "));
  await context.page.keyboard.press(MOD + "+Enter");
  context.pending("normal run refused with the reason", await shows(context, /Parametric runs are in progress/u, 20_000));
  context.pending("a manual start is not a queue entry", (await states(context)).length === 4, (await states(context)).join(" | "));
  if (await simulationTab(context)) context.pending("simulation window names the reason and shows no variant", await shows(context, /so the normal simulation does not start/u));
  context.pending("no variant shown as the model's result", [null, normal].includes(await siteEnergy(context)));
  await parametric(context);
  context.pending("baseline finishes", await settled(context, all => all[0] === "done", 600_000), (await states(context)).join(" | "));

  await choose(context, control("parametric.run.select"), /^V3 /u);
  await context.page.waitForTimeout(800);
  context.pending("one waiting run cancelled", await press(context, "parametric.cancel-one") && await settled(context, all => all[3] === "cancelled", 10_000), (await states(context)).join(" | "));
  context.pending("queue finishes without it", await settled(context, all => all.join() === "done,done,done,cancelled", 900_000), (await states(context)).join(" | "));
  context.pending("model unchanged while running", await north(context) === original, String(original));
  context.pending("last normal results visible again", await siteEnergy(context) === normal, `${await siteEnergy(context)} against ${normal}`);
  await parametric(context);

  const ranked = await grid(context, "parametric-ranked");
  context.pending("every finished run ranked", ranked?.rows.length === 3 && ranked.columns.length === 14, ranked?.columns.join("|"));
  const sorts = await options(context, control("parametric.sort.select"));
  context.pending("sortable by every headline figure in both directions", sorts.length === 26, String(sorts.length));
  await choose(context, control("parametric.sort.select"), /^Heating load peak \[kW\] ↓$/u);
  await context.page.waitForTimeout(800);
  const peaks = (await grid(context, "parametric-ranked"))?.rows.map(row => Number(row[1])) ?? [];
  context.pending("ranking follows the sort", peaks.length === 3 && peaks.every((peak, index) => !index || peak <= peaks[index - 1]!), peaks.join(" "));
  context.pending("existing run comparison holds the variants", (await grid(context, "parametric-compare"))?.columns.join("|").startsWith("Figure|Baseline|V"));
  await context.shot("ranked");

  await choose(context, control("parametric.run.select"), /^V1 /u);
  await context.page.waitForTimeout(800);
  context.pending("variant applied", await press(context, "parametric.apply") && await shows(context, /OUTDATED: the model changed after these runs/u, 20_000));
  context.pending("model holds the variant", await north(context) === 90);
  await context.page.keyboard.press(MOD + "+z");
  await context.page.waitForTimeout(1500);
  context.pending("one undo restores the model", await north(context) === original, String(await north(context)));

  await parametric(context);
  await enter(context, "parametric.0.values", "90;180");
  await press(context, "parametric.start");
  context.pending("second queue starts", await settled(context, all => all.length === 3 && all[0] !== "done", 20_000), (await states(context)).join(" | "));
  context.pending("model edited while running", await rename(context, "Changed while queued"));
  await parametric(context);
  context.pending("queue stops after the current run and says so", await shows(context, /The model changed, so the runs stopped after the one in progress/u, 600_000), (await states(context)).join(" | "));
  context.pending("current run finished", (await states(context)).join() === "done,waiting,waiting", (await states(context)).join(" | "));
  context.pending("continue and discard offered", await shows(context, /Continue with the changed model/u) && await shows(context, /Discard these runs/u));
  await press(context, "parametric.continue");
  context.pending("continues with the changed model", await settled(context, all => all.join() === "done,done,done", 900_000), (await states(context)).join(" | "));

  await press(context, "parametric.start");
  context.pending("third queue starts", await settled(context, all => all.length === 3 && all[0] !== "done", 20_000), (await states(context)).join(" | "));
  context.pending("all runs cancelled", await press(context, "parametric.cancel") && await shows(context, /Parametric runs cancelled/u, 20_000), (await states(context)).join(" | "));
  context.pending("normal run possible again", await annual(context));
  await parametric(context);

  await press(context, "parametric.start");
  await settled(context, all => all.length === 3, 20_000);
  await rename(context, "Changed again");
  await parametric(context);
  context.pending("stopped queue discarded", await shows(context, /Discard these runs/u, 600_000) && await press(context, "parametric.discard-runs") && await settled(context, all => !all.length, 20_000));
  await enter(context, "parametric.0.values", "90;180");
  await press(context, "parametric.start");
  await press(context, "parametric.cancel");

  await language(context, "de");
  await results(context);
  context.pending("section in German", await shows(context, /Parameterläufe abgebrochen/u) && await shows(context, /Zu startende Läufe einschließlich Ausgangsvariante: 3/u));
  await language(context, "en");
  await click(context, "framework.category.details");
}};
