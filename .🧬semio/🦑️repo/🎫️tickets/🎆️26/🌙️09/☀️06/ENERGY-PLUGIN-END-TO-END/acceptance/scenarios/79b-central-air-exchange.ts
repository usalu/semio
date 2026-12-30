import {readFileSync} from "node:fs";
import {join} from "node:path";
import {preservesCentralAir} from "../central-air-exchange.ts";
import {command,download,fresh,language,openFile} from "../files.ts";
import {example,until,type Context,type Scenario} from "../lib.ts";
import {ANY,families,listed} from "../model.ts";

const format = (context: Context, value: string) => command(context, "export-model", [{id: "format", label: /^(File format|Dateiformat)$/u, value, option: true}]);
const selectLanguage = async (context: Context, locale: "en" | "de") => await language(context, locale) &&
  await until(async () => await context.page.locator("html").getAttribute("lang") === locale, 10_000, 250);

export const scenario: Scenario = {id: "central-air-exchange", title: "Use native JSON to exchange central-air designs", async run(context) {
  if (!context.check("editor ready", await fresh(context))) return;
  const fixture = join(ANY, "🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json");
  const original = JSON.parse(readFileSync(fixture, "utf8"));
  const refused = await openFile(context, fixture);
  if (!context.check("central-air model opens", !refused, refused ?? "")) return;
  const loops = families().find(family => family.family === "air_loops")!;
  const loopVisible = () => until(async () => (await listed(context, loops)).some(row => row.text.includes("Central air acceptance loop")), 60_000, 250);
  if (!context.check("the opened model contains its air loop", await loopVisible())) return;

  for (const [locale, option, enclosing, guidance] of [
    ["en", "EnergyPlus IDF", /EnergyPlus idf cannot preserve/u, /In Export model, choose JSON/u],
    ["de", "EnergyPlus epJSON", /EnergyPlus epjson kann die zentrale Lüftungsauslegung nicht erhalten/u, /Unter Modell exportieren JSON auswählen/u],
  ] as const) {
    if (!context.check(`${locale} selected for refusal`, await selectLanguage(context, locale))) return;
    const hadDownload = (): void => {downloads++;};
    let downloads = 0;
    context.page.on("download", hadDownload);
    try {
      if (!context.check(`${locale}: export action dispatched`, await format(context, option))) return;
      const notice = context.page.locator('[data-notice-code="energy.export.central-air"]').filter({hasText: enclosing}).last();
      const text = await notice.innerText({timeout: 15_000}).catch(() => "");
      context.check(`${locale} refusal explains how to preserve the central-air design`, guidance.test(text), text);
      context.check(`${locale} refused export produces no file`, downloads === 0);
    } finally {
      context.page.off("download", hadDownload);
    }
  }
  if (!context.check("English restored after the refusal check", await selectLanguage(context, "en"))) return;
  const file = await download(context, () => format(context, "JSON"));
  if (!context.check("native JSON export downloads", file?.name.endsWith(".json"))) return;
  const exported = JSON.parse(file!.text);
  if (!context.check("native JSON retains the authored air system and its references", preservesCentralAir(original, exported))) return;
  const different = await example(context, /bestest[ -]?600\b/iu);
  if (!context.check("a different model is open before reopening JSON", different !== null && await until(async () =>
    !(await listed(context, loops)).some(row => row.text.includes("Central air acceptance loop")), 30_000, 250))) return;
  const reopened = await openFile(context, file!.path);
  if (!context.check("native JSON opens with its air loop", !reopened && await loopVisible(), reopened ?? "")) return;
  const second = await download(context, () => format(context, "JSON"));
  if (!context.check("reopened model exports as native JSON", second?.name.endsWith(".json"))) return;
  context.check("reopened JSON retains the full authored air graph and schedule values", preservesCentralAir(original, JSON.parse(second!.text)));
}};
