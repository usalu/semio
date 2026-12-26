import {type Context, type Scenario} from "../lib.ts";
import {annualFromWindow, choose, control, download, fresh, results, resultsExample, section, table} from "../files.ts";

const press = (context: Context, key: string): Promise<boolean> => context.page.locator(control(key)).first().click({timeout: 8000}).then(() => true, () => false);

/** 🔁️ Keeps a run, changes the model, runs again and keeps that one, naming the step an error belongs to. */
export const scenario: Scenario = {id: "tworuns", title: "Two kept runs of two models", async run(context) {
  await fresh(context);
  const calm = async (step: string, act: () => Promise<unknown>) => {
    const before = context.errors.length, began = performance.now(), result = await act();
    const rapid = process.env.ENERGY_COMPARISON_RAPID ?? "";
    if (!(rapid.includes("f") && step === "second run") && !(rapid.includes("v") && ["results again", "comparison again"].includes(step))) await context.page.waitForTimeout(3000);
    return context.check(`${step} without an error`, result && context.errors.length === before, `${Math.round(performance.now() - began)} ms ${context.errors.slice(before).join(" ; ").slice(0, 200)}`);
  };
  if (!await calm("600", () => resultsExample(context, "600"))) return;
  if (!await calm("first run", () => annualFromWindow(context))) return;
  await calm("results", () => results(context));
  if (process.env.ENERGY_COMPARISON_SETTINGS === "1") {
    await calm("prices", () => section(context, /^Energy prices$/u));
    for (const [field, value] of [["currency", "EUR"], ["electricityPerMonth", "10"], ["electricityPerKwh", "0,30"]]) {
      await calm(`price ${field}`, async () => {const input = context.page.locator(control(`${field}.input`)).first(); await input.fill(value); await input.press("Tab"); return true;});
    }
    await calm("factors", () => section(context, /^Primary energy and emission factors$/u));
    await calm("preset", () => choose(context, control("factorPreset.select"), /GModG annex 4/u));
    for (const field of ["primaryFactor.idealHeating", "primaryFactor.idealCooling"]) {
      await calm(field, async () => {const input = context.page.locator(control(`${field}.input`)).first(); await input.fill("1"); await input.press("Tab"); return true;});
    }
    await calm("environment", () => section(context, /^Primary energy and emissions$/u));
    for (const format of ["summaryCsv", "seriesCsv", "report"]) await calm(`export ${format}`, () => download(context, () => press(context, `export.${format}`)));
  }
  await calm("comparison", () => section(context, /^Run comparison$/u));
  await calm("keep", () => press(context, "keep"));
  if (!await calm("900", () => resultsExample(context, "900"))) return;
  if (!await calm("second run", () => annualFromWindow(context))) return;
  await calm("results again", () => results(context));
  await calm("comparison again", () => section(context, /^Run comparison$/u));
  const buttons = context.page.locator(control("keep"));
  context.check("keep target", await buttons.count() === 1, JSON.stringify(await buttons.evaluateAll(nodes => nodes.map(node => {const r = node.getBoundingClientRect(), top = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return {width:r.width,height:r.height,disabled:node.getAttribute("disabled"),ariaDisabled:node.getAttribute("aria-disabled"),top:top?.id,contained:!!top && node.contains(top)};}))));
  await calm("keep again", async () => {
    if (process.env.ENERGY_COMPARISON_KEYBOARD !== "1") return press(context, "keep");
    const button = context.page.locator(control("keep")).first(); await button.focus(); await button.press("Enter"); return true;
  });
  const shown = await table(context);
  context.check("two kept runs", shown?.columns.includes("#2"), shown?.columns.join("|"));
  const figures = shown?.rows.find(row => row[0] === "Ideal loads [kWh]");
  const first = Number(figures?.[shown?.columns.indexOf("#1") ?? -1]);
  const second = Number(figures?.[shown?.columns.indexOf("#2") ?? -1]);
  context.check("comparison preserves the distinct models' results", first > 9000 && second > 3500 && second < 5000, figures?.join(" | "));
  await context.shot("kept");
}};
