/** ✅️ Energy browser acceptance test: one headless browser runs every file of scenarios/ in name order.
 * usage: repo tools exec --light bun -- <this file> [scenario-name-part …]
 * Environment: ENERGY_URL (default http://127.0.0.1:6106/?plugin=energy), ENERGY_OUT (report folder name).
 * ENERGY_BROWSER: chromium (default), firefox or webkit.
 * ENERGY_TRAPS (a file): records the call stack of every trap of the plugin.
 * A new feature gets a new file scenarios/NN-name.ts exporting `scenario: Scenario`.
 * Exit: 1 with a failed check, else 2 with a missing one (`context.pending`, a feature not landed yet), else 0. */
import {mkdirSync, readdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {browserHome} from "./browser-home.ts";
import {report, verdict, type Check, type Context, type Scenario} from "./lib.ts";
import {newTimingMetadata} from "./timing-metadata.ts";
import {finishScenarioEvidence} from "./scenario-evidence.ts";
import {exactScenarioOrder, releaseScenarioFiles, releaseScenarioIds} from "./scenario-inventory.ts";

const repo = resolve(import.meta.dirname, "../../../../../../../.."), url = process.env.ENERGY_URL ?? "http://127.0.0.1:6106/?plugin=energy";
const scenarioFolder = join(import.meta.dirname, "scenarios");
const scenarioFiles = readdirSync(scenarioFolder).filter(name => name.endsWith(".ts")).sort();
if (!scenarioFiles.length) throw Error(`No acceptance scenarios in ${scenarioFolder}`);
const selectors = process.argv.slice(2);
if (!selectors.length && !exactScenarioOrder(scenarioFiles, releaseScenarioFiles)) throw Error("Full Energy acceptance needs the release scenario files");
const unknown = selectors.filter(selector => !selector || !scenarioFiles.some(file => file.includes(selector)));
if (unknown.length) throw Error(`Unknown acceptance scenario selection ${JSON.stringify(unknown)}`);
const selected = scenarioFiles.filter(file => !selectors.length || /^(00|99)-/u.test(file) || selectors.some(selector => file.includes(selector)));
const scenarios = new Map<string, Scenario>();
for (const file of selected) {
  const {scenario} = await import("./scenarios/" + file) as {scenario?: Scenario};
  if (!scenario?.id || typeof scenario.run !== "function") throw Error(`Invalid acceptance scenario in ${file}`);
  if (scenarios.has(scenario.id)) throw Error(`Repeated acceptance scenario ID ${scenario.id} in ${file}`);
  scenarios.set(scenario.id, scenario);
}
if (!selectors.length && !exactScenarioOrder([...scenarios.keys()], releaseScenarioIds)) throw Error("Full Energy acceptance needs the exact release scenario IDs");
const out = join(import.meta.dirname, "..", "🗑️generated", process.env.ENERGY_OUT ?? "acceptance");
mkdirSync(out, {recursive: true});
const browserName = process.env.ENERGY_BROWSER ?? "chromium";
if (browserName !== "chromium" && browserName !== "firefox" && browserName !== "webkit") throw Error(`Unknown browser engine ${browserName}`);
if (browserName !== "chromium" && process.env.ENERGY_TRAPS) throw Error("Trap recording requires Chromium");
const playwright = await loadPlaywrightV1(repo);
const home = browserHome(browserName, out);
const browser = await playwright[browserName].launch({headless: true, ...(browserName === "chromium" ? {args: [...process.env.ENERGY_TRAPS ? ["--remote-debugging-port=9338"] : [], "--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...process.platform === "darwin" ? ["--use-angle=metal"] : []]} : {}), ...(home ? {env: home.env} : {})}).catch(async (error: unknown) => {
  await home?.close();
  throw error;
});
let exitCode = 1;
try {
  if (process.env.ENERGY_TRAPS) await (await import("./crash-stack.ts")).recordTraps(9338, process.env.ENERGY_TRAPS);
  const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true})).newPage();
  const hardware = await page.evaluate(() => ({
    hardwareConcurrency: navigator.hardwareConcurrency ?? null,
    deviceMemoryGiB: (navigator as Navigator & {deviceMemory?: number}).deviceMemory ?? null,
  }));
  const execution = newTimingMetadata({
    ...hardware,
    platform: process.platform,
    architecture: process.arch,
    engine: browserName,
    browserVersion: browser.version(),
    scope: selectors.length ? "focused" : "full",
  });
  const checks: Check[] = [], measures: {name: string; value: number; unit: string}[] = [], errors: string[] = [], downloads: string[] = [];
  let crashed = false;
  page.on("console", (message: any) => {if (message.type() === "error") {errors.push(message.text()); console.log("[error]", message.text().slice(0, 4000));}});
  page.on("pageerror", (error: Error) => errors.push("pageerror " + String(error)));
  page.on("crash", () => {crashed = true; errors.push(`${browserName} page crashed`);});
  const record = (check: Check): boolean => {checks.push(check); console.log(`${verdict(check).toUpperCase()} ${check.scenario} ${check.id} ${check.detail}`.trim()); return check.ok;};
  for (const scenario of scenarios.values()) {
    const context: Context = {
      page, url, out, downloads, errors, candidate: process.env.ENERGY_EXPORTED_SITE_ROOT,
      check(id, ok, detail = "") {return record({scenario: scenario.id, id, ok: Boolean(ok), detail});},
      pending(id, ok, detail = "") {return record({scenario: scenario.id, id, ok: Boolean(ok), detail, missing: !ok});},
      measure(name, value, unit = "ms") {measures.push({name, value, unit}); console.log(`[measure] ${name} ${value.toFixed(0)} ${unit}`);},
      async shot(name) {if (!crashed) await page.screenshot({path: join(out, `${scenario.id}-${name}.png`), timeout: 5000}).catch(() => {});},
    };
    const started = performance.now();
    try {await scenario.run(context);}
    catch (error) {context.check("ran", false, String(error).split("\n")[0]); await context.shot("failure");}
    await finishScenarioEvidence(context, checks, scenario.id, () => crashed);
    console.log(`[scenario] ${scenario.id} ${Math.round(performance.now() - started)} ms`);
    report(out, url, checks, measures, errors, execution);
    if (crashed) break;
  }
  const count = (result: string) => checks.filter(check => verdict(check) === result).length;
  console.log(`[acceptance] ${count("pass")}/${checks.length} passed, ${count("FAIL")} failed, ${count("missing")} missing, report ${out}/report.md`);
  exitCode = crashed || count("FAIL") ? 1 : count("missing") ? 2 : 0;
} finally {
  try { await browser.close(); } finally { await home?.close(); }
}
process.exit(exitCode);
