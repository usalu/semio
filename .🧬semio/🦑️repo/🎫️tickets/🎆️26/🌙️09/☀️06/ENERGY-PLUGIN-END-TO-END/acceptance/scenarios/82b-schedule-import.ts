/** 🗓️ A missing or ambiguous epJSON schedule never binds to authored schedule zero. */
import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {command, download, energyModel, fresh, openFile} from "../files.ts";
import {panel, until, type Context, type Scenario} from "../lib.ts";
import {exactScheduleImport, type ScheduleCase} from "../schedule-import.ts";

const path = () => energyModel("io", "import", "deserializers", "artifacts", "epjson", "25.2", "any", "tests", "schedule-identity", "schedule-cases.json");
const cases = (): ScheduleCase[] => JSON.parse(readFileSync(path(), "utf8")).cases;

export const scenario: Scenario = {id: "schedule-import", title: "Import schedule references and preserve the valid zero identity", async run(context) {
  for (const [locale, name, reference] of [["en", "zero valid and missing isolated", "not found"], ["de", "fold duplicate does not capture", "duplicate"]] as const) {
    if (!context.check(`${locale}: editor ready`, await fresh(context, locale))) return;
    const fixture = cases().find(row => row.name === name);
    if (!context.check(`${locale}: mounted fixture exists`, fixture)) return;
    const input = join(context.out, `schedule-reference-${locale}.epjson`);
    writeFileSync(input, JSON.stringify(fixture!.document));
    const refused = await openFile(context, input);
    if (!context.check(`${locale}: epJSON selected through file picker`, !refused, refused ?? "")) return;
    const notice = context.page.locator('[data-notice-code="energy.import.report"]').filter({hasText: reference}).last();
    const expected = locale === "en"
      ? `schedule_name names the schedule "${reference}", which was not imported. The dependent object is skipped.`
      : `schedule_name nennt den Zeitplan "${reference}", der nicht übernommen wurde. Das abhängige Objekt wird übersprungen.`;
    const warning = await until(async () => await notice.isVisible().catch(() => false) ? await notice.innerText().catch(() => "") : "", 30_000, 250);
    if (!context.check(`${locale}: localized visible warning identifies the skipped reference`, Boolean(warning?.value.includes(expected)), warning?.value ?? "no visible import warning")) return;
    if (!context.check(`${locale}: imported zone is visible`, await until(async () => (await panel(context, "artifact")).some(row => /Zone A/iu.test(row.text)), 30_000, 250))) return;
    const output = await download(context, () => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value: "JSON", option: true}]));
    if (!context.check(`${locale}: native JSON downloaded`, output?.name.toLowerCase().endsWith(".json"), output?.name ?? "no download")) return;
    let decoded: unknown;
    try {decoded = JSON.parse(output!.text);} catch {context.check(`${locale}: native JSON parses`, false); return;}
    context.check(`${locale}: only the valid gain retains schedule zero`, exactScheduleImport(decoded, fixture!), output!.name);
    await context.shot(`schedule-import-${locale}`);
  }
}};
