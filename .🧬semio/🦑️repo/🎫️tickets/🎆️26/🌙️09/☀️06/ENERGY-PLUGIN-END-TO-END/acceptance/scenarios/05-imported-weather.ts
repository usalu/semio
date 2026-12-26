/** 🛰️ A locally kept EPW linked to the energy model drives the run after reload and reopening. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {boot, choose, execute, shows, text, until, ABORTED, COMPLETE, MOD, type Context, type Scenario} from "../lib.ts";
import {load} from "./90-weather.ts";
import {download, energyModel, openFile} from "../files.ts";

const STATION = "Acceptance Station", WARMER = 5;
const EXPORT = /Export model|Modell exportieren/u;
const IMPORT = /^(Import EPW file…|EPW-Datei importieren…)$/u;
const FIGURES = /(?:Heating|Cooling|Heizen|Kühlen)[^\n]{0,60}\d[^\n]*/gu;
const FAULT = /link-read\.[a-z-]+|unavailable|nicht verfügbar|no readable weather|kein lesbares Wetter|could not|konnte nicht|refused|abgelehnt|failed|fehlgeschlagen/iu;

type Run = {figures: string; mean: number | undefined};

/** 🔘️ The simulation window's entry with the given name. */
const entry = (context: Context, name: RegExp) => context.page.getByRole("button", {name}).or(context.page.getByRole("treeitem", {name})).first();

/** 🧪️ The Denver file renamed and warmed, so that no built-in source can pass for it. */
function station(out: string): {path: string; mean: number} {
  const lines = readFileSync(energyModel("tests", "fixtures", "denver-tmy", ".epw"), "utf8").split(/\r?\n/u).filter(Boolean);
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
  const used = /(?:Dry bulb mean|Mittel(?:wert)?[^\n:]*) \/ [^\n:]*: (-?\d+(?:\.\d+)?)/iu.exec(page)?.[1];
  await context.shot(when);
  await context.page.keyboard.press(MOD + "+Shift+Enter");
  await context.page.waitForTimeout(1000);
  await context.page.keyboard.press("Escape");
  return {figures: (page.match(FIGURES) ?? []).slice(0, 6).join(" ; "), mean: used === undefined ? undefined : Number(used)};
}

export const scenario: Scenario = {id: "imported-weather", title: "Keep and link an EPW; reload and reopening retain the link", async run(outer) {
  const profile = await outer.page.context().browser()!.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true});
  const page = await profile.newPage();
  const requests: string[] = [];
  page.on("request", request => { try { requests.push(decodeURIComponent(new URL(request.url()).pathname)); } catch {} });
  page.on("pageerror", error => outer.errors.push("pageerror " + String(error)));
  const context: Context = {...outer, page, async shot(name) {await page.screenshot({path: join(outer.out, `imported-weather-${name}.png`)}).catch(() => {});}};
  try { await exercise(context, requests); } finally { await profile.close(); }
}};

async function exercise(context: Context, requests: string[]): Promise<void> {
  await boot(context);
  const stdioCore = (path: string) => /(?:stdio-binary|🗄️stdio)\/[^/]*\.core\d*\.wasm(?:\.gz\.bin)?$/u.test(path);
  context.pending("initial Energy boot does not fetch Stdio cores", !requests.some(stdioCore), requests.filter(stdioCore).join(" | "));
  if (!await load(context)) return;
  const file = station(context.out);
  await context.page.getByText(/^(Energy simulation|Energiesimulation)$/u, {exact: true}).first().click({timeout: 10_000}).catch(() => {});
  const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
  const control = entry(context, IMPORT);
  const found = await control.count();
  const clickError = await control.click({timeout: 10_000}).then(() => "", (error: Error) => String(error).split("\n")[0]);
  const picked = await chooser;
  if (!context.pending("Import EPW asks for a file", picked, `matches ${found}; ${clickError}; ${await faults(context)}`)) return;
  await picked!.setFiles(file.path);
  const fetched = await until(async () => requests.some(path => stdioCore(path) && path.includes("stdio-binary")), 60_000, 200);
  if (!context.pending("selecting EPW loads its owner on demand", fetched, requests.filter(stdioCore).join(" | "))) return;
  if (!context.pending("station summary names the file", await shows(context, new RegExp(STATION, "u"), 60_000), await faults(context))) return;
  const summary = await text(context);
  context.pending("summary states coordinates and temperatures", /-?\d+\.\d+\s*°/u.test(summary) && summary.includes("°C"), await faults(context));
  await context.shot("summary");
  const first = await simulate(context, "imported");
  context.pending("a new simulation uses the linked weather revision", first.mean !== undefined && Math.abs(first.mean - file.mean) < 0.15 && Boolean(first.figures), `mean ${first.mean ?? "none"}; figures ${first.figures || "none"}`);
  const same = (when: string, result: Run): void => {
    context.pending(`${when}: run used the imported temperatures`, result.mean !== undefined && Math.abs(result.mean - file.mean) < 0.15, `shown ${result.mean ?? "none"}, file ${file.mean.toFixed(2)} °C`);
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
  await load(context, /bestest[ -]?900\b/iu);
  const again = await openFile(context, exported!.path);
  context.pending("exported model reopens with its local weather link", !again && await shows(context, new RegExp(STATION, "u"), 60_000), again ?? await faults(context));
  same("after-reopening", await simulate(context, "after-reopening"));
}
