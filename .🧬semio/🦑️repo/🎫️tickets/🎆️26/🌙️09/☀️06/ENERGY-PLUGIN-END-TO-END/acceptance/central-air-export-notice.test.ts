import {expect, test} from "bun:test";
import {join} from "node:path";
import {faultNotice} from "../../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🏷️notice-labels/🟦️.ts";
import law from "./central-air-export-notice.json";
import {ANY} from "./model.ts";

test("the shell renders the EnergyPlus refusal in the reader's language from the app declaration", async () => {
  const transfer = await Bun.file(join(ANY, "✏️editor/🔀️file-transfer/🦀️.rs")).text();
  const declaration = await Bun.file(join(ANY, "✏️editor/📄️natural-file/🦀️.rs")).text();
  const authored = (name: string): string => {
    const literal = transfer.match(new RegExp(`^(?:pub\\(crate\\) )?const CENTRAL_AIR_EXPORT_${name}: &str = ("[^"]+");$`, "mu"))?.[1];
    if (!literal) throw new Error(`Missing Energy export declaration ${name}`);
    return JSON.parse(literal);
  };
  expect(authored("CODE")).toBe(law.code);
  expect(declaration).toContain("(CENTRAL_AIR_EXPORT_CODE, LocalizedLabel::native(CENTRAL_AIR_EXPORT_EN, CENTRAL_AIR_EXPORT_DE))");
  const words = {en: authored("EN"), de: authored("DE")};
  const definitions = [{code: law.code, label: {native: words, common: words, reuse: words}}];
  for (const {format, locale, text} of law.cases) {
    if (locale !== "en" && locale !== "de") throw new Error("Unsupported fixture language");
    const formatOnly = {code: law.code, params: {format}};
    expect(faultNotice(formatOnly, definitions, "native", locale)).toEqual({code: law.code, text});
    const localized = {...formatOnly, params: {format, en: words.en.replace("{format}", format), de: words.de.replace("{format}", format)}};
    expect(faultNotice(localized, definitions, "native", locale)).toEqual({code: law.code, text});
  }
});
