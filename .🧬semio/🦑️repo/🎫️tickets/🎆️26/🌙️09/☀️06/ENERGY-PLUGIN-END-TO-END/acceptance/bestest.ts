/** 🏛️ Runs every bundled BESTEST case over the whole year on a served export, times it and compares the annual summary and peaks with the committed EnergyPlus runs.
 * usage: bun <this file> <exported folder> <work folder> [case,…] */
import {existsSync, readFileSync} from "node:fs";
import {join, resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {COMPLETE, example, ready, shows, start, text} from "./lib.ts";
import {energyModel, results, section, table} from "./files.ts";
import {args, chromium, siteContext} from "./site-context.ts";
import tolerances from "../../../../../../../../✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🏛️bestest/🧪️tests/🧫️fixtures/acceptance.json";
const [folder, work] = process.argv.slice(2, 4).map(path => resolve(path));
const cases = (process.argv[4] ?? "600,610,620,630,640,650,900,910,920,930,940,950,600FF,900FF").split(",");
const {server, url} = await serveStaticSite(folder!), browser = await chromium.launch({headless: true, args});
const failed = {count: 0};
for (const name of cases) {
  const page = await (await browser.newContext({viewport: {width: 1600, height: 1000}, locale: "en-GB"})).newPage();
  const context = siteContext(page, url + "?plugin=energy", work!, `bestest-${name}`, failed);
  await page.goto(context.url); await ready(context); await page.waitForTimeout(3000);
  context.check("example selected", await example(context, new RegExp(`bestest[ -]?${name}\\b`, "iu")) !== null);
  await page.waitForTimeout(1500);
  const began = performance.now();
  await start(context);
  const done = await shows(context, COMPLETE, 170_000), took = Math.round(performance.now() - began);
  await results(context);
  context.check("annual run completed", done, `${took} ms`);
  const rows: string[][] = [];
  for (const title of ["Annual summary", "Peaks"]) {await section(context, new RegExp(`^${title}$`, "u")); await page.waitForTimeout(600); rows.push(...((await table(context))?.rows ?? []));}
  const path = join(energyModel("tests", "fixtures"), `🏛️bestest-${name}`, "🔮️energyplus.json"), reference = existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : null;
  context.check("no browser errors", !context.errors.length, context.errors[0] ?? "");
  if (reference && !name.endsWith("FF")) for (const [label, expected, tolerance] of [
    ["Heating", reference.annual.heatingKwh, tolerances.annualHeatingRelative],
    ["Cooling", reference.annual.coolingKwh, tolerances.annualCoolingRelative],
    ["Building heating load", reference.peak.heatingKw, tolerances.peakRelative],
    ["Building cooling load", reference.peak.coolingKw, tolerances.peakRelative],
  ] as const) {
    const observed = Number(rows.find(row => row[0] === label)?.[1]?.replaceAll(/[,\s]/gu, ""));
    const difference = Math.abs(observed - expected) / expected;
    context.check(`${label} agrees with EnergyPlus`, difference <= tolerance, `${observed} vs ${expected}, ${(difference * 100).toFixed(2)}% within ${tolerance * 100}%`);
  }
  console.log("CASE", name, (await text(context)).match(/Name: [^\n]+/u)?.[0], "|", rows.filter(row => /heat|cool|temperature/iu.test(row[0] ?? "")).map(row => row.join(";")).join(" | ").slice(0, 700));
  await page.context().close();
}
await browser.close(); server.close(); process.exit(failed.count ? 1 : 0);
