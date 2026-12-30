/** 🛰️ A locally kept EPW linked to the energy model drives the run after reload and reopening. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {boot, choose, execute, fill, panel, select, shows, text, until, ABORTED, COMPLETE, MOD, type Context, type Scenario} from "../lib.ts";
import {load} from "./90-weather.ts";
import {download, energyModel, openFile} from "../files.ts";
import {serveStaticSite} from "../../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {DEFERRED_STDIO_CHECKS, hasDeferredStdioBinaryRequest, observeStdioRequests, stdioCorePaths} from "../stdio-origin-observer.ts";

const STATION = "Acceptance Station", EDITED_ZONE = "Weather persistence zone", WARMER = 5;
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
  const identity = context.page.locator('[id$="energy-run"]').first();
  const region = context.page.locator('[id$="energy-simulation-live-region"]').first();
  const readIdentity = () => identity.innerText({timeout: 500}).catch(() => "");
  const previous = await readIdentity();
  await context.page.keyboard.press(MOD + "+Enter");
  const began = await until(async () => {const current = await readIdentity(); return current && current !== previous ? current : null;}, 30_000, 100);
  const ended = began && await until(async () => {
    if (await readIdentity() !== began.value) return null;
    const message = await region.innerText({timeout: 500}).catch(() => "");
    return COMPLETE.test(message) ? "completed" : ABORTED.test(message) ? "refused" : null;
  }, 600_000, 500);
  if (!context.pending(`${when}: a new run completes`, ended?.value === "completed", ended?.value === "completed" ? "" : `${began ? ended?.value ?? "no result within 600 s" : "run identity did not change"}: ${await faults(context)}`)) return {figures: "", mean: undefined};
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
  const cores = outer.candidate ? stdioCorePaths(outer.candidate) : undefined;
  const site = outer.candidate ? await serveStaticSite(outer.candidate) : undefined;
  const observer = site && cores ? observeStdioRequests(site.server, cores.all) : undefined;
  try {
    const profile = await outer.page.context().browser()!.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true});
    try {
      const page = await profile.newPage();
      const url = site ? new URL(new URL(outer.url).search, site.url).href : outer.url;
      page.on("pageerror", error => outer.errors.push("pageerror " + String(error)));
      const context: Context = {...outer, page, url, async shot(name) {await page.screenshot({path: join(outer.out, `imported-weather-${name}.png`)}).catch(() => {});}};
      await exercise(context, observer && cores ? {paths: observer.paths, completed: observer.completed, binary: cores.binary} : undefined);
    } finally { await profile.close(); }
  } finally {
    observer?.close();
    site?.server.close();
  }
}};

async function exercise(context: Context, origin?: {paths: readonly string[]; completed: readonly string[]; binary: ReadonlySet<string>}): Promise<void> {
  if (!context.check("fresh editor boots", await boot(context) !== null)) return;
  if (!await load(context)) return;
  const file = station(context.out);
  await context.page.getByText(/^(Energy simulation|Energiesimulation)$/u, {exact: true}).first().click({timeout: 10_000}).catch(() => {});
  const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
  const control = entry(context, IMPORT);
  const found = await control.count();
  const clickError = await control.click({timeout: 10_000}).then(() => "", (error: Error) => String(error).split("\n")[0]);
  const picked = await chooser;
  if (!context.pending("Import EPW asks for a file", picked, `matches ${found}; ${clickError}; ${await faults(context)}`)) return;
  const beforeImport = origin?.paths.length ?? 0;
  if (origin) context.check(DEFERRED_STDIO_CHECKS[0], beforeImport === 0, JSON.stringify(origin.paths.slice(0, 3)));
  await picked!.setFiles(file.path);
  if (origin) {
    const fetched = beforeImport === 0 && await until(async () => hasDeferredStdioBinaryRequest(origin.completed, beforeImport, origin.binary), 60_000, 200);
    context.check(DEFERRED_STDIO_CHECKS[1], fetched, JSON.stringify(origin.paths.slice(0, 3)));
  }
  if (!context.pending("station summary names the file", await shows(context, new RegExp(STATION, "u"), 60_000), await faults(context))) return;
  const summary = await text(context);
  context.pending("summary states coordinates and temperatures", /-?\d+\.\d+\s*°/u.test(summary) && summary.includes("°C"), await faults(context));
  const {stationControls} = JSON.parse(readFileSync(energyModel("editor", "modes", "edit", "windows", "simulation", "tests", "fixtures", "bind-epw", ".json"), "utf8"));
  const [open, refresh] = stationControls.en.map((label: string, index: number) => entry(context, new RegExp(`^(?:${label}|${stationControls.de[index]})$`, "u")));
  if (context.pending("a loaded station can still be opened and refreshed", await open.isVisible() && await refresh.isVisible())) {
    await open.click({timeout: 10_000});
    context.pending("opening linked weather returns to the model's station", await until(async () => await refresh.isVisible() && (await text(context)).includes(STATION), 30_000, 200), await faults(context));
  }
  await context.shot("summary");
  const first = await simulate(context, "imported");
  context.pending("a new simulation uses the linked weather revision", first.mean !== undefined && Math.abs(first.mean - file.mean) < 0.15 && Boolean(first.figures), `mean ${first.mean ?? "none"}; figures ${first.figures || "none"}`);
  const same = (when: string, result: Run): void => {
    context.pending(`${when}: run used the imported temperatures`, result.mean !== undefined && Math.abs(result.mean - file.mean) < 0.15, `shown ${result.mean ?? "none"}, file ${file.mean.toFixed(2)} °C`);
    context.pending(`${when}: figures equal the first imported run`, result.figures && result.figures === first.figures, `${result.figures} / ${first.figures}`);
  };
  same("imported", first);
  const save = (format: RegExp) => download(context, async () => {
    if (!await choose(context, EXPORT)) return false;
    await context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first().click({timeout: 10_000}).catch(() => {});
    await context.page.getByRole("option", {name: format}).first().click({timeout: 5000}).catch(() => {});
    return execute(context, "export-model");
  });
  const reference = (contents: string): string | null => {
    try {
      const link = JSON.parse(contents).weatherLink;
      return link && typeof link === "object" && link.role === "weather" && link.target && link.pin ? JSON.stringify(link) : null;
    } catch { return null; }
  };
  const original = await save(/^JSON$/u);
  const originalLink = original && reference(original.text);
  if (!context.pending("the model records the imported weather reference", originalLink, "JSON export has no weather link")) return;
  if (!context.pending("a model zone can be selected", await select(context, "zone", /zone|back|sun/iu))) return;
  if (!context.pending("an intervening model edit is applied", await fill(context, "zone.name.input", EDITED_ZONE) && await until(async () => (await panel(context, "artifact")).some(row => row.text.includes(EDITED_ZONE)), 30_000, 200))) return;
  await context.page.waitForTimeout(3000);
  await boot(context);
  context.pending("station kept after reload", await shows(context, new RegExp(STATION, "u"), 30_000), await faults(context));
  context.pending("the model edit survives reload", await until(async () => (await panel(context, "artifact")).some(row => row.text.includes(EDITED_ZONE)), 30_000, 200));
  same("after-reload", await simulate(context, "after-reload"));
  const exported = await save(/^JSON$/u);
  if (!context.pending("model with weather exports", exported, "no download")) return;
  const reloadedLink = reference(exported!.text);
  context.pending("the same weather reference survives the edit and reload", reloadedLink !== null && reloadedLink === originalLink, reloadedLink === null ? "JSON export has no weather link" : "weather reference changed");
  if (!await load(context, /bestest[ -]?900\b/iu)) return;
  const again = await openFile(context, exported!.path);
  if (!context.pending("exported model reopens with its local weather link", !again && await shows(context, new RegExp(STATION, "u"), 60_000), again ?? await faults(context))) return;
  context.pending("the model edit survives export and reopening", await until(async () => (await panel(context, "artifact")).some(row => row.text.includes(EDITED_ZONE)), 30_000, 200));
  same("after-reopening", await simulate(context, "after-reopening"));
}
