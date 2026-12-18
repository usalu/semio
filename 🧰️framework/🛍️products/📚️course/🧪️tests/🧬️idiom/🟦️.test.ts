/** 🧬️ The Semio idiom, static: sharp corners (no radius), no shadow, no gap or margin between the children of a shared-border owner, no overflow outside a `Scrollable` and no purged shape token, in the course stylesheets, the site brand layers and the course's TSX modules. The cases file is language-agnostic and schema-first; our parser and lint are cross-checked by postcss (the CSS tree), the TypeScript compiler (TSX) and Stylelint (`declaration-property-value-disallowed-list`), and every real file must give the same violations in every engine. These cases fail until every work package has removed its violations; the failure lists them per file.
 *
 * @see ./🧬️idiom.cases.json
 * @see ./🌐️browser.test.ts
 * @see ../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/📐️design-spec.md
 */

import Ajv2020 from "ajv/dist/2020";
import { describe, expect, it } from "vitest";
import schema from "./🧬️idiom.schema.json";
import { CASES, cssRulesOf, filesOf, lintCss, lintCssPostcss, lintCssStylelint, lintScope, lintTsx, lintTsxAst, read, sorted, statedLines, type TsxRule } from "./🧮️lint";

const SCOPES = ["course-css", "site-css", "course-tsx"] as const;
const summary = (rows: ReturnType<typeof lintScope>): string[] => rows.map(([path, found]) => `${path.split("/").slice(-3).join("/")}: ${found.length} (${[...Map.groupBy(found, (one) => one.rule)].map(([rule, group]) => `${rule} ${group.length}`).join(", ")})`);

describe("🧬️ idiom cases", () => {
  it("validates against its own schema and rejects a rule without a verdict", () => {
    const validate = new Ajv2020({ strict: false }).compile(schema);
    expect(validate(CASES), JSON.stringify(validate.errors)).toBe(true);
    expect(validate({ ...CASES, cssRules: [{ id: "x", description: "", property: "a", scopes: ["course-css"] }] })).toBe(false);
  });

  it("reads files in every scope", () => {
    for (const scope of SCOPES) expect(filesOf(scope).length, scope).toBeGreaterThan(0);
    expect(filesOf("course-css").some((path) => path.endsWith("📚️course/🎨️.css"))).toBe(true);
    expect(filesOf("course-css").some((path) => path.endsWith("⚛️react/🎨️.css"))).toBe(true);
  });
});

const expectedOf = (fixture: (typeof CASES.fixtures)[number]): string[] => fixture.expected.map((one) => `${one.rule}@${one.line}`).sort();

describe("🧬️ idiom fixtures, our lint against the cases and against the parser twins", () => {
  for (const fixture of CASES.fixtures) {
    it(fixture.name, () => {
      if (fixture.kind === "css") {
        const rules = cssRulesOf(fixture.scope as never);
        expect(sorted(lintCss(fixture.source, rules))).toEqual(expectedOf(fixture));
        expect(sorted(lintCssPostcss(fixture.source, rules))).toEqual(expectedOf(fixture));
      } else {
        expect(sorted(lintTsx(fixture.source, CASES.tsxRules as TsxRule[]))).toEqual(expectedOf(fixture));
        expect(sorted(lintTsxAst(fixture.source, CASES.tsxRules as TsxRule[]))).toEqual(expectedOf(fixture));
      }
    });
  }
});

describe("🧬️ idiom fixtures, Stylelint twin", () => {
  for (const fixture of CASES.fixtures.filter((one) => one.kind === "css")) {
    it(fixture.name, async () => {
      const rules = cssRulesOf(fixture.scope as never);
      expect(await lintCssStylelint(fixture.source, rules)).toEqual(statedLines(lintCss(fixture.source, rules), rules));
      expect(statedLines(lintCss(fixture.source, rules), rules)).toEqual([...new Set(fixture.expected.filter((one) => rules.some((rule) => rule.stylelint && rule.id === one.rule)).map((one) => one.line))].sort((a, b) => a - b));
    });
  }
});

describe("🧬️ idiom, every engine reads the real files the same way", () => {
  it("gives postcss and Stylelint the same violations as our parser in every stylesheet", async () => {
    for (const scope of ["course-css", "site-css"] as const) {
      const rules = cssRulesOf(scope);
      for (const path of filesOf(scope)) {
        const css = read(path);
        expect(sorted(lintCssPostcss(css, rules)), path).toEqual(sorted(lintCss(css, rules)));
        expect(await lintCssStylelint(css, rules), `${path} (stylelint)`).toEqual(statedLines(lintCss(css, rules), rules));
      }
    }
  }, 120_000);

  it("gives the TypeScript compiler the same violations as our TSX lint in every module", () => {
    for (const path of filesOf("course-tsx")) expect(sorted(lintTsxAst(read(path), CASES.tsxRules as TsxRule[])), path).toEqual(sorted(lintTsx(read(path), CASES.tsxRules as TsxRule[])));
  }, 120_000);
});

describe("🧬️ idiom, the files are free of violations", () => {
  for (const scope of SCOPES) it(`${scope}: none per file`, () => expect(summary(lintScope(scope))).toEqual([]));
});
