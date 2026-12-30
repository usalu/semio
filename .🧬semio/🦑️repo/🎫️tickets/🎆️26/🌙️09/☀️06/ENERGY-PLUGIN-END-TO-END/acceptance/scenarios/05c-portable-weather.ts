/** 🌍️ A model export carries its personal weather into an independent browser profile. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {ABORTED, COMPLETE, MOD, boot, choose, execute, shows, until, type Context, type Scenario} from "../lib.ts";
import {download, energyModel, openFile} from "../files.ts";
import {load} from "./90-weather.ts";

const STATION = "Portable Acceptance Station";
const IMPORT = /^(Import EPW file…|EPW-Datei importieren…)$/u;
const INCLUDED = /Weather file included in this model|Wetterdatei ist in diesem Modell enthalten/u;
const READ_STATION = /^(Read station|Station lesen)$/u;
const MONTHLY = /Monthly mean dry bulb|Monatsmittel Trockentemperatur/u;
const SIMULATION = /^(Energy simulation|Energiesimulation)$/u;
const CLEAR_WEATHER = /^(Clear weather source|Wetterquelle lösen)$/u;
type Run = {mean: number; meters: number[]};

/** 🔢 Reads an exact completed-run meter in thousandths of a kilowatt-hour. */
export function meterValue(text: string): number | null {
  const match = /^[^:\n]+:\s*(\d+)\.(\d{3})\s+kWh$/u.exec(text.trim());
  if (!match) return null;
  const value = Number(match[1]) * 1000 + Number(match[2]);
  return Number.isSafeInteger(value) ? value : null;
}

export function capturedWeatherMatches(source: string, exported: string): boolean {
  try {
    const model = JSON.parse(exported) as {weatherLink?: unknown; portableWeather?: {link?: {role?: string; target?: {artifactId?: string; dialect?: {artifactKind?: string; standard?: string; subset?: string}}; pin?: {kind?: string; blob?: {hash?: string; size?: number; mediaType?: string}}}; source?: string}};
    const capture = model.portableWeather;
    const link = capture?.link;
    const blob = link?.pin?.blob;
    return capture?.source === source
      && link?.role === "weather" && typeof link.target?.artifactId === "string" && link.target.artifactId.length > 0
      && link.target.dialect?.artifactKind === "s.stdio.epw" && link.target.dialect.standard === "energyplus" && link.target.dialect.subset === "*"
      && link.pin?.kind === "snapshot" && blob?.mediaType === "application/vnd.semio.pack"
      && typeof blob.hash === "string" && /^[a-f0-9]{64}$/u.test(blob.hash)
      && Number.isSafeInteger(blob.size) && Number(blob.size) > 0
      && JSON.stringify(model.weatherLink) === JSON.stringify(link);
  } catch {return false;}
}

function personalWeather(out: string): {path: string; mean: number} {
  const lines = readFileSync(energyModel("tests", "fixtures", "denver-tmy", ".epw"), "utf8").split(/\r?\n/u).filter(Boolean);
  let sum = 0, count = 0;
  const warmed = lines.map((line, index) => {
    const fields = line.split(",");
    if (fields[0] === "LOCATION") fields[1] = STATION;
    else if (index >= 8) { const dry = Number(fields[6]) + 5; fields[6] = dry.toFixed(1); sum += dry; count++; }
    return fields.join(",");
  });
  if (count !== 8760 || !Number.isFinite(sum)) throw new Error("personal EPW fixture is incomplete");
  const path = join(out, "portable-station.epw");
  writeFileSync(path, warmed.join("\r\n") + "\r\n");
  return {path, mean: sum / count};
}

async function runWeather(context: Context, label: string): Promise<Run | null> {
  const identity = context.page.locator('[id$="energy-run"]').first();
  const region = context.page.locator('[id$="energy-simulation-live-region"]').first();
  const read = () => identity.innerText({timeout: 500}).catch(() => "");
  const previous = await read();
  await context.page.keyboard.press(MOD + "+Enter");
  const started = await until(async () => {const current = await read(); return current && current !== previous ? current : null;}, 30_000, 100);
  const completed = started && await until(async () => {
    if (await read() !== started.value) return null;
    const message = await region.innerText({timeout: 500}).catch(() => "");
    return COMPLETE.test(message) ? "completed" : ABORTED.test(message) ? "refused" : null;
  }, 600_000, 500);
  if (!context.pending(`${label}: a new annual run completes`, completed?.value === "completed")) return null;
  const visible = await until(async () => {
    if (await read() !== started.value) return null;
    const weather = context.page.locator('[id$="energy-weather-used-statistics"]').first();
    const preview = context.page.locator('[id$="energy-weather-temperature"]').first();
    const source = await weather.isVisible().catch(() => false) ? weather : preview;
    if (!await source.isVisible().catch(() => false)) return null;
    const weatherText = await source.innerText().catch(() => "");
    const raw = /:\s*(-?\d+(?:\.\d+)?)\s*\//u.exec(weatherText)?.[1];
    const mean = raw === undefined ? NaN : Number(raw);
    const meters: number[] = [];
    for (const id of ["heating", "cooling", "facility"]) {
      const meter = region.locator(`[id$="energy-meter-${id}"]`).first();
      if (!await meter.isVisible().catch(() => false)) return null;
      const value = meterValue(await meter.innerText().catch(() => ""));
      if (value === null) return null;
      meters.push(value);
    }
    return await read() === started.value && Number.isFinite(mean) ? {mean, meters} : null;
  }, 15_000, 100);
  context.pending(`${label}: weather and results are visible`, Boolean(visible?.value));
  return visible?.value ?? null;
}

