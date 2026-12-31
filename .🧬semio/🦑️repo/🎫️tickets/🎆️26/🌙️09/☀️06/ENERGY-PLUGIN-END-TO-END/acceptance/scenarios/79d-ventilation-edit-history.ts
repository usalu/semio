/** 🌬️ Checks live ventilation edits and history in both languages. */
import {mkdtempSync} from "node:fs";
import {join} from "node:path";
import {choose, command, download, fresh, language, openFile} from "../files.ts";
import {INSPECTOR, panel, until, type Context, type Scenario} from "../lib.ts";
import {control, counts, families, pick, redo, reveal, undo} from "../model.ts";
import {ventilationDesignDocument} from "./79c-ventilation-preview.ts";
import {preservesVentilation} from "../ventilation-exchange.ts";
import law from "../../ventilation-edit-history.fixture.json" with {type:"json"};

import evidence from "../../site/ventilation-edit-history-evidence.json" with {type:"json"};

type State = typeof law.states[number];
export const invalidEditChecks = (name: "English" | "German", value: 0 | 101) => ({
  refusal: `${name} ${value}% efficiency refused`, preview: `${name} ${value}% retains preview`,
});
const labels = {
  en: {heading: /At full schedule\s*·\s*design estimate/u, ach: /Design air changes.*1\/h/su, fan: /Design fan power.*\bW\b/su},
  de: {heading: /Bei vollem Zeitplan\s*·\s*Auslegungswert/u, ach: /Auslegungs-Luftwechsel.*1\/h/su, fan: /Ventilatorleistung bei Auslegung.*\bW\b/su},
};

async function text(context: Context, key: string): Promise<string> {
  const row = await reveal(context, `[id$="${INSPECTOR}.${key}"]`, INSPECTOR);
  return row ? row.innerText().catch(() => "") : "";
}

async function field(context: Context, key: string): Promise<number | null> {
  const input = await control(context, `entity.${key}.input`);
  if (!input) return null;
  const value = await input.inputValue().catch(() => "");
  if (!value.trim()) return null;
  const number = Number(value.replace(",", "."));
  return Number.isFinite(number) ? number : null;
}

function numberIn(text: string, value: number): boolean {
  const expected = String(Math.round(value * 1e9) / 1e9).replace(".", "[.,]");
  return new RegExp(`(?:^|[^\\d])${expected}(?![\\d.,])`, "u").test(text);
}

async function expectState(context: Context, step: string, expected: State, locale: "en" | "de"): Promise<boolean> {
  let seen = "";
  const found = await until(async () => {
    const flow = await field(context, "design_flow_m3_s"), pressure = await field(context, "fan_delta_pressure_pa"), efficiency = await field(context, "fan_total_efficiency");
    const heading = await text(context, "ventilation"), ach = await text(context, "ventilation.ach"), fan = await text(context, "ventilation.fan");
    seen = JSON.stringify({flow, pressure, efficiency, heading, ach, fan});
    return flow !== null && Math.abs(flow - expected.flowM3h) < 1e-6 && pressure === expected.pressurePa && efficiency === expected.efficiencyPercent &&
      labels[locale].heading.test(heading) && labels[locale].ach.test(ach) && numberIn(ach, expected.ach) && labels[locale].fan.test(fan) && numberIn(fan, expected.watts) ? seen : null;
  }, 20_000, 200);
  return Boolean(context.check(step, found, seen));
}

async function edit(context: Context, key: string, value: number): Promise<boolean> {
  const input = await control(context, `entity.${key}.input`);
  if (!input) return false;
  await input.fill(String(value));
  await input.press("Tab");
  return true;
}

