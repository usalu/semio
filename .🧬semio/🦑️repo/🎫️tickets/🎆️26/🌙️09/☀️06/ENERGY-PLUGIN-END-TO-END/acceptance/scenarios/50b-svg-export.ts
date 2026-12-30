/** 🖼️ Exports the authored BESTEST elevation from the File menu in both interface languages. */
import {validateSvg} from "../svg-geometry.ts";
import {example, execute, shows, type Scenario} from "../lib.ts";
import {download, fresh, language, menu} from "../files.ts";

const NOTICE = {
  en: /This SVG is a drawing of the elevation\. Keep the Energy model file to continue editing\./u,
  de: /Diese SVG-Datei zeigt eine Ansicht\. Behalten Sie die Energiemodell-Datei zur weiteren Bearbeitung\./u,
};

export const scenario: Scenario = {id: "svg-export", title: "Export the model elevation as SVG", async run(context) {
  if (!context.check("English editor boots", await fresh(context, "en"))) return;
  if (!context.check("BESTEST 600 loaded", await example(context, /bestest[ -]?600\b/iu) !== null)) return;
  try {
    for (const locale of ["en", "de"] as const) {
      if (locale === "de" && !context.check("German selected", await language(context, locale))) return;
      if (!context.check(`${locale}: File > Export model opens`, await menu(context, "file", locale === "en" ? /^Export model/u : /^Modell exportieren/u))) return;
      const format = context.page.locator('[role="combobox"][id$=".export-model.arg.format.input"]').first();
      const current = (await format.innerText({timeout: 8000}).catch(() => "")).trim();
      context.check(`${locale}: IDF is selected by default`, /EnergyPlus IDF/u.test(current), current);
      if (!context.check(`${locale}: format options open`, await format.click({timeout: 8000}).then(() => true, () => false))) return;
      const offered: string[] = await context.page.getByRole("option").allInnerTexts();
      context.check(`${locale}: IDF is the first visible option`, /EnergyPlus IDF/u.test(offered[0] ?? ""), offered.join(" | "));
      if (!context.check(`${locale}: SVG offered`, await context.page.getByRole("option", {name: /^SVG$/u}).first().click({timeout: 5000}).then(() => true, () => false))) return;
      const file = await download(context, () => execute(context, "export-model"));
      if (!context.check(`${locale}: SVG downloaded`, file?.name.toLowerCase().endsWith(".svg"), file?.name ?? "no download")) continue;
      const geometry = validateSvg(file!.text);
      context.check(`${locale}: XML contains model geometry`, geometry.valid, geometry.detail);
      context.check(`${locale}: keep-model notice shown`, await shows(context, NOTICE[locale], 10000));
    }
  } finally {await language(context, "en");}
}};