function isolated(outer: Context, page: any, label: string): Context {
  page.on("pageerror", (error: Error) => outer.errors.push("pageerror " + String(error)));
  return {...outer, page, async shot(name) {await page.screenshot({path: join(outer.out, `portable-weather-${label}-${name}.png`)}).catch(() => {});}};
}

async function exportJson(context: Context) {
  return download(context, async () => {
    if (!await choose(context, /Export model|Modell exportieren/u)) return false;
    await context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first().click({timeout: 10_000}).catch(() => {});
    if (!await context.page.getByRole("option", {name: /^JSON$/u}).first().click({timeout: 5000}).then(() => true, () => false)) return false;
    return execute(context, "export-model");
  });
}

export function clearedWeatherMatches(exported: string): boolean {
  try {
    const model = JSON.parse(exported) as {weatherLink?: unknown; portableWeather?: unknown};
    return model.weatherLink === null && model.portableWeather === null;
  } catch {return false;}
}

export const scenario: Scenario = {id: "portable-weather", title: "Export personal EPW weather into a separate browser profile", async run(outer) {
  const browser = outer.page.context().browser()!;
  const weather = personalWeather(outer.out);
  let modelPath: string | null = null, first: Run | null = null;
  const producer = await browser.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true});
  try {
    const context = isolated(outer, await producer.newPage(), "producer");
    if (!outer.check("producer editor boots", await boot(context) !== null) || !await load(context)) return;
    await context.page.getByText(SIMULATION, {exact: true}).first().click({timeout: 10_000}).catch(() => {});
    const chooser = context.page.waitForEvent("filechooser", {timeout: 20_000}).catch(() => null);
    const control = context.page.getByRole("button", {name: IMPORT}).or(context.page.getByRole("treeitem", {name: IMPORT})).first();
    const clicked = await control.click({timeout: 10_000}).then(() => true, () => false);
    const picked = await chooser;
    if (!outer.pending("personal weather chooser opens", clicked && picked)) return;
    await picked!.setFiles(weather.path);
    if (!outer.pending("producer shows the distinct station", await shows(context, new RegExp(STATION, "u"), 60_000))) return;
    if (!outer.pending("producer confirms the file is part of the model", await shows(context, INCLUDED, 15_000))) return;
    first = await runWeather(context, "producer");
    if (!outer.pending("producer uses the personal EPW", first && Math.abs(first.mean - weather.mean) < 0.15)) return;
    const readStation = context.page.getByRole("button", {name: READ_STATION}).or(context.page.getByRole("treeitem", {name: READ_STATION})).first();
    const read = await readStation.click({timeout: 10_000}).then(() => true, () => false);
    if (!outer.pending("the kept, pinned EPW reopens with its monthly climate preview", read && await shows(context, MONTHLY, 60_000))) return;
    await context.page.keyboard.press(MOD + "+Shift+Enter");
    await context.page.keyboard.press("Escape");
    const exported = await exportJson(context);
    if (!outer.pending("model with personal weather exports", exported)) return;
    if (!outer.pending("model contains the complete EPW and its exact selected snapshot pin", capturedWeatherMatches(readFileSync(weather.path, "utf8"), exported!.text))) return;
    modelPath = exported!.path;
  } finally {await producer.close();}
  if (!modelPath || !first) return;
  const consumer = await browser.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true});
  try {
    const context = isolated(outer, await consumer.newPage(), "consumer");
    if (!outer.check("independent editor boots", await boot(context) !== null) || !await load(context, /bestest[ -]?900\b/iu)) return;
    const refused = await openFile(context, modelPath);
    if (!outer.pending("export opens in a separate profile", !refused, refused ?? "")) return;
    if (!outer.pending("personal station survives independent import", await shows(context, new RegExp(STATION, "u"), 60_000))) return;
    if (!outer.pending("independent import confirms that its weather file is included", await shows(context, INCLUDED, 15_000))) return;
    const second = await runWeather(context, "independent import");
    if (!outer.pending("independent import uses the same weather and results", second && Math.abs(second.mean - weather.mean) < 0.15 && second.meters.every((value, index) => value === first!.meters[index]),
      `mean ${second?.mean ?? "missing"}; expected ${weather.mean.toFixed(2)}; meters ${second?.meters.join(", ") ?? "missing"} / ${first.meters.join(", ")}`)) return;
    const clear = context.page.getByRole("button", {name: CLEAR_WEATHER}).or(context.page.getByRole("treeitem", {name: CLEAR_WEATHER})).first();
    if (!outer.pending("the imported weather can be cleared", await clear.click({timeout: 10_000}).then(() => true, () => false))) return;
    const emptyWeather = context.page.locator('[id$="energy-weather-required"]').first();
    if (!outer.pending("clearing the source shows that the model needs weather", await emptyWeather.waitFor({state: "visible", timeout: 15_000}).then(() => true, () => false))) return;
    const cleared = await exportJson(context);
    outer.pending("an export after clearing includes neither the link nor the private file", cleared && clearedWeatherMatches(cleared.text));
  } finally {await consumer.close();}
}};
