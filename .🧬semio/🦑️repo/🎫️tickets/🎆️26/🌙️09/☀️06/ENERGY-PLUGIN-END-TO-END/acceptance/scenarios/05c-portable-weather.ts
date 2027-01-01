/** 🌍️ A model export carries its personal weather into an independent browser profile. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {blake3} from "@noble/hashes/blake3.js";
import {closeLibrary, currentDocumentId} from "../document-library.ts";
import {ABORTED, COMPLETE, MOD, boot, choose, execute, shows, until, type Context, type Scenario} from "../lib.ts";
import {download, energyModel, menu, openFile} from "../files.ts";
import {load} from "./90-weather.ts";

const STATION = "Portable Acceptance Station";
const IMPORT = /^(Import EPW file…|EPW-Datei importieren…)$/u;
const INCLUDED = /Weather file included in this model|Wetterdatei ist in diesem Modell enthalten/u;
const OPEN_WEATHER = /^(Open weather file|Wetterdatei öffnen)$/u;
const DOCUMENT_LIBRARY = /^(Documents in this browser|Dokumente in diesem Browser)/u;
const EXPORT_SNAPSHOT = /^(Export snapshot Pack|Momentaufnahme als Pack exportieren)$/u;
const READ_STATION = /^(Read station|Station lesen)$/u;
const MONTHLY = /Monthly mean dry bulb|Monatsmittel Trockentemperatur/u;
const SIMULATION = /^(Energy simulation|Energiesimulation)$/u;
const DOWNLOAD_WEATHER = /^(Download embedded EPW|Eingebettete EPW-Datei herunterladen)$/u;
const CLEAR_WEATHER = /^(Clear weather source|Wetterquelle lösen)$/u;
type Run = {mean: number; meters: number[]};

/** 🔢 Reads an exact completed-run meter in thousandths of a kilowatt-hour. */
export function meterValue(text: string): number | null {
  const match = /^[^:\n]+:\s*(\d+)\.(\d{3})\s+kWh$/u.exec(text.trim());
  if (!match) return null;
  const value = Number(match[1]) * 1000 + Number(match[2]);
  return Number.isSafeInteger(value) ? value : null;
}

type PackPin = Readonly<{artifactId: string; hash: string; size: number}>;

/** 📍 Checks the complete included file and its selected link against independently observed Pack evidence when supplied. */
export function capturedWeatherMatches(source: string, exported: string, expected?: PackPin): boolean {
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
      && JSON.stringify(model.weatherLink) === JSON.stringify(link)
      && (expected === undefined || (link.target.artifactId === expected.artifactId && blob.hash === expected.hash && blob.size === expected.size));
  } catch {return false;}
}

function personalWeather(out: string): {path: string; mean: number; monthly: number[]} {
  const lines = readFileSync(energyModel("tests", "fixtures", "denver-tmy", ".epw"), "utf8").split(/\r?\n/u).filter(Boolean);
  const months = Array.from({length: 12}, () => ({sum: 0, count: 0}));
  let sum = 0, count = 0;
  const warmed = lines.map((line, index) => {
    const fields = line.split(",");
    if (fields[0] === "LOCATION") fields[1] = STATION;
    else if (index >= 8) {
      const dry = Number(fields[6]) + 5;
      const month = months[Number(fields[1]) - 1];
      if (!month || !Number.isFinite(dry)) throw new Error("personal EPW has an invalid climate record");
      fields[6] = dry.toFixed(1);
      month.sum += dry;
      month.count++;
      sum += dry;
      count++;
    }
    return fields.join(",");
  });
  if (count !== 8760 || !Number.isFinite(sum) || months.some(month => month.count === 0)) throw new Error("personal EPW fixture is incomplete");
  const path = join(out, "portable-station.epw");
  writeFileSync(path, warmed.join("\r\n") + "\r\n");
  return {path, mean: sum / count, monthly: months.map(month => month.sum / month.count)};
}

/** 🌡️ Compares the twelve rendered monthly temperatures with the independently read source. */
export function monthlyClimateMatches(text: string, expected: readonly number[]): boolean {
  if (!MONTHLY.test(text) || expected.length !== 12) return false;
  const entries = Array.from(text.matchAll(/(?:^|\s)(0[1-9]|1[0-2]):\s*(-?\d+\.\d+)/gu));
  if (entries.length !== expected.length) return false;
  const fahrenheit = text.includes("°F");
  return entries.every(([, month, value], index) => {
    const target = expected[index]!;
    const visible = fahrenheit ? target * 9 / 5 + 32 : target;
    return Number(month) === index + 1 && Math.abs(Number(value) - visible) < 0.051;
  });
}

async function readMonthlyClimate(context: Context, expected: readonly number[]): Promise<boolean> {
  const readStation = context.page.getByRole("button", {name: READ_STATION}).or(context.page.getByRole("treeitem", {name: READ_STATION})).first();
  const monthly = context.page.locator('[id$="energy-weather-monthly"]').first();
  if (!await readStation.click({timeout: 10_000}).then(() => true, () => false)) return false;
  return await until(async () => monthlyClimateMatches(await monthly.innerText({timeout: 500}).catch(() => ""), expected), 60_000, 200) !== null;
}

