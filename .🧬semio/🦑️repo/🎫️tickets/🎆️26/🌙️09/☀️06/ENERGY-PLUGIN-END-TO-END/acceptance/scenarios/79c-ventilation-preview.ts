/** 🌬️ Opens a model with a mechanical ventilation fan and reads its bilingual design estimate. */
import {mkdtempSync} from "node:fs";
import {join} from "node:path";
import {choose, fresh, language, openFile} from "../files.ts";
import {INSPECTOR, panel, until, type Context, type Scenario} from "../lib.ts";
import {ANY, counts, families, pick, reveal} from "../model.ts";
import evidence from "../../site/ventilation-preview-evidence.json" with {type: "json"};
import fixture from "../../ventilation-preview-fixture.json" with {type: "json"};

const [englishHeading, englishValues, germanHeading, germanValues] = evidence.checks;
const source = join(ANY, "🧪️tests/🧫️fixtures/🏛️bestest-650/🔋️model.json");

async function sectionText(context: Context, key: string): Promise<string> {
  const section = await reveal(context, `[id$="${INSPECTOR}.${key}"]`, INSPECTOR);
  return section ? await section.innerText().catch(() => "") : "";
}

/** 📄️ Wraps the reference model in the canonical Energy document opened by File Open. */
export async function ventilationDesignDocument() {
  const design = fixture.cases.find(row => row.name === "nonzero-fan")!;
  const model = await Bun.file(source).json();
  const [ventilation] = model.mechanical_ventilations;
  if (ventilation?.id !== 64 || ventilation.design_flow_m3_s !== design.flow) throw Error("The authored ventilation reference changed");
  ventilation.fan_delta_pressure_pa = design.pressure;
  ventilation.fan_total_efficiency = design.efficiency;
  return {schema: "energy.model", model, referencedModel: null, weatherLink: null, portableWeather: null};
}

export const scenario: Scenario = {
  id: evidence.scenario,
  title: "Mechanical ventilation design estimates in English and German",
  async run(context) {
    if (!context.check("ventilation editor ready", await fresh(context))) return;
    const document = await ventilationDesignDocument();
    const path = join(mkdtempSync(join(context.out, "vent-")), "ventilation-design.json");
    await Bun.write(path, JSON.stringify(document));
    const refusal = await openFile(context, path);
    if (!context.check("ventilation design submitted", !refusal, refusal ?? "")) return;
    const family = families().find(row => row.family === "mechanical_ventilations");
    if (!context.check("mechanical ventilation family is available", family)) return;
    const item = (await counts(context, family!, 1))?.value[0];
    if (!context.check("one mechanical ventilation is listed", item)) return;
    if (!context.check("mechanical ventilation selected", await pick(context, item!.key))) return;
    await panel(context, "inspection");
    const units = `[id$="${INSPECTOR}.results.units.select"]`;
    if (!context.check("metric ventilation units selected", await reveal(context, units, INSPECTOR) && await choose(context, units, /^SI \(metric\)$/u))) return;
    if (!context.check("mechanical ventilation reselected in SI", await pick(context, item!.key))) return;

    const rendered = await until(async () => {
      const ach = await sectionText(context, "ventilation.ach"), fan = await sectionText(context, "ventilation.fan");
      return /Design air changes.*1\/h/su.test(ach) && /\b13[.,]141666667\b/u.test(ach) &&
        /Design fan power.*\bW\b/su.test(fan) && /\b236[.,]55\b/u.test(fan) ? `${ach} | ${fan}` : null;
    }, 20_000, 200);
    if (!context.check(englishValues!, rendered?.value, rendered?.value ?? "")) return;
    const english = await sectionText(context, "ventilation");
    context.check(englishHeading!, /At full schedule\s*·\s*design estimate/u.test(english), english);

    if (!context.check("German ventilation language selected", await language(context, "de"))) return;
    try {
      if (!context.check("mechanical ventilation selected in German", await pick(context, item!.key))) return;
      const german = await sectionText(context, "ventilation");
      context.check(germanHeading!, /Bei vollem Zeitplan\s*·\s*Auslegungswert/u.test(german), german);
      const deAch = await sectionText(context, "ventilation.ach"), deFan = await sectionText(context, "ventilation.fan");
      context.check(germanValues!, /Auslegungs-Luftwechsel.*1\/h/su.test(deAch) && /\b13[.,]141666667\b/u.test(deAch) &&
        /Ventilatorleistung bei Auslegung.*\bW\b/su.test(deFan) && /\b236[.,]55\b/u.test(deFan), `${deAch} | ${deFan}`);
      await context.shot("design");
    } finally {
      context.check("English ventilation language restored", await language(context, "en"));
    }
  },
};
