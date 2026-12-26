/** 🔬️ The results window's table after each choice of series and period, sampled over time, and the primary energy totals.
 * usage: bun <this file> <exported folder> <work folder> */
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {ready} from "./lib.ts";
import {annual, choose, control, options, results, section, table} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
const context = siteContext(page, url + "?plugin=energy", work!, "results-probe", {count: 0});
await page.goto(context.url);
await ready(context);
await page.waitForTimeout(4000);
console.log("PROBE annual", await annual(context), await results(context));
const watch = async (label: string) => {const began = performance.now(); let last = ""; while (performance.now() - began < 3000) {const shown = await table(context), now = `${shown?.label}: ${shown?.total}`; if (now !== last) {console.log("PROBE", label, Math.round(performance.now() - began), now); last = now;} await page.waitForTimeout(60);}};
await section(context, /^Hourly values$/u);
await watch("hourly");
console.log("PROBE spans", (await options(context, control("span.select"))).join(" | "));
await choose(context, control("trace.select"), /^Cooling load \[kW\]$/u);
await watch("cooling");
for (const span of ["Month", "Week", "Day", "Whole run"]) {console.log("PROBE chosen", await choose(context, control("span.select"), new RegExp(`^${span}$`, "u"))); await watch(span);}
await section(context, /^Primary energy and emission factors$/u);
await choose(context, control("factorPreset.select"), /GModG annex 4/u);
await page.waitForTimeout(1500);
for (const name of ["Annual summary", "Primary energy and emissions"]) {await section(context, new RegExp(`^${name}$`, "u")); await page.waitForTimeout(1500); for (const row of (await table(context))?.rows ?? []) if (/rimary|Total|Site/u.test(row[0] ?? "")) console.log("PROBE", name, row.join(" ; "));}
await browser.close(); server.close(); process.exit(0);
