/** 🗜️ Vite: the quiz documents as material in pieces. A quiz document imported with `?quiz-index` is its index entry (what the course lists of the quiz and the revision of the whole document, named here once) and with `?quiz-body=<language>` its body reduced to that language — every text `{ en, de }` of it holds that key alone — so the solutions of a quiz are a chunk of their own per language, fetched when the quiz is in play, and the index of all of them weighs next to nothing.
 * @see ../../../📚️course/🟦️.ts — the material that imports them
 * @see ../../../../../../🧰️framework/🛍️products/📚️course/🔨️modules/🗜️material/🟦️.ts — the index entry, the reduction and the revision */
import { readFileSync } from "node:fs";
import { dirname, isAbsolute, resolve } from "node:path";
import type { OwnedBuildPlugin } from "../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts";
import { quizIndexEntry } from "../../../../../../🧰️framework/🛍️products/📚️course/🔨️modules/🗜️material/🟦️.ts";
import { monolingual } from "../../../../../../🧰️framework/🛍️products/📚️course/🔨️modules/🗣️locales/🟦️.ts";

const QUERY = /^(?<file>[^?]+\.json)\?quiz-(?:(?<index>index)|body=(?<language>[a-z]{2,3}))$/u;
const VIRTUAL = /^\0quiz-material:(?<kind>index|body=[a-z]{2,3}):(?<file>.+)\.js$/u;

/** 🗜️ The plugin; `locales` are the languages the course's texts come in. The pieces are virtual modules of their own, so the build's JSON handling never reads them as the document they are made of. */
export function courseQuizMaterialVitePlugin(locales: readonly string[]): OwnedBuildPlugin {
  return {
    name: "architecture-course-quiz-material",
    enforce: "pre",
    resolveId(source, importer) {
      const found = QUERY.exec(source)?.groups;
      if (found === undefined) return undefined;
      const file = isAbsolute(found.file!) && importer === undefined ? found.file! : resolve(importer === undefined ? "" : dirname(importer.split("?")[0]!), found.file!);
      return `\0quiz-material:${found.index === undefined ? `body=${found.language}` : "index"}:${file}.js`;
    },
    load(id) {
      const found = VIRTUAL.exec(id)?.groups;
      if (found === undefined) return undefined;
      const quiz = JSON.parse(readFileSync(found.file!, "utf8"));
      if (found.kind === "index") return `export default ${JSON.stringify(quizIndexEntry(quiz))};`;
      const language = found.kind!.slice("body=".length);
      if (!locales.includes(language)) throw new Error(`Unknown quiz language: ${language}`);
      return `export default ${JSON.stringify(monolingual(quiz, [language], locales))};`;
    },
  };
}
