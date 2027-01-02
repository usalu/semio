import {shows, until, type Context, type Scenario} from "../lib.ts";
import {annualFromWindow, choose, control, csv, download, fresh, language, node, options, results, resultsExample, section, table, type Table} from "../files.ts";
import {control as inspected, deselect, families, listed, pick} from "../model.ts";

const SECTIONS: [string, RegExp, "table" | "chart" | "inputs" | "findings"][] = [
  ["summary", /^Annual summary$/u, "table"], ["monthly", /^Monthly end use$/u, "chart"], ["electricity", /^Electricity balance$/u, "table"],
  ["electricityMonthly", /^Monthly electricity balance$/u, "table"], ["hourly", /^Hourly values$/u, "chart"], ["duration", /^Load duration curve$/u, "chart"],
  ["balance", /^Zone heat balance$/u, "table"], ["peaks", /^Peaks$/u, "table"], ["comfort", /^Comfort hours$/u, "table"], ["comparison", /^Run comparison$/u, "table"],
  ["notes", /^Ignored and approximated$/u, "findings"], ["prices", /^Energy prices$/u, "inputs"], ["factors", /^Primary energy and emission factors$/u, "inputs"],
  ["environment", /^Primary energy and emissions$/u, "table"],
];

const figure = (text: string) => Number(text.replace(",", "."));
const row = (shown: Table | null, name: RegExp) => shown?.rows.find(cells => name.test(cells[0] ?? ""));
const chart = async (context: Context, id: string) => (await context.page.locator(`[data-surface-id*="energy.results.${id}"], [data-ui-node-key="energy.results.${id}"]`).first().boundingBox().catch(() => null))?.width ?? 0;

/** 🔘️ Activates a results row button. */
const press = (context: Context, key: string): Promise<boolean> => context.page.locator(control(key)).first().click({timeout: 8000}).then(() => true, () => false);

/** 🖊️ Types a value into a results input and commits it by leaving the field. */
async function enter(context: Context, field: string, value: string): Promise<boolean> {
  const input = context.page.locator(control(field + ".input")).first();
  if (!await input.fill(value, {timeout: 8000}).then(() => true, () => false)) return false;
  await input.press("Tab");
  await context.page.waitForTimeout(800);
  return true;
}