/** 🌡️ Normalizes the rendered annual dry-bulb mean to its source Celsius unit. */
export function annualWeatherMeanCelsius(text: string): number | null {
  const match = /^[^:\n]+:\s*(-?\d+\.\d+)\s*\/\s*-?\d+\.\d+\s*\/\s*-?\d+\.\d+\s+°([CF])$/u.exec(text.trim());
  if (!match) return null;
  const displayed = Number(match[1]);
  if (!Number.isFinite(displayed)) return null;
  return match[2] === "F" ? (displayed - 32) * 5 / 9 : displayed;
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
    const mean = annualWeatherMeanCelsius(weatherText);
    if (mean === null) return null;
    const meters: number[] = [];
    for (const id of ["heating", "cooling", "facility"]) {
      const meter = region.locator(`[id$="energy-meter-${id}"]`).first();
      if (!await meter.isVisible().catch(() => false)) return null;
      const value = meterValue(await meter.innerText().catch(() => ""));
      if (value === null) return null;
      meters.push(value);
    }
    return await read() === started.value ? {mean, meters} : null;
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

/** 📬 Reopens the actual saved source after reload and measures its native binary download. */
async function savedWeatherPin(context: Context): Promise<PackPin | null> {
  if (await boot(context) === null) return null;
  await context.page.getByText(SIMULATION, {exact: true}).first().click({timeout: 10_000}).catch(() => {});
  if (!await shows(context, INCLUDED, 25_000)) return null;
  const open = context.page.getByRole("button", {name: OPEN_WEATHER}).or(context.page.getByRole("treeitem", {name: OPEN_WEATHER})).first();
  if (!await open.click({timeout: 10_000}).then(() => true, () => false)) return null;
  const kept = await until(async () => {
    return await context.page.locator('[id^="ui.menuBar."]').count() > 0
      && await menu(context, "file", DOCUMENT_LIBRARY);
  }, 30_000, 300);
  if (!kept) return null;
  const selected = await until(async () => {
    const id = await currentDocumentId(context);
    return id?.startsWith("artifact:") ? id : null;
  }, 15_000, 200);
  if (!await closeLibrary(context) || !selected) return null;
  const slot = selected.value;
  const artifactId = slot.slice("artifact:".length);
  if (!artifactId) return null;
  const downloaded = await download(context, () => menu(context, "file", EXPORT_SNAPSHOT));
  if (!downloaded || downloaded.name !== "weather.pack") return null;
  const bytes = readFileSync(downloaded.path);
  return bytes.length ? {artifactId, hash: Buffer.from(blake3(bytes)).toString("hex"), size: bytes.length} : null;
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
    if (!outer.pending("producer previews all twelve months before simulation", await readMonthlyClimate(context, weather.monthly))) return;
    first = await runWeather(context, "producer");
    if (!outer.pending("producer uses the personal EPW", first && Math.abs(first.mean - weather.mean) < 0.15)) return;
    await context.page.keyboard.press(MOD + "+Shift+Enter");
    await context.page.keyboard.press("Escape");
    const exported = await exportJson(context);
    if (!outer.pending("model with personal weather exports", exported)) return;
    const pin = await savedWeatherPin(context);
    if (!outer.pending("linked EPW reopens after reload and exports its native snapshot Pack", pin)) return;
    if (!outer.pending("model contains the complete EPW and its independently verified snapshot pin", capturedWeatherMatches(readFileSync(weather.path, "utf8"), exported!.text, pin!))) return;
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
    if (!outer.pending("independent import previews all twelve months before simulation", await readMonthlyClimate(context, weather.monthly))) return;
    const second = await runWeather(context, "independent import");
    if (!outer.pending("independent import uses the same weather and results", second && Math.abs(second.mean - weather.mean) < 0.15 && second.meters.every((value, index) => value === first!.meters[index]),
      `mean ${second?.mean ?? "missing"}; expected ${weather.mean.toFixed(2)}; meters ${second?.meters.join(", ") ?? "missing"} / ${first.meters.join(", ")}`)) return;
    const embedded = context.page.getByRole("button", {name: DOWNLOAD_WEATHER}).or(context.page.getByRole("treeitem", {name: DOWNLOAD_WEATHER})).first();
    const weatherFile = await download(context, () => embedded.click({timeout: 10_000}).then(() => true, () => false));
    if (!outer.pending("the separate profile can download the exact embedded weather file", weatherFile?.name === "weather.epw" && readFileSync(weatherFile.path).equals(readFileSync(weather.path)))) return;
    const clear = context.page.getByRole("button", {name: CLEAR_WEATHER}).or(context.page.getByRole("treeitem", {name: CLEAR_WEATHER})).first();
    if (!outer.pending("the imported weather can be cleared", await clear.click({timeout: 10_000}).then(() => true, () => false))) return;
    const emptyWeather = context.page.locator('[id$="energy-weather-required"]').first();
    if (!outer.pending("clearing the source shows that the model needs weather", await emptyWeather.waitFor({state: "visible", timeout: 15_000}).then(() => true, () => false))) return;
    if (!outer.pending("clearing the source removes its download action", await embedded.waitFor({state: "hidden", timeout: 15_000}).then(() => true, () => false))) return;
    const cleared = await exportJson(context);
    outer.pending("an export after clearing includes neither the link nor the private file", cleared && clearedWeatherMatches(cleared.text));
  } finally {await consumer.close();}
}};
