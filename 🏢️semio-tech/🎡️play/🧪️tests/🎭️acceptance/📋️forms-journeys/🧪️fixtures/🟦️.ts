/** 🧪️ Checks the journey fixture without a browser: Ajv against its schema, the forms code against every backup, question
 * kind, template, page condition and expected table, and every expected text against the source that publishes it. */
import { describe, expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import { BYTE_ORDER_MARK, exportResponses, responseRows } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📨️response/📤️export/🟦️.ts";
import { FORM_BUILTIN_KINDS, isStepVisible, parseFormsJsonArtifact } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🟦️.ts";
import { largeForm } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🐘️scale/🏭️generator/🟦️.ts";
import journeys from "../../🧫️fixtures/📋️forms/🗺️journeys/🔣️.json" with { type: "json" };
import schema from "../../🧫️fixtures/📋️forms/🗺️journeys/🧬️schema/🔣️.json" with { type: "json" };
import { parseCsv } from "../🧰️driver/🔣️csv/🟦️.ts";
import { backup, calculationForm, everyKindForm, journeyForm, localize, quizForm, signatureForm } from "../🧰️driver/💾️backup/🟦️.ts";
import { piped } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📨️response/📊️report/🪈️piping/🟦️.ts";
import { score } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📨️response/📊️report/💯️scoring/🟦️.ts";
import { answerText, definitionColumns } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📨️response/📊️report/🟦️.ts";
import { parseFormula } from "../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📝️definition/🧮️formula/🟦️.ts";
import { readLaunchLink, writeLaunchLink } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔗️launch-link/🟦️.ts";
import { THEME_BACKGROUNDS, themeAccent } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎨️ThemeScopeHost/🌈️scope/🟦️.ts";

const repository = join(import.meta.dirname, "../../../../../..");
const languages = ["en", "de"] as const;

describe("forms journey fixture", () => {
  test("matches its schema", () => {
    const validate = new Ajv2020({ strict: true }).compile(schema);
    expect(validate(journeys), JSON.stringify(validate.errors)).toBe(true);
  });

  test("covers every built-in question kind and bundled template", () => {
    expect([...journeys.questionKinds].sort()).toEqual([...FORM_BUILTIN_KINDS].sort());
    for (const id of journeys.templates) expect(existsSync(join(repository, journeys.templateRoot, (journeys.templateFolders as Record<string, string>)[id]!, "🔣️.json"))).toBe(true);
  });

  for (const language of languages) {
    test(`${language}: backups decode with the forms code`, () => {
      const document = parseFormsJsonArtifact(journeyForm(language, { closed: true, responseLimit: 2 }, journeys.responses.length));
      expect(document.responses).toHaveLength(journeys.responses.length);
      const scale = JSON.parse(readFileSync(join(repository, journeys.scaleFixture), "utf8"));
      const large = parseFormsJsonArtifact(backup("large", "Large", largeForm(scale.form)));
      expect(large.definition.steps.flatMap(step => step.blocks)).toHaveLength(scale.expect.form.questions);
    });

    test(`${language}: every template decodes as a backup`, () => {
      for (const id of journeys.templates) {
        const source = JSON.parse(readFileSync(join(repository, journeys.templateRoot, (journeys.templateFolders as Record<string, string>)[id]!, "🔣️.json"), "utf8"));
        const template = localize(source, language) as { title: string; definition: unknown };
        expect(() => parseFormsJsonArtifact(backup(id, template.title, template.definition)), id).not.toThrow();
      }
    });

    test(`${language}: the pet page is branched on`, () => {
      const [, animal] = parseFormsJsonArtifact(journeyForm(language)).definition.steps;
      expect(isStepVisible(animal!, { pet: { kind: "text", value: "yes" } })).toBe(true);
      expect(isStepVisible(animal!, { pet: { kind: "text", value: "no" } })).toBe(false);
    });

    test(`${language}: the feature forms decode and behave as the journeys expect`, () => {
      for (const form of [calculationForm(language), quizForm(language), signatureForm(language), everyKindForm(language)]) expect(() => parseFormsJsonArtifact(form), form.id).not.toThrow();
      const { piping, calculation, quiz } = journeys.features;
      expect(piped(journeyForm(language).definition as never, { kind: "step", id: "animal" } as never, piping.title[language], { name: piping.answer } as never, { yes: "", no: "", signature: "", dayFirst: false } as never)).toBe(piping.shown[language]);
      expect(parseFormula(calculation.factors.map(factor => `{${factor.id}}`).join(" * "))).toBeDefined();
      expect(calculation.values.reduce((product, value) => product * value, 1)).toBe(Number(calculation.shown));
      const answers = Object.entries(quiz.answers).map(([questionId, value]) => ({ questionId, value }));
      expect(score(quizForm(language).definition as never, answers)).toMatchObject({ points: quiz.points, maximum: quiz.maximum });
    });

    test(`${language}: every answerable kind reads as the journey expects`, () => {
      const form = everyKindForm(language);
      const columns = new Map(definitionColumns(form.definition as never).map(column => [column.id, column]));
      const spoken = (key: "yes" | "no" | "signature") => journeys.labels[key][language];
      const shownWords = { yes: spoken("yes"), no: spoken("no"), signature: spoken("signature"), dayFirst: language === "de" };
      for (const { question, value, shown } of journeys.features.everyKind) expect(answerText(columns.get(question.id)!, value, shownWords), question.id).toBe(shown[language]);
      expect(journeys.features.everyKind.map(entry => entry.question.kind).sort()).toEqual(FORM_BUILTIN_KINDS.filter(kind => kind !== "note" && kind !== "image").sort());
    });

    test(`${language}: the link round trips with its prefill and the accent is adjusted`, async () => {
      const written = await writeLaunchLink({ origin: "http://localhost", pathname: "/", hash: "#forms" }, { payload: JSON.stringify({ definition: journeyForm(language).definition }), mode: "fill" });
      expect(written.kind).toBe("link");
      const hash = new URL((written as { url: string }).url).hash;
      expect(await readLaunchLink(`${hash}&p.name=${journeys.features.prefill}`)).toMatchObject({ kind: "launch", parameters: { name: journeys.features.prefill } });
      expect(themeAccent(journeys.features.theme.accent, THEME_BACKGROUNDS.light).adjusted).toBe(true);
    });

    test(`${language}: the expected table is what the export writes`, () => {
      const document = parseFormsJsonArtifact(journeyForm(language, {}, journeys.responses.length));
      expect(responseRows(document.definition, document.responses)).toEqual(journeys.expected.csv[language]);
      const csv = exportResponses(document.definition, document.responses, "csv");
      expect(csv.startsWith(BYTE_ORDER_MARK)).toBe(true);
      expect(parseCsv(csv)).toEqual(journeys.expected.csv[language]);
      expect(journeys.expected.csv[language].filter(row => row.join(" ").includes(journeys.expected.search.query))).toHaveLength(journeys.expected.search.matches);
    });
  }

  test("every expected text is published by a named source", () => {
    const sources = journeys.labelSources.map(path => readFileSync(join(repository, path), "utf8")).join("\n");
    const missing = Object.entries(journeys.labels).flatMap(([key, text]) => languages.filter(language => !sources.includes(JSON.stringify(text[language]))).map(language => `${key}.${language}`));
    expect(missing).toEqual([]);
  });
});
