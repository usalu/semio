/** 🛰️ An EPW imported into the energy model drives the run after a reload and after export and reopening; epJSON says it leaves it out. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {boot, choose, execute, shows, text, until, ABORTED, COMPLETE, MOD, type Context, type Scenario} from "../lib.ts";
import {load} from "./90-weather.ts";
import {download, energyModel, openFile} from "../files.ts";

const STATION = "Acceptance Station", WARMER = 5;
const EXPORT = /Export model|Modell exportieren/u;
const IMPORT = /^(Import weather file…|Wetterdatei importieren…)$/u, UNDO = /^(Undo import|Import rückgängig( machen)?)$/u;
const NOT_EXPORTED = /weather[^\n]*not (included|in)|Wetter[^\n]*nicht (enthalten|in)/iu;
const FIGURES = /(?:Heating|Cooling|Heizen|Kühlen)[^\n]{0,60}\d[^\n]*/gu;
const FAULT = /link-read\.[a-z-]+|unavailable|nicht verfügbar|no readable weather|kein lesbares Wetter|could not|konnte nicht|refused|abgelehnt|failed|fehlgeschlagen/iu;

type Run = {figures: string; mean: number | undefined};

/** 🔘️ The simulation window's entry with the given name. */
const entry = (context: Context, name: RegExp) => context.page.getByRole("button", {name}).or(context.page.getByRole("treeitem", {name})).first();

/** 🧪️ The Denver file renamed and warmed, so that no built-in source can pass for it. */
function station(out: string): {path: string; mean: number} {
  const lines = readFileSync(energyModel("🧪️tests", "🧫️fixtures", "🌦️denver-tmy", "🌦️.epw"), "utf8").split(/\r?\n/u).filter(Boolean);
  let sum = 0, hours = 0;
  const warmed = lines.map((line, index) => {
    const fields = line.split(",");
    if (fields[0] === "LOCATION") fields[1] = STATION;
    else if (index >= 8) {
      const dry = Number(fields[6]) + WARMER;
      fields[6] = dry.toFixed(1);
      sum += dry;
      hours += 1;
    }
    return fields.join(",");
  });
  const path = join(out, "acceptance-station.epw");
  writeFileSync(path, warmed.join("\r\n") + "\r\n");
  return {path, mean: sum / hours};
}

/** 🗒️ The lines of the page that report a fault. */
const faults = async (context: Context): Promise<string> => (await text(context)).split("\n").filter(line => FAULT.test(line)).slice(0, 6).join(" | ").slice(0, 600);

/** 🏁️ One annual run with the weather the model has: its result figures and the mean temperature it states. */
async function simulate(context: Context, when: string): Promise<Run> {
  await context.page.keyboard.press(MOD + "+Enter");
  await until(async () => {const page = await text(context); return !COMPLETE.test(page) && !ABORTED.test(page);}, 5000, 100);
  const ended = await until(async () => {
    const page = await text(context);
    return COMPLETE.test(page) ? "completed" : ABORTED.test(page) ? "refused" : null;
  }, 600_000, 500);
  context.pending(`${when}: run completes`, ended?.value === "completed", ended?.value === "completed" ? "" : `${ended?.value ?? "no result within 600 s"}: ${await faults(context)}`);
  await context.page.waitForTimeout(2000);
  const page = await text(context);
  const used = /(?:Mean|Mittel) \/ [^\n:]*: (-?\d+(?:\.\d+)?)/u.exec(page)?.[1];
  await context.shot(when);
  await context.page.keyboard.press(MOD + "+Shift+Enter");
  await context.page.waitForTimeout(1000);
  await context.page.keyboard.press("Escape");
  return {figures: (page.match(FIGURES) ?? []).slice(0, 6).join(" ; "), mean: used === undefined ? undefined : Number(used)};
}

export const scenario: Scenario = {id: "imported-weather", title: "Import an EPW into the model; reload, export and reopening keep it", async run(context) {
  if (!await load(context)) return;
  const denver = await simulate(context, "built-in-denver");
  const file = station(context.out);
  const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
  await entry(context, IMPORT).click({timeout: 10_000}).catch(() => {});
  const picked = await chooser;
  if (!context.pending("Import weather file asks for a file", picked, await faults(context))) return;
  await picked!.setFiles(file.path);
  if (!context.pending("station summary names the file", await shows(context, new RegExp(STATION, "u"), 60_000), await faults(context))) return;
  const summary = await text(context);
  context.pending("summary states coordinates, temperatures and source", /acceptance-station\.epw/u.test(summary) && /-?\d+\.\d+\s*°/u.test(summary) && summary.includes("°C"), await faults(context));
  context.pending("import can be undone from the window", await entry(context, UNDO).count(), "no Undo import entry");
  await context.shot("summary");
  const first = await simulate(context, "imported");
  const same = (when: string, result: Run): void => {
    context.pending(`${when}: run used the imported temperatures`, result.mean !== undefined && Math.abs(result.mean - file.mean) < 0.15, `shown ${result.mean ?? "none"}, file ${file.mean.toFixed(2)} °C`);
    context.pending(`${when}: figures differ from built-in Denver`, result.figures && result.figures !== denver.figures, result.figures || "no figures");
    context.pending(`${when}: figures equal the first imported run`, result.figures && result.figures === first.figures, `${result.figures} / ${first.figures}`);
  };
  same("imported", first);
  await context.page.waitForTimeout(3000);
  await boot(context);
  context.pending("station kept after reload", await shows(context, new RegExp(STATION, "u"), 30_000), await faults(context));
  same("after-reload", await simulate(context, "after-reload"));
  const save = (format: RegExp) => download(context, async () => {
    if (!await choose(context, EXPORT)) return false;
    await context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first().click({timeout: 10_000}).catch(() => {});
    await context.page.getByRole("option", {name: format}).first().click({timeout: 5000}).catch(() => {});
    return execute(context, "export-model");
  });
  const exported = await save(/^JSON$/u);
  if (!context.pending("model with weather exports", exported, "no download")) return;
  context.pending("epJSON export is offered", await save(/epJSON/iu), "no epJSON download");
  context.pending("epJSON export says the weather is not included", await shows(context, NOT_EXPORTED, 15_000), await faults(context));
  await load(context, /bestest[ -]?900\b/iu);
  const again = await openFile(context, exported!.path);
  context.pending("exported model reopens with its weather", !again && await shows(context, new RegExp(STATION, "u"), 60_000), again ?? await faults(context));
  same("after-reopening", await simulate(context, "after-reopening"));
}};