export const scenario: Scenario = {
  id: evidence.scenario,
  title: "Mechanical ventilation live preview and history in English and German",
  async run(context) {
    if (!context.check("ventilation editor ready", await fresh(context))) return;
    const document = await ventilationDesignDocument();
    document.model.mechanical_ventilations[0].fan_delta_pressure_pa = law.states[0]!.pressurePa;
    const file = join(mkdtempSync(join(context.out, "vent-history-")), "ventilation-history.json");
    await Bun.write(file, JSON.stringify(document));
    const refusal = await openFile(context, file);
    if (!context.check("ventilation design submitted", !refusal, refusal ?? "")) return;
    const family = families().find(row => row.family === "mechanical_ventilations");
    if (!context.check("mechanical ventilation family exists", family)) return;
    const item = (await counts(context, family!, 1))?.value.find(row => row.key === "64");
    if (!context.check("ventilation 64 is listed", item)) return;
    if (!context.check("ventilation selected", await pick(context, item!.key))) return;
    await panel(context, "inspection");
    const units = `[id$="${INSPECTOR}.results.units.select"]`;
    if (!context.check("metric units selected", await reveal(context, units, INSPECTOR) && await choose(context, units, /^SI \(metric\)$/u))) return;
    if (!context.check("ventilation reselected", await pick(context, item!.key))) return;
    if (!await expectState(context, "loaded sentinel preview in English", law.states[0]!, "en")) return;
    const notice = context.page.locator('[data-semio-transient-notice][data-notice-code="energy.ventilation.invalid-fan-efficiency"][role="alert"]');
    const messages = {en: "Enter a fan efficiency greater than 0% and at most 100%.", de: "Geben Sie einen Ventilatorwirkungsgrad größer als 0 % und höchstens 100 % ein."};
    let restored = false;
    try {
      for (const [locale, name] of [["en", "English"], ["de", "German"]] as const) {
        if (!context.check(`${name} selected for invalid edits`, await language(context, locale))) return;
        if (!context.check(`${name} ventilation selected for invalid edits`, await pick(context, item!.key))) return;
        for (const value of [0, 101] as const) {
          const checks = invalidEditChecks(name, value);
          if (!context.check(`${name} ${value}% efficiency submitted`, await edit(context, "fan_total_efficiency", value))) return;
          const found = await until(async () => await notice.count() && await notice.last().isVisible() && (await notice.last().innerText()).includes(messages[locale]) && await notice.last().getAttribute("aria-live") === "assertive", 15_000, 150);
          if (!context.check(checks.refusal, found, JSON.stringify(await notice.allTextContents()))) return;
          await notice.last().getByRole("button").last().click();
          if (!context.check(`${name} ${value}% ventilation reselected`, await pick(context, item!.key))) return;
          if (!await expectState(context, checks.preview, law.states[0]!, locale)) return;
        }
      }
    } finally { restored = await language(context, "en"); context.check("English restored after invalid edits", restored); }
    if (!restored) return;
    const saved = await download(context, () => command(context, "export-model", [{id:"format", label:/^(File format|Dateiformat)$/u, value:"JSON", option:true}]));
    let same = false;
    try { same = Boolean(saved && preservesVentilation(document, JSON.parse(saved.text))); } catch {}
    if (!context.check("Invalid efficiency retains exported ventilation", same, saved?.name ?? "no JSON export")) return;
    if (!context.check("ventilation reselected after invalid edits", await pick(context, item!.key))) return;
    if (!await expectState(context, "English preview restored after invalid edits", law.states[0]!, "en")) return;
    const transitions = [
      {key:"fan_delta_pressure_pa", value:600, from:0, to:1},
      {key:"fan_total_efficiency", value:75, from:1, to:2},
      {key:"design_flow_m3_s", value:1800, from:2, to:3},
    ];
    for (const change of transitions) {
      if (!context.check(`edit ${change.key} submitted`, await edit(context, change.key, change.value))) return;
      if (!await expectState(context, `edit ${change.key} updates preview`, law.states[change.to]!, "en")) return;
      await undo(context);
      if (!await expectState(context, `undo ${change.key} restores preview`, law.states[change.from]!, "en")) return;
      await redo(context);
      if (!await expectState(context, `redo ${change.key} restores preview`, law.states[change.to]!, "en")) return;
    }
    if (!context.check("German selected", await language(context, "de"))) return;
    try {
      if (!context.check("ventilation reselected in German", await pick(context, item!.key))) return;
      if (!await expectState(context, "German preview after edits", law.states[3]!, "de")) return;
      if (!context.check("German flow edit submitted", await edit(context, "design_flow_m3_s", 1440))) return;
      if (!await expectState(context, "German edit updates preview", law.states[4]!, "de")) return;
      await undo(context);
      if (!await expectState(context, "German undo restores preview", law.states[3]!, "de")) return;
      await redo(context);
      if (!await expectState(context, "German redo restores preview", law.states[4]!, "de")) return;
      await context.shot("ventilation-live-history");
    } finally { context.check("English restored", await language(context, "en")); }
  },
};