export const scenario: Scenario = {id: "results", title: "Results window: sections, series, comparison, prices, factors and exports", async run(context) {
  if (!context.check("editor reopens in English", await fresh(context))) return;
  if (!context.check("600 loaded", await resultsExample(context, "600"))) return;
  if (!context.check("results tab", await results(context))) return;
  context.check("empty state", await shows(context, /No results yet: start the energy simulation/u));
  if (context.check("variation preview available before running", await section(context, /^Variation plan$/u))) {
    context.check("variation plan exposes three axes and no start button",
      await context.page.locator(control("parametric.0.parameter.select")).count() > 0 &&
      await context.page.locator(control("parametric.1.parameter.select")).count() > 0 &&
      await context.page.locator(control("parametric.2.parameter.select")).count() > 0 &&
      await shows(context, /Plan preview only. No simulations have been started\./u) &&
      await context.page.getByRole("button", {name: /^Start (parametric )?runs$/iu}).count() === 0);
    const selectAxis = async (index: number, label: RegExp) => {
      const selected = await choose(context, control(`parametric.${index}.parameter.select`), label);
      await context.page.waitForTimeout(800);
      return selected;
    };
    const target = async (index: number) => {
      const selected = await choose(context, control(`parametric.${index}.target.select`), /^Floor Insulation$/u);
      await context.page.waitForTimeout(800);
      return selected;
    };
    const sparseError = await selectAxis(2, /^Building rotation$/u) &&
      await enter(context, "parametric.2.values", "east") &&
      await shows(context, /^Input 3: A value is not a number\.$/u);
    const cleared = await selectAxis(2, /^Not varied$/u);
    const entered = cleared && await selectAxis(0, /^Building rotation$/u) && await enter(context, "parametric.0.values", "0;90") &&
      await selectAxis(1, /^Layer thickness$/u) && await target(1) && await enter(context, "parametric.1.values", "0.05;0.1") &&
      await selectAxis(2, /^Conductivity$/u) && await target(2) && await enter(context, "parametric.2.values", "0.04;0.08");
    context.check("three-axis known-material plan counts baseline", entered && await shows(context, /Runs in this plan, including baseline: 9/u));
    context.check("variation preview lists baseline and ordered settings", entered &&
      await shows(context, /^Baseline$/u) &&
      await shows(context, /^Building rotation 0 ° · Layer thickness Floor Insulation 0\.05 m · Conductivity Floor Insulation 0\.04 W\/\(m·K\)$/u) &&
      await shows(context, /^Building rotation 90 ° · Layer thickness Floor Insulation 0\.1 m · Conductivity Floor Insulation 0\.08 W\/\(m·K\)$/u));
    context.check("variation input validation removes rows", sparseError && await enter(context, "parametric.0.values", "east") &&
      await shows(context, /Input 1: A value is not a number\./u) &&
      await context.page.getByText(/^Baseline$/u).count() === 0);
    await enter(context, "parametric.0.values", "0;90");
    const german = await language(context, "de") && await results(context);
    context.check("variation preview is German and retains the plan", german &&
      await shows(context, /Nur Planvorschau\. Es wurden keine Simulationen gestartet\./u) &&
      await shows(context, /Größe 1/u) && await shows(context, /Werte 1/u) &&
      await shows(context, /Läufe in diesem Plan einschließlich Ausgangsvariante: 9/u) &&
      await shows(context, /^Ausgangsvariante$/u) &&
      await shows(context, /^Gebäudedrehung 0 ° · Schichtdicke Floor Insulation 0,05 m · Wärmeleitfähigkeit Floor Insulation 0,04 W\/\(m·K\)$/u));
    if (!context.check("restore English after variation preview", await language(context, "en") && await results(context))) return;
  }
  if (!context.check("annual run", await annualFromWindow(context))) return;
  await results(context);
  await section(context, /^Annual summary$/u);
  context.check("banner names the weather", /Weather: /u.test(await node(context, "banner").innerText().catch(() => "")));

  for (const [id, label, kind] of SECTIONS) {
    if (!context.check(`section ${id} selectable`, await section(context, label))) continue;
    if (kind === "inputs") {
      context.check(`section ${id} inputs`, await context.page.locator(`[id$=".input"][id*="energy.results."]`).count() > 0);
      continue;
    }
    if (kind === "findings") {
      context.check("section notes lists the findings", await context.page.getByText(/^Findings \(\d+\)$/iu).count() > 0);
      await context.shot(id);
      continue;
    }
    const shown = await table(context);
    context.check(`section ${id} table`, shown && shown.columns.length >= 2 && (shown.rows.length > 0 || id === "notes"), shown ? `${shown.label}: ${shown.total} rows` : "no table");
    if (kind === "chart") context.check(`section ${id} chart`, await chart(context, id === "monthly" ? "monthly-chart" : id === "hourly" ? "hourly-chart" : "duration-chart") > 100);
    await context.shot(id);
  }

  await section(context, /^Hourly values$/u);
  const quantities = await options(context, control("trace.select"));
  context.check("series offered", quantities.includes("Heating load [kW]") && quantities.includes("Cooling load [kW]"), quantities.join(" | "));
  await choose(context, control("trace.select"), /^Cooling load \[kW\]$/u);
  await context.page.waitForTimeout(800);
  context.check("series selection shown", (await table(context))?.label === "Cooling load [kW]");
  for (const [span, rows] of [["Month", 24], ["Week", 7], ["Day", 24], ["Whole run", 12]] as const) {
    await choose(context, control("span.select"), new RegExp(`^${span}$`, "u"));
    await context.page.waitForTimeout(500);
    const shown = await table(context);
    context.check(`period ${span}`, shown?.total === rows, `${shown?.total} rows, expected ${rows}`);
  }
  await choose(context, control("span.select"), /^Day$/u);
  const before = JSON.stringify((await table(context))?.rows);
  await press(context, "next");
  await context.page.waitForTimeout(800);
  context.check("next period moves", JSON.stringify((await table(context))?.rows) !== before && await context.page.locator(control("offset.input")).inputValue().catch(() => "") === "1");
  const zones = await options(context, control("zone.select"));
  context.check("building and zones offered", zones[0] === "Building" && zones.length > 1, zones.join(" | "));
  await choose(context, control("zone.select"), new RegExp(`^${zones[1] ?? ""}$`, "u"));
  await context.page.waitForTimeout(800);
  const zoned = await options(context, control("trace.select"));
  context.check("zone series offered", zoned.length > 0 && !zoned.includes("Heating load [kW]") || zoned.some(name => /temperature/iu.test(name)), zoned.join(" | "));
  await choose(context, control("zone.select"), /^Building$/u);
  await section(context, /^Load duration curve$/u);
  await context.page.waitForTimeout(1500);
  const curve = (await table(context))?.rows ?? [];
  context.check("duration curve falls", curve.length === 9 && curve.every((cells, index) => !index || figure(cells[2]!) <= figure(curve[index - 1]![2]!)), curve.map(cells => cells[2]).join(" "));

  await section(context, /^Energy prices$/u);
  const priceRoundTrip = async (value: string): Promise<boolean> => {
    if (!await enter(context, "electricityPerKwh", value) || !await section(context, /^Annual summary$/u)) return false;
    if (!await until(async () => await context.page.locator(control("electricityPerKwh.input")).count() === 0, 10_000, 200)) return false;
    if (!await section(context, /^Energy prices$/u)) return false;
    return Boolean(await until(async () => {
      const field = context.page.locator(control("electricityPerKwh.input")).first();
      return await field.isVisible().catch(() => false) && await field.inputValue().catch(() => null) === value;
    }, 10_000, 200));
  };
  context.check("entered zero survives price section remount", await priceRoundTrip("0"));
  await section(context, /^Energy prices$/u);
  context.check("cleared price survives price section remount", await priceRoundTrip(""));
  await section(context, /^Energy prices$/u);
  context.check("prices typed", await enter(context, "currency", "EUR") && await enter(context, "electricityPerMonth", "10") && await enter(context, "electricityPerKwh", "0,30"));
  await section(context, /^Annual summary$/u);
  const billed = row(await table(context), /^Cost: Grid import \[EUR\]$/u);
  context.check("cost holds twelve monthly charges", billed && figure(billed[1]!) >= 120, billed?.join(" ; ") ?? "no cost row");

  await section(context, /^Primary energy and emission factors$/u);
  context.check("preset applied", await choose(context, control("factorPreset.select"), /GModG annex 4/u));
  await context.page.waitForTimeout(800);
  context.check("preset value and source", await context.page.locator(control("primaryFactor.electricity.input")).inputValue().catch(() => "") === "1.8" && await shows(context, /BGBl\. I 2020, 1775/u));
  await section(context, /^Annual summary$/u);
  context.check("missing factors named", row(await table(context), /^Primary energy \[kWh\] \(not shown, factor not set for: Ideal-loads/u));
  await section(context, /^Primary energy and emission factors$/u);
  for (const field of ["primaryFactor.idealHeating", "primaryFactor.idealCooling"]) await enter(context, field, "1");
  await section(context, /^Annual summary$/u);
  const summary = await table(context);
  const primary = row(summary, /^Primary energy \[kWh\] \(factors: /u), site = row(summary, /^Site energy consumption/u);
  context.check("primary energy shown", primary && site && figure(primary[1]!) > 0, `${primary?.join(" ; ")} / ${site?.join(" ; ")}`);
  await section(context, /^Primary energy and emissions$/u);
  context.check("factor table totals", row(await table(context), /^Total$/u)?.[4]?.replace(/\.\d$/u, "") === primary?.[1], `${(await table(context))?.columns.join("|")} ${row(await table(context), /^Total$/u)?.join(";")} against ${primary?.[1]}`);

  const files: Record<string, Awaited<ReturnType<typeof download>>> = {};
  for (const [format, name] of [["summaryCsv", "energy-summary.csv"], ["seriesCsv", "energy-hourly.csv"], ["report", "energy-report.html"]] as const) {
    files[format] = await download(context, () => press(context, `export.${format}`));
    context.check(`export ${format}`, files[format]?.name === name, files[format]?.name ?? "no download");
  }
  if (files.summaryCsv) {
    const records = csv(files.summaryCsv.text);
    context.check("summary CSV sections", ["Annual energy summary", "Monthly energy by end use", "Peaks (hourly means)"].every(title => records.some(record => record.length === 1 && record[0] === title)));
    const exported = records.find(record => /^Site energy consumption/u.test(record[0] ?? ""));
    context.check("summary CSV states the shown figure", exported?.[1] === site?.[1], `${exported?.[1]} against ${site?.[1]}`);
  }
  if (files.seriesCsv && files.summaryCsv) {
    const [header, ...hours] = csv(files.seriesCsv.text).filter(record => record.length > 1);
    context.check("hourly CSV holds a year", hours.length === 8760 && header?.slice(0, 5).join(",") === "Hour,Date,Hour ending,Heating load [W],Cooling load [W]", `${hours.length} rows, ${header?.slice(0, 5).join(",")}`);
    for (const name of ["Ideal-loads heating", "Ideal-loads cooling"]) {
      const column = header?.indexOf(name + " [W]") ?? -1, total = hours.reduce((sum, hour) => sum + Number(hour[column] ?? 0), 0) / 1000;
      const stated = csv(files.summaryCsv.text).find(record => record[0] === `${name} (load, not a fuel)`)?.[1];
      context.check(`${name} hours add up to the summary`, column >= 0 && stated && Math.abs(total - Number(stated)) <= 1, `${total.toFixed(1)} kWh against ${stated}`);
    }
  }
  if (files.report) {
    const report = await context.page.evaluate((html: string) => {
      const parsed = new DOMParser().parseFromString(html, "text/html");
      return {language: parsed.documentElement.lang, title: parsed.querySelector("h1")?.textContent, captions: [...parsed.querySelectorAll("caption")].map(caption => caption.textContent), headers: parsed.querySelectorAll('th[scope="col"]').length, external: parsed.querySelectorAll("script,link,img[src^=http]").length};
    }, files.report.text);
    context.check("HTML report", report.language === "en" && report.title === "Energy simulation report" && report.captions.includes("Annual energy summary") && report.captions.includes("Sources of the factors") && report.headers > 20 && !report.external, JSON.stringify(report).slice(0, 300));
  }

  await section(context, /^Run comparison$/u);
  await press(context, "discard");
  const keep = async (column: string) => {
    if (!await press(context, "keep")) return null;
    return (await until(async () => {
      const shown = await table(context);
      return shown?.columns.includes(column) ? shown : null;
    }, 15_000, 250))?.value ?? null;
  };
  const firstKept = await keep("#1");
  context.check("first run kept", firstKept?.columns.join("|") === "Figure|Current run|#1|Current minus #1", firstKept?.columns.join("|"));
  const matched = row(firstKept, /^Cost less export revenue/u);
  const matchingDifference = matched?.[3]?.match(/-?\d+(?:[.,]\d+)?/u)?.[0];
  context.check("matching tariff bases compare the same run at zero",
    /\bEUR\b/u.test(matched?.[1] ?? "") && /\bEUR\b/u.test(matched?.[2] ?? "") &&
    matchingDifference !== undefined && figure(matchingDifference) === 0, matched?.join(" | "));
  if (!context.check("900 loaded", await resultsExample(context, "900"))) return;
  if (!context.check("second annual run", await annualFromWindow(context))) return;
  await results(context);
  if (!context.check("second run uses USD prices", await section(context, /^Energy prices$/u) &&
    await enter(context, "currency", "USD") && await enter(context, "electricityPerMonth", "10") &&
    await enter(context, "electricityPerKwh", "0,30"))) return;
  await section(context, /^Run comparison$/u);
  const secondPublished = await until(async () => {
    const shown = await table(context);
    const values = row(shown, /^Ideal loads \[kWh\]$/u);
    return shown?.columns.includes("#1") && values && figure(values[1]!) < 5000 && figure(values[2]!) > 9000;
  }, 15_000, 250);
  context.check("comparison shows the finalized second model", secondPublished);
  const compared = await keep("#2");
  const at = (name: string) => compared?.columns.indexOf(name) ?? -1;
  context.check("two kept runs", at("#1") > 0 && at("#2") > 0 && compared!.total === 13, compared?.columns.join("|"));
  const heating = row(compared, /^Ideal loads \[kWh\]$/u);
  context.check("kept runs differ by the model", heating && at("#1") > 0 && at("#2") > 0 && figure(heating[at("#1")]!) !== figure(heating[at("#2")]!) && Math.abs(figure(heating[at("Current minus #1")]!) - (figure(heating[1]!) - figure(heating[at("#1")]!))) <= 0.2, heating?.join(" ; "));
  const cost = row(compared, /^Cost less export revenue/u);
  const costDifference = at("Current minus #1");
  context.check("different currencies prevent a cost difference", costDifference > 0 &&
    /\bUSD\b/u.test(cost?.[1] ?? "") && /\bEUR\b/u.test(cost?.[at("#1")] ?? "") &&
    cost?.[costDifference] === "–", cost?.join(" | "));
  await context.shot("two-runs");

  await deselect(context);
  const zonesFamily = families().find(entry => entry.family === "zones")!;
  const zone = (await listed(context, zonesFamily))[0];
  if (zone) await pick(context, zone.key);
  const name = await inspected(context, "zone.name.input");
  await name?.fill("Changed after run");
  await name?.press("Enter");
  context.check("zone renamed after the run", name && await until(async () => (await listed(context, zonesFamily)).some(entry => entry.text.includes("Changed after run")), 10_000, 250));
  await results(context);
  context.check("outdated banner", await shows(context, /OUTDATED: the model or settings changed/u, 20_000));
}};
