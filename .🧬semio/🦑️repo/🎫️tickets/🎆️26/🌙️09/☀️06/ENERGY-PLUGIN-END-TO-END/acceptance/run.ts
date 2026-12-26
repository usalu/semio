/** ✅️ Energy browser acceptance test: one headless browser runs every file of scenarios/ in name order.
 * usage: repo tools exec --light bun -- <this file> [scenario-name-part …]
 * Environment: ENERGY_URL (default http://127.0.0.1:6106/?plugin=energy), ENERGY_OUT (report folder name).
 * ENERGY_TRAPS (a file): records the call stack of every trap of the plugin.
 * A new feature gets a new file scenarios/NN-name.ts exporting `scenario: Scenario`.
 * Exit: 1 with a failed check, else 2 with a missing one (`context.pending`, a feature not landed yet), else 0. */
import {mkdirSync, readdirSync} from "node:fs";
import {join, resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {report, verdict, type Check, type Context, type Scenario} from "./lib.ts";

const repo = resolve(import.meta.dirname, "../../../../../../../.."), url = process.env.ENERGY_URL ?? "http://127.0.0.1:6106/?plugin=energy";
const out = join(import.meta.dirname, "..", "🗑️generated", process.env.ENERGY_OUT ?? "acceptance");
mkdirSync(out, {recursive: true});
const {chromium} = await loadPlaywrightV1(repo);
const browser = await chromium.launch({headless: true, args: [...process.env.ENERGY_TRAPS ? ["--remote-debugging-port=9338"] : [], "--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...process.platform === "darwin" ? ["--use-angle=metal"] : []]});
if (process.env.ENERGY_TRAPS) await (await import("./crash-stack.ts")).recordTraps(9338, process.env.ENERGY_TRAPS);
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, acceptDownloads: true})).newPage();
const checks: Check[] = [], measures: {name: string; value: number; unit: string}[] = [], errors: string[] = [], downloads: string[] = [];
page.on("console", (message: any) => {if (message.type() === "error") {errors.push(message.text()); console.log("[error]", message.text().slice(0, 4000));}});
page.on("pageerror", (error: Error) => errors.push("pageerror " + String(error)));
const record = (check: Check): boolean => {checks.push(check); console.log(`${verdict(check).toUpperCase()} ${check.scenario} ${check.id} ${check.detail}`.trim()); return check.ok;};
const only = process.argv.slice(2);
for (const file of readdirSync(join(import.meta.dirname, "scenarios")).filter(name => name.endsWith(".ts")).sort()) {
  if (only.length && !/^(00|99)-/u.test(file) && !only.some(part => file.includes(part))) continue;
  const {scenario} = await import("./scenarios/" + file) as {scenario: Scenario};
  const context: Context = {
    page, url, out, downloads, errors,
    check(id, ok, detail = "") {return record({scenario: scenario.id, id, ok: Boolean(ok), detail});},
    pending(id, ok, detail = "") {return record({scenario: scenario.id, id, ok: Boolean(ok), detail, missing: !ok});},
    measure(name, value, unit = "ms") {measures.push({name, value, unit}); console.log(`[measure] ${name} ${value.toFixed(0)} ${unit}`);},
    async shot(name) {await page.screenshot({path: join(out, `${scenario.id}-${name}.png`)}).catch(() => {});},
  };
  const started = performance.now();
  try {await scenario.run(context);}
  catch (error) {context.check("ran", false, String(error).split("\n")[0]); await context.shot("failure");}
  await page.keyboard.press("Escape").catch(() => {});
  console.log(`[scenario] ${scenario.id} ${Math.round(performance.now() - started)} ms`);
  report(out, url, checks, measures, errors);
}
await browser.close();
const count = (result: string) => checks.filter(check => verdict(check) === result).length;
console.log(`[acceptance] ${count("pass")}/${checks.length} passed, ${count("FAIL")} failed, ${count("missing")} missing, report ${out}/report.md`);
process.exit(count("FAIL") ? 1 : count("missing") ? 2 : 0);
